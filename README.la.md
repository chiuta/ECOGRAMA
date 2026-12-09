# ECOGRAMA — Editor spectrogrammatum et restitutio soni: elige in spectrogrammate, refice, exporta.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

Versio: 0.1.0-alpha.1 · Ultima renovatio: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Status

Primum schema (ante-alpha): spatium operis aedificatur et probationes in CI transeunt. Omnis facultas destinata est munus apertum in `docs/issues/`.

## Ambitus destinatus

- STFT cum fenestra et gradu configurabilibus, tabulae colorum (viridis, magma, scala canorum) et lectio/scriptio WAV (PCM 16/24 bitorum, numerus fluitans 32 bitorum).
- Visus spectrogrammatis in egui cum amplificatione et motu.
- Selectiones rectangulae et laqueares, quae larvam temporis–frequentiae efficiunt, per resynthesim superpositionis-additionis (overlap-add) attenuatam.
- Reparatio spectralis interpolatione tabularum circumiacentium et detractio murmuris, quae 50/60 Hz et harmonicos deprehendit.
- Involucrum additamenti CLAP (VST3 postea) et decisio de ratione cum `cathar`: pendere, cooperari vel ad originale incepto conferre.

Nihil horum nondum perfectum est: omnis res est munus apertum in `docs/issues/`.

## Aedificatio et probatio

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribue

Lege `CONTRIBUTING.md`, elige munus titulo `good first issue` notatum ex `docs/issues/` et aperi pull request. Nulla contributio nimis parva est: linea tabulae, probatio vel translatio valet.

## Exsecutio independens

Ex specificationibus publicis et libris scholasticis scripta; nullus codex fontis tertiorum exscriptus est (vide `CLEANROOM.md`).

## Licentia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Auxilium

Trade-free: sine indagatione, sine publicitate. Si utile est, auctorem iuvare potes: https://buymeacoffee.com/echo.of.the.strings
