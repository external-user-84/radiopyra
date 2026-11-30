//! Spectrum display data.
//!
//! The audio callback copies what is actually being played (mono, before the
//! volume is applied) into a small ring buffer, the [`SpectrumTap`]. The UI
//! reads the latest samples whenever it repaints and turns them into bar
//! heights with an [`Analyzer`] (FFT, logarithmic bands, smoothing, peaks).
//! Doing the FFT on the UI side keeps the audio thread trivial and the bars in
//! sync with what you hear, not with what was decoded seconds earlier.

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

const RING: usize = 4096;

pub struct SpectrumTap {
    ring: Mutex<Ring>,
    rate: AtomicU32,
}

struct Ring {
    buf: Vec<f32>,
    pos: usize,
}

impl SpectrumTap {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            ring: Mutex::new(Ring {
                buf: vec![0.0; RING],
                pos: 0,
            }),
            rate: AtomicU32::new(48_000),
        })
    }

    pub(crate) fn set_rate(&self, rate: u32) {
        self.rate.store(rate, Ordering::Relaxed);
    }

    pub fn rate(&self) -> u32 {
        self.rate.load(Ordering::Relaxed)
    }

    /// Called from the audio callback; never blocks.
    pub(crate) fn writer(&self) -> Option<TapWriter<'_>> {
        self.ring.try_lock().ok().map(|g| TapWriter { ring: g })
    }

    /// The most recent `n` mono samples (oldest first).
    pub fn latest(&self, n: usize) -> Vec<f32> {
        let n = n.min(RING);
        let Ok(r) = self.ring.lock() else {
            return vec![0.0; n];
        };
        (0..n)
            .map(|i| r.buf[(r.pos + RING - n + i) % RING])
            .collect()
    }

    /// Silence the display (e.g. after stopping).
    pub fn clear(&self) {
        if let Ok(mut r) = self.ring.lock() {
            r.buf.iter_mut().for_each(|v| *v = 0.0);
        }
    }
}

pub(crate) struct TapWriter<'a> {
    ring: std::sync::MutexGuard<'a, Ring>,
}

impl TapWriter<'_> {
    pub(crate) fn push(&mut self, v: f32) {
        let pos = self.ring.pos;
        self.ring.buf[pos] = v;
        self.ring.pos = (pos + 1) % RING;
    }
}

/// FFT analyser producing `bands` bar levels in 0..=1 with falling peaks.
pub struct Analyzer {
    fft: Arc<dyn Fft<f32>>,
    size: usize,
    window: Vec<f32>,
    scratch: Vec<Complex32>,
    edges: Vec<(usize, usize)>,
    rate: u32,
    pub levels: Vec<f32>,
    pub peaks: Vec<f32>,
}

impl Analyzer {
    pub fn new(bands: usize) -> Self {
        let size = 2048;
        let fft = FftPlanner::new().plan_fft_forward(size);
        let window = (0..size)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (size - 1) as f32).cos())
            .collect();
        let mut a = Self {
            fft,
            size,
            window,
            scratch: vec![Complex32::default(); size],
            edges: Vec::new(),
            rate: 0,
            levels: vec![0.0; bands],
            peaks: vec![0.0; bands],
        };
        a.set_rate(48_000);
        a
    }

    fn set_rate(&mut self, rate: u32) {
        if rate == self.rate || rate == 0 {
            return;
        }
        self.rate = rate;
        let bands = self.levels.len();
        let (lo, hi) = (40.0f32, 16_000.0f32.min(rate as f32 / 2.0 - 1.0));
        let bin_hz = rate as f32 / self.size as f32;
        self.edges = (0..bands)
            .map(|b| {
                let f0 = lo * (hi / lo).powf(b as f32 / bands as f32);
                let f1 = lo * (hi / lo).powf((b + 1) as f32 / bands as f32);
                let i0 = ((f0 / bin_hz) as usize).max(1);
                let i1 = ((f1 / bin_hz) as usize).max(i0 + 1).min(self.size / 2);
                (i0, i1)
            })
            .collect();
    }

    /// Update `levels` and `peaks` from the latest audio.
    /// `dt` is the time since the previous call in seconds.
    pub fn update(&mut self, tap: &SpectrumTap, dt: f32) {
        self.set_rate(tap.rate());
        let samples = tap.latest(self.size);
        for (i, s) in samples.iter().enumerate() {
            self.scratch[i] = Complex32::new(s * self.window[i], 0.0);
        }
        self.fft.process(&mut self.scratch);
        let norm = 2.0 / (self.size as f32 * 0.5);
        let fall = (dt * 1.6).min(1.0); // full height falls in ~0.6 s
        let peak_fall = (dt * 0.5).min(1.0);
        for (b, &(i0, i1)) in self.edges.iter().enumerate() {
            // Band power = mean power of its bins (RMS), so wide high bands
            // are not inflated by a single loud bin.
            let bins = &self.scratch[i0..i1];
            let power = bins.iter().map(|c| c.norm_sqr()).sum::<f32>() / bins.len().max(1) as f32;
            let mag = power.sqrt() * norm;
            let db = 20.0 * mag.max(1e-7).log10();
            // Typical music sits between -72 and -12 dBFS per band.
            let target = ((db + 72.0) / 60.0).clamp(0.0, 1.0);
            let lvl = &mut self.levels[b];
            *lvl = if target > *lvl {
                target
            } else {
                (*lvl - fall).max(target)
            };
            let pk = &mut self.peaks[b];
            *pk = if *lvl > *pk {
                *lvl
            } else {
                (*pk - peak_fall).max(*lvl)
            };
        }
    }

    pub fn reset(&mut self) {
        self.levels.iter_mut().for_each(|v| *v = 0.0);
        self.peaks.iter_mut().for_each(|v| *v = 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_lights_the_right_band() {
        let tap = SpectrumTap::new();
        tap.set_rate(48_000);
        {
            let mut w = tap.writer().unwrap();
            for i in 0..RING {
                w.push((2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 48_000.0).sin() * 0.5);
            }
        }
        let mut a = Analyzer::new(24);
        a.update(&tap, 0.033);
        let bin_hz = 48_000.0 / 2048.0;
        let band_1k = a
            .edges
            .iter()
            .position(|&(lo, hi)| lo as f32 * bin_hz <= 1000.0 && hi as f32 * bin_hz > 1000.0)
            .expect("a band covers 1 kHz");
        let max = a.levels.iter().cloned().fold(0.0f32, f32::max);
        assert!(
            a.levels[band_1k] >= max - 0.05,
            "1 kHz band should be (near) the loudest"
        );
        assert!(
            *a.levels.last().unwrap() < 0.3,
            "top band should stay quiet"
        );
        assert!(a.levels[0] < 0.3, "low band should stay quiet");
    }
}
