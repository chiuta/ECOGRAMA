//! STFT / inverse STFT with overlap-add and rectangular time–frequency attenuation.
//!
//! Everything here is plain `std` (no dependencies): a radix-2 FFT, a Hann-windowed STFT and its
//! overlap-add inverse (windowed synthesis, normalised by the summed squared window), and
//! [`attenuate_rect`], which lowers the level of a time–frequency rectangle by a fixed number of
//! decibels. Internal arithmetic is `f64`; samples are `f32`. The naive DFT in the crate root stays
//! the oracle that the FFT is tested against.

use std::f64::consts::PI;

/// A complex number `(re, im)`.
pub type Cx = (f64, f64);

fn mul(a: Cx, b: Cx) -> Cx {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

/// In-place iterative radix-2 FFT (`inverse = true` computes the unscaled inverse transform).
/// The length must be a power of two.
pub fn fft(buf: &mut [Cx], inverse: bool) {
    let n = buf.len();
    assert!(n.is_power_of_two(), "FFT length must be a power of two");
    if n < 2 {
        return;
    }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            buf.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= n {
        let ang = sign * 2.0 * PI / len as f64;
        let wl = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let mut w = (1.0, 0.0);
            for k in 0..len / 2 {
                let u = buf[start + k];
                let v = mul(buf[start + k + len / 2], w);
                buf[start + k] = (u.0 + v.0, u.1 + v.1);
                buf[start + k + len / 2] = (u.0 - v.0, u.1 - v.1);
                w = mul(w, wl);
            }
        }
        len <<= 1;
    }
}

/// Periodic Hann window in `f64`.
fn hann64(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos())
        .collect()
}

/// Settings of the analysis/synthesis grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stft {
    /// Frame length in samples (power of two).
    pub n_fft: usize,
    /// Hop in samples (`1..=n_fft`; `n_fft / 4` is a good default for a Hann window).
    pub hop: usize,
}

impl Stft {
    fn check(&self) {
        assert!(
            self.n_fft.is_power_of_two() && self.n_fft >= 4,
            "n_fft must be a power of two >= 4"
        );
        assert!(
            self.hop >= 1 && self.hop <= self.n_fft / 2,
            "hop must be in 1..=n_fft/2"
        );
    }

    /// Number of frames used for a signal of `len` samples (the signal is zero-padded by `n_fft`
    /// samples on each side so that every sample is covered by the same number of windows).
    pub fn frames(&self, len: usize) -> usize {
        self.check();
        (len + 2 * self.n_fft - self.n_fft) / self.hop + 1
    }

    /// Complex spectra of all frames. Frame `f` starts at padded position `f * hop`, i.e. at
    /// original sample `f * hop - n_fft`.
    pub fn analyze(&self, x: &[f32]) -> Vec<Vec<Cx>> {
        self.check();
        let w = hann64(self.n_fft);
        (0..self.frames(x.len()))
            .map(|f| {
                let mut buf: Vec<Cx> = (0..self.n_fft)
                    .map(|i| {
                        let p = (f * self.hop + i) as isize - self.n_fft as isize;
                        let v = if p >= 0 && (p as usize) < x.len() {
                            f64::from(x[p as usize])
                        } else {
                            0.0
                        };
                        (v * w[i], 0.0)
                    })
                    .collect();
                fft(&mut buf, false);
                buf
            })
            .collect()
    }

    /// Overlap-add resynthesis of `spectra` into `len` samples.
    pub fn synthesize(&self, spectra: &[Vec<Cx>], len: usize) -> Vec<f32> {
        self.check();
        let w = hann64(self.n_fft);
        let total = len + 2 * self.n_fft;
        let (mut acc, mut norm) = (vec![0.0f64; total], vec![0.0f64; total]);
        for (f, spec) in spectra.iter().enumerate() {
            let mut buf = spec.clone();
            fft(&mut buf, true);
            for i in 0..self.n_fft {
                let p = f * self.hop + i;
                if p < total {
                    acc[p] += buf[i].0 / self.n_fft as f64 * w[i];
                    norm[p] += w[i] * w[i];
                }
            }
        }
        (0..len)
            .map(|i| {
                let p = i + self.n_fft;
                if norm[p] > 1e-9 {
                    (acc[p] / norm[p]) as f32
                } else {
                    0.0
                }
            })
            .collect()
    }
}

