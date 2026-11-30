# ECOGRAMA. առաջին տասը խնդիրները

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Ստեղծեք դրանք GitHub-ում `scripts/create-issues.sh OWNER/REPO` հրամանով։ Խնդիրը վերցնելու համար մեկնաբանություն թողեք դրա տակ։

1. **STFT կարգավորվող պատուհանով և քայլով. թեստ `dft_magnitude`-ի դեմ** — `good first issue`, `area:dsp`
   Օգտագործել `rustfft`-ը feature-ի հետևում. պարզունակ DFT-ն մնում է որպես հենակետ (oracle)։ Առավելագույն տարբերությունը յուրաքանչյուր բինում < 1e-3։

2. **Գունային քարտեզներ որպես տվյալ՝ viridis, magma, grayscale** — `good first issue`, `data`, `area:gui`
   256 մուտքանոց աղյուսակներ `data/*.csv`-ում, `ColorMap` տիպ և թեստ, որ յուրաքանչյուր աղյուսակ մոնոտոն է լուսայնությամբ։

3. **WAV կարդալ և գրել (16/24-բիթ PCM և 32-բիթ float)** — `good first issue`, `area:io`
   Իրականացնել կամ ընտրել թույլատրող արտոնագրով crate. round-trip թեստեր. մերժել սխալ վերնագրերը՝ առանց panic անելու։

4. **Սպեկտրոգրամի տեսք egui-ում՝ ռենդեր, խոշորացում և տեղաշարժ** — `help wanted`, `area:gui`
   Լոգարիթմական հաճախականության ընտրանք. 10-րոպեանոց ֆայլերը մշակել սալիկավորմամբ։ Էկրանի նկար PR-ում։

5. **Ընտրություններ՝ ուղղանկյուն և լասո ստեղծում են ժամանակ–հաճախականություն դիմակ** — `help wanted`, `area:gui`
   Դիմակը նոսր կառուցվածք է՝ փափուկ եզրերով. միավոր-թեստավորել դիմակի միավորումը/տարբերությունը։

6. **Ընտրության թուլացում overlap-add վերասինթեզով** — `help wanted`, `area:dsp`
   Round-trip թեստ՝ առանց ընտրության = բիթ առ բիթ ճշգրիտ 1e-6-ի սահմաններում. ընտրությունը հեռացնում է սինթետիկ տոնը ≥ 40 դԲ-ով։

7. **Սպեկտրալ վերականգնում՝ ընտրության լրացում շրջակա կադրերի ինտերպոլյացիայով** — `help wanted`, `area:dsp`
   Սկզբում՝ կտտոցներ և կարճ ընդհատումներ։ Թեստ սինուսոիդով + կտտոցով. հաղորդել SNR-ը առաջ/հետո։

8. **De-hum՝ հայտնաբերել 50/60 Հց և ներդաշնակները, կիրառել նեղ նոչեր** — `good first issue`, `area:dsp`
   Սինթետիկ բզզոց + աղմուկ թեստ. խոսքի տիրույթը թողնել անփոփոխ (չափել այն)։

9. **CLAP plug-in փաթաթիչ (VST3՝ հետագայում)** — `help wanted`, `area:plugin`
   Սկզբում ստուգել plug-in շրջանակի և VST3 կապերի արտոնագրերը. արդյունքը գրել `docs/`-ում։

10. **Համեմատել `cathar`-ի հետ և որոշել՝ կախում, փոխգործունակություն թե ներդրում upstream-ում** — `help wanted`, `docs`
   Չափարկել de-click և սպեկտրալ վերականգնումը նույն սինթետիկ ազդանշանների վրա. գրել `docs/ADR-001.md`։
