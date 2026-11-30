# ECOGRAMA — Editor spektrogramov a reštaurovanie zvuku: vyberte na spektrograme, opravte, exportujte.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzia: 0.1.0-alpha.1 · Posledná aktualizácia: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stav

Skorá kostra (pre-alfa): pracovný priestor sa zostavuje a testy prechádzajú v CI. Každá plánovaná funkcia je otvorená úloha v `docs/issues/`.

## Plánovaný rozsah

- STFT s nastaviteľným oknom a krokom, farebné mapy (viridis, magma, odtiene sivej) a čítanie/zápis WAV (16/24-bitový PCM, 32-bitové číslo s pohyblivou rádovou čiarkou).
- Zobrazenie spektrogramu v egui s priblížením a posúvaním.
- Obdĺžnikový a lasový výber, ktoré vytvárajú časovo-frekvenčnú masku, tlmenú resyntézou metódou prekrytia a sčítania (overlap-add).
- Spektrálna oprava interpoláciou okolitých snímok a odstránenie brumu, ktoré deteguje 50/60 Hz a harmonické.
- Obal pluginu CLAP (VST3 neskôr) a rozhodnutie, ako sa vzťahovať k `cathar`: závisieť, spolupracovať alebo prispievať do pôvodného projektu.

Nič z toho zatiaľ nie je implementované: každá položka je otvorená úloha v `docs/issues/`.

## Zostavenie a testovanie

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Prispejte

Prečítajte si `CONTRIBUTING.md`, vyberte si v `docs/issues/` úlohu so štítkom `good first issue` a otvorte pull request. Žiadny príspevok nie je primalý: riadok tabuľky, test alebo preklad sa počíta.

## Nezávislá implementácia

Napísané z verejných špecifikácií a učebníc; nebol skopírovaný žiadny zdrojový kód tretích strán (pozri `CLEANROOM.md`).

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledovania, bez reklám. Ak je to pre vás užitočné, môžete autora podporiť: https://buymeacoffee.com/echo.of.the.strings
