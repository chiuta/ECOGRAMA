# ECOGRAMA — Spektrograma redaktilo kaj sonrestaŭrado: elektu sur la spektrogramo, riparu, eksportu.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0-alpha.1 · Lasta ĝisdatigo: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stato

Frua skeleto (antaŭ-alfa): la laborspaco konstruiĝas kaj la testoj sukcesas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- STFT kun agordebla fenestro kaj paŝo, kolormapoj (viridis, magma, grizo) kaj legado/skribado de WAV (16/24-bita PCM, 32-bita glitkoma).
- Spektrograma vido en egui kun zomado kaj ŝovado.
- Ortangulaj kaj laso-elektoj, kiuj produktas tempo–frekvencan maskon, malfortigitan per resintezo de trairo-aldono (overlap-add).
- Spektra riparo per interpolado de ĉirkaŭaj kadroj, kaj forigo de zumo, kiu detektas 50/60 Hz kaj harmonojn.
- Ĉirkaŭaĵo de CLAP-kromaĵo (VST3 poste) kaj decido pri kiel rilati al `cathar`: dependi, kunfunkcii aŭ kontribui al la originala projekto.

Nenio el tio estas ankoraŭ realigita: ĉiu punkto estas malferma tasko en `docs/issues/`.

## Konstruado kaj testado

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Kontribuu

Legu `CONTRIBUTING.md`, elektu taskon kun la etikedo `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: tabellinio, testo aŭ traduko valoras.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fontkodo de triaj partioj estis kopiita (vidu `CLEANROOM.md`).

## Licenco

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Trade-free: sen spurado, sen reklamoj. Se ĝi utilas al vi, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings
