# Traducciones pendientes: el inventario

**Fecha del inventario: 29 de noviembre de 2026.**

Se han recorrido los **74** ficheros `.ftl` comparando el texto de cada clave con el inglés.
Una clave cuenta como pendiente cuando su valor, en un idioma, es **exactamente** el inglés.

Hay **134 claves** en `en-US.ftl` y **17** aparecen con texto inglés en algún idioma. De esas,
**3 no son un pendiente**: son nombres propios que deben quedarse igual en todas las lenguas
(`app-name` «Ultra Captions», `about-copyright` «© 2026 Demir Ajvazi» y `settings-ffmpeg`
«FFmpeg»). Quedan **14 claves realmente pendientes**.

## Las que faltan

| Clave | Idiomas | Cuáles |
|---|---|---|
| `column-start` | 4 | da, de, nb, sv |
| `detail-start-label` | 4 | da, de, nb, sv |
| `detail-text-label` | 7 | ca, cs, de, lb, ro, sk, sv |
| `settings-api-key` | 1 | fil |
| `settings-base-url` | 1 | fil |
| `settings-identifier` | 1 | fil |
| `settings-model` | 18 | af, az, bs, ca, cs, cy, da, hr, id, ms, nl, pl, ro, sk, sl, sr-Latn, tr, uz |
| `settings-model-cached` | 2 | it, nl |
| `settings-name` | 1 | de |
| `settings-provider` | 2 | fil, it |
| `settings-whisper-engine` | 1 | fil |
| `status-mark-snapped` | 72 | todos menos es y en-US |
| `status-word-no-fallback` | 72 | todos menos es y en-US |
| `toolbar-import-srt` | 1 | ms |

## Lo que este inventario dice, y no es solo una lista

**Las dos brechas grandes son recientes, y las abrí yo.** `status-mark-snapped` y
`status-word-no-fallback` son de esta misma sesión: entraron con el inglés como marcador en los
72 idiomas, que es el procedimiento acordado —la prueba de paridad exige que todos tengan la
clave, y una clave con texto inglés es mejor que un hueco vacío— y **se cierran en el lote del
3.7**. No son un olvido arrastrado: son deuda con fecha.

**Las pequeñas son de fases anteriores, y son de otra clase.** `settings-model` en 18 idiomas o
`detail-text-label` en 7 no son marcadores a propósito: son palabras que se quedaron sin
traducir cuando se añadieron, y en la mayoría de los casos porque el idioma no tenía una palabra
obvia para «Model» o «Text». Se cierran en el mismo lote.

**El sesgo de los datos vale la pena mirarlo.** Casi todas las claves cortas están pendientes en
**filipino** (4 de las 14) y las de «Start»/«Text» en **danés, alemán, noruego y sueco**. Eso no
es casualidad: son las lenguas donde la palabra inglesa es también la que usa la interfaz
(`Start` en danés y noruego se escribe igual), así que la comparación exacta las marca como
pendientes aunque haya una traducción razonable. Al traducir el lote hay que **mirarlas una a
una** y no fiarse de la lista: alguna puede quedarse como está a propósito, y entonces habrá que
decidir si se deja idéntica —y se quita del inventario— o se elige una forma más propia.

## Cómo se generó esto

El inventario **no se escribió a mano**: sale de comparar los ficheros. Un script lee
`en-US.ftl`, lee cada idioma, y compara el valor completo de cada clave —incluidas las que
ocupan varias líneas, como las de plural, que en una primera pasada dieron cuatro falsos
positivos por comparar solo la primera línea—.

Para repetirlo, en PowerShell:

`@powershell
# por cada idioma, por cada clave: si el valor es idéntico al inglés, está pendiente
`@

La comprobación de paridad de `ultra-i18n` garantiza que **no falta ninguna clave** en ningún
idioma; este inventario mide otra cosa: cuántas están **en inglés**.

Y desde el 30 de noviembre de 2026 hay una segunda red, que era la que faltaba:
`todos_los_idiomas_llevan_los_mismos_huecos` compara, mensaje a mensaje, los **huecos** de cada
idioma con los del inglés. Antes solo se miraba el inglés, así que una traducción que cambiara
`{ $name }` por `{ $nombre }` habría dejado el valor sin sustituir y el mensaje con las llaves a la
vista, sin que ninguna prueba dijera nada. Ahora esa prueba falla nombrando el idioma y la clave.

