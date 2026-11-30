# ECOGRAMA — Редактор на спектрограми и възстановяване на звук: изберете върху спектрограмата, поправете, експортирайте.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последна актуализация: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Състояние

Ранен скелет (пре-алфа): работното пространство се компилира, а тестовете минават в CI. Всяка планирана функция е отворена задача в `docs/issues/`.

## Планиран обхват

- STFT с настройваеми прозорец и стъпка, цветови карти (viridis, magma, нюанси на сивото) и четене/запис на WAV (16/24-битов PCM, 32-битово число с плаваща запетая).
- Изглед на спектрограмата в egui с мащабиране и придвижване.
- Правоъгълни и ласо селекции, които създават времево-честотна маска, заглушавана чрез ресинтез с припокриване и събиране (overlap-add).
- Спектрално възстановяване чрез интерполиране на съседните кадри и премахване на бръмчене, което открива 50/60 Hz и хармоници.
- Обвивка за CLAP плъгин (VST3 по-късно) и решение как да се отнасяме към `cathar`: да зависим, да взаимодействаме или да допринасяме към оригиналния проект.

Нищо от това още не е реализирано: всяка точка е отворена задача в `docs/issues/`.

## Компилиране и тестване

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Принос

Прочетете `CONTRIBUTING.md`, изберете задача с етикет `good first issue` от `docs/issues/` и отворете pull request. Никой принос не е твърде малък: ред от таблица, тест или превод също се броят.

## Независима реализация

Написано по публични спецификации и учебници; не е копиран никакъв чужд изходен код (вижте `CLEANROOM.md`).

## Лиценз

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подкрепа

Trade-free: без проследяване, без реклами. Ако е полезно за вас, можете да подкрепите автора: https://buymeacoffee.com/echo.of.the.strings
