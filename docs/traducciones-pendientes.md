# Traducciones pendientes: el inventario

**Fecha del inventario: 29 de noviembre de 2026.**

Se recorren los **74** ficheros `.ftl` comparando el texto de cada clave con el inglés.
Una clave cuenta como pendiente cuando su valor, en un idioma, es **exactamente** el inglés.

**Medición del 30 de noviembre de 2026, que sustituye a la del 29.** Aquella decía 14 claves y se
quedó corta por dos motivos distintos:

* **17 claves entraron después de aquel inventario**, marcadas en inglés a propósito y con la
  traducción pendiente: las de la ventana de configuración (`settings-remove-yes`, `settings-cancel`,
  `settings-remove-confirm`, las cuatro del llavero, las cuatro de probar la conexión) y las dos de
  estado (`status-mark-snapped`, `status-word-no-fallback`).
* **5 casos no son deuda** y están separados más abajo, para que no vuelvan a contarse.

El número de hoy es **29 claves reales y 1.133 cadenas**: casi todas afectan a 72 idiomas y unas
pocas a uno o a siete.

## Las que faltan

29 claves, **1.133 cadenas**. La columna de idiomas es cuántos están en inglés; la lista exacta la
imprime el script de la sección «Cómo se generó esto», que es la fuente y no esta tabla.

| Clave | Idiomas | Inglés de referencia |
|---|---|---|
| `about-license` | 2 | Licence: GPL-3.0 |
| `column-start` | 4 | Start |
| `column-text` | 7 | Text |
| `detail-start-label` | 4 | Start: |
| `detail-text-label` | 7 | Text: |
| `settings-api-key` | 1 | API key |
| `settings-api-key-forget` | 72 | Delete from the keyring |
| `settings-api-key-from-env` | 72 | Using the environment variable { $name } |
| `settings-api-key-save` | 72 | Save in the keyring |
| `settings-api-key-stored` | 72 | Saved in the keyring |
| `settings-base-url` | 1 | Base URL |
| `settings-cancel` | 72 | Cancel |
| `settings-connection-error` | 73 | Error: { $reason } |
| `settings-connection-ok` | 72 | Connection successful: { $count } models available. |
| `settings-identifier` | 1 | Identifier |
| `settings-model` | 18 | Model |
| `settings-model-cached` | 2 | In cache |
| `settings-name` | 1 | Name |
| `settings-provider` | 2 | Provider |
| `settings-remove-confirm` | 72 | Delete the provider { $name }? |
| `settings-remove-yes` | 72 | Yes, delete |
| `settings-test-connection` | 72 | Test connection |
| `settings-test-done` | 72 | Completed |
| `settings-test-failed` | 72 | Failed |
| `settings-testing` | 72 | Testing the connection... |
| `settings-whisper-engine` | 1 | Whisper engine |
| `status-mark-snapped` | 72 | Cut moved to the nearest word: { $time } |
| `status-word-no-fallback` | 72 | Word-level transcription has no external fallback. If Groq is unavailable, transcription without word timings will be used. |
| `toolbar-import-srt` | 1 | Import .srt |

## Intencionalmente en inglés

Estos cinco casos **no son deuda** y no deben volver a contarse. Si un recuento futuro los saca, es
que el script no los está excluyendo.

| Clave | Por qué se queda así |
|---|---|
| `app-name` | «Ultra Captions» es el nombre del producto. No se traduce. |
| `about-copyright` | «© 2026 Demir Ajvazi» es un nombre propio y un año. |
| `settings-ffmpeg` | «FFmpeg» es el nombre de la herramienta. |
| `settings-remove-no` | El valor es «No», y en español, italiano y portugués **esa es la palabra**: la comparación con el inglés la marca como pendiente aunque esté traducida. |
| `status-label` | El valor es «Status», que es también la palabra correcta en alemán, neerlandés, danés, noruego y sueco. |

Quedan anotados aquí para que la próxima medición no los vuelva a meter en la lista: el aviso vale
también para las claves cortas de «Start» y «Text» en danés, noruego y sueco, donde la palabra
inglesa puede ser la propia y hay que mirarla una a una antes de darla por pendiente.

### Casos por idioma, que no son cinco sino más

