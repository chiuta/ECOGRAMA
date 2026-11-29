# ECOGRAMA — Éditeur de spectrogramme et restauration audio : sélectionner sur le spectrogramme, réparer, exporter.

[English](README.md) · [Română](README.ro.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Version : 0.1.0-alpha.1 · Dernière mise à jour : 2026-11-22

🌐 https://ecograma.chiuta.ro

## État

Squelette précoce (pré-alpha) : le workspace compile et les tests passent en CI. Chaque fonctionnalité prévue est une tâche ouverte dans `docs/issues/`.

## Périmètre prévu

- STFT à fenêtre et pas configurables, palettes de couleurs (viridis, magma, niveaux de gris) et lecture/écriture WAV (PCM 16/24 bits, flottant 32 bits).
- Une vue spectrogramme dans egui, avec zoom et déplacement.
- Sélections rectangulaires et au lasso qui produisent un masque temps–fréquence, atténué par resynthèse overlap-add.
- Réparation spectrale par interpolation des trames voisines et suppression du ronflement, qui détecte 50/60 Hz et les harmoniques.
- Un habillage de plug-in CLAP (VST3 plus tard) et une décision sur la relation avec `cathar` : dépendre, interopérer ou contribuer en amont.

Rien de tout cela n’est encore implémenté : chaque point est une tâche ouverte dans `docs/issues/`.

## Ce qui est implémenté et relation avec des projets similaires

- Implémenté et testé dans `crates/ecograma-core/src/stft.rs` : FFT radix-2, STFT et STFT inverse avec recouvrement-addition, et `attenuate_rect`, qui abaisse de N dB un rectangle temps–fréquence (bords francs, sans adoucissement). Tests : FFT contre la DFT naïve, aller-retour sans sélection (erreur < 1e-6), une tonalité de 1 kHz abaissée d’au moins 40 dB alors qu’une tonalité de 2 kHz varie de moins de 0,1 dB, et une sélection limitée dans le temps. `cargo run -p ecograma-cli -- demo-attenuate 40` affiche les niveaux avant/après sur un signal synthétique. Vérifié uniquement sur des signaux synthétiques, pas sur des enregistrements réels. Reste à faire : E/S WAV, vue egui, sélection au lasso, réparation, de-hum, greffon.
- Même domaine, trois projets. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) est l’éditeur de spectrogramme fonctionnel en un seul fichier HTML (sélection temps–fréquence, suppression/isolement, réduction du bruit, export WAV). ECOGRAMA et [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) sont deux débuts natifs en Rust dont le périmètre se recoupe (STFT, sélection de régions, débruitage). Proposition, pas encore tranchée par l’auteur : ECOGRAMA est le cœur DSP et l’éditeur communs ; ecou-spectral-rs ne garde que ce qui lui est propre (greffons comme le débruitage par soustraction spectrale et la détection de voix, et le schéma de données) et dépend du cœur ECOGRAMA au lieu d’écrire sa propre STFT. D’ici là, évitez le travail en double et consultez d’abord l’autre dépôt.

## Compiler et tester

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribuer

Lisez `CONTRIBUTING.md`, choisissez une tâche étiquetée `good first issue` dans `docs/issues/` et ouvrez une pull request. Aucune contribution n'est trop petite : une ligne de table, un test ou une traduction comptent.

## Implémentation indépendante

Écrite à partir de spécifications publiques et de manuels ; aucun code source tiers n'a été copié (voir `CLEANROOM.md`).

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Soutien

Trade-free : ni pistage ni publicité. Si cela vous est utile, vous pouvez soutenir l'auteur : https://buymeacoffee.com/echo.of.the.strings
