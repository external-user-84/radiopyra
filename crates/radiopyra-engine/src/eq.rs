//! Equalizer: ten peaking filters (31 Hz – 16 kHz, one octave apart) with
//! a handful of presets. The preset is global, so every player (also the
//! two of a crossfade) sounds the same and a change applies at once.
//!
//! Filters follow the well-known "Audio EQ Cookbook" peaking biquad,
//! run in transposed direct form II on interleaved f32 samples.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Band centre frequencies in Hz.
pub const BANDS: [f32; 10] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

/// Presets: (id, gain per band in dB). Index 0 is "off".
pub const PRESETS: [(&str, [f32; 10]); 7] = [
    ("off", [0.0; 10]),
    ("jazz", [3.0, 2.0, 1.0, 1.5, -1.0, -1.0, 0.0, 1.0, 2.0, 3.0]),
    (
        "pop",
        [-1.0, 0.0, 1.5, 3.0, 3.5, 2.0, 0.5, -0.5, -1.0, -1.0],
    ),
    (
        "rock",
        [4.5, 3.0, 1.0, -1.5, -2.5, -1.0, 1.5, 3.0, 4.0, 4.5],
    ),
    (
        "classical",
        [2.0, 1.5, 0.0, 0.0, 0.0, 0.0, -1.0, -1.5, -1.0, 1.0],
    ),
    ("bass", [6.0, 5.0, 3.5, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    (
        "speech",
        [-6.0, -4.0, -2.0, 0.0, 2.0, 3.0, 3.0, 2.0, 0.0, -2.0],
    ),
];

static PRESET: AtomicUsize = AtomicUsize::new(0);

/// Choose the preset for all players (out-of-range values switch it off).
pub fn set_preset(index: usize) {
    let i = if index < PRESETS.len() { index } else { 0 };
    PRESET.store(i, Ordering::Relaxed);
}

pub fn preset() -> usize {
    PRESET.load(Ordering::Relaxed)
}

#[derive(Clone, Copy)]
struct Coefs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Coefs {
    fn peaking(rate: f32, freq: f32, gain_db: f32, q: f32) -> Self {
        let a = 10f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / rate;
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: (-2.0 * cos) / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha / a) / a0,
        }
    }
}

/// One player's filter state.
pub struct Equalizer {
    rate: u32,
    channels: usize,
    active: usize,
    filters: Vec<Coefs>,
    /// [filter][channel] = (z1, z2)
    state: Vec<Vec<(f32, f32)>>,
    pre_gain: f32,
}

impl Equalizer {
    pub fn new(rate: u32, channels: usize) -> Self {
        let mut eq = Self {
            rate,
            channels: channels.max(1),
            active: usize::MAX,
            filters: Vec::new(),
            state: Vec::new(),
            pre_gain: 1.0,
        };
        eq.configure(preset());
        eq
    }

    fn configure(&mut self, index: usize) {
        self.active = index;
        let gains = PRESETS.get(index).map(|p| p.1).unwrap_or([0.0; 10]);
        let nyquist = self.rate as f32 / 2.0;
        self.filters = BANDS
            .iter()
            .zip(gains)
            .filter(|(f, g)| g.abs() > 0.05 && **f < nyquist * 0.9)
            .map(|(f, g)| Coefs::peaking(self.rate as f32, *f, g, 1.4))
            .collect();
        self.state = vec![vec![(0.0, 0.0); self.channels]; self.filters.len()];
        // leave headroom for boosted bands so loud music does not clip
        let boost = gains.iter().cloned().fold(0.0f32, f32::max);
        self.pre_gain = 10f32.powf(-boost * 0.6 / 20.0);
    }

    /// Filter interleaved samples in place.
    pub fn process(&mut self, samples: &mut [f32]) {
        let wanted = preset();
        if wanted != self.active {
            self.configure(wanted);
        }
        if self.filters.is_empty() {
            return;
        }
        let ch = self.channels;
        for frame in samples.chunks_mut(ch) {
            for (c, s) in frame.iter_mut().enumerate() {
                let mut x = *s * self.pre_gain;
                for (f, st) in self.filters.iter().zip(self.state.iter_mut()) {
                    let (z1, z2) = &mut st[c];
                    let y = f.b0 * x + *z1;
                    *z1 = f.b1 * x - f.a1 * y + *z2;
                    *z2 = f.b2 * x - f.a2 * y;
                    x = y;
                }
                *s = x.clamp(-1.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms_after(eq: &mut Equalizer, freq: f32) -> f32 {
        let rate = 48_000.0;
        let mut buf: Vec<f32> = (0..48_000)
            .flat_map(|i| {
                let v = 0.1 * (2.0 * std::f32::consts::PI * freq * i as f32 / rate).sin();
                [v, v]
            })
            .collect();
        eq.process(&mut buf);
        let tail = &buf[48_000..];
        (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt()
    }

    #[test]
    fn bass_preset_boosts_low_frequencies() {
        // tests share the global preset, so set it inside one test only
        set_preset(0);
        let flat = rms_after(&mut Equalizer::new(48_000, 2), 62.0);
        set_preset(5);
        let mut eq = Equalizer::new(48_000, 2);
        let low = rms_after(&mut eq, 62.0);
        let high = rms_after(&mut Equalizer::new(48_000, 2), 4000.0);
        set_preset(0);
        assert!(low > flat * 1.3, "bass {low} vs flat {flat}");
        assert!(high < flat, "treble {high} should drop by the headroom");
    }
}
