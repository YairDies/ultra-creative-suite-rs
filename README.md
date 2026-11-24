# Ultra Creative Suite RS

Port a **Rust** de [Ultra Creative Suite](https://github.com/demirajvazi10-max/Ultra-Creative-suite),
el conjunto de aplicaciones creativas accesibles de Demir Ajvazi, diseñadas para
usarse completamente con el teclado y con lector de pantalla.

La aplicación piloto es **Ultra Captions** (editor de subtítulos). Los crates
compartidos que se construyan aquí son la base para portar después las otras
siete aplicaciones.

## Estado

**Fases 0, 1 y 2 terminadas**: el workspace compila en Windows y en Linux, el
núcleo de subtítulos tiene pruebas de paridad contra la obra original, y la
aplicación habla inglés, serbio latino y español. Lo siguiente es la Fase 3
(`ultra-media`).

| Fase | Contenido | Estado |
|---|---|---|
| 0 | Workspace, licencia, CI en Windows y Linux | Terminada |
| 1 | `ultra-core`: modelo y formato SRT | Terminada |
| 2 | `ultra-i18n`: Fluent + ICU4X (`en-US`, `sr-Latn`, `es`) | Terminada |
| 3 | `ultra-media`: FFmpeg, reproducción, posición y seek | Siguiente |
| 4 | `ultra-ai`: proveedores configurables por BaseUrl + clave + modelo | Pendiente |
| 5 | `ultra-a11y`: UIA en Windows, AT-SPI en Linux | Pendiente |
| 6 | `ultra-ui-win` (windows-reactor) y `ultra-ui-gtk` (gtk4-rs) | Pendiente |
| 7 | QA de paridad con la aplicación original | Pendiente |
| 8 | Empaquetado (MSIX / Flatpak) | Pendiente |

Los crates de las fases 3 a 6 ya existen con su documentación y su frontera
escrita, pero todavía sin código: fijan la forma del workspace y hacen que la
compilación cruzada se verifique desde el primer commit.

## Estructura

```
crates/
  ultra-core/     modelo de dominio y formato .srt   (Rust puro, sin UI)
  ultra-media/    decodificación y reproducción      (FFmpeg + cpal/rodio)
  ultra-ai/       proveedores de transcripción y chat
  ultra-i18n/     Fluent + ICU4X
  ultra-a11y/     anuncios, nombres y foco           (UIA / AT-SPI)
  ultra-ui-win/   interfaz Windows                   (windows-reactor)
  ultra-ui-gtk/   interfaz Linux                     (gtk4-rs)
apps/
  ultra-captions/ el binario
```

La regla de dependencias es estricta: `ultra-core` no sabe nada de interfaz ni
de idiomas. La interfaz no contiene lógica de edición. Así las dos interfaces
comparten exactamente el mismo comportamiento.

## Compilar y probar

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

El binario incluye un arnés de línea de comandos para verificar paridad mientras
la interfaz todavía no existe:

```sh
cargo run -p ultra-captions -- srt roundtrip entrada.srt salida.srt
cargo run -p ultra-captions -- lang list
cargo run -p ultra-captions -- lang show es
```

## Decisiones de diseño

- **Formato de salida SRT**: se escribe siempre con final de línea `CRLF`, que
  es lo que produce la aplicación original en Windows y lo que espera el
  formato SubRip. Así la salida es idéntica byte a byte en las dos plataformas.
  La lectura acepta `LF` y `CRLF`, y descarta el BOM inicial.
- **FFmpeg**: la decodificación se aísla detrás de un trait propio de
  `ultra-media`, de modo que la implementación pueda cambiar sin tocar la
  aplicación. FFmpeg se usa en su compilación LGPL.
- **i18n**: los mensajes viven en ficheros Fluent (`.ftl`) con identificadores
  reales, no con el texto en inglés como clave. Assumimos divergencia con la
  localización en JSON que la obra original está preparando.
- **Interfaz**: `native-windows-gui` queda descartado por no tener
  mantenimiento; se usa `windows-reactor` sobre controles nativos WinUI 3.

## Licencia y créditos

GPL-3.0, igual que la obra original, de la que este proyecto es una obra
derivada. Véase [LICENSE](LICENSE) y [NOTICE](NOTICE).

El diseño de producto, la arquitectura de accesibilidad y los textos de la
interfaz son obra de **Demir Ajvazi**.
