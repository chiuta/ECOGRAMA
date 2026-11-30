# ECOGRAMA — prvních deset úkolů

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · **Čeština** · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvořte je na GitHubu pomocí `scripts/create-issues.sh OWNER/REPO`. Úkol si přivlastníte komentářem u příslušného issue.

1. **STFT s konfigurovatelným oknem a krokem; test proti `dft_magnitude`** — `good first issue`, `area:dsp`
   Použijte `rustfft` za feature; naivní DFT zůstává jako věštec (oracle). Maximální rozdíl na pásmo < 1e-3.

2. **Barevné mapy jako data: viridis, magma, odstíny šedi** — `good first issue`, `data`, `area:gui`
   256položkové tabulky v `data/*.csv`, typ `ColorMap` a test, že každá tabulka je monotónní ve svítivosti.

3. **Čtení a zápis WAV (16/24bitové PCM a 32bitový float)** — `good first issue`, `area:io`
   Implementujte nebo vyberte crate s permisivní licencí; testy zpětného převodu; poškozené hlavičky odmítněte bez paniky.

4. **Zobrazení spektrogramu v egui: vykreslení, zoom a posun** — `help wanted`, `area:gui`
   Volba logaritmické frekvence; soubory dlouhé 10 minut zpracujte po dlaždicích. Snímek obrazovky do PR.

5. **Výběry: obdélník a laso vytvoří časově-frekvenční masku** — `help wanted`, `area:gui`
   Maska je řídká struktura s měkkými okraji; jednotkově otestujte sjednocení/rozdíl masek.

6. **Zeslabení výběru resyntézou metodou overlap-add** — `help wanted`, `area:dsp`
   Test zpětného převodu: bez výběru = bitově přesné v rámci 1e-6; výběr odstraní syntetický tón alespoň o 40 dB.

7. **Spektrální oprava: vyplnění výběru interpolací okolních snímků** — `help wanted`, `area:dsp`
   Nejdřív lupance a krátké výpadky. Test se sinusovkou + lupnutím; uveďte SNR před/po.

8. **De-hum: detekce 50/60 Hz a harmonických, aplikace úzkých notch filtrů** — `good first issue`, `area:dsp`
   Test se syntetickým brumem + šumem; pásmo řeči nechte nedotčené (změřte to).

9. **Obal pro plug-in CLAP (VST3 později)** — `help wanted`, `area:plugin`
   Nejdřív zkontrolujte licence frameworku pro plug-iny a vazeb VST3; zjištění zapište do `docs/`.

10. **Porovnat s `cathar` a rozhodnout: závislost, interoperabilita, nebo příspěvek do upstreamu** — `help wanted`, `docs`
   Změřte odstraňování lupanců a spektrální opravu na stejných syntetických signálech; napište `docs/ADR-001.md`.
