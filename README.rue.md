# ECOGRAMA — Уредзователь спектрограмох и обнова гласу: виберайце на спектрограме, поправце, експортуйце.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзия: 0.1.0-alpha.1 · Остатнє актуалізованє: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Стан

Ранєйши костур (прето-алфа): роботне простори ше будує, а тести преходза у CI. Кажда планована функция є отворена задача у `docs/issues/`.

## Планована обсяг

- STFT зоз наставлївым облаком и крочайом, мапи фарбох (viridis, magma, одтінї сивого) и читанє/писанє WAV (16/24-бітни PCM, 32-бітне число зоз плывучу запятку).
- Погляд спектрограми у egui зоз вецшаньом и посуваньом.
- Правокутне и ласо виберанє, хторе твори часово-частотну маску, олабену ресинтезу методом преплєтаня и сумованя (overlap-add).
- Спектрална поправа интерполацию присушедних кадрох и одстраньованє бруменя, хторе виявйоє 50/60 Hz и хармоники.
- Облєчиво за CLAP додаток (VST3 познєйше) и одлука о тим, як ше односиц ґу `cathar`: залежиц, співпрацовац або приношиц до оригиналного проєкту.

Ничого з того ище нє реалізоване: кажда точка є отворена задача у `docs/issues/`.

## Будованє и тестованє

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Приношенє

Прочитайце `CONTRIBUTING.md`, виберайце зоз `docs/issues/` задачу зоз ознаку `good first issue` и отворце pull request. Жадне приношенє нє є премале: ряд таблічки, тест або превод ше теж почитує.

## Незалежна реалізация

Написане на подставі явных специфікацийох и учебнікох; жадзен вихідни код трецих особох нє копирани (позерайце `CLEANROOM.md`).

## Ліценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подпера

Trade-free: без шлєдзеня, без реклам. Кед вам є корисне, можеце подперц автора: https://buymeacoffee.com/echo.of.the.strings
