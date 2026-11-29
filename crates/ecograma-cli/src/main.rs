use ecograma_core::stft::{Rect, Stft, attenuate_rect, change_db, tone_amplitude};
use ecograma_core::{dft_magnitude, hann, peak_bin};
use std::f64::consts::PI;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["--version"] => println!("ecograma {}", env!("CARGO_PKG_VERSION")),
        ["selftest", n, bin] => match (n.parse::<usize>(), bin.parse::<f64>()) {
            (Ok(n), Ok(bin)) if n > 0 => {
                let w = hann(n);
                let x: Vec<f32> = (0..n)
                    .map(|i| ((2.0 * PI * bin * i as f64 / n as f64).sin() as f32) * w[i])
                    .collect();
                println!("peak bin: {:?}", peak_bin(&dft_magnitude(&x)));
            }
            _ => usage(),
        },
        ["demo-attenuate", db] => match db.parse::<f64>() {
            Ok(db) if db >= 0.0 => demo_attenuate(db),
            _ => usage(),
        },
        _ => usage(),
    }
}

/// Synthetic demo (no file input yet): 1 kHz + 2 kHz tones, the 1 kHz band is attenuated between
/// 0.4 s and 0.6 s; prints the level of each region before and after.
fn demo_attenuate(db: f64) {
    let sr = 8000.0;
    let x: Vec<f32> = (0..8000)
        .map(|i| {
            let t = f64::from(i) / sr;
            (0.5 * (2.0 * PI * 1000.0 * t).sin() + 0.25 * (2.0 * PI * 2000.0 * t).sin()) as f32
        })
        .collect();
    let sel = Rect {
        t0: 0.4,
        t1: 0.6,
        f0: 900.0,
        f1: 1100.0,
    };
    let y = attenuate_rect(
        &x,
        sr,
        Stft {
            n_fft: 512,
            hop: 128,
        },
        sel,
        db,
    );
    println!("synthetic signal, selection 0.4-0.6 s x 900-1100 Hz, requested {db} dB");
    for (name, hz, a, b) in [
        ("1 kHz inside selection ", 1000.0, 3600, 4400),
        ("1 kHz before selection ", 1000.0, 800, 2400),
        ("2 kHz inside time range", 2000.0, 3600, 4400),
    ] {
        let (ba, aa) = (
            tone_amplitude(&x, sr, hz, a, b),
            tone_amplitude(&y, sr, hz, a, b),
        );
        println!(
            "{name}: before {ba:.4}  after {aa:.4}  change {:.1} dB",
            change_db(ba, aa)
        );
    }
}

fn usage() {
    eprintln!("usage: ecograma selftest N BIN | demo-attenuate DB | --version");
    std::process::exit(2);
}
