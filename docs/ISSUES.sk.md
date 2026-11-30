# ECOGRAMA — prvých desať úloh

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · **Slovenčina** · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvorte ich na GitHube pomocou `scripts/create-issues.sh OWNER/REPO`. Úlohu si zaberiete komentárom v issue.

1. **STFT s nastaviteľným oknom a posunom; test voči `dft_magnitude`** — `good first issue`, `area:dsp`
   Použiť `rustfft` za feature; naivná DFT zostáva ako referencia (oracle). Maximálny rozdiel na jeden bin < 1e-3.

2. **Farebné mapy ako dáta: viridis, magma, odtiene sivej** — `good first issue`, `data`, `area:gui`
   256-položkové tabuľky v `data/*.csv`, typ `ColorMap` a test, že každá tabuľka je monotónna vzhľadom na svietivosť.

3. **Čítanie a zápis WAV (16/24-bitové PCM a 32-bitový float)** — `good first issue`, `area:io`
   Implementovať alebo vybrať crate s permisívnou licenciou; testy spätnej konverzie; poškodené hlavičky odmietnuť bez pádu.

4. **Zobrazenie spektrogramu v egui: vykresľovanie, priblíženie a posun** — `help wanted`, `area:gui`
   Možnosť logaritmickej frekvencie; súbory s dĺžkou 10 minút zvládnuť dlaždicovaním. Snímka obrazovky v PR.

5. **Výbery: obdĺžnik a laso vytvoria časovo-frekvenčnú masku** — `help wanted`, `area:gui`
   Maska je riedka štruktúra s mäkkými okrajmi; jednotkovo otestovať zjednotenie/rozdiel masiek.

6. **Utlmiť výber resyntézou metódou overlap-add** — `help wanted`, `area:dsp`
   Test spätnej konverzie: bez výberu = bitovo presne v rámci 1e-6; výber odstráni syntetický tón aspoň o 40 dB.

7. **Spektrálna oprava: vyplniť výber interpoláciou okolitých rámcov** — `help wanted`, `area:dsp`
   Najprv kliknutia a krátke výpadky. Test so sínusom + kliknutím; nahlásiť SNR pred a po.

8. **De-hum: zistiť 50/60 Hz a harmonické, použiť úzke ihlové filtre (notch)** — `good first issue`, `area:dsp`
   Test so syntetickým hučaním + šumom; pásmo reči ponechať nedotknuté (zmerať to).

9. **Obal pre plugin CLAP (VST3 neskôr)** — `help wanted`, `area:plugin`
   Najprv skontrolovať licencie frameworku pluginov a väzieb VST3; zistenie zapísať do `docs/`.

10. **Porovnať s `cathar` a rozhodnúť: závisieť, spolupracovať alebo prispievať upstream** — `help wanted`, `docs`
   Porovnať (benchmark) odstraňovanie kliknutí a spektrálnu opravu na rovnakých syntetických signáloch; napísať `docs/ADR-001.md`.
