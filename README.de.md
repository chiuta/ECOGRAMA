# ECOGRAMA — Spektrogramm-Editor und Audiorestaurierung: im Spektrogramm auswählen, reparieren, exportieren.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md)

Version: 0.1.0-alpha.1 · Letzte Aktualisierung: 2026-11-14

🌐 https://ecograma.chiuta.ro

## Status

Frühes Grundgerüst (Pre-Alpha): Das Workspace baut, und die Tests laufen in der CI durch. Jede geplante Funktion ist eine offene Aufgabe in `docs/issues/`.

## Geplanter Umfang

- STFT mit einstellbarem Fenster und Hop, Farbtabellen (viridis, magma, Graustufen) und WAV-Lesen/-Schreiben (16/24-Bit-PCM, 32-Bit-Float).
- Eine Spektrogrammansicht in egui mit Zoom und Verschieben.
- Rechteck- und Lasso-Auswahlen, die eine Zeit-Frequenz-Maske erzeugen, abgeschwächt per Overlap-Add-Resynthese.
- Spektrale Reparatur durch Interpolation benachbarter Frames und Brummentfernung, die 50/60 Hz und Obertöne erkennt.
- Ein CLAP-Plug-in-Wrapper (VST3 später) und eine Entscheidung zum Verhältnis zu `cathar`: abhängen, interoperieren oder upstream beitragen.

Nichts davon ist bisher umgesetzt: Jeder Punkt ist eine offene Aufgabe in `docs/issues/`.

## Was schon umgesetzt ist, und Verhältnis zu ähnlichen Projekten

- Umgesetzt und getestet in `crates/ecograma-core/src/stft.rs`: Radix-2-FFT, STFT und inverse STFT mit Overlap-Add sowie `attenuate_rect`, das ein Zeit-Frequenz-Rechteck um N dB absenkt (harte Kanten, ohne Überblendung). Tests: FFT gegen die naive DFT, Hin- und Rückweg ohne Auswahl (Fehler < 1e-6), ein 1-kHz-Ton wird um mindestens 40 dB abgesenkt, während sich ein 2-kHz-Ton um weniger als 0,1 dB ändert, und eine zeitlich begrenzte Auswahl. `cargo run -p ecograma-cli -- demo-attenuate 40` gibt die Pegel davor/danach für ein synthetisches Signal aus. Nur mit synthetischen Signalen geprüft, nicht mit echten Aufnahmen. Offen: WAV-E/A, egui-Ansicht, Lasso-Auswahl, Reparatur, De-Hum, Plug-in.
- Gleiches Feld, drei Projekte. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) ist der funktionierende Spektrogramm-Editor in einer einzigen HTML-Datei (Zeit-Frequenz-Auswahl, Entfernen/Isolieren, Rauschminderung, WAV-Export). ECOGRAMA und [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) sind zwei native Rust-Anfänge mit überlappendem Umfang (STFT, Bereichsauswahl, Entrauschen). Vorschlag, vom Autor noch nicht entschieden: ECOGRAMA ist der gemeinsame DSP-Kern und Editor; ecou-spectral-rs behält nur das Eigene (Plug-ins wie Entrauschen per Spektralsubtraktion und Stimmerkennung, dazu das Datenschema) und hängt vom ECOGRAMA-Kern ab, statt eine eigene STFT zu schreiben. Bis zur Entscheidung: doppelte Arbeit vermeiden und zuerst das andere Repository prüfen.

## Bauen und testen

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Mitmachen

Lies `CONTRIBUTING.md`, wähle in `docs/issues/` eine Aufgabe mit dem Label `good first issue` und öffne einen Pull Request. Kein Beitrag ist zu klein: eine Tabellenzeile, ein Test oder eine Übersetzung zählt.

## Unabhängige Implementierung

Geschrieben nach öffentlichen Spezifikationen und Lehrbüchern; es wurde kein fremder Quellcode kopiert (siehe `CLEANROOM.md`).

## Lizenz

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Unterstützung

Trade-free: kein Tracking, keine Werbung. Wenn es dir nützt, kannst du den Autor unterstützen: https://buymeacoffee.com/echo.of.the.strings
