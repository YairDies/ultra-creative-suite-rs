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
| **Compilar FFmpeg en el manifiesto** | Manifiesto largo y compilación de decenas de minutos en cada construcción limpia | Nada, si sale; es lo que hacen los demás |
| **Usar la extensión `ffmpeg-full` del runtime** | Manifiesto corto | Da bibliotecas, **no los programas**: habría que cambiar `ultra-media` para enlazar en vez de ejecutar, y eso es reescribir la capa de medios |
| **Cambiar `ultra-media` para enlazar FFmpeg** | Bytes de sobra y sin subprocesos | Ataría la aplicación a la versión de FFmpeg del sistema, y perdería la ventaja de que hoy funciona con el FFmpeg que el usuario ya tenga |
| **No empaquetar** | Nada | La aplicación se queda sin forma de instalarse |

La tercera opción no es descabellada, pero es un cambio de arquitectura de la capa
que hoy tiene 16 pruebas pasando, y no se hace a la ligera.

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