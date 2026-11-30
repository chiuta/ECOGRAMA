# ECOGRAMA — la unuaj dek taskoj

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · **Esperanto** · [Latina](ISSUES.la.md)

Kreu ilin en GitHub per `scripts/create-issues.sh OWNER/REPO`. Komentu en problemo por postuli ĝin.

1. **STFT kun agordebla fenestro kaj salto; testo kontraŭ `dft_magnitude`** — `good first issue`, `area:dsp`
   Uzu `rustfft` malantaŭ trajto; la naiva DFT restas kiel orakolo. Maksimuma diferenco por ujo < 1e-3.

2. **Kolorkartoj kiel datumoj: viridis, magma, grizskalo** — `good first issue`, `data`, `area:gui`
   Tabeloj de 256 eroj en `data/*.csv`, tipo `ColorMap`, kaj testo, ke ĉiu tabelo estas monotona laŭ lumeco.

3. **Legado kaj skribado de WAV (16/24-bita PCM kaj 32-bita glitkomo)** — `good first issue`, `area:io`
   Realigu aŭ elektu permesemlicencan keston; rondvojaĝaj testoj; rifuzu misformitajn kapojn sen panikiĝo.

4. **Spektrograma vido en egui: bildigo, zomo kaj ŝovo** — `help wanted`, `area:gui`
   Opcio de log-frekvenco; traktu 10-minutajn dosierojn per kahelado. Ekrankopio en la PR.

5. **Elektoj: rektangulo kaj laso produktas tempo–frekvencan maskon** — `help wanted`, `area:gui`
   La masko estas maldensa strukturo kun molaj randoj; unuo-testu unuiĝon/diferencon de maskoj.

6. **Malfortigu la elekton per resintezo kun overlap-add** — `help wanted`, `area:dsp`
   Rondvojaĝa testo: sen elekto = bit-preciza ene de 1e-6; elekto forigas sintezan tonon per ≥ 40 dB.

7. **Spektra riparo: plenigi elekton per interpolado de ĉirkaŭaj kadroj** — `help wanted`, `area:dsp`
   Unue klakoj kaj mallongaj paŭzoj. Testu per sinuso + klako; raportu SNR antaŭ/post.

8. **De-hum: detekti 50/60 Hz kaj harmonojn, apliki mallarĝajn noĉojn** — `good first issue`, `area:dsp`
   Testo kun sinteza zumo + bruo; lasu la paroladan bandon netuŝita (mezuru ĝin).

9. **CLAP-kromprograma envolvaĵo (VST3 poste)** — `help wanted`, `area:plugin`
   Unue kontrolu la licencojn de la kromprograma kadro kaj de la VST3-ligoj; skribu la trovon en `docs/`.

10. **Komparu kun `cathar` kaj decidu: dependi, kunfunkcii aŭ kontribui al la fonto** — `help wanted`, `docs`
   Etalonu de-click kaj spektran riparon sur la samaj sintezaj signaloj; skribu `docs/ADR-001.md`.
