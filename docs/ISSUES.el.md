# ECOGRAMA — οι πρώτες δέκα εργασίες

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · **Ελληνικά** · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Δημιουργήστε τες στο GitHub με `scripts/create-issues.sh OWNER/REPO`. Σχολιάστε σε ένα issue για να το διεκδικήσετε.

1. **STFT με ρυθμιζόμενο παράθυρο και βήμα (hop)· δοκιμή απέναντι στο `dft_magnitude`** — `good first issue`, `area:dsp`
   Χρησιμοποιήστε το `rustfft` πίσω από ένα feature· ο απλοϊκός DFT παραμένει ως μέτρο αναφοράς (oracle). Μέγιστη διαφορά ανά bin < 1e-3.

2. **Χάρτες χρωμάτων ως δεδομένα: viridis, magma, κλίμακα του γκρι** — `good first issue`, `data`, `area:gui`
   Πίνακες 256 εγγραφών στο `data/*.csv`, ένας τύπος `ColorMap` και μια δοκιμή ότι κάθε πίνακας είναι μονότονος ως προς τη φωτεινότητα.

3. **Ανάγνωση και εγγραφή WAV (PCM 16/24 bit και float 32 bit)** — `good first issue`, `area:io`
   Υλοποιήστε ή επιλέξτε ένα crate με ελεύθερη άδεια· δοκιμές μετατροπής εκεί και πίσω· απορρίψτε κακοσχηματισμένες κεφαλίδες χωρίς panic.

4. **Προβολή φασματογραφήματος σε egui: απόδοση, ζουμ και μετακίνηση** — `help wanted`, `area:gui`
   Επιλογή λογαριθμικής συχνότητας· χειριστείτε αρχεία 10 λεπτών με πλακίδια (tiling). Στιγμιότυπο οθόνης στο PR.

5. **Επιλογές: ορθογώνιο και lasso παράγουν μάσκα χρόνου–συχνότητας** — `help wanted`, `area:gui`
   Η μάσκα είναι αραιή δομή με μαλακές άκρες· δοκιμές μονάδας για ένωση/διαφορά μασκών.

6. **Εξασθένιση της επιλογής με επανασύνθεση overlap-add** — `help wanted`, `area:dsp`
   Δοκιμή μετατροπής εκεί και πίσω: καμία επιλογή = ακριβώς ίδια bit εντός 1e-6· η επιλογή αφαιρεί συνθετικό τόνο κατά ≥ 40 dB.

7. **Φασματική επιδιόρθωση: συμπλήρωση επιλογής με παρεμβολή των γύρω πλαισίων** — `help wanted`, `area:dsp`
   Πρώτα κλικ και σύντομες διακοπές. Δοκιμή με ημίτονο + κλικ· αναφέρετε SNR πριν/μετά.

8. **De-hum: ανίχνευση 50/60 Hz και αρμονικών, εφαρμογή στενών notch** — `good first issue`, `area:dsp`
   Δοκιμή με συνθετικό βόμβο + θόρυβο· αφήστε άθικτη τη ζώνη ομιλίας (μετρήστε το).

9. **Περιτύλιγμα plug-in CLAP (VST3 αργότερα)** — `help wanted`, `area:plugin`
   Ελέγξτε πρώτα τις άδειες του πλαισίου plug-in και των δεσμεύσεων (bindings) VST3· γράψτε το εύρημα στο `docs/`.

10. **Σύγκριση με το `cathar` και απόφαση: εξάρτηση, διαλειτουργικότητα ή συνεισφορά upstream** — `help wanted`, `docs`
   Μετρήστε σε benchmark το de-click και τη φασματική επιδιόρθωση στα ίδια συνθετικά σήματα· γράψτε το `docs/ADR-001.md`.
