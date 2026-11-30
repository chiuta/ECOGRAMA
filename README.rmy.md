# ECOGRAMA — Editori le spektrogramengo thaj restaurimo le glasosqo: lel pe o spektrogram, thovel, anel avri.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0-alpha.1 · Palutni nevidipen: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stari

Skeleto ankle (pre-alfa): o workspace bichol thaj le testuri nikon ando CI. Sa so si planuimè si putardi buti ando `docs/issues/`.

## Planuimo ohvato

- STFT le konfigurabilone fereastraha thaj hop, kolorengere harti (viridis, magma, sivo) thaj genipen/ramosaripen WAV (16/24-bito PCM, 32-bito float).
- Jekh dikhipen le spektrogramesqo ando egui le zoom thaj pan.
- Selektsie le dirikanesa thaj le lasoha so keren jekh maska vremeski–frekventsiaki, tanavime resintezaha overlap-add.
- Spektralo thoviben so interpolil le kadre dojenge, thaj de-hum so arakhel 50/60 Hz thaj harmonike.
- Jekh wrapper CLAP plug-in (VST3 pale) thaj jekh hotarimo sar te del pe le `cathar`: te si ande leste, te kerel lesa, vaj te del godi ando bazno proiekto.

Ni jekh katar kadava ni si ankoni keda: sa so si jekh putardi buti ando `docs/issues/`.

## Keripen thaj testuri

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Del godi

Genen o `CONTRIBUTING.md`, lel jekh buti le etiketaha `good first issue` andar o `docs/issues/` thaj putren jekh pull request. Nisavi del godi ni si but cini: jekh rindo andar tabela, jekh test vaj jekh targumi si but.

## Nezavisno keripen

Ramome pal le publichne specifikacie thaj le kechaja; ni jekh kod anglo dujto nashti kopirimo (dikh `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Zorali

Trade-free: bi dikhimasqo, bi reklamengo. Te si tuke xasnisardo, shaj zoralis le autorose: https://buymeacoffee.com/echo.of.the.strings
