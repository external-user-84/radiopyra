//! Batch tester: connect to many stations, decode a few seconds with each
//! decoder (no audio output), and report what works and why not.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use radiopyra_engine::cancel::Cancel;
use radiopyra_engine::decode::{self, DecodeOut, DecoderKind, FfmpegInput};
use radiopyra_engine::http::RequestOptions;
use radiopyra_engine::icy::IcyReader;
use radiopyra_engine::source::{self, Opened};

use crate::stations::{self, Station};

pub struct ProbeConfig {
    pub list: PathBuf,
    pub out_dir: PathBuf,
    pub decoders: Vec<DecoderKind>,
    pub ffmpeg: PathBuf,
    pub jobs: usize,
    pub seconds: f64,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Default)]
struct ProbeResult {
    title: String,
    url: String,
    origin: String,
    decoder: String,
    ok: bool,
    category: String,
    error: String,
    final_url: String,
    playlists: String,
    hls: bool,
    content_type: String,
    icy_server: bool,
    icy_metaint: bool,
    codec: String,
    rate: u32,
    channels: u16,
    connect_ms: u128,
    first_audio_ms: Option<u128>,
    decoded_s: f64,
    decode_errors: u32,
    stream_title: String,
}

const WALL_LIMIT: Duration = Duration::from_secs(30);
const MIN_OK_SECONDS: f64 = 2.0;

pub fn run(cfg: &ProbeConfig) -> Result<()> {
    let mut list = stations::read_list(&cfg.list)?;
    if let Some(n) = cfg.limit {
        list.truncate(n);
    }
    fs::create_dir_all(&cfg.out_dir)?;
    let jobs: Vec<(Station, DecoderKind)> = list
        .iter()
        .flat_map(|s| cfg.decoders.iter().map(move |d| (s.clone(), *d)))
        .collect();
    let total = jobs.len();
    println!(
        "probing {} stations × {} decoders = {} jobs, {} in parallel",
        list.len(),
        cfg.decoders.len(),
        total,
        cfg.jobs
    );

    let queue = Arc::new(Mutex::new(jobs.into_iter().enumerate().collect::<Vec<_>>()));
    let results = Arc::new(Mutex::new(Vec::<(usize, ProbeResult)>::new()));
    let started = Instant::now();
    let mut workers = Vec::new();
    for _ in 0..cfg.jobs {
        let queue = queue.clone();
        let results = results.clone();
        let ffmpeg = cfg.ffmpeg.clone();
        let seconds = cfg.seconds;
        workers.push(thread::spawn(move || {
            loop {
                let Some((idx, (st, dec))) = queue.lock().unwrap().pop() else {
                    break;
                };
                let mut r = probe_one(&st, dec, &ffmpeg, seconds);
                // like the app: when the address fails, try the fallback one
                if !r.ok
                    && let Some(alt) = &st.alt
                {
                    let alt_st = Station {
                        url: alt.clone(),
                        ..st.clone()
                    };
                    let r2 = probe_one(&alt_st, dec, &ffmpeg, seconds);
                    if r2.ok {
                        r = ProbeResult {
                            origin: format!("{} (alt)", r2.origin),
                            ..r2
                        };
                    }
                }
                let done = {
                    let mut res = results.lock().unwrap();
                    res.push((idx, r.clone()));
                    res.len()
                };
                println!(
                    "[{done:>3}/{total}] {:<9} {:<4} {:<34.34} {}",
                    r.decoder,
                    if r.ok { "OK" } else { "FAIL" },
                    r.title,
                    if r.ok {
                        r.codec.clone()
                    } else {
                        format!("{}: {:.80}", r.category, r.error)
                    }
                );
            }
        }));
    }
    for w in workers {
        let _ = w.join();
    }
    let mut results: Vec<ProbeResult> = {
        let mut v = std::mem::take(&mut *results.lock().unwrap());
        v.sort_by_key(|(i, _)| *i);
        v.into_iter().map(|(_, r)| r).collect()
    };
    results.sort_by(|a, b| a.url.cmp(&b.url).then(a.decoder.cmp(&b.decoder)));

    let csv_path = cfg.out_dir.join("probe-results.csv");
    fs::write(&csv_path, to_csv(&results))?;
    let md_path = cfg.out_dir.join("probe-summary.md");
    fs::write(&md_path, summary(&results, cfg, started.elapsed()))?;
    println!(
        "\nwrote {}\nwrote {}",
        csv_path.display(),
        md_path.display()
    );
    Ok(())
}

