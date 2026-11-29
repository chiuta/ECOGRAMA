# Registo de alterações

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · **Português** · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Formato: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Não lançado]

### Alterado
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY e CLEANROOM são agora documentos completos, numa só língua, nas oito línguas (antes eram bilingues inglês/romeno).
- README em inglês, romeno, francês, italiano, espanhol, português, alemão e húngaro: nova secção «Âmbito previsto» (derivada de `docs/issues/`) e datas ISO.

### Adicionado
- `ecograma_core::stft`: FFT radix-2, STFT/STFT inversa com sobreposição-soma e `attenuate_rect` (retângulo tempo–frequência baixado N dB); `ecograma demo-attenuate DB` mostra os níveis antes/depois num sinal sintético; 6 testes novos. README: relação com Ecoul Spectral e ecou-spectral-rs (proposta, ainda não decidida pelo autor).
- Esqueleto do workspace (0.1.0-alpha.1): `ecograma-core` com um módulo inicial testado, `ecograma-cli`, CI, documentos para colaboradores e as dez primeiras tarefas (`docs/issues/`).
