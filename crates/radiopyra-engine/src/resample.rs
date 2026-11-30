//! Channel mapping and sample-rate conversion to the output device format.
//!
//! SPIKE: linear interpolation. Audible on careful listening at 44.1→48 kHz;
//! the application will use a windowed-sinc resampler (e.g. `rubato`).

/// Convert interleaved audio between channel counts.
/// Mono is duplicated; extra source channels beyond stereo are dropped;
/// extra device channels are filled with silence.
pub fn map_channels(input: &[f32], in_ch: usize, out_ch: usize, out: &mut Vec<f32>) {
    out.clear();
    if in_ch == 0 || out_ch == 0 {
        return;
    }
    if in_ch == out_ch {
        out.extend_from_slice(input);
        return;
    }
    let frames = input.len() / in_ch;
    out.reserve(frames * out_ch);
    for f in input.chunks_exact(in_ch) {
        for c in 0..out_ch {
            let v = match (in_ch, c) {
                (1, 0 | 1) => f[0],
                (_, c) if c < 2 && c < in_ch => f[c],
                _ => 0.0,
            };
            out.push(v);
        }
    }
    let _ = frames;
}

pub struct LinearResampler {
    in_rate: u32,
    out_rate: u32,
    channels: usize,
    /// Position of the next output sample, in input frames, relative to `prev`.
    pos: f64,
    prev: Vec<f32>,
}

impl LinearResampler {
    pub fn new(in_rate: u32, out_rate: u32, channels: usize) -> Self {
        Self {
            in_rate,
            out_rate,
            channels,
            pos: 0.0,
            prev: Vec::new(),
        }
    }

    pub fn is_passthrough(&self) -> bool {
        self.in_rate == self.out_rate
    }

    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        out.clear();
        let ch = self.channels;
        if ch == 0 || self.in_rate == 0 || self.out_rate == 0 {
            return;
        }
        if self.is_passthrough() {
            out.extend_from_slice(input);
            return;
        }
        // Frame i of the virtual stream: i == 0 is `prev` (if any), then input.
        let has_prev = !self.prev.is_empty();
        let in_frames = input.len() / ch;
        let total = in_frames + usize::from(has_prev);
        if total < 2 {
            if in_frames == 1 {
                self.prev = input[..ch].to_vec();
            }
            return;
        }
        let frame = |i: usize| -> &[f32] {
            if has_prev {
                if i == 0 {
                    &self.prev[..]
                } else {
                    &input[(i - 1) * ch..i * ch]
                }
            } else {
                &input[i * ch..(i + 1) * ch]
            }
        };
        let step = f64::from(self.in_rate) / f64::from(self.out_rate);
        let mut t = self.pos;
        let last = (total - 1) as f64;
        out.reserve(((last - t) / step) as usize * ch + ch);
        while t < last {
            let i = t as usize;
            let frac = (t - i as f64) as f32;
            let (a, b) = (frame(i), frame(i + 1));
            for c in 0..ch {
                out.push(a[c] + (b[c] - a[c]) * frac);
            }
            t += step;
        }
        self.pos = t - last;
        self.prev = frame(total - 1).to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_to_stereo() {
        let mut out = Vec::new();
        map_channels(&[0.5, -0.5], 1, 2, &mut out);
        assert_eq!(out, vec![0.5, 0.5, -0.5, -0.5]);
    }

    #[test]
    fn resample_length_is_proportional() {
        let mut r = LinearResampler::new(44_100, 48_000, 1);
        let mut total = 0;
        let mut out = Vec::new();
        for _ in 0..100 {
            r.process(&vec![0.25; 441], &mut out);
            total += out.len();
            assert!(out.iter().all(|&v| (v - 0.25).abs() < 1e-6));
        }
        // 44100 input frames -> ~48000 output frames.
        assert!((total as i64 - 48_000).abs() < 3, "{total}");
    }
}
