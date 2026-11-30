# ECOGRAMA — првите десет задачи

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · **Македонски** · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Создајте ги на GitHub со `scripts/create-issues.sh OWNER/REPO`. Коментирајте на задачата за да ја преземете.

1. **STFT со прилагодлив прозорец и чекор; тестирање наспроти `dft_magnitude`** — `good first issue`, `area:dsp`
   Користете `rustfft` зад feature; наивниот DFT останува како оракул. Максимална разлика по бин < 1e-3.

2. **Бојни мапи како податоци: viridis, magma, сива скала** — `good first issue`, `data`, `area:gui`
   Табели од 256 внесови во `data/*.csv`, тип `ColorMap` и тест дека секоја табела е монотона по луминанса.

3. **Читање и пишување WAV (16/24-битен PCM и 32-битен float)** — `good first issue`, `area:io`
   Имплементирајте или изберете crate со пермисивна лиценца; тестови на повратно претворање; одбијте неисправни заглавија без panic.

4. **Приказ на спектрограм во egui: рендерирање, зумирање и поместување** — `help wanted`, `area:gui`
   Опција за логаритамска фреквенција; обработете 10-минутни датотеки со плочки. Снимка на екранот во PR.

5. **Селекции: правоаголник и ласо даваат временско-фреквентна маска** — `help wanted`, `area:gui`
   Маската е ретка структура со меки рабови; единечен тест на унија/разлика на маски.

6. **Намалување на селекцијата со ресинтеза overlap-add** — `help wanted`, `area:dsp`
   Тест на повратно претворање: без селекција = бит-точно во рамки на 1e-6; селекцијата отстранува синтетички тон за ≥ 40 dB.

7. **Спектрална поправка: пополнување на селекција со интерполација на околните рамки** — `help wanted`, `area:dsp`
   Прво кликови и кратки прекини. Тест со синус + клик; пријавете SNR пред/по.

8. **De-hum: откријте 50/60 Hz и хармоници, примени тесни notch-филтри** — `good first issue`, `area:dsp`
   Тест со синтетичко брмчење + шум; говорниот опсег да остане недопрен (измерете го).

9. **CLAP plug-in обвивка (VST3 подоцна)** — `help wanted`, `area:plugin`
   Најпрво проверете ги лиценците на plug-in framework-от и на VST3-врските; запишете го наодот во `docs/`.

10. **Споредба со `cathar` и одлука: зависност, интероперабилност или придонес кон изворниот проект** — `help wanted`, `docs`
   Мерете ги de-click и спектралната поправка врз исти синтетички сигнали; напишете `docs/ADR-001.md`.
