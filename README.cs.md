# ECOGRAMA — Editor spektrogramů a restaurování zvuku: vyberte ve spektrogramu, opravte, exportujte.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verze: 0.1.0-alpha.1 · Poslední aktualizace: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stav

Raná kostra (pre-alfa): pracovní prostor se sestavuje a testy projdou v CI. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- STFT s nastavitelným oknem a krokem, barevné mapy (viridis, magma, odstíny šedi) a čtení/zápis WAV (16/24bitové PCM, 32bitové číslo s plovoucí řádovou čárkou).
- Zobrazení spektrogramu v egui s přiblížením a posunem.
- Obdélníkový a lasový výběr, které vytvářejí časově-frekvenční masku, tlumenou resyntézou metodou překryvu a sčítání (overlap-add).
- Spektrální oprava interpolací okolních snímků a odstranění brumu, které detekuje 50/60 Hz a harmonické.
- Obal pluginu CLAP (VST3 později) a rozhodnutí, jak se vztahovat k `cathar`: záviset, spolupracovat nebo přispívat do původního projektu.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testování

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Přispějte

Přečtěte si `CONTRIBUTING.md`, vyberte si v `docs/issues/` úkol se štítkem `good first issue` a otevřete pull request. Žádný příspěvek není příliš malý: řádek tabulky, test nebo překlad se počítá.

## Nezávislá implementace

Napsáno podle veřejných specifikací a učebnic; žádný zdrojový kód třetích stran nebyl zkopírován (viz `CLEANROOM.md`).

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledování, bez reklam. Pokud je pro vás užitečné, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings
