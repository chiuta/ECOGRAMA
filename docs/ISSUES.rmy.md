# ECOGRAMA — e angluna deš buti

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · **Romani čhib** · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Kera len ko GitHub le `scripts/create-issues.sh OWNER/REPO`. Pišin jekh komentar ko issue te phenes kaj lea les.

1. **STFT le konfigurabilo window thaj hop; test pe `dft_magnitude`** — `good first issue`, `area:dsp`
   Isteminen `rustfft` pala jekh feature; o naivno DFT ačhel sar oracle. Maximum diferenca pe bin < 1e-3.

2. **Colour maps sar data: viridis, magma, grayscale** — `good first issue`, `data`, `area:gui`
   256-entry tabele ando `data/*.csv`, jekh `ColorMap` type, thaj jekh test so dikhel kaj sako tabelo si monotono ando luminansa.

3. **WAV citipe thaj pišipe (16/24-bit PCM thaj 32-bit float)** — `good first issue`, `area:io`
   Implementin vaj alav jekh crate le permisive licensa; round-trip testurja; na primin e phagarde headerurja, bi panic.

4. **Spectrogram view ando egui: render, zoom thaj pan** — `help wanted`, `area:gui`
   Log-frequency opcija; isteminen 10-minutengere file-urja le tiling. Screenshot ando PR.

5. **Selekciji: rectangle thaj lasso kerel jekh time–frequency mask** — `help wanted`, `area:gui`
   O mask si jekh sparse struktura le nežne kanturjenca; unit-testin mask union/difference.

6. **Atenuin e selekcija le overlap-add resynthesis** — `help wanted`, `area:dsp`
   Round-trip test: bi selekcija = bit-exact ande 1e-6; selekcija thovel avri jekh sintetiko ton dži ko ≥ 40 dB.

7. **Spectral repair: bharel jekh selekcija le interpolacija le frame-urjenqi paše** — `help wanted`, `area:dsp`
   Majanglal clicks thaj ṭhikne dropouts. Test le sine + click; phen SNR angleder/pala.

8. **De-hum: arakh 50/60 Hz thaj harmonici, thov narrow notches** — `good first issue`, `area:dsp`
   Sintetiko hum + noise test; na pherav o speech band (mezurin les).

9. **CLAP plug-in wrapper (VST3 majpalal)** — `help wanted`, `area:plugin`
   Dikh angleder e licenci le plug-in framework thaj le VST3 bindings; pišin o rezultato ando `docs/`.

10. **Kerel kompariso le `cathar` thaj hotarisar: depend, interoperate vaj contribute upstream** — `help wanted`, `docs`
   Benchmark de-click thaj spectral repair pe e ista sintetike signalurja; pišin `docs/ADR-001.md`.
