# ECOGRAMA — првих десет задатака

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · **Српски** · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Направите их на GitHub-у помоћу `scripts/create-issues.sh OWNER/REPO`. Оставите коментар на issue-у да бисте га преузели.

1. **STFT са подесивим прозором и кораком; тест према `dft_magnitude`** — `good first issue`, `area:dsp`
   Користите `rustfft` иза feature-а; наивни DFT остаје као оракл. Максимална разлика по појасу < 1e-3.

2. **Мапе боја као подаци: viridis, magma, сива скала** — `good first issue`, `data`, `area:gui`
   Табеле са 256 уноса у `data/*.csv`, тип `ColorMap` и тест да је свака табела монотона по луминансији.

3. **Читање и писање WAV (16/24-битни PCM и 32-битни float)** — `good first issue`, `area:io`
   Имплементирајте или изаберите crate са пермисивном лиценцом; тестови повратног конвертовања; одбијте неисправна заглавља без панике.

4. **Приказ спектрограма у egui: цртање, зумирање и померање** — `help wanted`, `area:gui`
   Опција логаритамске фреквенције; обрадите датотеке од 10 минута поплочавањем. Снимак екрана у PR-у.

5. **Селекције: правоугаоник и ласо производе временско–фреквенцијску маску** — `help wanted`, `area:gui`
   Маска је ретка структура са меким ивицама; јединично тестирајте унију/разлику маски.

6. **Пригушење селекције ресинтезом overlap-add** — `help wanted`, `area:dsp`
   Тест повратног конвертовања: без селекције = бит по бит тачно у оквиру 1e-6; селекција уклања синтетички тон за ≥ 40 dB.

7. **Спектрална поправка: попуњавање селекције интерполацијом околних оквира** — `help wanted`, `area:dsp`
   Прво кликови и кратки испади. Тест са синусом + кликом; пријавите SNR пре/после.

8. **Уклањање брујања: откријте 50/60 Hz и хармонике, примените уске notch филтере** — `good first issue`, `area:dsp`
   Тест са синтетичким брујањем + шумом; оставите опсег говора нетакнутим (измерите га).

9. **CLAP plug-in омотач (VST3 касније)** — `help wanted`, `area:plugin`
   Прво проверите лиценце оквира за plug-in и VST3 веза; резултат запишите у `docs/`.

10. **Упоредите са `cathar` и одлучите: зависити, интероперирати или доприносити узводно** — `help wanted`, `docs`
   Измерите уклањање клика и спектралну поправку на истим синтетичким сигналима; напишите `docs/ADR-001.md`.
