//! FFmpeg decoder linked in-process (libavformat/libavcodec/libswresample).
//!
//! Same contract as `decode::decode_ffmpeg`, but without a child process: our
//! own byte stream (after ICY demuxing and recording) is handed to libavformat
//! through a custom `AVIOContext` (`StreamIo`). HLS URLs are opened by
//! libavformat directly.
//!
//! Requires the `ffmpeg-inproc` feature, FFmpeg development files
//! (`FFMPEG_DIR`) and libclang (`LIBCLANG_PATH`) at build time, and the FFmpeg
//! shared libraries at run time.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::{Arc, Once, OnceLock};

use ffmpeg_next as ff;

use crate::PcmFormat;
use crate::cancel::Cancel;
use crate::decode::{DecodeError, DecodeOut, DecodeSummary, FfmpegInput, Sink};

static LAST_WORDS: OnceLock<fn(&str)> = OnceLock::new();

/// Where to write what FFmpeg says right before it ends the program (a
/// failed assertion). By default that is stderr, which nobody sees in a
/// program with windows.
pub fn on_abort(log: fn(&str)) {
    let _ = LAST_WORDS.set(log);
}

#[cfg(all(unix, target_arch = "x86_64"))]
type VaList = *mut ff::ffi::__va_list_tag;
#[cfg(not(all(unix, target_arch = "x86_64")))]
type VaList = ff::ffi::va_list;

/// FFmpeg's log callback; called from any thread.
unsafe extern "C" fn log_callback(
    context: *mut c_void,
    level: c_int,
    format: *const c_char,
    args: VaList,
) {
    let log = match LAST_WORDS.get() {
        Some(log) if level <= ff::ffi::AV_LOG_PANIC => log,
        // SAFETY: the arguments are handed on as they came.
        _ => return unsafe { ff::ffi::av_log_default_callback(context, level, format, args) },
    };
    let mut line = [0 as c_char; 512];
    let mut prefix = 1;
    // SAFETY: the arguments are handed on as they came; `line` is as long as
    // stated and always comes back with a terminating zero.
    let text = unsafe {
        ff::ffi::av_log_format_line2(
            context,
            level,
            format,
            args,
            line.as_mut_ptr(),
            line.len() as c_int,
            &mut prefix,
        );
        CStr::from_ptr(line.as_ptr())
    };
    log(&format!("FFmpeg: {}", text.to_string_lossy().trim_end()));
}

fn init() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let _ = ff::init();
        ff::util::log::set_level(ff::util::log::Level::Fatal);
        // SAFETY: the callback is a plain function that keeps no state.
        unsafe { ff::ffi::av_log_set_callback(Some(log_callback)) };
    });
}

/// A filename gives libavformat a format hint and speeds up probing.
fn filename_hint(ct: Option<&str>) -> Option<&'static str> {
    Some(match ct? {
        "audio/mpeg" | "audio/mp3" | "audio/mpeg3" | "audio/x-mpeg" => "stream.mp3",
        "audio/aac" | "audio/aacp" | "audio/x-aac" | "audio/x-aacp" => "stream.aac",
        "audio/ogg" | "application/ogg" | "audio/vorbis" => "stream.ogg",
        "audio/opus" => "stream.opus",
        "audio/flac" | "audio/x-flac" => "stream.flac",
        "video/x-ms-asf" | "audio/x-ms-wma" => "stream.asf",
        _ => return None,
    })
}

fn describe(dec: &ff::decoder::Audio, rate: u32, channels: u16) -> String {
    let name = dec
        .codec()
        .map(|c| c.name().to_string())
        .unwrap_or_else(|| "?".into());
    // SAFETY: `as_ptr` points at the live codec context owned by `dec`;
    // `avcodec_profile_name` returns a static string or null.
    let profile = unsafe {
        let ctx = dec.as_ptr();
        let p = ff::ffi::avcodec_profile_name((*ctx).codec_id, (*ctx).profile);
        if p.is_null() {
            None
        } else {
            Some(CStr::from_ptr(p).to_string_lossy().into_owned())
        }
    };
    let bitrate = dec.bit_rate();
    let mut s = match profile {
        Some(p) => format!("{name} ({p})"),
        None => name,
    };
    s.push_str(&format!(", {rate} Hz, {channels} ch"));
    if bitrate > 0 {
        s.push_str(&format!(", {} kb/s", bitrate / 1000));
    }
    s
}

