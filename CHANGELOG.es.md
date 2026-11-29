# Registro de cambios

[English](CHANGELOG.md) · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · **Español** · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Formato: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Sin publicar]

### Cambiado
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY y CLEANROOM son ahora documentos completos, en un solo idioma, en los ocho idiomas (antes eran bilingües inglés/rumano).
- README en inglés, rumano, francés, italiano, español, portugués, alemán y húngaro: nueva sección «Alcance previsto» (derivada de `docs/issues/`) y fechas ISO.

### Añadido
- `ecograma_core::stft`: FFT radix-2, STFT/STFT inversa con solapamiento-suma y `attenuate_rect` (rectángulo tiempo–frecuencia bajado N dB); `ecograma demo-attenuate DB` muestra los niveles antes/después en una señal sintética; 6 pruebas nuevas. README: relación con Ecoul Spectral y ecou-spectral-rs (propuesta, aún sin decidir por el autor).
- Esqueleto del workspace (0.1.0-alpha.1): `ecograma-core` con un módulo inicial probado, `ecograma-cli`, CI, documentos para colaboradores y las diez primeras tareas (`docs/issues/`).
