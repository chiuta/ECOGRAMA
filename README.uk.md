# ECOGRAMA — Редактор спектрограм і відновлення звуку: виділяйте на спектрограмі, ремонтуйте, експортуйте.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версія: 0.1.0-alpha.1 · Востаннє оновлено: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Стан

Ранній каркас (пре-альфа): робочий простір збирається, а тести проходять у CI. Кожна запланована функція — відкрите завдання в `docs/issues/`.

## Запланований обсяг

- STFT з настроюваними вікном і кроком, кольорові палітри (viridis, magma, відтінки сірого) та читання/запис WAV (16/24-бітний PCM, 32-бітне число з плаваючою комою).
- Вигляд спектрограми в egui зі збільшенням і прокручуванням.
- Прямокутне та ласо-виділення, що створюють часо-частотну маску, послаблену за допомогою ресинтезу методом перекриття-додавання.
- Спектральне відновлення інтерполяцією сусідніх кадрів і придушення гулу мережі, що виявляє 50/60 Гц та гармоніки.
- Обгортка плагіна CLAP (VST3 пізніше) і рішення про те, як ставитися до `cathar`: залежати, взаємодіяти чи вносити зміни в основний проєкт.

Нічого з цього ще не реалізовано: кожен пункт — відкрите завдання в `docs/issues/`.

## Збирання й тестування

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Долучитися

Прочитайте `CONTRIBUTING.md`, виберіть у `docs/issues/` завдання з міткою `good first issue` і відкрийте pull request. Жоден внесок не буває надто малим: рядок таблиці, тест чи переклад — усе враховується.

## Незалежна реалізація

Написано за публічними специфікаціями та підручниками; жодного стороннього вихідного коду не скопійовано (див. `CLEANROOM.md`).

## Ліцензія

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без стеження й реклами. Якщо застосунок корисний, ви можете підтримати автора: https://buymeacoffee.com/echo.of.the.strings