pub fn decode_ffmpeg_lib(
    input: FfmpegInput,
    content_type: Option<&str>,
    out_rate: u32,
    cancel: Option<&Arc<Cancel>>,
    sink: Sink<'_>,
) -> Result<DecodeSummary, DecodeError> {
    const MAX_CONSECUTIVE_ERRORS: u32 = 100;
    init();

    let c2 = cancel.cloned();
    let interrupted = move || c2.as_ref().is_some_and(|c| c.is_cancelled());

    // Keep start-up fast on live streams: probe ~128 KB / 1.5 s at most.
    let mut opts = ff::Dictionary::new();
    opts.set("probesize", "131072");
    opts.set("analyzeduration", "1500000");

    let mut ictx = match input {
        FfmpegInput::Reader(r) => {
            let io = ff::format::context::StreamIo::from_read_with_capacity(r, 64 * 1024)
                .map_err(|e| DecodeError::Probe(e.to_string()))?;
            ff::format::input_from_stream_with_interrupt(
                io,
                filename_hint(content_type),
                Some(opts),
                interrupted,
            )
        }
        FfmpegInput::Url(url) => {
            opts.set("user_agent", crate::USER_AGENT);
            opts.set("reconnect", "1");
            opts.set("reconnect_streamed", "1");
            opts.set("reconnect_delay_max", "5");
            if let Some(proxy) = crate::relay::url_for_ffmpeg()? {
                opts.set("http_proxy", &proxy);
                // a relayed connection is for one request
                opts.set("http_persistent", "0");
            }
            ff::format::input_with_interrupt_and_dictionary(&url, interrupted, opts)
        }
    }
    .map_err(|e| DecodeError::Probe(e.to_string()))?;

    let stream = ictx
        .streams()
        .best(ff::media::Type::Audio)
        .ok_or(DecodeError::NoTrack)?;
    let stream_index = stream.index();
    let codec_ctx = ff::codec::context::Context::from_parameters(stream.parameters())
        .map_err(|e| DecodeError::Unsupported(e.to_string()))?;
    let mut decoder = codec_ctx
        .decoder()
        .audio()
        .map_err(|e| DecodeError::Unsupported(e.to_string()))?;

    let mut summary = DecodeSummary {
        codec: describe(&decoder, decoder.rate(), decoder.channels()),
        format: Some(PcmFormat {
            rate: out_rate,
            channels: 2,
        }),
        ..Default::default()
    };
    if !sink(DecodeOut::Codec(summary.codec.clone())) {
        return Ok(summary);
    }

    let out_format = ff::format::Sample::F32(ff::format::sample::Type::Packed);
    let out_fmt = PcmFormat {
        rate: out_rate,
        channels: 2,
    };
    // The resampler is rebuilt whenever the decoded format changes; HE-AAC
    // streams, for example, may switch sample rate after the first frames.
    let mut resampler: Option<(
        (ff::format::Sample, u16, u32),
        ff::software::resampling::Context,
    )> = None;
    let mut frame = ff::frame::Audio::empty();
    let mut samples: Vec<f32> = Vec::new();
    let mut consecutive = 0u32;

    'outer: loop {
        // A fresh packet each time: `av_read_frame` does not release what a
        // reused packet still holds, so reusing one leaked every packet
        // (~4 MB a minute on a 256 kb/s stream). Dropping it frees it.
        let mut packet = ff::Packet::empty();
        match packet.read(&mut ictx) {
            Ok(()) => {}
            Err(ff::Error::Eof) | Err(ff::Error::Exit) => break,
            Err(ff::Error::Other { errno }) if errno == ff::util::error::EAGAIN => continue,
            Err(e) => {
                if summary.frames > 0 {
                    break; // stream dropped after playing: treat as end
                }
                return Err(DecodeError::Codec(e.to_string()));
            }
        }
        if packet.stream() != stream_index {
            continue;
        }
        if decoder.send_packet(&packet).is_err() {
            summary.errors += 1;
            consecutive += 1;
            if consecutive > MAX_CONSECUTIVE_ERRORS {
                return Err(DecodeError::Corrupt);
            }
            continue;
        }
        while decoder.receive_frame(&mut frame).is_ok() {
            consecutive = 0;
            if frame.samples() == 0 || frame.rate() == 0 {
                continue;
            }
            let key = (frame.format(), frame.channels(), frame.rate());
            if resampler.as_ref().is_none_or(|(k, _)| *k != key) {
                let mut layout = frame.channel_layout();
                if layout.channels() <= 0 {
                    layout = ff::ChannelLayout::default(i32::from(frame.channels().max(1)));
                }
                let ctx = ff::software::resampling::Context::get(
                    frame.format(),
                    layout,
                    frame.rate(),
                    out_format,
                    ff::ChannelLayout::STEREO,
                    out_rate,
                )
                .map_err(|e| DecodeError::Codec(format!("resampler: {e}")))?;
                resampler = Some((key, ctx));
            }
            let (_, swr) = resampler.as_mut().expect("resampler set above");
            // Room for everything the resampler can give back now. (Left
            // empty, `run` allocates only as many samples as came in: when
            // upsampling, e.g. 44.1 -> 48 kHz, the rest piled up inside the
            // resampler, so ~8 % less audio came out than the station sent
            // and the buffer slowly ran dry.)
            // SAFETY: `swr` is a live, initialised resampler context.
            let room =
                unsafe { ff::ffi::swr_get_out_samples(swr.as_mut_ptr(), frame.samples() as i32) };
            let room = usize::try_from(room).unwrap_or(0).max(frame.samples()) + 32;
            let mut out = ff::frame::Audio::new(out_format, room, ff::ChannelLayout::STEREO);
            if swr.run(&frame, &mut out).is_err() {
                summary.errors += 1;
                continue;
            }
            let n = out.samples();
            if n == 0 {
                continue;
            }
            let bytes = &out.data(0)[..n * 2 * 4];
            samples.clear();
            samples.extend(
                bytes
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])),
            );
            summary.frames += n as u64;
            if !sink(DecodeOut::Pcm(&samples, out_fmt)) {
                break 'outer;
            }
        }
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_words_reach_the_log() {
        static HEARD: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
        init();
        on_abort(|line| *HEARD.lock().unwrap() = line.to_string());
        let say = |level| unsafe {
            ff::ffi::av_log(
                std::ptr::null_mut(),
                level,
                c"Assertion %s failed at %s:%d\n".as_ptr(),
                c"x".as_ptr(),
                c"hls.c".as_ptr(),
                1907 as c_int,
            )
        };
        say(ff::ffi::AV_LOG_ERROR);
        assert_eq!(*HEARD.lock().unwrap(), "");
        say(ff::ffi::AV_LOG_PANIC);
        assert_eq!(
            *HEARD.lock().unwrap(),
            "FFmpeg: Assertion x failed at hls.c:1907"
        );
    }

    /// A live HLS station that stops answering when its fourth segment is
    /// asked for. Returns the address and a signal that this has happened.
    fn hls_station_that_hangs() -> (String, std::sync::mpsc::Receiver<()>) {
        use std::io::{BufRead, Write};
        const INIT: &[u8] = include_bytes!("../tests/hls/init.mp4");
        const SEGMENT: &[u8] = include_bytes!("../tests/hls/segment.m4s");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/live.m3u8", listener.local_addr().unwrap());
        let (asked, hangs) = std::sync::mpsc::channel();
        let lists = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        std::thread::spawn(move || {
            for mut c in listener.incoming().flatten() {
                let (asked, lists) = (asked.clone(), lists.clone());
                std::thread::spawn(move || {
                    let mut lines = std::io::BufReader::new(c.try_clone().unwrap()).lines();
                    // one connection serves many requests, as real servers do
                    while let Some(Ok(request)) = lines.next() {
                        while lines.next().is_some_and(|l| l.is_ok_and(|l| !l.is_empty())) {}
                        let path = request.split(' ').nth(1).unwrap_or_default();
                        let body = if path.ends_with(".m3u8") {
                            let first =
                                lists.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
                            let mut list = "#EXTM3U\n#EXT-X-VERSION:7\n#EXT-X-TARGETDURATION:1\n\
                                #EXT-X-MEDIA-SEQUENCE:0\n#EXT-X-MAP:URI=\"init.mp4\"\n"
                                .to_string();
                            for i in 0..if first { 3 } else { 4 } {
                                list.push_str(&format!("#EXTINF:1.0,\nseg{i}.m4s\n"));
                            }
                            list.into_bytes()
                        } else if path == "/init.mp4" {
                            INIT.to_vec()
                        } else if path == "/seg3.m4s" {
                            let _ = asked.send(());
                            continue; // no answer; the connection stays open
                        } else {
                            SEGMENT.to_vec()
                        };
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n",
                            body.len()
                        );
                        if c.write_all(head.as_bytes()).is_err() || c.write_all(&body).is_err() {
                            break;
                        }
                    }
                });
            }
        });
        (url, hangs)
    }

    /// Leaving an HLS station while its next segment is being opened ended
    /// the whole program (an assertion in FFmpeg 9.1, fixed in our build:
    /// tools/ffmpeg-min/build.sh). A failure here is an abort of the tests.
    #[test]
    fn leaving_an_hls_station_between_segments() {
        init();
        let ours = ff::format::configuration().contains("--extra-version=radiopyra");
        if !ours && std::env::var_os("RADIOPYRA_ANY_FFMPEG").is_none() {
            eprintln!("not the FFmpeg from tools/ffmpeg-min, skipping");
            return;
        }
        let (url, hangs) = hls_station_that_hangs();
        let cancel = Cancel::new();
        let c2 = cancel.clone();
        let playing = std::thread::spawn(move || {
            let mut sink = |_: DecodeOut<'_>| true;
            decode_ffmpeg_lib(FfmpegInput::Url(url), None, 48_000, Some(&c2), &mut sink)
        });
        hangs
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("the fourth segment was never asked for");
        std::thread::sleep(std::time::Duration::from_millis(300));
        cancel.cancel();
        let summary = playing.join().unwrap().unwrap();
        assert!(summary.frames > 48_000, "{} samples", summary.frames);
    }

    /// 44.1 kHz in, 48 kHz out: every second of the stream must give a full
    /// second of audio (the buffer ran dry when the resampler held some back).
    /// Needs `ffmpeg` (the command-line tool) to make the test file.
    #[test]
    fn upsampling_keeps_length() {
        let dir = std::env::temp_dir().join("radiopyra-test-resample");
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("tone.mp3");
        let ffmpeg = std::env::var("FFMPEG_DIR")
            .map(|d| std::path::Path::new(&d).join("bin").join("ffmpeg"))
            .unwrap_or_else(|_| "ffmpeg".into());
        let made = std::process::Command::new(&ffmpeg)
            .args(["-y", "-loglevel", "error", "-f", "lavfi", "-i"])
            .arg("sine=frequency=440:sample_rate=44100:duration=60")
            .args(["-ac", "2", "-b:a", "128k"])
            .arg(&file)
            .status()
            .is_ok_and(|s| s.success());
        if !made {
            eprintln!("ffmpeg not found, skipping");
            return;
        }
        let reader = Box::new(std::fs::File::open(&file).unwrap());
        let mut frames = 0usize;
        let mut sink = |out: DecodeOut<'_>| {
            if let DecodeOut::Pcm(s, _) = out {
                frames += s.len() / 2;
            }
            true
        };
        decode_ffmpeg_lib(
            FfmpegInput::Reader(reader),
            Some("audio/mpeg"),
            48_000,
            None,
            &mut sink,
        )
        .unwrap();
        let secs = frames as f64 / 48_000.0;
        assert!((secs - 60.0).abs() < 0.2, "{secs} s of audio from 60 s");
    }
}
