# Änderungsprotokoll

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · **Deutsch** · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unveröffentlicht]

### Geändert
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY und CLEANROOM sind jetzt vollständige, einsprachige Dokumente in allen acht Sprachen (sie waren zweisprachig Englisch/Rumänisch).
- README auf Englisch, Rumänisch, Französisch, Italienisch, Spanisch, Portugiesisch, Deutsch und Ungarisch: neuer Abschnitt „Geplanter Umfang“ (abgeleitet aus `docs/issues/`) und ISO-Daten.

### Hinzugefügt
- `ecograma_core::stft`: Radix-2-FFT, STFT/inverse STFT mit Overlap-Add und `attenuate_rect` (Zeit-Frequenz-Rechteck um N dB abgesenkt); `ecograma demo-attenuate DB` gibt die Pegel davor/danach für ein synthetisches Signal aus; 6 neue Tests. README: Verhältnis zu Ecoul Spectral und ecou-spectral-rs (Vorschlag, vom Autor noch nicht entschieden).
- Workspace-Gerüst (0.1.0-alpha.1): `ecograma-core` mit einem getesteten Startmodul, `ecograma-cli`, CI, Dokumente für Mitwirkende und die ersten zehn Aufgaben (`docs/issues/`).