La comparación con el inglés no distingue una palabra sin traducir de una palabra que **es** la
correcta en ese idioma. Al traducir la tanda 1 aparecieron tres más, y se quedan como están:

| Idioma | Clave | Por qué |
|---|---|---|
| de | `settings-name` | «Name» es la palabra alemana. |
| de | `column-start`, `detail-start-label` | «Start» es la palabra alemana, y hace pareja con `column-end = Ende`. |
| de | `column-text`, `detail-text-label` | «Text» es la palabra alemana. |
| it | `settings-provider` | El fichero italiano usa «Provider» en todo el resto de la ventana: `settings-providers`, `settings-add-provider`, `settings-provider-saved`. Cambiar solo esta lo dejaría incoherente. |

Y las mismas de «Start» y «Text» aparecerán en danés, noruego y sueco por el mismo motivo. Cada una
se decide al abrir su idioma, no desde aquí.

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

## El plan: tandas por idioma

**Decidido el 30 de noviembre de 2026.** Se traduce **un idioma entero por tanda** —todas las claves
pendientes de ese idioma de una vez— y no una clave en 72 idiomas. El motivo no es el contexto: es
la terminología. Traduciendo por idioma, las claves nuevas se escriben con la misma voz que las 134
anteriores de ese fichero; traduciendo por clave, cada tanda llega con la terminología de la
anterior todavía sin asentar y hay que corregir hacia atrás.

Cada tanda: 6–8 idiomas, todas las claves, la prueba de huecos en verde, commit aislado y CI verde
**antes** de empezar la siguiente. Si el volumen no cabe, se baja a 4–5 idiomas y suben las tandas:
es mejor más tandas pequeñas y verdes que una grande a medias.

| Tanda | Idiomas | Estado |
|---|---|---|
| 1 | de, fr, it, pt-BR | **cerrada el 30 nov** (las otras tres pasan a la 2) |
| 2 | nl, ru, ja, zh-CN, ko, tr, pl | pendiente |
| 3 | sv, da, nb, fi, is, et, lv, lt | pendiente |
| 4 | uk, bg, sr-Cyrl, sr-Latn, hr, bs, sl, mk | pendiente |
| 5 | el, ka, hy, az, kk, uz, tt, sq | pendiente |
| 6 | id, ms, fil, vi, th, lo, km, sw | pendiente |
| 7 | hi, bn, pa, gu, mr, ne, or, as | pendiente |
| 8 | ta, te, kn, ml, kok, mi, mt, lb | pendiente |
| 9 | ca, gl, eu, cy, ga, gd, af | pendiente |
| 10 | am, be | pendiente |

Y la **revisión final**: cuando las diez estén cerradas se abren dos o tres ficheros completos —uno
grande, uno pequeño y uno de escritura no latina— y se comprueba que la terminología nueva encaja
con la vieja. Lo que chirríe se corrige en un commit de revisión, no en un commit suelto por cada
palabra.

### Diario de las tandas

Se anota cada tanda al cerrarla: fecha, idiomas, claves traducidas e incidencias. Así se sabe
siempre qué queda sin abrir el script.

### Tanda 1 — 30 de noviembre de 2026

**Idiomas:** de, fr, it, pt-BR. **Cadenas traducidas:** 61. **Prueba de huecos:** verde en los cuatro.

Se hicieron 15 en alemán, 15 en francés, 16 en italiano (entró `In cache` → «Nella cache») y 15 en
portugués de Brasil. Al medir después: **fr y pt-BR a cero pendientes**; de se queda con las 5 que
son correctas en alemán; it con la de «Provider».

**Terminología.** Cada fichero ya tenía `settings-credential-keyring`, así que se reutilizó su palabra
en vez de inventar una: alemán «Systemschlüsselbund», francés «trousseau de clés», italiano
«portachiavi», portugués «chaveiro».

**Registro.** El alemán trata de «Sie» en el resto del fichero («Installieren Sie»), así que las claves
nuevas van en ese registro; el italiano y el portugués tutean («Lascia», «Deixe») y así van.

**Incidencias.** Tres casos que la medición marca como pendientes y no lo son —«Name», «Start» y «Text»
en alemán, «Provider» en italiano—, anotados arriba como casos por idioma.

**Quedan:** 1.072 cadenas.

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

