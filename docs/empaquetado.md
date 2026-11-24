# Empaquetado (Fase 8)

Estado: **el paquete de Linux se construye y está verificado**, y en Windows hay un
paquete portable verificado. Queda el MSIX, que no depende de mí: necesita el SDK de
Windows y un certificado de firma. Está explicado abajo.

## Lo que ya está

| Pieza | Para qué sirve |
|---|---|
| `packaging/flatpak/…yml` + `cargo-sources.json` | El paquete de Linux: **construido y verificado** |
| `scripts/paquete-windows.ps1` | El paquete portable de Windows, con su FFmpeg dentro |
| `packaging/…png` y `packaging/icons/` | El icono en los tamaños que piden AppStream y Flatpak |
| `packaging/…desktop` | La entrada del menú, con nombre y comentario en los tres idiomas, y asociación de `.srt` |
| `packaging/…metainfo.xml` | Los metadatos de AppStream: descripción, licencia y categorías |

Los tres últimos sirven igual para Flatpak, para un `.deb` y para un AppImage.

## El problema de fondo: FFmpeg

La aplicación **no enlaza FFmpeg, lo ejecuta**: llama a `ffmpeg` y `ffprobe` como
programas aparte, buscándolos junto al ejecutable y en el `PATH`.

Dentro de un Flatpak eso no funciona, y no por un descuido:

1. El `PATH` del sandbox no incluye los programas del sistema anfitrión, y no debe.
2. El runtime de freedesktop **sí** trae bibliotecas de FFmpeg, pero **no los
   programas**, y además omite los códecs con licencia GPL —justo los que graban la
   mayoría de los vídeos—.

La consecuencia es que un Flatpak que de verdad funcione tiene que **compilar
FFmpeg desde fuentes dentro del manifiesto**, con x264 y x265. Es lo que hacen los
proyectos que dependen de él, y no es un `apt install`: son módulos de construcción
con sus dependencias, y un tiempo de compilación que se mide en decenas de minutos.

### Las salidas, con su coste

| Opción | Coste | Dónde falla |
|---|---|---|
| **Empaquetar un FFmpeg estático en el manifiesto** | Manifiesto con una descarga; **cero código tocado** | Flathub no quiere binarios opacos, pero para un repositorio propio es perfectamente válido |
| **Compilar FFmpeg en el manifiesto** | Manifiesto largo y compilación de decenas de minutos | Nada, si sale; es lo que hacen los demás |
| **Enlazar FFmpeg en `ultra-media`** | Reescribir **leer y decodificar** contra libav, no solo leer (ver el apéndice) | Ata la aplicación a la versión del sistema, y en Windows obliga a vcpkg o a cambiar de cadena de herramientas |
| **No empaquetar** | Nada | La aplicación se queda sin forma de instalarse |

## Estado por plataforma

| | Linux | Windows |
|---|---|---|
| Icono, entrada de menú, metadatos | ✅ | — |
| Paquete | ✅ **Flatpak, construido y verificado** | ✅ **ZIP portable, construido y verificado** |
| Falta | — | MSIX, y no depende de mí (ver abajo) |

### Windows: por qué un ZIP y no un MSIX

Un MSIX es la forma oficial de distribuir en Windows, y no está descartado. Le faltan
dos cosas, y **ninguna la puedo resolver yo**:

1. **El SDK de Windows**, unos dos gigas, para `makeappx` y `signtool`. Comprobado en
   esta máquina: el directorio de los Kits existe, pero las herramientas no están.
2. **Un certificado de firma.** Un MSIX sin firmar no se puede instalar sin
   intervención manual, así que tampoco se puede verificar de extremo a extremo.

Lo que sí se puede, y está hecho: el paquete portable
(`scripts/paquete-windows.ps1`), con el ejecutable y **su propio FFmpeg al lado**, que
es justo donde la aplicación lo busca.

Verificado de la forma que importa: se lanza el ejecutable del paquete con un `PATH`
**sin ningún ffmpeg** y abre el medio igual, luego está usando el suyo. Esa es la
razón de ser del paquete.

### Lo que necesita el MSIX el día que se haga

Para no volver a investigarlo. Un MSIX de esta aplicación —escritorio con Windows App
SDK— necesita:

- `<Application ... uap10:TrustLevel="mediumIL" uap10:RuntimeBehavior="win32App">`.
- `<TargetDeviceFamily Name="Windows.Desktop" ...>`.
- La capacidad `runFullTrust`.
- Y una **dependencia del paquete del entorno de ejecución**: en esta máquina hay
  instaladas la 1.5 y la 1.6 (`Microsoft.WindowsAppRuntime.1.6`, 6000.519.329.0), que
  es la versión que habría que declarar.

## Apéndice: la API de `ffmpeg-next` 9.1, ya comprobada

Escrito para no repetir el trabajo. Son firmas leídas del código de la crate, no de
la documentación ni de memoria —la primera vez las escribí de memoria y no compiló—.

```rust
// Abrir un fichero. Acepta `&Path`, y es `P: AsRef<Path>`.
let context = ffmpeg_next::format::input(&path)?;

// Duración del contenedor, en microsegundos (AV_TIME_BASE). Puede ser 0 o
// negativa: significa que el contenedor no la declara, no que esté mal.
let micros: i64 = context.duration();

// Las pistas. `disposition()` existe en `Stream`, y es lo que marca una portada
// incrustada: sin mirarlo, un `.mp3` con carátula parece un vídeo.
for stream in context.streams() {
    let medio = stream.parameters().medium();   // media::Type::{Audio, Video, ...}
    let portada = stream.disposition()
        .contains(ffmpeg_next::format::stream::Disposition::ATTACHED_PIC);
}
```

Para el formato de audio, el camino es abrir el decodificador **solo para
preguntar**, sin decodificar nada:

```rust
let contexto = ffmpeg_next::codec::context::Context::from_parameters(parameters)?;
let decodificador = contexto.decoder().audio()?;
let ritmo = decodificador.rate();
let canales = decodificador.channels();
```

Dos cosas que **no** existen donde yo las busqué: `sample_rate()` y `channels()` no
están en `codec::Parameters` (están en el decodificador de audio), y hay dos
ficheros con nombre `stream`, uno en `format/` y otro en `format/context/`, con
cosas distintas dentro.

Y lo que de verdad cuesta: leer es solo la mitad. Para **reproducir** hay que
reimplementar la decodificación a PCM con `libavcodec` y `libswresample`, que es la
otra mitad de `ultra-media` y la que hoy tiene 16 pruebas pasando.

## Lo que se puede verificar dónde

- **Flatpak**: se construye en el flujo `Paquete`. Comprueba que construye, y además
  **instala el paquete y ejecuta su FFmpeg**, que es lo único que demuestra que la
  pieza problemática está dentro y funciona. Lo que no puede comprobar es que la
  ventana se abra: no hay servidor gráfico en el CI.
- **Windows portable**: se verifica entero aquí, **ejecutándolo**. Es lo que se hizo.
- **MSIX**: sin certificado no hay forma de instalarlo, así que no hay forma de
  verificarlo. Es el motivo de que no esté hecho.

## Lo que queda

- **El MSIX**, que espera al SDK y a un certificado (arriba, con lo que necesita).
- **Cambiar `--locked` por fuentes fijadas en el propio manifiesto**, si algún día se
  quiere publicar en Flathub. Hoy las dependencias están empaquetadas y la
  construcción es reproducible, pero el `Cargo.lock` podría cambiar sin que el
  manifiesto se entere.