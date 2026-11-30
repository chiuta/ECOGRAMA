# ECOGRAMA — Redaktor spektrogramesh dhe restaurim audioje: zgjidh në spektrogram, ndreq, eksporto.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0-alpha.1 · Përditësimi i fundit: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Gjendja

Skelet i hershëm (para-alfa): hapësira e punës ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur te `docs/issues/`.

## Fusha e planifikuar

- STFT me dritare dhe hap të konfigurueshëm, harta ngjyrash (viridis, magma, nuanca gri) dhe lexim/shkrim WAV (PCM 16/24 bit, pikë lundruese 32 bit).
- Një pamje spektrogrami në egui me zmadhim dhe zhvendosje.
- Përzgjedhje drejtkëndëshe dhe me lasso që prodhojnë një maskë kohë–frekuencë, e zbutur me risintezë mbivendosje-mbledhje (overlap-add).
- Ndreqje spektrale duke interpoluar kornizat përreth dhe heqje e zukatjes që zbulon 50/60 Hz dhe harmonikat.
- Një mbështjellës shtojce CLAP (VST3 më vonë) dhe një vendim se si të lidhemi me `cathar`: të varemi, të bashkëveprojmë ose të kontribuojmë te projekti burimor.

Asnjë nga këto nuk është zbatuar ende: çdo pikë është një detyrë e hapur te `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Kontribuo

Lexo `CONTRIBUTING.md`, zgjidh një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hap një pull request. Asnjë kontribut nuk është shumë i vogël: një rresht tabele, një test ose një përkthim llogaritet.

## Zbatim i pavarur

Shkruar nga specifikime publike dhe tekste shkollore; nuk është kopjuar asnjë kod burimor i palëve të treta (shih `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetje

Trade-free: pa gjurmim, pa reklama. Nëse të vjen e dobishme, mund ta mbështetësh autorin: https://buymeacoffee.com/echo.of.the.strings
