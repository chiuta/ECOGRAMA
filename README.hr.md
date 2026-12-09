# ECOGRAMA — Uređivač spektrograma i restauracija zvuka: odaberite na spektrogramu, popravite, izvezite.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzija: 0.1.0-alpha.1 · Posljednje ažuriranje: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stanje

Rani kostur (pre-alfa): radni prostor se gradi, a testovi prolaze u CI-ju. Svaka planirana značajka otvoren je zadatak u `docs/issues/`.

## Planirani opseg

- STFT s podesivim prozorom i korakom, karte boja (viridis, magma, sivi tonovi) te čitanje/pisanje WAV-a (16/24-bitni PCM, 32-bitni broj s pomičnim zarezom).
- Prikaz spektrograma u egui-ju sa zumiranjem i pomicanjem.
- Pravokutni i laso odabir koji stvaraju vremensko-frekvencijsku masku, ublaženu resintezom metodom preklapanja i zbrajanja (overlap-add).
- Spektralni popravak interpolacijom susjednih okvira i uklanjanje brujanja koje otkriva 50/60 Hz i harmonike.
- Omotač za CLAP dodatak (VST3 kasnije) i odluka o tome kako se odnositi prema `cathar`: ovisiti, surađivati ili doprinositi izvornom projektu.

Ništa od toga još nije implementirano: svaka stavka otvoren je zadatak u `docs/issues/`.

## Gradnja i testiranje

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Doprinesite

Pročitajte `CONTRIBUTING.md`, odaberite u `docs/issues/` zadatak s oznakom `good first issue` i otvorite pull request. Nijedan doprinos nije premalen: redak tablice, test ili prijevod također se računa.

## Neovisna implementacija

Napisano prema javnim specifikacijama i udžbenicima; nije kopiran nikakav izvorni kôd trećih strana (vidi `CLEANROOM.md`).

## Licencija

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podrška

Trade-free: bez praćenja i bez oglasa. Ako vam je korisno, možete podržati autora: https://buymeacoffee.com/echo.of.the.strings
