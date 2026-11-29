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

## Cosa è implementato e relazione con progetti simili

- Implementato e testato in `crates/ecograma-core/src/stft.rs`: FFT radix-2, STFT e STFT inversa con overlap-add, e `attenuate_rect`, che abbassa di N dB un rettangolo tempo–frequenza (bordi netti, senza sfumatura). Test: FFT contro la DFT ingenua, andata e ritorno senza selezione (errore < 1e-6), un tono da 1 kHz abbassato di almeno 40 dB mentre un tono da 2 kHz cambia di meno di 0,1 dB, e una selezione limitata nel tempo. `cargo run -p ecograma-cli -- demo-attenuate 40` stampa i livelli prima/dopo su un segnale sintetico. Verificato solo su segnali sintetici, non su registrazioni reali. Ancora aperti: I/O WAV, vista egui, selezione a lazo, riparazione, de-hum, plug-in.
- Stesso ambito, tre progetti. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) è l’editor di spettrogrammi funzionante in un solo file HTML (selezione tempo–frequenza, rimozione/isolamento, riduzione del rumore, esportazione WAV). ECOGRAMA e [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) sono due inizi nativi in Rust con ambiti sovrapposti (STFT, selezione di regioni, riduzione del rumore). Proposta, non ancora decisa dall’autore: ECOGRAMA è il nucleo DSP e l’editor comuni; ecou-spectral-rs conserva solo ciò che gli è proprio (plug-in come la riduzione del rumore per sottrazione spettrale e il rilevamento della voce, più lo schema dei dati) e dipende dal nucleo ECOGRAMA invece di scrivere una propria STFT. Fino alla decisione, evita il lavoro doppio e controlla prima l’altro repository.

## Compilare e testare

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribuire

Leggi `CONTRIBUTING.md`, scegli un'attività con etichetta `good first issue` in `docs/issues/` e apri una pull request. Nessun contributo è troppo piccolo: una riga di tabella, un test o una traduzione contano.

## Implementazione indipendente

Scritta a partire da specifiche pubbliche e manuali; nessun codice sorgente di terzi è stato copiato (vedi `CLEANROOM.md`).

## Licenza

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Sostegno

Trade-free: niente tracciamento, niente pubblicità. Se ti è utile, puoi sostenere l'autore: https://buymeacoffee.com/echo.of.the.strings
