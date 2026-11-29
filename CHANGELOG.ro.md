# Jurnal de modificări

[English](CHANGELOG.md) · **Română** · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Nelansat]

### Modificat
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY și CLEANROOM sunt acum documente complete, într-o singură limbă, în toate cele opt limbi (înainte erau bilingve engleză/română).
- README în engleză, română, franceză, italiană, spaniolă, portugheză, germană și maghiară: secțiune nouă „Domeniu planificat” (derivată din `docs/issues/`) și date ISO.

### Adăugat
- `ecograma_core::stft`: FFT radix-2, STFT/STFT inversă cu overlap-add și `attenuate_rect` (dreptunghi timp–frecvență coborât cu N dB); `ecograma demo-attenuate DB` afișează nivelurile înainte/după pe un semnal sintetic; 6 teste noi. README: relația cu Ecoul Spectral și ecou-spectral-rs (propunere, nedecisă încă de autor).
- Schelet de workspace (0.1.0-alpha.1): `ecograma-core` cu un modul de pornire testat, `ecograma-cli`, CI, documente pentru contribuitori și primele zece sarcini (`docs/issues/`).
