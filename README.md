# ECOGRAMA — Spectrogram editor and audio restoration: select on the spectrogram, repair, export.

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Version: 0.1.0-alpha.2 · Last updated: 2026-12-26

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

## Build and test

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Check for a new version

```bash
cargo run -p ecograma-cli -- check-update
```

This is the only command that uses the network, and only when you type it: it asks `api.github.com` whether a newer version exists (GitHub sees your IP address), prints the answer and downloads or installs nothing. It needs `curl`.

## Contribute

Read `CONTRIBUTING.md`, pick a task labelled `good first issue` from `docs/issues/` and open a pull request. No contribution is too small: a table row, a test or a translation counts.

## Independent implementation

Written from public specifications and textbooks; no third-party source code is copied (see `CLEANROOM.md`).

## License

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Support

Trade-free: no tracking, no ads. If it is useful, you can support the author: https://buymeacoffee.com/echo.of.the.strings

## Calitate și securitate

Verificări rulate local (18 dec. 2026):

- cargo fmt --check, cargo clippy --workspace --all-targets -D warnings și cargo test --workspace: ok (toolchain stable 1.97.0).
- `cargo audit`: rulat, 0 vulnerabilități — vezi secțiunea „Audit dependențe” de mai jos; dependențele sunt urmărite și prin Dependabot.
- Pagina web (`index.html`): scoruri Lighthouse 12.8.2 măsurate la 18 dec. 2026 pe un server local, fără compresie, cu emulare mobilă și rețea 4G încetinită: performanță 95, accesibilitate 100, bune practici 100, SEO 92. Dialogul „Calitate și securitate” se deschide cu `index.html?calitate` sau `#calitate` și arată aceste scoruri împreună cu verificări făcute chiar în browserul tău.
- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).

## Audit dependențe

Verificat la 18 dec. 2026 cu `cargo audit` 0.23.0, față de baza de advisory-uri RustSec (1662 advisory-uri, commit `advisory-db` `d1dd20e`):

- `cargo audit -f Cargo.lock`: **0 vulnerabilități, 0 avertismente** (cod de ieșire 0).
- 2 crate-uri scanate: propriile `ecograma-core` și `ecograma-cli` ale workspace-ului. `Cargo.lock` nu conține dependențe din crates.io sau git, deci nu era nimic de actualizat (`cargo update` nu a fost necesar) și nu există upgrade-uri majore în așteptare.
- Rezultatul acoperă doar `Cargo.lock`-ul actual: rulează din nou `cargo audit -f Cargo.lock` la fiecare dependență adăugată sau actualizată.