fn probe_one(
    st: &Station,
    dec: DecoderKind,
    ffmpeg: &std::path::Path,
    seconds: f64,
) -> ProbeResult {
    let mut r = ProbeResult {
        title: st.title.clone(),
        url: st.url.clone(),
        origin: st.origin.clone(),
        decoder: dec.name().into(),
        ..Default::default()
    };
    let cancel = Cancel::new();
    // Watchdog: hard wall-clock limit per job.
    let (done_tx, done_rx) = crossbeam_channel::bounded::<()>(1);
    let wd_cancel = cancel.clone();
    let watchdog = thread::spawn(move || {
        if done_rx.recv_timeout(WALL_LIMIT).is_err() {
            wd_cancel.cancel();
        }
    });

    let t0 = Instant::now();
    let req = RequestOptions {
        connect_timeout: Duration::from_secs(8),
        read_timeout: Duration::from_secs(10),
        ..Default::default()
    };
    let opened = source::open(&st.url, &req, Some(&cancel));
    match opened {
        Err(e) => {
            r.error = e.to_string();
            r.category = categorize(&r.error, cancel.is_cancelled());
        }
        Ok(opened) => {
            let info = opened.info().clone();
            r.final_url = info.final_url.clone();
            r.playlists = info
                .playlists
                .iter()
                .map(|k| k.name())
                .collect::<Vec<_>>()
                .join(">");
            r.hls = info.hls;
            r.content_type = info.content_type.clone().unwrap_or_default();
            r.icy_server = info.icy_status_line;
            r.icy_metaint = info.icy_metaint.is_some();
            r.connect_ms = info.connect_ms;

            let title_seen = Arc::new(Mutex::new(String::new()));
            let input = match opened {
                Opened::Hls { url, .. } => FfmpegInput::Url(url.to_string()),
                Opened::Stream { body, .. } => {
                    let mut reader: Box<dyn Read + Send> = body;
                    if let Some(mi) = info.icy_metaint {
                        let ts = title_seen.clone();
                        reader = Box::new(IcyReader::new(
                            reader,
                            mi,
                            Default::default(),
                            Box::new(move |m| {
                                if let (Some(t), Ok(mut s)) = (m.stream_title, ts.lock())
                                    && s.is_empty()
                                {
                                    *s = t;
                                }
                            }),
                        ));
                    }
                    FfmpegInput::Reader(reader)
                }
            };

            let mut first_audio = None;
            let mut frames = 0u64;
            let mut rate = 0u32;
            let mut sink = |out: DecodeOut<'_>| -> bool {
                match out {
                    DecodeOut::Codec(_) => true,
                    DecodeOut::Pcm(s, f) => {
                        if first_audio.is_none() {
                            first_audio = Some(t0.elapsed().as_millis());
                        }
                        rate = f.rate;
                        frames += (s.len() / usize::from(f.channels.max(1))) as u64;
                        (frames as f64 / f64::from(f.rate.max(1))) < seconds
                    }
                }
            };
            let res = decode::run(
                dec,
                input,
                info.content_type.as_deref(),
                ffmpeg,
                48_000,
                Some(&cancel),
                &mut sink,
            );
            r.first_audio_ms = first_audio;
            r.decoded_s = if rate > 0 {
                frames as f64 / f64::from(rate)
            } else {
                0.0
            };
            match res {
                Ok(sum) => {
                    r.codec = sum.codec;
                    if let Some(f) = sum.format {
                        r.rate = f.rate;
                        r.channels = f.channels;
                    }
                    r.decode_errors = sum.errors;
                    r.ok = r.decoded_s >= MIN_OK_SECONDS.min(seconds);
                    if !r.ok {
                        r.error =
                            format!("only {:.1}s of audio before the stream ended", r.decoded_s);
                        r.category = if cancel.is_cancelled() {
                            "timeout".into()
                        } else {
                            "stream-ended".into()
                        };
                    }
                }
                Err(e) => {
                    r.error = e.to_string();
                    r.category = categorize(&r.error, cancel.is_cancelled());
                    // A partial decode that reached the target is still a pass.
                    if r.decoded_s >= MIN_OK_SECONDS.min(seconds) {
                        r.ok = true;
                    }
                }
            }
            r.stream_title = title_seen.lock().map(|s| s.clone()).unwrap_or_default();
        }
    }
    cancel.cancel();
    let _ = done_tx.send(());
    let _ = watchdog.join();
    r
}

