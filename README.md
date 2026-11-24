# Ultra Creative Suite RS

Port a **Rust** de [Ultra Creative Suite](https://github.com/demirajvazi10-max/Ultra-Creative-suite),
el conjunto de aplicaciones creativas accesibles de Demir Ajvazi, diseñadas para
usarse completamente con el teclado y con lector de pantalla.

La aplicación piloto es **Ultra Captions** (editor de subtítulos). Los crates
compartidos que se construyan aquí son la base para portar después las otras
siete aplicaciones.

## Estado

**Fases 0 a 6 terminadas.** El workspace compila en Windows y en Linux, el núcleo
de subtítulos tiene pruebas de paridad contra la obra original, la aplicación
habla inglés, serbio latino y español, lee un medio con FFmpeg, sabe hablar con
proveedores de IA configurables por dirección, clave y modelo, pregunta al
sistema si hay un lector de pantalla, y **abre ventana en las dos plataformas**
con controles nativos: WinUI 3 en Windows y GTK4 en Linux. Lo siguiente es la
Fase 7, la prueba de paridad con lectores de pantalla de verdad.

| Fase | Contenido | Estado |
|---|---|---|
| 0 | Workspace, licencia, CI en Windows y Linux | Terminada |
| 1 | `ultra-core`: modelo y formato SRT | Terminada |
| 2 | `ultra-i18n`: Fluent + ICU4X (`en-US`, `sr-Latn`, `es`) | Terminada |
| 3 | `ultra-media`: duración, decodificación y búsqueda con FFmpeg | Terminada |
| 4 | `ultra-ai`: proveedores configurables por BaseUrl + clave + modelo | Terminada |
| 5 | `ultra-a11y`: anuncios, detección de lector y temas | Terminada |
| 6a | `ultra-ui-win`: ventana, lista, atajos y nombres accesibles | Terminada |
| 6b | `ultra-ui-gtk`: la misma aplicación en Linux | Terminada |
| 7 | QA de paridad y prueba con lectores de pantalla | **En curso** |
| 8 | Empaquetado (MSIX / Flatpak) | Pendiente |

### Decisión tomada: de dónde sale Reactor

La versión publicada de `windows-reactor` (0.100) **no** expone las
notificaciones ni las regiones vivas de UI Automation, que son la vía para
anunciar sin mover el foco. Se descartó apoyarse en un reempaquetado de terceros
y se toma la crate del **repositorio oficial**, **fijada a una revisión
concreta**:

```
windows-reactor = { git = "https://github.com/microsoft/windows-rs", rev = "c614bab..." }
```

Fijarla y no seguir `master` es deliberado: una compilación de hoy se reproduce
mañana, y actualizar es un acto con su commit, no algo que ocurre porque el
repositorio se movió. La revisión fijada trae `automation_name`,
`automation_help_text`, `automation_full_description`, `automation_live_setting`
y `ElementRef::request_notification`, que es más de lo que había en la 0.100.

### Configurar un proveedor de IA

Todavía **no hay pantalla de ajustes**, así que hoy se configura editando un
fichero. Es el paso siguiente, y mientras tanto queda documentado aquí para que la
función se pueda usar.

El fichero es `%LOCALAPPDATA%\UltraCaptions\providers.json` en Windows y
`$XDG_CONFIG_HOME/UltraCaptions/providers.json` en Linux:

```json
{
  "kind": "open-ai-compatible",
  "base_url": "https://api.groq.com/openai/v1",
  "transcription_model": "whisper-large-v3",
  "chat_model": "llama-3.1-70b",
  "account": "groq",
  "timeout_seconds": 600
}
```

Los valores de `kind` son `open-ai-compatible`, `anthropic` y `local-whisper`. La
dirección base es lo que distingue a cada servicio: la de Groq, la de Mistral, la
de Token Harbor o la de una instalación propia. **Sin fichero se usa Whisper
local**, que es el estado de la primera vez y no pide nada.

La **clave no va en ese fichero**, ni cifrada: se guarda en el almacén de
credenciales del sistema, bajo el nombre de la cuenta (`account`). Así, copiar la
carpeta de configuración no se lleva las claves. Añadir la clave desde la línea de
órdenes todavía no está implementado; es parte de la pantalla de ajustes.

### La prueba que necesita una persona

El guion está en [`docs/prueba-manual-accesibilidad.md`](docs/prueba-manual-accesibilidad.md):
qué abrir, qué pulsar, qué debería oírse y dónde anotar lo que se oyó. Son quince
minutos por plataforma y es lo único que cierra la accesibilidad: un agente puede
comprobar que los nombres son correctos y que la política hace lo que dice, pero
no puede oír un lector de pantalla.

### Anuncios: qué está conectado y qué está comprobado

Las dos interfaces llevan la misma política de anuncios, pero **no están en el
mismo punto**, y conviene no confundirlos:

* **Linux (GTK)**: GTK expone `announce`, el anuncio por AT-SPI, así que la
  entrega está **conectada de verdad**. Está compilado y sin avisos en el flujo
  de integración continua; oírlo con Orca es la prueba manual que queda.
* **Windows (WinUI)**: la línea de estado está declarada como región viva
  educada. Al intentar comprobarlo con UI Automation, la consulta de esa
  propiedad devuelve «propiedad no admitida» en *todos* los elementos, así que
  esa vía no sirve para verificarlo. Queda como «declarado y compilado».

En los dos casos la comprobación definitiva es con un lector delante —NVDA y JAWS
en Windows, Orca en Linux—, y esa es la prueba manual prevista para la Fase 7.

Un detalle de GTK que costo un ciclo de integración continua y conviene recordar:
gtk-rs esconde las APIs de accesibilidad detrás de características de versión,
porque solo existen desde cierta versión de GTK. `update_property` necesita la
4.10 y `announce` la 4.14, así que el crate activa `v4_14`. Sin eso, los métodos
sencillamente no existen.

También queda pendiente, dentro de su fase, la salida de audio
(`cpal`/`rodio`), que es lo único que le falta a `ultra-media`.

## Lo que falta para la paridad

Lo que ya está portado y lo que queda —con lo que se averiguó de cómo hacerlo, para no
volver a investigarlo— está en
[`docs/paridad-con-el-original.md`](docs/paridad-con-el-original.md).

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
cargo run -p ultra-captions -- probe entrevista.mp4
cargo run -p ultra-captions -- providers
cargo run -p ultra-captions -- a11y
cargo run -p ultra-captions -- lang list
cargo run -p ultra-captions -- lang show es
```

Las pruebas que necesitan FFmpeg se omiten si no está instalado. Para exigir que
se ejecuten, y que una omisión cuente como fallo, se pone `ULTRA_REQUIRE_FFMPEG=1`;
es lo que hace la integración continua.

## Decisiones de diseño

- **Formato de salida SRT**: se escribe siempre con final de línea `CRLF`, que
  es lo que produce la aplicación original en Windows y lo que espera el
  formato SubRip. Así la salida es idéntica byte a byte en las dos plataformas.
  La lectura acepta `LF` y `CRLF`, y descarta el BOM inicial.
- **FFmpeg**: la decodificación se aísla detrás de un trait propio de
  `ultra-media`, de modo que la implementación pueda cambiar sin tocar la
  aplicación. FFmpeg se usa en su compilación LGPL.

  El proceso se conduce con `std::process::Command` en lugar de con el iterador
  de `ffmpeg-sidecar`, por dos motivos concretos: ese iterador toma prestado el
  proceso hijo y no se puede guardar junto a él, y hace falta **poseer** el
  proceso para poder terminarlo, que es exactamente lo que significa detener la
  reproducción.

  Se desactiva la característica `download_ffmpeg` de la crate, que viene
  activada por defecto: arrastra `ureq` y con él `ring`, que compila C y exige
  un compilador en cada plataforma. La descarga automática del binario, que la
  aplicación original sí tiene, se hará con el mismo cliente HTTP que use la
  capa de proveedores, para no llevar dos pilas de red distintas.
- **i18n**: los mensajes viven en ficheros Fluent (`.ftl`) con identificadores
  reales, no con el texto en inglés como clave. Assumimos divergencia con la
  localización en JSON que la obra original está preparando.
- **Proveedores de IA**: un trait propio con dos operaciones —transcribir y
  conversar— y tres implementaciones. Un solo cliente «compatible con OpenAI»
  cubre OpenAI, Groq, Mistral, Token Harbor y cualquier servicio propio, porque
  lo único que cambia es la dirección, la clave y el modelo, que es justo lo que
  se configura. Anthropic va aparte: no comparte ni el formato de los mensajes
  ni las cabeceras, y no ofrece transcripción de audio.

  Las claves **no** se guardan en ningún fichero de configuración: van al almacén
  de credenciales del sistema, el Administrador de credenciales en Windows y el
  servicio de secretos del escritorio en Linux.
- **TLS del sistema**: se usa `native-tls` en lugar de `rustls` por dos motivos.
  Aprovecha el almacén de certificados del propio sistema, que es lo que
  necesita quien trabaja detrás de un proxy corporativo o con una autoridad de
  certificación propia, justo el caso de un servicio autoalojado; y en Windows no
  compila nada de C, mientras que el proveedor criptográfico de `rustls` sí lo
  hace. El precio es que en Linux hace falta OpenSSL, que ya está en el sistema.
- **Anuncios que no ahogan**: la posición de reproducción cambia cinco veces por
  segundo, así que anunciar cada cambio haría que el lector no terminara una
  frase. `ultra-a11y` separa los anuncios *educados*, de los que solo se conserva
  el último, de los *urgentes*, que se acumulan en orden porque interrumpir es
  justo lo que se les pide. Tampoco repite un mensaje idéntico al anterior: un
  estado que no cambia no tiene nada que contar. La entrega al lector la hace la
  interfaz, que es quien posee el árbol de accesibilidad de la ventana.
- **Interfaz**: `native-windows-gui` queda descartado por no tener
  mantenimiento; se usa `windows-reactor` sobre controles nativos WinUI 3.

## Licencia y créditos

GPL-3.0, igual que la obra original, de la que este proyecto es una obra
derivada. Véase [LICENSE](LICENSE) y [NOTICE](NOTICE).

El diseño de producto, la arquitectura de accesibilidad y los textos de la
interfaz son obra de **Demir Ajvazi**.
