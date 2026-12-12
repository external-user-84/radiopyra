//! RadioPyra engine spike: play a station, build a test list, and batch-test
//! decoders against many real stations.

mod probe;
mod stations;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use radiopyra_engine::decode::DecoderKind;
use radiopyra_engine::player::{self, PlayerEvent, PlayerOptions, RecordOptions};

#[derive(Parser)]
#[command(name = "engine-spike", about = "RadioPyra audio engine spike")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Dec {
    Auto,
    Symphonia,
    Ffmpeg,
    /// FFmpeg linked in-process (build with `--features ffmpeg-inproc`).
    FfmpegLib,
}

impl From<Dec> for DecoderKind {
    fn from(d: Dec) -> Self {
        match d {
            Dec::Auto => DecoderKind::Auto,
            Dec::Symphonia => DecoderKind::Symphonia,
            Dec::Ffmpeg => DecoderKind::Ffmpeg,
            Dec::FfmpegLib => DecoderKind::FfmpegLib,
        }
    }
}

#[derive(Subcommand)]
enum Cmd {
    /// Play a station on the default audio device.
    Play {
        url: String,
        #[arg(long, value_enum, default_value = "auto")]
        decoder: Dec,
        #[arg(long, default_value = "ffmpeg")]
        ffmpeg: PathBuf,
        /// Stop after this many seconds (default: play until the stream ends).
        #[arg(long)]
        seconds: Option<u64>,
        #[arg(long, default_value_t = 0.5)]
        volume: f32,
        /// Record the raw stream into this folder.
        #[arg(long)]
        record: Option<PathBuf>,
        /// Start a new file whenever the stream title changes.
        #[arg(long)]
        split: bool,
        /// Re-encode the recording to MP3 at this bitrate (kb/s).
        #[arg(long)]
        mp3: Option<u32>,
    },
    /// Build a test list: random stations from our database, plus history and
    /// favourites from a user's own RadioSure.xml.
    MakeList {
        /// RadioSure.xml (history and favourites are always included).
        #[arg(long)]
        rsxml: Option<PathBuf>,
        /// Station database (`fresh.pyra`) to sample from.
        #[arg(long)]
        db: Option<PathBuf>,
        /// Number of stations to sample from the database.
        #[arg(long, default_value_t = 70)]
        sample: usize,
        #[arg(long, default_value_t = 2026)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Test many stations with one or more decoders and write a report.
    Probe {
        /// Tab-separated list: title<TAB>url<TAB>origin
        #[arg(long)]
        list: PathBuf,
        #[arg(long)]
        out_dir: PathBuf,
        #[arg(long, value_delimiter = ',', default_value = "symphonia,ffmpeg")]
        decoders: Vec<Dec>,
        #[arg(long, default_value = "ffmpeg")]
        ffmpeg: PathBuf,
        #[arg(long, default_value_t = 8)]
        jobs: usize,
        /// Seconds of audio to decode per station.
        #[arg(long, default_value_t = 6.0)]
        seconds: f64,
        #[arg(long)]
        limit: Option<usize>,
    },
}

fn main() -> Result<()> {
    radiopyra_engine::output::prepare_environment();
    match Cli::parse().cmd {
        Cmd::Play {
            url,
            decoder,
            ffmpeg,
            seconds,
            volume,
            record,
            split,
            mp3,
        } => play(
            &url,
            decoder.into(),
            ffmpeg,
            seconds,
            volume,
            record,
            split,
            mp3,
        ),
        Cmd::MakeList {
            rsxml,
            db,
            sample,
            seed,
            out,
        } => stations::make_list(rsxml.as_deref(), db.as_deref(), sample, seed, &out),
        Cmd::Probe {
            list,
            out_dir,
            decoders,
            ffmpeg,
            jobs,
            seconds,
            limit,
        } => probe::run(&probe::ProbeConfig {
            list,
            out_dir,
            decoders: decoders.into_iter().map(Into::into).collect(),
            ffmpeg,
            jobs: jobs.max(1),
            seconds,
            limit,
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    url: &str,
    decoder: DecoderKind,
    ffmpeg: PathBuf,
    seconds: Option<u64>,
    volume: f32,
    record: Option<PathBuf>,
    split: bool,
    mp3: Option<u32>,
) -> Result<()> {
    let (tx, rx) = crossbeam_channel::unbounded();
    let opts = PlayerOptions {
        decoder,
        ffmpeg,
        volume,
        record: record.map(|dir| RecordOptions {
            dir,
            split_by_track: split,
            mp3_kbps: mp3,
        }),
        ..Default::default()
    };
    let t0 = Instant::now();
    let handle = player::play(url, opts, tx);
    let deadline = seconds.map(|s| t0 + Duration::from_secs(s));
    loop {
        let wait = deadline.map_or(Duration::from_millis(500), |d| {
            d.saturating_duration_since(Instant::now())
                .min(Duration::from_millis(500))
        });
        match rx.recv_timeout(wait) {
            Ok(ev) => {
                let stop = matches!(ev, PlayerEvent::Stopped);
                print_event(t0, &ev);
                if stop {
                    break;
                }
            }
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                if deadline.is_some_and(|d| Instant::now() >= d) {
                    println!(
                        "[{:>6.2}s] time limit reached, stopping",
                        t0.elapsed().as_secs_f32()
                    );
                    handle.stop();
                    for ev in rx.try_iter() {
                        print_event(t0, &ev);
                    }
                    return Ok(());
                }
            }
            Err(_) => break,
        }
    }
    Ok(())
}

fn print_event(t0: Instant, ev: &PlayerEvent) {
    let t = t0.elapsed().as_secs_f32();
    match ev {
        PlayerEvent::Connecting(u) => println!("[{t:>6.2}s] connecting {u}"),
        PlayerEvent::Connected(i) => {
            println!(
                "[{t:>6.2}s] connected: {} ({}){}",
                i.final_url,
                i.content_type.as_deref().unwrap_or("?"),
                if i.icy_status_line {
                    " [ICY server]"
                } else {
                    ""
                }
            );
            if let Some(n) = &i.icy_name {
                println!("          station: {n}");
            }
            if !i.playlists.is_empty() {
                let p: Vec<_> = i.playlists.iter().map(|k| k.name()).collect();
                println!("          via playlist: {}", p.join(" > "));
            }
        }
        PlayerEvent::Decoder(k) => println!("[{t:>6.2}s] decoder: {}", k.name()),
        PlayerEvent::Codec(c) => println!("[{t:>6.2}s] codec: {c}"),
        PlayerEvent::Format(f) => println!(
            "[{t:>6.2}s] decoded format: {} Hz, {} ch",
            f.rate, f.channels
        ),
        PlayerEvent::Playing { device, startup_ms } => {
            println!("[{t:>6.2}s] PLAYING on \"{device}\" (startup {startup_ms} ms)")
        }
        PlayerEvent::Title(s) => println!("[{t:>6.2}s] ♪ {s}"),
        PlayerEvent::RecordingStarted(d) => println!("[{t:>6.2}s] recording into {}", d.display()),
        PlayerEvent::RecordingFiles(f) => {
            for p in f {
                let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                println!("          recorded: {} ({} KB)", p.display(), size / 1024);
            }
        }
        PlayerEvent::Error(e) => println!("[{t:>6.2}s] ERROR: {e}"),
        PlayerEvent::Stopped => println!("[{t:>6.2}s] stopped"),
    }
}
