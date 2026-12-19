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

## Compiler et tester

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribuer

Lisez `CONTRIBUTING.md`, choisissez une tâche étiquetée `good first issue` dans `docs/issues/` et ouvrez une pull request. Aucune contribution n'est trop petite : une ligne de table, un test ou une traduction comptent.

## Implémentation indépendante

Écrite à partir de spécifications publiques et de manuels ; aucun code source tiers n'a été copié (voir `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualité et sécurité

**Lighthouse** (2026-12-18 ; v12.8.2 ; émulation mobile, serveur local sans compression) : performance 95 · accessibilité 100 · bonnes pratiques 100 · SEO 92.

Les scores ont été mesurés sur un serveur local sans compression ; sur d'autres hébergements, les résultats peuvent différer.

**Page qualité en direct :** ajoutez `?calitate` à l'adresse de la page (ou `#calitate` après celle-ci) pour voir les cercles de score, les contrôles de performance mesurés dans votre propre navigateur et les contrôles de sécurité (HTTPS, Content-Security-Policy, cookies, hôtes tiers et plus encore).

- **Content-Security-Policy :** la page déclare une politique stricte pour les scripts, qui n'autorise ni `unsafe-inline` ni `unsafe-eval`.
- **Aucune connexion externe déclarée :** la page ne déclare aucun hôte sortant (egress: none).
- **Signalement des vulnérabilités :** voir `SECURITY.md`.
- **Mises à jour des dépendances :** Dependabot est activé (`.github/dependabot.yml`).

Le détail des derniers contrôles (formatage, linting, tests, audit des dépendances) figure dans le README principal.
<!-- fff:quality:end -->

## Licence

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Soutien

Trade-free : ni pistage ni publicité. Si cela vous est utile, vous pouvez soutenir l'auteur : https://buymeacoffee.com/echo.of.the.strings
