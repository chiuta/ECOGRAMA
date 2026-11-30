# ECOGRAMA — prima decem munera

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · **Latina**

Crea ea in GitHub per `scripts/create-issues.sh OWNER/REPO`. In quaestione commentare ut eam suscipias.

1. **STFT cum fenestra et saltu configurabilibus; contra `dft_magnitude` proba** — `good first issue`, `area:dsp`
   `rustfft` post feature utere; DFT naivus manet ut oraculum. Differentia maxima per cistam < 1e-3.

2. **Mappae colorum ut data: viridis, magma, grayscale** — `good first issue`, `data`, `area:gui`
   Tabulae 256 introituum in `data/*.csv`, typus `ColorMap`, et probatio quod quaeque tabula in luminositate monotona sit.

3. **Lectio et scriptio WAV (PCM 16/24 bit et float 32 bit)** — `good first issue`, `area:io`
   Effice vel crate licentia permissiva elige; probationes circuitus; capita malformata sine «panic» reice.

4. **Species spectrogrammatis in egui: reddere, zoom et pan** — `help wanted`, `area:gui`
   Optio frequentiae logarithmicae; files 10 minutorum per tessellationem tracta. Imago scraeni in PR.

5. **Selectiones: rectangulum et lasso maculam temporis–frequentiae producunt** — `help wanted`, `area:gui`
   Macula est structura rara cum marginibus mollibus; unione/differentiam macularum proba.

6. **Selectionem cum resynthesi overlap-add attenua** — `help wanted`, `area:dsp`
   Probatio circuitus: nulla selectio = bit-exacte intra 1e-6; selectio tonum syntheticum ≥ 40 dB removet.

7. **Reparatio spectralis: selectionem interpolatione fenestrarum circumstantium imple** — `help wanted`, `area:dsp`
   Primum clicks et brevia defectus. Proba cum sinu + click; SNR ante/post refer.

8. **De-hum: 50/60 Hz et harmonicas detege, incisiones angustas applica** — `good first issue`, `area:dsp`
   Probatio cum hum synthetico + strepitu; zonam loquelae intactam serva (mensura).

9. **Involucrum plug-in CLAP (VST3 postea)** — `help wanted`, `area:plugin`
   Primum licentias machinae plug-in et ligaminum VST3 inspice; inventum in `docs/` scribe.

10. **Cum `cathar` compara et decide: dependere, interoperare vel upstream conferre** — `help wanted`, `docs`
   De-click et reparationem spectralem in eisdem signis syntheticis compara; `docs/ADR-001.md` scribe.
