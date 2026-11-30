# ECOGRAMA — די ערשטע צען אויפֿגאַבעס

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · **ייִדיש** · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

שאַפֿט זיי אין GitHub מיט `scripts/create-issues.sh OWNER/REPO`. שרײַבט אַ קאָמענטאַר אין אַן issue כּדי עס צו נעמען.

1. **STFT מיט קאָנפֿיגורירבאַרן פֿענצטער און הופּ; טעסט קעגן `dft_magnitude`** — `good first issue`, `area:dsp`
   נוצט `rustfft` הינטער אַ feature; דער נאַיִוער DFT בלײַבט ווי אָראַקל. מאַקסימאַלער חילוק פּער bin < 1e-3.

2. **קאָלירן־מאַפּעס ווי דאַטן: viridis, magma, גרויסטאָן** — `good first issue`, `data`, `area:gui`
   טאַבעלן מיט 256 איינטראָגן אין `data/*.csv`, אַ `ColorMap`־טיפּ, און אַ טעסט אַז יעדע טאַבעלע איז מאָנאָטאָן אין לומינאַנץ.

3. **WAV לייענען און שרײַבן (16/24־ביט PCM און 32־ביט float)** — `good first issue`, `area:io`
   אימפּלעמענטירט אָדער קלײַבט אויס אַ crate מיט אַ פּערמיסיווער ליצענץ; round-trip־טעסטן; פֿאַרווערפֿט פֿאַרקריפּלטע קאָפּשורות אָן פּאַניקירן.

4. **ספּעקטראָגראַם־אָנזיכט אין egui: רענדער, זום און פּאַן** — `help wanted`, `area:gui`
   לאָגאַריטמישע פֿרעקווענץ־אָפּציע; באַהאַנדלט 10־מינוטיקע טעקעס דורך צעטיילן אין טײַלן (tiling). סקרין־בילד אין דעם PR.

5. **סעלעקציעס: רעקטאַנגל און לאַסאָ ברענגען אַ צײַט־פֿרעקווענץ־מאַסקע** — `help wanted`, `area:gui`
   די מאַסקע איז אַ דינע סטרוקטור מיט ווײַכע ראַנדן; אַפּטיילונג־טעסטן פֿאַר פֿאַראײניקונג/חילוק פֿון מאַסקעס.

6. **שוואַכן די סעלעקציע מיט overlap-add רעסינטעז** — `help wanted`, `area:dsp`
   Round-trip־טעסט: קיין סעלעקציע = ביט־גענוי אינערהאַלב 1e-6; סעלעקציע באַזײַטיקט אַ סינטעטישן טאָן מיט ≥ 40 dB.

7. **ספּעקטראַלע רעפּאַראַציע: אָנפֿילן אַ סעלעקציע דורך אינטערפּאָלירן אַרומיקע פֿריימס** — `help wanted`, `area:dsp`
   קליקס און קורצע אויסלאָזונגען צוערשט. טעסט מיט אַ סינוס + קליק; באַריכט SNR פֿאַר/נאָך.

8. **De-hum: דערקענען 50/60 Hz און הארמאָנישע, אָנווענדן שמאָלע נאָטשעס** — `good first issue`, `area:dsp`
   טעסט מיט סינטעטישן הום + ראַש; לאָזט דעם רעדע־באַנד אומבאַרירט (מעסט עס).

9. **CLAP־פּלאַגין־אײַנוויקלער (VST3 שפּעטער)** — `help wanted`, `area:plugin`
   פּריפֿט צוערשט די ליצענצן פֿון דעם פּלאַגין־פֿרײַמווערק און פֿון די VST3־בינדונגען; שרײַבט דעם אויספֿינד אין `docs/`.

10. **פֿאַרגלײַכט מיט `cathar` און באַשליסט: אָפּהענגען, צוזאַמענאַרבעטן אָדער בײַטראָגן אַפּסטרים** — `help wanted`, `docs`
   בענטשמאַרקט de-click און ספּעקטראַלע רעפּאַראַציע אויף די זעלבע סינטעטישע סיגנאַלן; שרײַבט `docs/ADR-001.md`.
