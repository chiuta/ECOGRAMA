# ECOGRAMA — Editor de spectrogramă și restaurare audio: selectezi pe spectrogramă, repari, exporți.

[English](README.md) · **Română** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versiune: 0.1.0-alpha.2 · Ultima actualizare: 2026-12-26

🌐 https://ecograma.chiuta.ro

## Stare

Schelet timpuriu (pre-alfa): workspace-ul se compilează, iar testele trec în CI. Fiecare funcție planificată este o sarcină deschisă în `docs/issues/`.

## Domeniu planificat

- STFT cu fereastră și pas configurabile, hărți de culori (viridis, magma, tonuri de gri) și citire/scriere WAV (PCM 16/24 biți, float 32 biți).
- O vizualizare a spectrogramei în egui, cu zoom și derulare.
- Selecții dreptunghiulare și cu lasou care produc o mască timp–frecvență, atenuată prin resinteză overlap-add.
- Reparare spectrală prin interpolarea cadrelor învecinate și eliminarea zumzetului, care detectează 50/60 Hz și armonicele.
- Un înveliș de plugin CLAP (VST3 mai târziu) și o decizie despre relația cu `cathar`: dependență, interoperare sau contribuție în amonte.

Nimic din asta nu este implementat încă: fiecare punct este o sarcină deschisă în `docs/issues/`.

## Compilare și testare

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Verificarea unei versiuni noi

```bash
cargo run -p ecograma-cli -- check-update
```

Este singura comandă care folosește rețeaua și doar când o scrii tu: întreabă `api.github.com` dacă există o versiune mai nouă (GitHub îți vede adresa IP), afișează răspunsul și nu descarcă și nu instalează nimic. Are nevoie de `curl`.

## Contribuie

Citește `CONTRIBUTING.md`, alege o sarcină etichetată `good first issue` din `docs/issues/` și deschide un pull request. Nicio contribuție nu e prea mică: un rând de tabel, un test sau o traducere contează.

## Implementare independentă

Scrisă pornind de la specificații publice și manuale; nu s-a copiat cod sursă de la terți (vezi `CLEANROOM.md`).

<!-- fff:quality:start -->
## Calitate și securitate

**Lighthouse** (2026-12-18; v12.8.2; emulare mobilă, server local fără compresie): performanță 95 · accesibilitate 100 · bune practici 100 · SEO 92.

Scorurile au fost măsurate pe un server local fără compresie; pe alte servere rezultatele pot diferi.

**Pagina de calitate în direct:** adăugați `?calitate` la adresa paginii (sau `#calitate` după ea) pentru a vedea cercurile scorurilor, verificările de performanță măsurate în propriul browser și verificările de securitate (HTTPS, Content-Security-Policy, cookie-uri, gazde ale terților și altele).

- **Content-Security-Policy:** pagina declară o politică strictă pentru scripturi, care nu permite nici `unsafe-inline`, nici `unsafe-eval`.
- **Nicio conexiune externă declarată:** pagina nu declară nicio gazdă către care să se conecteze (egress: none).
- **Raportarea vulnerabilităților:** vezi `SECURITY.md`.
- **Actualizări ale dependențelor:** Dependabot este activat (`.github/dependabot.yml`).

Detaliile ultimelor verificări (formatare, linting, teste, audit al dependențelor) se găsesc în README-ul principal.
<!-- fff:quality:end -->

## Licență

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Sprijin

Trade-free: fără urmărire, fără reclame. Dacă ți-e de folos, poți sprijini autorul: https://buymeacoffee.com/echo.of.the.strings