/// A time–frequency rectangle: seconds and hertz, both ends inclusive of the start, exclusive of the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub t0: f64,
    pub t1: f64,
    pub f0: f64,
    pub f1: f64,
}

/// Lowers the level of the time–frequency rectangle `sel` by `atten_db` decibels (0 = unchanged,
/// large values approach removal) and resynthesises the signal. A frame belongs to the selection
/// when its centre time lies in `[t0, t1)`; a bin when its frequency lies in `[f0, f1)`.
/// The selection edges are hard (no feathering), so expect some spectral leakage at the borders.
pub fn attenuate_rect(
    x: &[f32],
    sample_rate: f64,
    cfg: Stft,
    sel: Rect,
    atten_db: f64,
) -> Vec<f32> {
    assert!(sample_rate > 0.0 && atten_db >= 0.0);
    let gain = 10f64.powf(-atten_db / 20.0);
    let mut spectra = cfg.analyze(x);
    let n = cfg.n_fft;
    for (f, spec) in spectra.iter_mut().enumerate() {
        let centre = ((f * cfg.hop) as f64 + n as f64 / 2.0 - n as f64) / sample_rate;
        if centre < sel.t0 || centre >= sel.t1 {
            continue;
        }
        for k in 0..=n / 2 {
            let hz = k as f64 * sample_rate / n as f64;
            if hz >= sel.f0 && hz < sel.f1 {
                spec[k] = (spec[k].0 * gain, spec[k].1 * gain);
                if k != 0 && k != n / 2 {
                    spec[n - k] = (spec[n - k].0 * gain, spec[n - k].1 * gain);
                }
            }
        }
    }
    cfg.synthesize(&spectra, x.len())
}

/// Amplitude of the sinusoid of frequency `hz` in `x[from..to]` (single-bin correlation), for
/// before/after reports.
pub fn tone_amplitude(x: &[f32], sample_rate: f64, hz: f64, from: usize, to: usize) -> f64 {
    let to = to.min(x.len());
    if from >= to {
        return 0.0;
    }
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, &v) in x[from..to].iter().enumerate() {
        let a = 2.0 * PI * hz * (from + i) as f64 / sample_rate;
        re += f64::from(v) * a.cos();
        im += f64::from(v) * a.sin();
    }
    2.0 * (re * re + im * im).sqrt() / (to - from) as f64
}

