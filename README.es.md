# ECOGRAMA — Editor de espectrogramas y restauración de audio: seleccionar en el espectrograma, reparar, exportar.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Versión: 0.1.0-alpha.1 · Última actualización: 2026-11-22

🌐 https://ecograma.chiuta.ro

## Estado

Esqueleto inicial (pre-alfa): el workspace compila y las pruebas pasan en CI. Cada función prevista es una tarea abierta en `docs/issues/`.

## Alcance previsto

- STFT con ventana y salto configurables, mapas de color (viridis, magma, escala de grises) y lectura/escritura WAV (PCM 16/24 bits, flotante de 32 bits).
- Una vista de espectrograma en egui con zoom y desplazamiento.
- Selecciones rectangulares y de lazo que producen una máscara tiempo–frecuencia, atenuada con resíntesis overlap-add.
- Reparación espectral por interpolación de los fotogramas vecinos y eliminación del zumbido, que detecta 50/60 Hz y armónicos.
- Un envoltorio de plug-in CLAP (VST3 más adelante) y una decisión sobre la relación con `cathar`: depender, interoperar o contribuir aguas arriba.

Nada de esto está implementado todavía: cada punto es una tarea abierta en `docs/issues/`.

## Qué está implementado y relación con proyectos similares

- Implementado y probado en `crates/ecograma-core/src/stft.rs`: FFT radix-2, STFT y STFT inversa con solapamiento-suma, y `attenuate_rect`, que baja N dB un rectángulo tiempo–frecuencia (bordes duros, sin suavizado). Pruebas: FFT frente a la DFT ingenua, ida y vuelta sin selección (error < 1e-6), un tono de 1 kHz reducido al menos 40 dB mientras uno de 2 kHz cambia menos de 0,1 dB, y una selección limitada en el tiempo. `cargo run -p ecograma-cli -- demo-attenuate 40` muestra los niveles antes/después en una señal sintética. Verificado solo con señales sintéticas, no con grabaciones reales. Pendiente: E/S WAV, vista egui, selección con lazo, reparación, de-hum, plug-in.
- Mismo ámbito, tres proyectos. [Ecoul Spectral](https://github.com/chiuta/EcoulSpectral) es el editor de espectrogramas funcional en un solo archivo HTML (selección tiempo–frecuencia, eliminar/aislar, reducción de ruido, exportación WAV). ECOGRAMA y [ecou-spectral-rs](https://github.com/chiuta/ecou-spectral-rs) son dos comienzos nativos en Rust con ámbitos que se solapan (STFT, selección de regiones, reducción de ruido). Propuesta, aún sin decidir por el autor: ECOGRAMA es el núcleo DSP y el editor comunes; ecou-spectral-rs conserva solo lo específico (plug-ins como la reducción de ruido por sustracción espectral y la detección de voz, y el esquema de datos) y depende del núcleo de ECOGRAMA en lugar de escribir su propia STFT. Hasta entonces, evita el trabajo duplicado y revisa primero el otro repositorio.

## Compilar y probar

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Contribuir

Lee `CONTRIBUTING.md`, elige una tarea con la etiqueta `good first issue` en `docs/issues/` y abre un pull request. Ninguna contribución es demasiado pequeña: una fila de tabla, una prueba o una traducción cuentan.

## Implementación independiente

Escrita a partir de especificaciones públicas y manuales; no se ha copiado código fuente de terceros (véase `CLEANROOM.md`).

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Apoyo

Trade-free: sin rastreo ni publicidad. Si te resulta útil, puedes apoyar al autor: https://buymeacoffee.com/echo.of.the.strings
