# ECOGRAMA — Spektrogram düzenleyici ve ses restorasyonu: spektrogram üzerinde seçin, onarın, dışa aktarın.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0-alpha.1 · Son güncelleme: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Durum

Erken iskelet (alfa öncesi): çalışma alanı derleniyor ve testler CI'da geçiyor. Planlanan her özellik `docs/issues/` içinde açık bir görevdir.

## Planlanan kapsam

- Yapılandırılabilir pencere ve adımlı STFT, renk haritaları (viridis, magma, gri tonlama) ve WAV okuma/yazma (16/24 bit PCM, 32 bit kayan nokta).
- egui içinde yakınlaştırma ve kaydırma destekli bir spektrogram görünümü.
- Zaman–frekans maskesi üreten dikdörtgen ve kement seçimleri; maske, bindirmeli toplama (overlap-add) yeniden sentezi ile zayıflatılır.
- Çevre kareleri enterpole ederek spektral onarım ve 50/60 Hz ile harmonikleri algılayan uğultu giderme.
- Bir CLAP eklenti sarmalayıcısı (VST3 daha sonra) ve `cathar` ile nasıl ilişki kurulacağına dair bir karar: bağımlı olmak, birlikte çalışmak ya da üst projeye katkı vermek.

Bunların hiçbiri henüz uygulanmadı: her madde `docs/issues/` içinde açık bir görevdir.

## Derleme ve test

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Katkıda bulunun

`CONTRIBUTING.md` dosyasını okuyun, `docs/issues/` içinden `good first issue` etiketli bir görev seçin ve bir pull request açın. Hiçbir katkı küçük değildir: bir tablo satırı, bir test ya da bir çeviri de sayılır.

## Bağımsız uygulama

Kamuya açık şartnamelerden ve ders kitaplarından yazılmıştır; hiçbir üçüncü taraf kaynak kodu kopyalanmamıştır (bkz. `CLEANROOM.md`).

## Lisans

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: izleme yok, reklam yok. Faydalı bulduysanız yazara destek olabilirsiniz: https://buymeacoffee.com/echo.of.the.strings
