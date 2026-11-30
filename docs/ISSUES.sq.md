# ECOGRAMA — dhjetë detyrat e para

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · **Shqip** · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Krijoni ato në GitHub me `scripts/create-issues.sh OWNER/REPO`. Komentoni në një issue për ta marrë.

1. **STFT me dritare dhe hop të konfigurueshëm; test kundrejt `dft_magnitude`** — `good first issue`, `area:dsp`
   Përdorni `rustfft` pas një feature; DFT naive mbetet si orakull. Diferenca maksimale për bin < 1e-3.

2. **Hartat e ngjyrave si të dhëna: viridis, magma, grayscale** — `good first issue`, `data`, `area:gui`
   Tabela me 256 hyrje në `data/*.csv`, një tip `ColorMap`, dhe një test që çdo tabelë është monotone në ndriçim.

3. **Leximi dhe shkrimi i WAV (PCM 16/24-bit dhe float 32-bit)** — `good first issue`, `area:io`
   Zbatojeni ose zgjidhni një crate me licencë lejuese; teste kthimi; refuzoni kreje të gabuara pa bërë panic.

4. **Pamja e spektrogramës në egui: vizatim, zmadhim dhe zhvendosje** — `help wanted`, `area:gui`
   Opsion frekuence logaritmike; trajtoni skedarë 10-minutësh me pllakëzim. Pamje ekrani në PR.

5. **Përzgjedhjet: drejtkëndëshi dhe lasso prodhojnë një maskë kohë–frekuencë** — `help wanted`, `area:gui`
   Maska është një strukturë e rrallë me skaje të buta; testoni njësi bashkimin/diferencën e maskave.

6. **Dobësimi i përzgjedhjes me risintezë overlap-add** — `help wanted`, `area:dsp`
   Test kthimi: pa përzgjedhje = bit-saktë brenda 1e-6; përzgjedhja heq një ton sintetik me ≥ 40 dB.

7. **Riparimi spektral: plotësimi i një përzgjedhjeje duke interpoluar kornizat përreth** — `help wanted`, `area:dsp`
   Fillimisht kërcitjet dhe ndërprerjet e shkurtra. Testoni me sinus + kërcitje; raportoni SNR para/pas.

8. **De-hum: zbulim i 50/60 Hz dhe harmonikëve, zbatim i filtrave të ngushtë notch** — `good first issue`, `area:dsp`
   Test me gumëzhitje sintetike + zhurmë; lini të paprekur brezin e të folurit (matjeni).

9. **Mbështjellës për shtojcën CLAP (VST3 më vonë)** — `help wanted`, `area:plugin`
   Kontrolloni fillimisht licencat e kornizës së shtojcës dhe të lidhjeve VST3; shkruani gjetjen në `docs/`.

10. **Krahasoni me `cathar` dhe vendosni: varësi, ndërveprim apo kontribut në upstream** — `help wanted`, `docs`
   Matni de-click dhe riparimin spektral mbi të njëjtat sinjale sintetike; shkruani `docs/ADR-001.md`.
