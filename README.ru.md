# ECOGRAMA — Редактор спектрограмм и реставрация звука: выделяйте на спектрограмме, исправляйте, экспортируйте.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последнее обновление: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Состояние

Ранний каркас (пре-альфа): рабочее пространство собирается, а тесты проходят в CI. Каждая запланированная функция — открытая задача в `docs/issues/`.

## Планируемый объём

- STFT с настраиваемыми окном и шагом, цветовые карты (viridis, magma, оттенки серого) и чтение/запись WAV (16/24-битный PCM, 32-битное число с плавающей запятой).
- Вид спектрограммы в egui с масштабированием и прокруткой.
- Прямоугольное и лассо-выделение, создающие частотно-временную маску, ослабляемую ресинтезом методом перекрытия с суммированием (overlap-add).
- Спектральное восстановление интерполяцией соседних кадров и подавление фона сети, определяющее 50/60 Гц и гармоники.
- Обёртка плагина CLAP (VST3 позже) и решение о том, как относиться к `cathar`: зависеть, взаимодействовать или вносить вклад в основной проект.

Ничего из этого ещё не реализовано: каждый пункт — открытая задача в `docs/issues/`.

## Сборка и тестирование

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Как внести вклад

Прочитайте `CONTRIBUTING.md`, выберите в `docs/issues/` задачу с меткой `good first issue` и откройте pull request. Любой вклад важен: строка таблицы, тест или перевод — всё засчитывается.

## Независимая реализация

Написано по открытым спецификациям и учебникам; сторонний исходный код не копировался (см. `CLEANROOM.md`).

## Лицензия

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддержка

Trade-free: без слежки и рекламы. Если приложение полезно, вы можете поддержать автора: https://buymeacoffee.com/echo.of.the.strings
