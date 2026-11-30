# ECOGRAMA — ilk on görev

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Bunları GitHub'da `scripts/create-issues.sh OWNER/REPO` ile oluşturun. Üstlenmek için bir konuya yorum yazın.

1. **Yapılandırılabilir pencere ve atlama (hop) ile STFT; `dft_magnitude` karşısında test** — `good first issue`, `area:dsp`
   Bir özellik (feature) arkasında `rustfft` kullanın; naif DFT kehanet (oracle) olarak kalır. Bin başına en büyük fark < 1e-3.

2. **Veri olarak renk haritaları: viridis, magma, gri tonlama** — `good first issue`, `data`, `area:gui`
   `data/*.csv` içinde 256 girdili tablolar, bir `ColorMap` türü ve her tablonun parlaklıkta monoton olduğunu sınayan bir test.

3. **WAV okuma ve yazma (16/24 bit PCM ve 32 bit kayan nokta)** — `good first issue`, `area:io`
   İzin verici lisanslı bir crate uygulayın veya seçin; gidiş-dönüş testleri; bozuk başlıkları panik yapmadan reddedin.

4. **egui'de spektrogram görünümü: çizim, yakınlaştırma ve kaydırma** — `help wanted`, `area:gui`
   Logaritmik frekans seçeneği; 10 dakikalık dosyaları döşemeleyerek (tiling) işleyin. PR'ye ekran görüntüsü ekleyin.

5. **Seçimler: dikdörtgen ve kement (lasso) bir zaman–frekans maskesi üretir** — `help wanted`, `area:gui`
   Maske, yumuşak kenarlı seyrek bir yapıdır; maske birleşimi/farkını birim testle sınayın.

6. **Seçimi örtüşme-ekleme (overlap-add) yeniden sentezi ile zayıflatın** — `help wanted`, `area:dsp`
   Gidiş-dönüş testi: seçim yoksa 1e-6 içinde bit düzeyinde aynı; seçim yapay bir tonu ≥ 40 dB bastırır.

7. **Spektral onarım: bir seçimi çevredeki kareleri aradeğerleyerek doldurun** — `help wanted`, `area:dsp`
   Önce tıklamalar ve kısa kesintiler. Sinüs + tıklama ile test edin; öncesi/sonrası SNR'ı raporlayın.

8. **Uğultu giderme: 50/60 Hz ve harmonikleri algılayın, dar çentik süzgeçler uygulayın** — `good first issue`, `area:dsp`
   Yapay uğultu + gürültü testi; konuşma bandına dokunmayın (ölçün).

9. **CLAP eklenti sarmalayıcısı (VST3 daha sonra)** — `help wanted`, `area:plugin`
   Önce eklenti çerçevesinin ve VST3 bağlamalarının lisanslarını kontrol edin; bulguyu `docs/` içine yazın.

10. **`cathar` ile karşılaştırın ve karar verin: bağımlı olmak, birlikte çalışmak veya üst projeye katkı vermek** — `help wanted`, `docs`
   Tıklama giderme ve spektral onarımı aynı yapay sinyallerde kıyaslayın; `docs/ADR-001.md` dosyasını yazın.
