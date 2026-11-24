# Empaquetado (Fase 8)

Estado: **empezada**. Están el icono y el fichero de escritorio, que hacen falta en
cualquier formato. El manifiesto de Flatpak **no está**, y el motivo está explicado
abajo: hay una decisión que tomar antes.

---

## Lo que ya está

| Pieza | Para qué sirve |
|---|---|
| `packaging/org.ultracreativesuite.UltraCaptions.png` | El icono, 1024×1024, del tamaño mayor que pide Flatpak |
| `packaging/org.ultracreativesuite.UltraCaptions.desktop` | La entrada del menú, con nombre y comentario en los tres idiomas |

Los dos sirven igual para Flatpak, para un `.deb` y para un AppImage.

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

- **Flatpak**: se construye en el CI de Linux. Yo puedo comprobar el código de GTK
  en local desde que está MSYS2, pero **Flatpak no está en Windows**: del manifiesto
  solo puedo ver que la construcción pasa, no que la aplicación arranque dentro.
- **MSIX**: necesita el SDK de Windows y **firmar con un certificado**. Sin
  certificado se puede generar el paquete, pero no instalarlo sin intervención.
- **Un ZIP portable** con el ejecutable, el icono y el `.desktop`: es lo único que
  puedo verificar entero aquí, pero no es «una aplicación instalada».

## Lo que falta, además

- El lanzador de Linux **todavía no acepta un fichero al arrancar** (el de Windows
  sí, con `--open`). Sin eso, abrir un subtítulo desde el gestor de archivos no
  hace nada, y el `.desktop` no puede llevar `%f`.
- Falta un `metainfo.xml` de AppStream, que Flatpak pide para publicar.