# Változásnapló

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · **Magyar**

Formátum: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Kiadatlan]

### Módosítva
- A CONTRIBUTING, CODE_OF_CONDUCT, SECURITY és CLEANROOM mostantól teljes, egynyelvű dokumentumok mind a nyolc nyelven (korábban angol–román kétnyelvűek voltak).
- README angolul, románul, franciául, olaszul, spanyolul, portugálul, németül és magyarul: új „Tervezett terjedelem” szakasz (a `docs/issues/` alapján) és ISO-dátumok.

### Hozzáadva
- `ecograma_core::stft`: radix-2 FFT, STFT/inverz STFT átlapolásos összegzéssel és `attenuate_rect` (N dB-lel lejjebb vitt idő–frekvencia téglalap); az `ecograma demo-attenuate DB` kiírja az előtte/utána szinteket egy szintetikus jelen; 6 új teszt. README: viszony az Ecoul Spectralhoz és az ecou-spectral-rs-hez (javaslat, a szerző még nem döntött).
- Workspace-váz (0.1.0-alpha.1): `ecograma-core` egy tesztelt kezdőmodullal, `ecograma-cli`, CI, közreműködői dokumentumok és az első tíz feladat (`docs/issues/`).
