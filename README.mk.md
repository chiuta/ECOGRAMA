# ECOGRAMA — Уредник на спектрограми и обнова на звук: изберете на спектрограмата, поправете, извезете.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последно ажурирање: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Состојба

Рана скелетна верзија (пред-алфа): работниот простор се гради, а тестовите поминуваат во CI. Секоја планирана функција е отворена задача во `docs/issues/`.

## Планиран опфат

- STFT со прилагодлив прозорец и чекор, мапи на бои (viridis, magma, нијанси на сива) и читање/пишување на WAV (16/24-битен PCM, 32-битен број со подвижна запирка).
- Приказ на спектрограм во egui со зумирање и поместување.
- Правоаголни и ласо избори што создаваат временско-фреквентна маска, ублажена со ресинтеза по метод на преклопување и собирање (overlap-add).
- Спектрална поправка со интерполација на соседните рамки и отстранување на брмчење што открива 50/60 Hz и хармоници.
- Обвивка за CLAP додаток (VST3 подоцна) и одлука како да се однесуваме кон `cathar`: да зависиме, да соработуваме или да придонесуваме кон изворниот проект.

Ништо од ова сѐ уште не е имплементирано: секоја ставка е отворена задача во `docs/issues/`.

## Градење и тестирање

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Придонесете

Прочитајте го `CONTRIBUTING.md`, изберете задача со ознака `good first issue` од `docs/issues/` и отворете pull request. Ниеден придонес не е премал: ред од табела, тест или превод се смета.

## Независна имплементација

Напишано според јавни спецификации и учебници; не е копиран никаков изворен код од трети страни (видете `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддршка

Trade-free: без следење, без реклами. Ако ви е корисно, можете да го поддржите авторот: https://buymeacoffee.com/echo.of.the.strings
