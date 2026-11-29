# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Added
- `ecograma_core::stft`: radix-2 FFT, STFT/inverse STFT with overlap-add and `attenuate_rect` (time–frequency rectangle lowered by N dB); `ecograma demo-attenuate DB` prints before/after levels on a synthetic signal; 6 new tests. README: relation to Ecoul Spectral and ecou-spectral-rs (proposal, not yet decided by the author).
- Workspace skeleton (0.1.0-alpha.1): `ecograma-core` with a tested starting module, `ecograma-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).
