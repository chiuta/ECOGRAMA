# ECOGRAMA — Editor de espectrogramas e restauração de áudio: selecionar no espectrograma, reparar, exportar.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · **Português** · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versão: 0.1.0-alpha.1 · Última atualização: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Estado

Esqueleto inicial (pré-alfa): o workspace compila e os testes passam no CI. Cada funcionalidade prevista é uma tarefa aberta em `docs/issues/`.

## Âmbito previsto

- STFT com janela e salto configuráveis, mapas de cor (viridis, magma, escala de cinzentos) e leitura/escrita WAV (PCM 16/24 bits, vírgula flutuante de 32 bits).
- Uma vista de espectrograma em egui com zoom e deslocamento.
- Seleções retangulares e de laço que produzem uma máscara tempo–frequência, atenuada com ressíntese overlap-add.
- Reparação espectral por interpolação dos quadros vizinhos e remoção do zumbido, que deteta 50/60 Hz e harmónicos.
- Um invólucro de plug-in CLAP (VST3 mais tarde) e uma decisão sobre a relação com `cathar`: depender, interoperar ou contribuir a montante.

Nada disto está ainda implementado: cada ponto é uma tarefa aberta em `docs/issues/`.

## O que está implementado e relação com projetos semelhantes

- Implementado e testado em `crates/ecograma-core/src/stft.rs`: FFT radix-2, STFT e STFT inversa com sobreposição-soma, e `attenuate_rect`, que baixa N dB um retângulo tempo–frequência (bordas duras, sem suavização). Testes: FFT face à DFT ingénua, ida e volta sem seleção (erro < 1e-6), um tom de 1 kHz reduzido em pelo menos 40 dB enquanto um tom de 2 kHz varia menos de 0,1 dB, e uma seleção limitada no tempo. `cargo run -p ecograma-cli -- demo-attenuate 40` mostra os níveis antes/depois num sinal sintético. Verificado apenas com sinais sintéticos, não com gravações reais. Em aberto: E/S WAV, vista egui, seleção por laço, reparação, de-hum, plug-in.
- Mesmo âmbito, três projetos. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) é o editor de espectrogramas funcional num único ficheiro HTML (seleção tempo–frequência, remover/isolar, redução de ruído, exportação WAV). ECOGRAMA e [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) são dois começos nativos em Rust com âmbitos que se sobrepõem (STFT, seleção de regiões, redução de ruído). Proposta, ainda não decidida pelo autor: ECOGRAMA é o núcleo DSP e o editor comuns; ecou-spectral-rs fica apenas com o que lhe é específico (plug-ins como a redução de ruído por subtração espectral e a deteção de voz, e o esquema de dados) e depende do núcleo ECOGRAMA em vez de escrever a sua própria STFT. Até lá, evite trabalho duplicado e consulte primeiro o outro repositório.

## Compilar e testar

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribuir

Leia `CONTRIBUTING.md`, escolha uma tarefa com a etiqueta `good first issue` em `docs/issues/` e abra um pull request. Nenhuma contribuição é demasiado pequena: uma linha de tabela, um teste ou uma tradução contam.

## Implementação independente

Escrita a partir de especificações públicas e manuais; não foi copiado código-fonte de terceiros (ver `CLEANROOM.md`).

## Licença

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Apoio

Trade-free: sem rastreamento nem publicidade. Se lhe for útil, pode apoiar o autor: https://buymeacoffee.com/echo.of.the.strings
