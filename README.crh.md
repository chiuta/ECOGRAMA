# ECOGRAMA — Spektrogram redaktorı ve ses tiklemesi: spektrogramda saylañız, tüzetiñiz, çıqarıñız.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versiya: 0.1.0-alpha.1 · Soñki yañartma: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Alet

Erte iskelet (alfa aldı): çalışma alanı yığıla ve testler CI'de keçe. Planlanğan er bir imkân `docs/issues/` içinde açıq bir vazifedir.

## Planlanğan kenişlik

- Sazlanabilir pencere ve adımlı STFT, renk haritaları (viridis, magma, kül renk tonları) ve WAV oqumaq/yazmaq (16/24 bit PCM, 32 bit sürüşken noqta).
- egui içinde yaqınlaştırma ve kaydırma ile spektrogram körünişi.
- Zaman–çoqluq maskesini peyda etken tüzbucaq ve kement saylamaları; maske üst-üste qoşma (overlap-add) yañıdan sintezi ile zayıflatıla.
- Etrafındaki kadrlerni enterpolatsiya etip spektral tüzetüv ve 50/60 Hz ile armonikalarnı tapqan guvültü ketkerüv.
- Bir CLAP eklenti sarmalayıcısı (VST3 soñra) ve `cathar` ile nasıl bağ qurulacağı aqqında bir qarar: bağlı olmaq, bir arada çalışmaq yaki baş proyektke qatqı bermek.

Bunlardan hiç biri daa tatbiq etilmegen: er bir madde `docs/issues/` içinde açıq bir vazifedir.

## Yığmaq ve sınamaq

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Qatqı qoşuñız

`CONTRIBUTING.md` dosyasını oquñız, `docs/issues/` içinden `good first issue` etiketli bir vazife saylañız ve bir pull request açıñız. Hiç bir qatqı küçük degildir: bir cedvel satırı, bir test yaki bir tercime de sayılır.

## Serbest tatbiq

Açıq şartnamelerden ve derslıklerden yazılğandır; üçünci taraf menba kodı kopiyalanmağan (bakıñız `CLEANROOM.md`).

## Lisenziya

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: közetüv yoq, reklâma yoq. Faydalı bulsañız, müellifke destek olabilirsiñiz: https://buymeacoffee.com/echo.of.the.strings
