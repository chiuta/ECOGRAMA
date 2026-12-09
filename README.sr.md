# ECOGRAMA — Уређивач спектрограма и рестаурација звука: изаберите на спектрограму, поправите, извезите.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Стање

Рани костур (пре-алфа): радни простор се гради, а тестови пролазе у CI-ју. Свака планирана функција је отворен задатак у `docs/issues/`.

## Планирани обим

- STFT са подесивим прозором и кораком, мапе боја (viridis, magma, нијансе сиве) и читање/писање WAV-а (16/24-битни PCM, 32-битни број са покретним зарезом).
- Приказ спектрограма у egui-ју са зумирањем и померањем.
- Правоугаони и ласо избор који стварају временско-фреквенцијску маску, ублажену ресинтезом методом преклапања и сабирања (overlap-add).
- Спектрална поправка интерполацијом суседних оквира и уклањање брујања које открива 50/60 Hz и хармонике.
- Омотач за CLAP додатак (VST3 касније) и одлука о томе како се односити према `cathar`: зависити, сарађивати или доприносити изворном пројекту.

Ништа од тога још није имплементирано: свака ставка је отворен задатак у `docs/issues/`.

## Грађење и тестирање

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Допринос

Прочитајте `CONTRIBUTING.md`, изаберите у `docs/issues/` задатак са ознаком `good first issue` и отворите pull request. Ниједан допринос није премали: ред табеле, тест или превод — све се рачуна.

## Независна имплементација

Написано на основу јавних спецификација и уџбеника; ниједан изворни код трећих страна није копиран (погледајте `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Trade-free: без праћења и без реклама. Ако вам је корисно, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings
