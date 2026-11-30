# ECOGRAMA — першых десец задачох

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · **Русиньскый язык** · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створце їх на GitHub зоз `scripts/create-issues.sh OWNER/REPO`. Жебы сте задачу взали на себе, напишце коментар при нєй.

1. **STFT зоз конфіґурабилним окном и скоком; тест напроцив `dft_magnitude`** — `good first issue`, `area:dsp`
   Хасноц `rustfft` за feature; наївни DFT остава як оракул. Макс. розлика по бину < 1e-3.

2. **Мапи фарбох як даты: viridis, magma, сива скала** — `good first issue`, `data`, `area:gui`
   Таблїци зоз 256 вношеньми у `data/*.csv`, тип `ColorMap` и тест же кажда таблїца є монотона по луминанциї.

3. **Читанє и писанє WAV (16/24-битни PCM и 32-битни float)** — `good first issue`, `area:io`
   Імплементуй або вибери crate зоз пермісивну ліцензию; round-trip тести; одбий похибни заглавя бим паданя.

4. **Спектроґрамни погляд у egui: рендер, зум и помераньє** — `help wanted`, `area:gui`
   Опция за логаритмичну фреквенцию; обробя датотеки по 10 минут зоз плочками. Слика екрана до PR.

5. **Выберанє: правоугельник и ласо творя часово-фреквенцийну маску** — `help wanted`, `area:gui`
   Маска є рідка структура зоз мекшима краями; унит-тестуй унию/розлику маскох.

6. **Ослабйованє выбераня зоз overlap-add ресинтезу** — `help wanted`, `area:dsp`
   Round-trip тест: без выбераня = бит-точно по 1e-6; выберанє вилучує синтетични тон за ≥ 40 dB.

7. **Спектрална справка: наполнїц выберанє интерполацию окруженых окнох** — `help wanted`, `area:dsp`
   Найперше клики и кратки випадки. Тест зоз синусом + кликом; наведзце SNR перед/потим.

8. **Анти-хум: детекция 50/60 Hz и гармоникох, применьованє вузких нотчох** — `good first issue`, `area:dsp`
   Тест зоз синтетичним хумом + шумом; ґовореньове пасмо остава нєдотканє (змерай го).

9. **CLAP plug-in обвивка (VST3 познєйше)** — `help wanted`, `area:plugin`
   Найперше провер ліцензиї plug-in framework-а и VST3 біндинґох; резултат напиши до `docs/`.

10. **Порівнай зоз `cathar` и одлюч: залежносц, інтероперабилносц або допринос до верхнього проєкту** — `help wanted`, `docs`
   Бенчмаркуй de-click и спектралну справку на истих синтетичних сиґналох; напиши `docs/ADR-001.md`.
