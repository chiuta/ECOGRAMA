# ECOGRAMA — prvih deset zadataka

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Izradite ih na GitHubu pomoću `scripts/create-issues.sh OWNER/REPO`. Komentirajte issue da biste ga preuzeli.

1. **STFT s podesivim prozorom i korakom; test prema `dft_magnitude`** — `good first issue`, `area:dsp`
   Koristiti `rustfft` iza značajke (feature); naivni DFT ostaje kao oracle. Najveća razlika po binu < 1e-3.

2. **Karte boja kao podaci: viridis, magma, grayscale** — `good first issue`, `data`, `area:gui`
   Tablice od 256 unosa u `data/*.csv`, tip `ColorMap` i test da je svaka tablica monotona po luminanciji.

3. **Čitanje i pisanje WAV‑a (16/24‑bitni PCM i 32‑bitni float)** — `good first issue`, `area:io`
   Implementirati ili odabrati crate s permisivnom licencom; testovi povratne pretvorbe; odbiti neispravna zaglavlja bez panike (panic).

4. **Prikaz spektrograma u egui: crtanje, zumiranje i pomicanje** — `help wanted`, `area:gui`
   Opcija logaritamske frekvencije; podržati datoteke od 10 minuta pločicama (tiling). Snimka zaslona u PR‑u.

5. **Odabiri: pravokutnik i laso daju vremensko–frekvencijsku masku** — `help wanted`, `area:gui`
   Maska je rijetka struktura s mekim rubovima; jedinični test unije/razlike maski.

6. **Prigušiti odabir resintezom s overlap‑add** — `help wanted`, `area:dsp`
   Test povratne pretvorbe: bez odabira = bit‑točno unutar 1e-6; odabir uklanja sintetski ton za ≥ 40 dB.

7. **Spektralni popravak: ispuniti odabir interpolacijom okolnih okvira** — `help wanted`, `area:dsp`
   Prvo klikovi i kratki ispadi. Test sa sinusom + klikom; prijaviti SNR prije/poslije.

8. **De‑hum: otkriti 50/60 Hz i harmonike, primijeniti uske notch filtre** — `good first issue`, `area:dsp`
   Test sa sintetskim brujanjem + šumom; govorni pojas ostaje netaknut (izmjeriti).

9. **CLAP omotač dodatka (VST3 kasnije)** — `help wanted`, `area:plugin`
   Prvo provjeriti licence okvira za dodatke i VST3 vezova; nalaz zapisati u `docs/`.

10. **Usporediti s `cathar` i odlučiti: ovisiti, interoperirati ili doprinositi izvornom projektu** — `help wanted`, `docs`
   Usporediti de‑click i spektralni popravak na istim sintetskim signalima; napisati `docs/ADR-001.md`.