/// `20·log10(after / before)` in dB (negative when the level dropped); `f64::NEG_INFINITY` if `after` is 0.
pub fn change_db(before: f64, after: f64) -> f64 {
    if after <= 0.0 {
        f64::NEG_INFINITY
    } else {
        20.0 * (after / before).log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dft_magnitude;

    const SR: f64 = 8000.0;

    fn two_tones(secs: f64) -> Vec<f32> {
        let n = (SR * secs) as usize;
        (0..n)
            .map(|i| {
                let t = i as f64 / SR;
                (0.5 * (2.0 * PI * 1000.0 * t).sin() + 0.25 * (2.0 * PI * 2000.0 * t).sin()) as f32
            })
            .collect()
    }

    #[test]
    fn fft_matches_naive_dft() {
        let n = 64;
        let x: Vec<f32> = (0..n).map(|i| ((i * 7 % 13) as f32 - 6.0) / 6.0).collect();
        let want = dft_magnitude(&x);
        let mut buf: Vec<Cx> = x.iter().map(|&v| (f64::from(v), 0.0)).collect();
        fft(&mut buf, false);
        for (k, w) in want.iter().enumerate() {
            let got = (buf[k].0.powi(2) + buf[k].1.powi(2)).sqrt() as f32;
            assert!((got - w).abs() < 1e-3, "bin {k}: {got} vs {w}");
        }
    }

    #[test]
    fn no_selection_is_a_round_trip() {
        let x = two_tones(0.5);
        let cfg = Stft {
            n_fft: 512,
            hop: 128,
        };
        let empty = Rect {
            t0: 0.0,
            t1: 0.0,
            f0: 0.0,
            f1: 0.0,
        };
        let y = attenuate_rect(&x, SR, cfg, empty, 60.0);
        assert_eq!(y.len(), x.len());
        let worst = x
            .iter()
            .zip(&y)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-6, "round-trip error {worst}");
    }

    #[test]
    fn selection_removes_a_tone_by_at_least_40_db_and_keeps_the_other() {
        let x = two_tones(1.0);
        let cfg = Stft {
            n_fft: 512,
            hop: 128,
        };
        let sel = Rect {
            t0: 0.0,
            t1: 1.0,
            f0: 900.0,
            f1: 1100.0,
        };
        let y = attenuate_rect(&x, SR, cfg, sel, 80.0);
        let (a, b) = (2000, 6000); // skip the edges of the file
        let d1 = change_db(
            tone_amplitude(&x, SR, 1000.0, a, b),
            tone_amplitude(&y, SR, 1000.0, a, b),
        );
        let d2 = change_db(
            tone_amplitude(&x, SR, 2000.0, a, b),
            tone_amplitude(&y, SR, 2000.0, a, b),
        );
        assert!(d1 <= -40.0, "1 kHz only changed by {d1} dB");
        assert!(d2.abs() < 0.1, "2 kHz changed by {d2} dB");
    }

    #[test]
    fn selection_is_limited_in_time() {
        let x = two_tones(1.0);
        let cfg = Stft {
            n_fft: 512,
            hop: 128,
        };
        let sel = Rect {
            t0: 0.40,
            t1: 0.60,
            f0: 900.0,
            f1: 1100.0,
        };
        let y = attenuate_rect(&x, SR, cfg, sel, 80.0);
        // well inside the selection (0.45–0.55 s) vs well outside (0.1–0.3 s and 0.7–0.9 s)
        let inside = change_db(
            tone_amplitude(&x, SR, 1000.0, 3600, 4400),
            tone_amplitude(&y, SR, 1000.0, 3600, 4400),
        );
        let before = change_db(
            tone_amplitude(&x, SR, 1000.0, 800, 2400),
            tone_amplitude(&y, SR, 1000.0, 800, 2400),
        );
        let after = change_db(
            tone_amplitude(&x, SR, 1000.0, 5600, 7200),
            tone_amplitude(&y, SR, 1000.0, 5600, 7200),
        );
        assert!(inside <= -40.0, "inside: {inside} dB");
        assert!(
            before.abs() < 0.1 && after.abs() < 0.1,
            "outside changed: {before} / {after} dB"
        );
    }

    #[test]
    fn partial_attenuation_is_close_to_requested() {
        let x = two_tones(1.0);
        let cfg = Stft {
            n_fft: 512,
            hop: 128,
        };
        let sel = Rect {
            t0: 0.0,
            t1: 1.0,
            f0: 900.0,
            f1: 1100.0,
        };
        let y = attenuate_rect(&x, SR, cfg, sel, 12.0);
        let d = change_db(
            tone_amplitude(&x, SR, 1000.0, 2000, 6000),
            tone_amplitude(&y, SR, 1000.0, 2000, 6000),
        );
        assert!((d + 12.0).abs() < 0.5, "asked 12 dB, got {d}");
    }

    #[test]
    fn empty_signal_is_fine() {
        let cfg = Stft { n_fft: 64, hop: 16 };
        let y = attenuate_rect(
            &[],
            SR,
            cfg,
            Rect {
                t0: 0.0,
                t1: 1.0,
                f0: 0.0,
                f1: 100.0,
            },
            10.0,
        );
        assert!(y.is_empty());
    }
}
