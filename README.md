# ECOGRAMA — Spectrogram editor and audio restoration: select on the spectrogram, repair, export.

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Version: 0.1.0-alpha.1 · Last updated: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Status

Early skeleton (pre-alpha): the workspace builds and the tests pass in CI. Every planned feature is an open task in `docs/issues/`.

## Planned scope

- STFT with a configurable window and hop, colour maps (viridis, magma, grayscale) and WAV reading/writing (16/24-bit PCM, 32-bit float).
- A spectrogram view in egui with zoom and pan.
- Rectangle and lasso selections that produce a time–frequency mask, attenuated with overlap-add resynthesis.
- Spectral repair by interpolating surrounding frames, and de-hum that detects 50/60 Hz and harmonics.
- A CLAP plug-in wrapper (VST3 later) and a decision on how to relate to `cathar`: depend, interoperate or contribute upstream.

None of this is implemented yet: each item is an open task in `docs/issues/`.

## Implemented so far, and relation to similar projects

- Implemented and tested in `crates/ecograma-core/src/stft.rs`: radix-2 FFT, STFT and inverse STFT with overlap-add, and `attenuate_rect`, which lowers a time–frequency rectangle by N dB (hard edges, no feathering). Tests: FFT against the naive DFT, round trip without selection (error < 1e-6), a 1 kHz tone lowered by at least 40 dB while a 2 kHz tone changes by less than 0.1 dB, and a selection limited in time. `cargo run -p ecograma-cli -- demo-attenuate 40` prints before/after levels on a synthetic signal. Verified on synthetic signals only, not on real recordings. Still open: WAV I/O, the egui view, lasso selection, repair, de-hum, plug-in.
- Same space, three projects. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) is the working single-file HTML spectrogram editor (time–frequency selection, remove/isolate, noise reduction, WAV export). ECOGRAMA and [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) are two native Rust starts whose scope overlaps (STFT, region selection, denoising). Proposal, not yet decided by the author: ECOGRAMA is the shared DSP core and editor; ecou-spectral-rs keeps only what is specific to it (plug-ins such as spectral-subtraction denoising and voice detection, and the data schema) and depends on the ECOGRAMA core instead of writing its own STFT. Until that is decided, avoid duplicate work and check the other repository first.

## Build and test

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribute

Read `CONTRIBUTING.md`, pick a task labelled `good first issue` from `docs/issues/` and open a pull request. No contribution is too small: a table row, a test or a translation counts.

## Independent implementation

Written from public specifications and textbooks; no third-party source code is copied (see `CLEANROOM.md`).

## License

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Support

Trade-free: no tracking, no ads. If it is useful, you can support the author: https://buymeacoffee.com/echo.of.the.strings
