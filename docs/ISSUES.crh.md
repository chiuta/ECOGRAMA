# ECOGRAMA — ilk on vazife

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · **Qırımtatarca** · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Olarnı GitHub'da `scripts/create-issues.sh OWNER/REPO` ile yarat. Üstüne aluv içün issue'ğa yorum yaz.

1. **Sazlanuvlı pencere ve adımlı STFT; `dft_magnitude`'ge qarşı sına** — `good first issue`, `area:dsp`
   `rustfft`'ni feature artında qullan; sade DFT oracle olaraq qalır. Er bin içün azamiy fark < 1e-3.

2. **Malümat olaraq renk haritaları: viridis, magma, grayscale** — `good first issue`, `data`, `area:gui`
   `data/*.csv` içinde 256 yazılı cedveller, `ColorMap` tipi ve er cedvelniñ parlaqlıqta monoton olğanını tekşergen sınav.

3. **WAV oqumaq ve yazmaq (16/24-bit PCM ve 32-bit float)** — `good first issue`, `area:io`
   Müsaadeli lisenziyalı crate'ni icra et yaki sayla; round-trip sınavları; bozuq başlıqlarnı panic yapmadan ret et.

4. **egui'de spektrogramma körünişi: çizim, yaqınlaştıruv ve kaydırıv** — `help wanted`, `area:gui`
   Logaritmik çıqlıq saylavı; 10 daqqalıq dosyelerni tilimlep işle. PR'de ekran körünişi.

5. **Saylavlar: dörtbucaq ve lasso vaqıt–çıqlıq maskasını berir** — `help wanted`, `area:gui`
   Maska yumuşaq kenarlı seyrek yapıdır; maska birleşüvi/farqı içün birim sınavları.

6. **Saylavnı overlap-add resintezi ile zayıflat** — `help wanted`, `area:dsp`
   Round-trip sınavı: saylav yoq = 1e-6 içinde bit-bit aynı; saylav sentetik tonnı ≥ 40 dB çıqara.

7. **Spektral tüzetüv: saylavnı etrafındaki kadrlarnı interpolyatsiya etip toldur** — `help wanted`, `area:dsp`
   Evel şıqırtılar ve qısqa kesilmeler. Sinüs + şıqırtı ile sına; SNR'nı evel/soñ köster.

8. **De-hum: 50/60 Hz ve armonikalarnı tap, dar notch qullan** — `good first issue`, `area:dsp`
   Sentetik hum + gürültü sınavı; nutuq bandını tuqunmadan qaldır (ölç).

9. **CLAP plug-in sarmalı (VST3 soñra)** — `help wanted`, `area:plugin`
   Evel plug-in frameworkınıñ ve VST3 bağlamalarınıñ lisenziyalarını tekşer; neticeni `docs/` içine yaz.

10. **`cathar` bilen ölçeştir ve qarar ber: bağlan, birgelikte çalış yaki upstream'ge hisse qoş** — `help wanted`, `docs`
   De-click ve spektral tüzetüvni aynı sentetik sinyallerde ölç; `docs/ADR-001.md` yaz.
