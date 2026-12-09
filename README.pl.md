# ECOGRAMA — Edytor spektrogramów i restauracja dźwięku: zaznacz na spektrogramie, napraw, wyeksportuj.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Wersja: 0.1.0-alpha.1 · Ostatnia aktualizacja: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stan

Wczesny szkielet (pre-alfa): przestrzeń robocza się buduje, a testy przechodzą w CI. Każda planowana funkcja to otwarte zadanie w `docs/issues/`.

## Planowany zakres

- STFT z konfigurowalnym oknem i krokiem, mapy kolorów (viridis, magma, skala szarości) oraz odczyt/zapis WAV (16/24-bitowy PCM, 32-bitowa liczba zmiennoprzecinkowa).
- Widok spektrogramu w egui z powiększaniem i przesuwaniem.
- Zaznaczanie prostokątne i lassem, które tworzy maskę czas–częstotliwość, tłumioną resyntezą metodą nakładania i sumowania (overlap-add).
- Naprawa widmowa przez interpolację sąsiednich ramek oraz usuwanie buczenia wykrywające 50/60 Hz i harmoniczne.
- Opakowanie wtyczki CLAP (VST3 później) oraz decyzja, jak odnieść się do `cathar`: zależeć, współpracować lub wnosić wkład do projektu źródłowego.

Nic z tego nie jest jeszcze zaimplementowane: każdy punkt to otwarte zadanie w `docs/issues/`.

## Budowanie i testowanie

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Współtworzenie

Przeczytaj `CONTRIBUTING.md`, wybierz z `docs/issues/` zadanie z etykietą `good first issue` i otwórz pull request. Żaden wkład nie jest za mały: wiersz tabeli, test czy tłumaczenie się liczy.

## Niezależna implementacja

Napisane na podstawie publicznych specyfikacji i podręczników; nie skopiowano żadnego kodu źródłowego stron trzecich (zob. `CLEANROOM.md`).

## Licencja

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Wsparcie

Trade-free: bez śledzenia, bez reklam. Jeśli jest to dla Ciebie przydatne, możesz wesprzeć autora: https://buymeacoffee.com/echo.of.the.strings
