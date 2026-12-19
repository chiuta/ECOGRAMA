# ECOGRAMA — Editor di spettrogrammi e restauro audio: selezioni sullo spettrogramma, ripari, esporti.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versione: 0.1.0-alpha.1 · Ultimo aggiornamento: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Stato

Scheletro iniziale (pre-alfa): il workspace compila e i test passano in CI. Ogni funzione prevista è un'attività aperta in `docs/issues/`.

## Ambito previsto

- STFT con finestra e passo configurabili, mappe di colore (viridis, magma, scala di grigi) e lettura/scrittura WAV (PCM 16/24 bit, float 32 bit).
- Una vista spettrogramma in egui con zoom e scorrimento.
- Selezioni rettangolari e a lazo che producono una maschera tempo–frequenza, attenuata con risintesi overlap-add.
- Riparazione spettrale per interpolazione dei frame vicini e rimozione del ronzio, che rileva 50/60 Hz e le armoniche.
- Un wrapper plug-in CLAP (VST3 più avanti) e una decisione sul rapporto con `cathar`: dipendere, interoperare o contribuire a monte.

Nulla di tutto ciò è ancora implementato: ogni voce è un compito aperto in `docs/issues/`.

## Compilare e testare

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribuire

Leggi `CONTRIBUTING.md`, scegli un'attività con etichetta `good first issue` in `docs/issues/` e apri una pull request. Nessun contributo è troppo piccolo: una riga di tabella, un test o una traduzione contano.

## Implementazione indipendente

Scritta a partire da specifiche pubbliche e manuali; nessun codice sorgente di terzi è stato copiato (vedi `CLEANROOM.md`).

<!-- fff:quality:start -->
## Qualità e sicurezza

**Lighthouse** (2026-12-18; v12.8.2; emulazione mobile, server locale senza compressione): prestazioni 95 · accessibilità 100 · best practice 100 · SEO 92.

I punteggi sono stati misurati su un server locale senza compressione; su altri host i risultati possono variare.

**Pagina di qualità in tempo reale:** aggiungere `?calitate` all'indirizzo della pagina (oppure `#calitate` dopo di esso) per vedere i cerchi dei punteggi, i controlli di prestazioni misurati nel proprio browser e i controlli di sicurezza (HTTPS, Content-Security-Policy, cookie, host di terze parti e altro).

- **Content-Security-Policy:** la pagina dichiara una politica rigorosa per gli script, che non consente né `unsafe-inline` né `unsafe-eval`.
- **Nessuna connessione esterna dichiarata:** la pagina non dichiara alcun host in uscita (egress: none).
- **Segnalazione delle vulnerabilità:** vedere `SECURITY.md`.
- **Aggiornamenti delle dipendenze:** Dependabot è attivo (`.github/dependabot.yml`).

I dettagli degli ultimi controlli (formattazione, linting, test, audit delle dipendenze) si trovano nel README principale.
<!-- fff:quality:end -->

## Licenza

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Sostegno

Trade-free: niente tracciamento, niente pubblicità. Se ti è utile, puoi sostenere l'autore: https://buymeacoffee.com/echo.of.the.strings
