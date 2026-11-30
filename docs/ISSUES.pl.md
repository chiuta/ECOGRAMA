# ECOGRAMA — pierwsze dziesięć zadań

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · **Polski** · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Utwórz je na GitHubie poleceniem `scripts/create-issues.sh OWNER/REPO`. Aby zająć zadanie, skomentuj zgłoszenie.

1. **STFT z konfigurowalnym oknem i krokiem; test względem `dft_magnitude`** — `good first issue`, `area:dsp`
   Użyj `rustfft` za flagą funkcji; naiwna DFT pozostaje wyrocznią. Maksymalna różnica na prążek < 1e-3.

2. **Mapy kolorów jako dane: viridis, magma, skala szarości** — `good first issue`, `data`, `area:gui`
   256-elementowe tabele w `data/*.csv`, typ `ColorMap` oraz test, że każda tabela jest monotoniczna pod względem luminancji.

3. **Odczyt i zapis WAV (PCM 16/24-bitowy i 32-bitowy float)** — `good first issue`, `area:io`
   Zaimplementuj lub wybierz crate o licencji permisywnej; testy w obie strony; odrzucaj nieprawidłowe nagłówki bez paniki.

4. **Widok spektrogramu w egui: rysowanie, powiększanie i przesuwanie** — `help wanted`, `area:gui`
   Opcja skali logarytmicznej częstotliwości; obsługa 10-minutowych plików przez kafelkowanie. Zrzut ekranu w PR.

5. **Zaznaczenia: prostokąt i lasso tworzą maskę czas–częstotliwość** — `help wanted`, `area:gui`
   Maska to rzadka struktura z miękkimi krawędziami; przetestuj jednostkowo sumę/różnicę masek.

6. **Tłumienie zaznaczenia resyntezą z nakładaniem (overlap-add)** — `help wanted`, `area:dsp`
   Test w obie strony: brak zaznaczenia = bit w bit z dokładnością 1e-6; zaznaczenie usuwa syntetyczny ton o ≥ 40 dB.

7. **Naprawa widmowa: wypełnianie zaznaczenia przez interpolację sąsiednich ramek** — `help wanted`, `area:dsp`
   Najpierw trzaski i krótkie ubytki. Test na sinusoidzie z trzaskiem; podaj SNR przed/po.

8. **De-hum: wykrywanie 50/60 Hz i harmonicznych, wąskie filtry wycinające** — `good first issue`, `area:dsp`
   Test na syntetycznym buczeniu z szumem; pasmo mowy ma pozostać nienaruszone (zmierz to).

9. **Nakładka na wtyczkę CLAP (VST3 później)** — `help wanted`, `area:plugin`
   Najpierw sprawdź licencje frameworka wtyczek i powiązań VST3; wynik zapisz w `docs/`.

10. **Porównaj z `cathar` i zdecyduj: zależeć, współdziałać czy wnosić wkład do źródła** — `help wanted`, `docs`
   Porównaj de-click i naprawę widmową na tych samych sygnałach syntetycznych; napisz `docs/ADR-001.md`.