fn categorize(err: &str, timed_out: bool) -> String {
    let e = err.to_ascii_lowercase();
    let c = if timed_out {
        "timeout"
    } else if e.contains("dns") {
        "dns"
    } else if e.contains("tls") || e.contains("certificate") {
        "tls"
    } else if e.contains("cannot connect") {
        "connect"
    } else if e.contains("http status 4") {
        "http-4xx"
    } else if e.contains("http status 5") {
        "http-5xx"
    } else if e.contains("not audio") {
        "not-audio"
    } else if e.contains("playlist") {
        "playlist"
    } else if e.contains("hls") {
        "hls-unsupported"
    } else if e.contains("unrecognised") || e.contains("unsupported") || e.contains("no decodable")
    {
        "codec-unsupported"
    } else if e.contains("timed out") || e.contains("os error 10060") || e.contains("would block") {
        "timeout"
    } else if e.contains("ffmpeg") {
        "ffmpeg-error"
    } else if e.contains("corrupt") || e.contains("decoder error") {
        "decode-error"
    } else {
        "other"
    };
    c.into()
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn to_csv(rs: &[ProbeResult]) -> String {
    let mut out = String::from(
        "title,url,origin,decoder,ok,category,error,final_url,playlists,hls,content_type,icy_server,icy_metaint,codec,rate,channels,connect_ms,first_audio_ms,decoded_s,decode_errors,stream_title\n",
    );
    for r in rs {
        let row = [
            csv_field(&r.title),
            csv_field(&r.url),
            csv_field(&r.origin),
            r.decoder.clone(),
            r.ok.to_string(),
            r.category.clone(),
            csv_field(&r.error),
            csv_field(&r.final_url),
            r.playlists.clone(),
            r.hls.to_string(),
            csv_field(&r.content_type),
            r.icy_server.to_string(),
            r.icy_metaint.to_string(),
            csv_field(&r.codec),
            r.rate.to_string(),
            r.channels.to_string(),
            r.connect_ms.to_string(),
            r.first_audio_ms.map(|v| v.to_string()).unwrap_or_default(),
            format!("{:.1}", r.decoded_s),
            r.decode_errors.to_string(),
            csv_field(&r.stream_title),
        ];
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

fn median(mut v: Vec<u128>) -> Option<u128> {
    if v.is_empty() {
        return None;
    }
    v.sort_unstable();
    Some(v[v.len() / 2])
}

fn summary(rs: &[ProbeResult], cfg: &ProbeConfig, elapsed: Duration) -> String {
    let mut s = String::new();
    let stations: BTreeMap<&str, Vec<&ProbeResult>> =
        rs.iter().fold(BTreeMap::new(), |mut m, r| {
            m.entry(r.url.as_str()).or_insert_with(Vec::new).push(r);
            m
        });
    let n = stations.len();
    let _ = writeln!(s, "# RadioPyra engine spike – probe summary\n");
    let _ = writeln!(
        s,
        "{} stations, decoders: {}, {:.0} s of audio per test, run time {:.0} s.\n",
        n,
        cfg.decoders
            .iter()
            .map(|d| d.name())
            .collect::<Vec<_>>()
            .join(", "),
        cfg.seconds,
        elapsed.as_secs_f64()
    );

    let _ = writeln!(s, "## Pass rate per decoder\n");
    let _ = writeln!(
        s,
        "| Decoder | OK | Fail | Pass rate | Median time to first audio |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|");
    let mut decs: Vec<&str> = rs.iter().map(|r| r.decoder.as_str()).collect();
    decs.sort_unstable();
    decs.dedup();
    for d in &decs {
        let all: Vec<_> = rs.iter().filter(|r| r.decoder == *d).collect();
        let ok = all.iter().filter(|r| r.ok).count();
        let med = median(
            all.iter()
                .filter(|r| r.ok)
                .filter_map(|r| r.first_audio_ms)
                .collect(),
        );
        let _ = writeln!(
            s,
            "| {d} | {ok} | {} | {:.0}% | {} |",
            all.len() - ok,
            100.0 * ok as f64 / all.len().max(1) as f64,
            med.map(|m| format!("{m} ms")).unwrap_or("–".into())
        );
    }

    // Auto policy: what the player would choose per stream.
    let mut auto_ok = 0;
    let mut any_ok = 0;
    let mut reachable = 0;
    for rows in stations.values() {
        if rows.iter().any(|r| r.ok) {
            any_ok += 1;
        }
        if rows.iter().any(|r| {
            !matches!(
                r.category.as_str(),
                "dns"
                    | "connect"
                    | "http-4xx"
                    | "http-5xx"
                    | "tls"
                    | "not-audio"
                    | "playlist"
                    | "timeout"
            ) || r.ok
        }) {
            reachable += 1;
        }
        let first = rows[0];
        let ct = (!first.content_type.is_empty()).then_some(first.content_type.as_str());
        let kind = DecoderKind::Auto.resolve(ct, first.hls);
        if rows.iter().any(|r| r.decoder == kind.name() && r.ok) {
            auto_ok += 1;
        }
    }
    let _ = writeln!(
        s,
        "\n**Playable by any decoder:** {any_ok}/{n} ({:.0}%). **Auto policy** (Symphonia for MP3/FLAC, FFmpeg otherwise): {auto_ok}/{n}. **Reachable** (server answered with audio): {reachable}/{n}.\n",
        100.0 * any_ok as f64 / n.max(1) as f64
    );

    let _ = writeln!(s, "## Failure reasons\n");
    let _ = writeln!(s, "| Category | {} |", decs.join(" | "));
    let _ = writeln!(s, "|---|{}", "---|".repeat(decs.len()));
    let mut cats: Vec<&str> = rs
        .iter()
        .filter(|r| !r.ok)
        .map(|r| r.category.as_str())
        .collect();
    cats.sort_unstable();
    cats.dedup();
    for c in cats {
        let cells: Vec<String> = decs
            .iter()
            .map(|d| {
                rs.iter()
                    .filter(|r| !r.ok && r.decoder == *d && r.category == c)
                    .count()
                    .to_string()
            })
            .collect();
        let _ = writeln!(s, "| {c} | {} |", cells.join(" | "));
    }

    let _ = writeln!(s, "\n## Stream types (successful streams)\n");
    let mut by_codec: BTreeMap<String, usize> = BTreeMap::new();
    for r in rs.iter().filter(|r| r.ok && r.decoder == "ffmpeg") {
        let c = r.codec.split(',').next().unwrap_or("").trim().to_string();
        *by_codec
            .entry(if r.hls { format!("{c} [HLS]") } else { c })
            .or_default() += 1;
    }
    if by_codec.is_empty() {
        for r in rs.iter().filter(|r| r.ok) {
            *by_codec.entry(r.codec.clone()).or_default() += 1;
        }
    }
    let _ = writeln!(s, "| Codec (FFmpeg description) | Stations |\n|---|---|");
    for (c, k) in &by_codec {
        let _ = writeln!(s, "| {c} | {k} |");
    }

    let protocol = |pred: &dyn Fn(&ProbeResult) -> bool| {
        stations.values().filter(|rows| pred(rows[0])).count()
    };
    let _ = writeln!(s, "\n## Protocol facts\n");
    let _ = writeln!(
        s,
        "- HTTPS final URL: {}",
        protocol(&|r| r.final_url.starts_with("https"))
    );
    let _ = writeln!(
        s,
        "- Old SHOUTcast `ICY 200 OK` servers: {}",
        protocol(&|r| r.icy_server)
    );
    let _ = writeln!(
        s,
        "- ICY metadata offered: {}",
        protocol(&|r| r.icy_metaint)
    );
    let _ = writeln!(
        s,
        "- Reached through a playlist: {}",
        protocol(&|r| !r.playlists.is_empty())
    );
    let _ = writeln!(s, "- HLS: {}", protocol(&|r| r.hls));

    let _ = writeln!(s, "\n## Stations where decoders disagree\n");
    let _ = writeln!(
        s,
        "| Station | Content type | Result per decoder |\n|---|---|---|"
    );
    for rows in stations.values() {
        if rows.iter().any(|r| r.ok) && rows.iter().any(|r| !r.ok) {
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    if r.ok {
                        format!("{}: OK ({})", r.decoder, r.codec)
                    } else {
                        format!("{}: {} – {:.60}", r.decoder, r.category, r.error)
                    }
                })
                .collect();
            let _ = writeln!(
                s,
                "| {} | {} | {} |",
                rows[0].title.replace('|', "/"),
                rows[0].content_type,
                per.join("<br>").replace('|', "/")
            );
        }
    }

    let _ = writeln!(s, "\n## Stations that failed everywhere\n");
    let _ = writeln!(s, "| Station | Origin | Reason |\n|---|---|---|");
    for rows in stations.values() {
        if rows.iter().all(|r| !r.ok) {
            let r = rows[0];
            let _ = writeln!(
                s,
                "| {} | {} | {}: {:.90} |",
                r.title.replace('|', "/"),
                r.origin,
                r.category,
                r.error.replace('|', "/")
            );
        }
    }
    s
}
