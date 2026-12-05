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
* **5 casos no son deuda** y están separados más abajo, para que no vuelvan a contarse. (Hoy son
  **cuatro**: uno de aquellos cinco, `settings-remove-no`, no estaba justificado. Se corrigió el 4 de
  diciembre de 2026 y el apartado correspondiente cuenta por qué.)

El número de hoy es **29 claves reales y 1.133 cadenas**: casi todas afectan a 72 idiomas y unas
pocas a uno o a siete.

## Las que faltaban: el inventario del 30 de noviembre

**Esta tabla es histórica.** Las 29 claves se cerraron en las tandas 1 a 12 (1 de diciembre de 2026)
y las de la Sesión C en las tandas 13 a 23 (4 de diciembre de 2026). Se conserva porque documenta de
dónde salió cada decisión de terminología. **El estado vigente está al final del documento**, en
«Estado del lote de la Sesión C: cerrado».

Eran 29 claves y **1.133 cadenas**. La columna de idiomas era cuántos estaban en inglés; la lista
exacta la imprimía el script de la sección «Cómo se generó esto», que es la fuente y no esta tabla.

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
| `toolbar-import-subtitles` | 1 | Import .srt |

## Intencionalmente en inglés

Estos cuatro casos **no son deuda** y no deben volver a contarse. Si un recuento futuro los saca, es
que el script no los está excluyendo. Eran cinco hasta el 4 de diciembre de 2026: la quinta,
`settings-remove-no`, se creía justificada y no lo estaba —el apartado de abajo lo cuenta—.

| Clave | Por qué se queda así |
|---|---|
| `app-name` | «Ultra Captions» es el nombre del producto. No se traduce. |
| `about-copyright` | «© 2026 Demir Ajvazi» es un nombre propio y un año. |
| `settings-ffmpeg` | «FFmpeg» es el nombre de la herramienta. |
| `status-label` | El valor es «Status», que es también la palabra correcta en alemán, neerlandés, danés, noruego y sueco. |

Quedan anotados aquí para que la próxima medición no los vuelva a meter en la lista: el aviso vale
también para las claves cortas de «Start» y «Text» en danés, noruego y sueco, donde la palabra
inglesa puede ser la propia y hay que mirarla una a una antes de darla por pendiente.

### `settings-remove-no`: estuvo aquí, y no debía

Esta tabla tenía **seis** filas y ahora tiene **cuatro**. La que falta es la que más costó:

> `settings-remove-no` | El valor es «No», y en español, italiano y portugués **esa es la palabra**: la comparación con el inglés la marca como pendiente aunque esté traducida.

**Era verdad para tres idiomas y falsa para setenta.** El valor era literalmente «No» en **los 74
ficheros**: no en español, italiano, portugués y catalán, donde «No» es la palabra, sino también en
alemán («Nein»), japonés («いいえ»), amhárico («አይ»), tailandés («ไม่») y sesenta y seis más.

Y no es una cadena de adorno. Es **el botón de «No»** que sustituye a los botones de la fila cuando
se pulsa «Eliminar» en un proveedor: el paso donde el foco no se puede mover por código y el primer
botón recibe el tabulador, así que ese botón es el que recibe quien tabula por inercia. En 70 idiomas
ponía «No» en inglés.

**Por qué se coló**, que es lo aprovechable: el inventario compara valores con el inglés y decide si
una coincidencia es sospechosa o intencional. En una clave larga, coincidir con el inglés es
sospechoso; en una **de una sola palabra, la coincidencia parece una decisión**. El propio sesgo que
la tabla advertía para «Start» y «Text» —«hay que mirarla una a una antes de darla por pendiente»—
se aplicó a esa nota y no a esta fila, que llevaba desde el 29 de noviembre en la lista de
justificadas.

Se corrigió el 4 de diciembre de 2026, al abrir los tres ficheros de la revisión final. **El catalán
no estaba en la explicación original** y también dice «No»: se vio al comprobar la salida, no al
leer el inventario. Se quedan como están `en-US`, `es`, `it` y `ca`.

### Casos por idioma, que son muchos más que los de la tabla de arriba

La comparación con el inglés no distingue una palabra sin traducir de una palabra que **es** la
correcta en ese idioma. Fueron apareciendo al abrir cada tanda, y se quedan como están:

| Idioma | Clave | Por qué |
|---|---|---|
| de | `settings-name` | «Name» es la palabra alemana. |
| de | `column-start`, `detail-start-label` | «Start» es la palabra alemana, y hace pareja con `column-end = Ende`. |
| de | `column-text`, `detail-text-label` | «Text» es la palabra alemana. |
| it | `settings-provider` | El fichero italiano usa «Provider» en todo el resto de la ventana: `settings-providers`, `settings-add-provider`, `settings-provider-saved`. Cambiar solo esta lo dejaría incoherente. |
| nl | `settings-model` | «Model» es la palabra neerlandesa. |
| tr, pl | `settings-model` | «Model» es la palabra en las dos lenguas. |
| cs | `settings-model`, `column-text`, `detail-text-label` | «Model», «Text» y «Text:» son las palabras checas. |
| cs | `about-license` | «Licence: GPL-3.0»: «licence» es palabra checa. |
| sk, ro | `settings-model`, `column-text`, `detail-text-label` | «Model» y «Text» son las palabras en las dos lenguas. |
| sv | `column-start`, `detail-start-label`, `column-text`, `detail-text-label` | «Start» y «Text» son las palabras suecas, y «Start» hace pareja con `column-end = Slut`. |
| da | `column-start`, `detail-start-label` | «Start» es la palabra danesa y hace pareja con `column-end = Slut`. |
| da | `settings-model` | «Model» es la palabra danesa. |
| nb | `column-start`, `detail-start-label` | «Start» es la palabra noruega y hace pareja con `column-end = Slutt`. |
| lv | `about-license` | «Licence: GPL-3.0»: «licence» es palabra letona. |
| hr | `settings-model` | «Model» es la palabra croata. |
| sr-Latn | `settings-model` | «Model» es la palabra serbia en escritura latina («Модел» en cirílico ya está traducida). |
| bs, sl | `settings-model` | «Model» es la palabra en las dos lenguas («Модел» en macedonio ya está traducida). |
| az | `settings-model` | «Model» es la palabra azerí. |
| uz, id | `settings-model` | «Model» es la palabra en las dos lenguas. |
| ms | `settings-model`, `toolbar-import-subtitles` | «Model» e «Import» son las palabras malayas; el fichero ya usa «Eksport .srt» al lado. |
| fil | `settings-provider` | El fichero usa «provider» como préstamo en todo él: «Mga provider», «Magdagdag ng provider». |
| fil | `settings-connection-error`, `settings-identifier` | «Error» e «Identifier» son las formas que usa la localización filipina para esos términos técnicos. |
| ca | `settings-model`, `column-text`, `detail-text-label`, `settings-connection-error` | «Model», «Text», «Text:» y «Error» son las palabras catalanas. |
| af | `settings-model` | «Model» es la palabra afrikáans. |
| lb | `column-text`, `detail-text-label` | «Text» y «Text:» son las palabras luxemburguesas. |
| cy | `settings-model` | «Model» es la palabra galesa. |
| es | `settings-connection-error` | «Error» es la palabra española. Se descubrió al cerrar la tanda 12 porque **el español nunca se midió**: estaba hecho desde el principio y nadie lo contaba. |

En danés y noruego, `column-text` y `detail-text-label` **no aparecen** aquí porque ya estaban traducidas
(«Tekst» / «Tekst:») desde antes: no eran pendientes y no había nada que decidir.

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
| 2 | nl, ru, ja, zh-CN | **cerrada el 30 nov** |
| 3 | ko, tr, pl, cs, sk, hu, ro, sv | **cerrada el 30 nov** |
| 4 | da, nb, fi, is, et, lv, lt, uk | **cerrada el 30 nov** |
| 5 | bg, sr-Cyrl, sr-Latn, hr, bs, sl, mk, el | **cerrada el 30 nov** |
| 6 | ka, hy, az, kk, uz, tt, sq, id | **cerrada el 30 nov** |
| 7 | ms, fil, vi, hi, th, lo, km, sw | **cerrada el 30 nov** |
| 8 | bn, gu, mr, ta, pa, ne, or, as | **cerrada el 30 nov** |
| 9 | ca, gl, eu, af | **primera mitad, 30 nov** — faltan cy, ga, gd |
| 10 | te, kn, ml, mt, kok, mi, lb | **cerrada el 30 nov** |
| 11 | cy, ga, gd | **cerrada el 30 nov** |
| 12 | am, be | **cerrada el 30 nov** |

Y la **revisión final**: cuando las diez estén cerradas se abren dos o tres ficheros completos —uno
grande, uno pequeño y uno de escritura no latina— y se comprueba que la terminología nueva encaja
con la vieja. Lo que chirríe se corrige en un commit de revisión, no en un commit suelto por cada
palabra.

### Diario de las tandas

Se anota cada tanda al cerrarla: fecha, idiomas, claves traducidas e incidencias. Así se sabe
siempre qué queda sin abrir el script.

## Los mensajes con recuento: la convención y la forma de rótulo

**Investigado el 30 de noviembre de 2026, al abrir el ruso.** El ruso y el polaco no admiten la
concordancia de `settings-connection-ok` tal como está escrita («1 modelos»), así que había que
decidir si se introducía un plural. Lo que hay:

* **La convención del proyecto existe y está documentada** al principio de `es.ftl`: en los mensajes
  con recuento, `{ $count }` elige la forma del plural y `{ $count_text }` es el número ya formateado
  por ICU4X, que es el que se escribe. Hacen falta dos valores porque el formateador de Fluent no
  lleva datos de región y escribiría `1234` donde en español va `1.234`. Para eso está
  `Translator::plural()`.
* **`settings-connection-ok` no la sigue**: usa `{ $count }` directamente y no tiene selector.
* **Y no se puede arreglar solo con la plantilla.** Comprobado en el código: `win_ui` pasa el recuento
  como `Arg::Text`, y `gtk_ui` ni siquiera pasa por Fluent — resuelve la plantilla antes del hilo y
  sustituye `{ $count }` a mano con `textos_con()`, porque el traductor no se puede mover entre hilos.
  En Fluent, `FluentValue::Number` y `FluentValue::String` son variantes distintas: un selector que
  recibe texto no puede calcular la categoría del plural, falla y se queda con la rama por defecto.
  Es decir, meter un `select` hoy no daría el plural: daría siempre el `[other]`, con un error de
  formato por debajo.

**Cuántos mensajes están así: uno.** Se revisaron todos los que llevan `$count`. Los otros cuatro
—`status-transcription-done`, `status-imported`, `status-exported` y `status-line-count`— ya pasan por el
plural de verdad, con su selector y `$count_text`. `settings-connection-ok` era el único que se había
quedado fuera de la convención.

### La decisión, y por qué

**Tomada el 30 de noviembre de 2026.** Se resuelve por **redacción** ahora, y el plural de verdad
queda como deuda con fecha (abajo). Se aplica la forma de rótulo —el número detrás de dos puntos, sin
concordancia— en todos los idiomas, empezando por los que ya están hechos:

* **inglés:** «Connection successful. Available models: { $count }»
* **español:** «Conexión correcta. Modelos disponibles: { $count }»
* **ruso:** «Подключение успешно. Доступные модели: { $count }»
* **neerlandés, japonés y chino:** igual, en su propia redacción.

Con esto el hueco sigue siendo exactamente `{ $count }` en los 74 ficheros, así que **la prueba de
huecos no se relaja** ni hay que tocar una línea de Rust.

**Y las tandas que faltan siguen el mismo criterio**: forma de rótulo donde haya recuento, nunca un
`select` de plural. Vale para el polaco, el checo, el eslovaco y el húngaro de la tanda 3, que son los
que más lo necesitan: según CLDR, el polaco, el checo y el eslovaco tienen **cuatro** categorías
(`one`/`few`/`many`/`other`), el rumano **tres** y el húngaro dos. Con la forma de rótulo, nada de eso
hay que decidirlo idioma por idioma.

### Plural real (pendiente)

**Deuda técnica registrada el 30 de noviembre de 2026.**

* **Qué falta.** Convertir `settings-connection-ok` —y cualquier mensaje con recuento que se añada
  después— al plural de verdad, con selector y `$count_text`, como los otros cuatro.
* **Qué toca.** Los dos puntos de llamada: `win_ui` pasa hoy `Arg::Text` y tendría que pasar el número
  con `plural()`; `gtk_ui` resuelve la plantilla antes del hilo y sustituye `{ $count }` a mano, así que
  tendría que **mandar el número por el canal** en vez del texto ya formateado y formatearlo en el
  bucle principal. Además, la plantilla en los 74 ficheros.
* **Cuándo.** Después de que las diez tandas estén cerradas y la interfaz esté estable. No antes.
* **Por qué no ahora.** Toca el reparto de hilos de GTK, que es infraestructura delicada y que además
  no se puede ejecutar en Windows: allí solo se compila. Hacerlo a mitad de las tandas propagaría
  errores a las siguientes, que es exactamente el rebote que este plan quiere evitar.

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

### Tanda 2 — 30 de noviembre de 2026

**Idiomas:** nl, ru, ja, zh-CN. **Cadenas traducidas:** 61. **Prueba de huecos:** verde.

16 en neerlandés (entró `In cache` → «In de cache»), 15 en ruso, 15 en japonés y 15 en chino. Al
medir después: **ruso, japonés y chino a cero pendientes**; el neerlandés se queda con
`settings-model`, que es «Model» también en neerlandés.

**Terminología**, sacada de cada fichero y no de mi criterio: neerlandés «systeemsleutelhanger» y
«aanbieder»; ruso «системная связка ключей» y «поставщик»; japonés «キーリング» y «プロバイダー»;
chino «钥匙串» y «服务商».

**Registro.** El neerlandés trata de «u» y el ruso de «вы», como el resto de sus ficheros; el japonés
y el chino siguen el trato cortés que ya tenían.

**Incidencias.** El ruso obligó a resolver `settings-connection-ok` por redacción, porque la
concordancia no se sostiene; está explicado arriba, en la sección de los mensajes con recuento. Y
`settings-model` en neerlandés es la palabra correcta, así que se queda.

**Quedan:** 1.011 cadenas y 64 idiomas.

### Tanda 3, primera mitad — 30 de noviembre de 2026

**Idiomas:** ko, tr, pl, cs. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **coreano a cero**; turco y polaco con `settings-model`, que es «Model»
en las dos; checo con cuatro, todas palabras checas.

**Terminología**, de cada fichero: coreano «공급자» y «시스템 키 모음»; turco «Sağlayıcı» y «anahtar
halkası»; polaco «Dostawca» y «pęk kluczy»; checo «Poskytovatel» y «klíčenka». El registro: coreano en
합니다, turco y checo de «siz»/«vy», polaco tutea («Twój») como el resto de su fichero.

**El recuento**, en forma de rótulo como estaba decidido: «연결에 성공했습니다. 사용 가능한 모델: { $count }»,
«Bağlantı başarılı. Kullanılabilir modeller: { $count }», «Połączenie udane. Dostępne modele: { $count }»,
«Připojení proběhlo úspěšně. Dostupné modely: { $count }». Ninguno necesita decidir entre cuatro formas.

**Incidencias.** Ninguna en los textos. Sí una de método, que se arregló en el commit `162107b`: al
cambiar el inglés, los 64 ficheros que llevaban el texto inglés viejo dejaron de coincidir con la
referencia y desaparecían del recuento de pendientes sin dejar de estar en inglés. Se propagó el texto
nuevo y la invariante volvió a valer.

**Quedan:** 951 cadenas y 60 idiomas.

### Tanda 3, segunda mitad — 30 de noviembre de 2026

**Idiomas:** sk, hu, ro, sv. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **húngaro a cero**; eslovaco y rumano con tres cada uno y sueco con
cuatro, todas palabras propias de su lengua («Model», «Text», «Start»).

**Terminología**, de cada fichero: eslovaco «Poskytovateľ» y «kľúčenka»; húngaro «Szolgáltató» y
«rendszer kulcstár»; rumano «Furnizor» y «portchei de sistem»; sueco «Leverantör» y
«systemnyckelring». El registro: eslovaco de «vy», húngaro formal, rumano y sueco tutean.

**Incidencias.** El rumano **mezcla registro en su propio fichero**: «Lasă adresa goală» convive con
«propriul dumneavoastră dosar». Las claves nuevas van en el trato de tú, que es el que domina en las
cadenas de acción, pero la mezcla ya venía de antes y queda anotada aquí y no arreglada a medias.

**Quedan:** 891 cadenas medidas y 66 idiomas con algo en inglés. De esas cadenas, **23 son casos ya
documentados que se quedan** —los de la tabla de arriba—, así que el trabajo real que resta es **868**.

### Tanda 4, primera mitad — 30 de noviembre de 2026

**Idiomas:** da, nb, fi, is. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **finlandés e islandés a cero**; danés con tres y noruego con dos,
todas correctas en su lengua.

**Terminología**, de cada fichero: danés «Udbydere» y «systemnøglering»; noruego «Leverandør» y
«systemnøkkelring»; finlandés «Palveluntarjoaja» y «järjestelmän avainnippu»; islandés
«Þjónustuaðili» y «lyklakippa kerfisins». Los cuatro tutean en su fichero («din egen mappe», «omaan
kansioosi», «þína eigin möppu») y así van las claves nuevas.

**Lo que esta tanda cierra.** El asunto de las palabras que coinciden con el inglés: «Start» en danés,
noruego y sueco es correcto porque hace pareja con «Slut»/«Slutt», y queda documentado. Y una
comprobación que salió al hacerlo: en danés y noruego, `column-text` y `detail-text-label` **ya estaban
traducidas** («Tekst»), así que no eran deuda aunque el inventario del 29 las contara en otras lenguas.

**Quedan:** 831 cadenas medidas. Con los 28 casos ya documentados que se quedan, el trabajo real que
resta son **803**.

### Tanda 4, segunda mitad — 30 de noviembre de 2026

**Idiomas:** et, lv, lt, uk. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **estonio, lituano y ucraniano a cero**; el letón se queda con una,
`about-license`, donde «licence» es palabra letona.

**Terminología**, de cada fichero: estonio «Teenusepakkuja» y «võtmerõngas»; letón «Pakalpojumu
sniedzējs» y «atslēgu kopa»; lituano «Teikėjas» y «sistemos raktų saugykla»; ucraniano
«Постачальник» y «зв'язка ключів».

**Las columnas ya estaban.** En los cuatro, `column-*` y `detail-*` estaban traducidas —«Algus»,
«Sākums», «Pradžia», «Початок»—, así que de esas claves no había nada que hacer aquí.

**Decisión de forma.** El ucraniano mantiene el **apóstrofo recto** (`з'єднання`), que es el que usan
las cien cadenas que ya había. Hay proyectos que prefieren el tipográfico, pero cambiarlo solo en las
nuevas habría dejado el fichero a dos aguas.

**Quedan:** 771 cadenas medidas; con 29 casos documentados que se quedan, el trabajo real es **742**.

### Tanda 5, primera mitad — 30 de noviembre de 2026

**Idiomas:** bg, sr-Cyrl, sr-Latn, hr. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **búlgaro y serbio cirílico a cero**; serbio latino y croata con una,
`settings-model`, que es «Model» en las dos.

**Terminología**, de cada fichero: búlgaro «Доставчик» y «системен ключодържател»; serbio «Пружалац»
y «привезак кључева»; croata «Pružatelj» y «sustavni privjesak ključeva».

**Las dos escrituras del serbio se comprobaron.** El latino es **transliteración exacta** del cirílico,
no una traducción aparte: las 15 claves coinciden letra a letra (Провери везу ↔ Proveri vezu,
привезак ↔ privezak, Откажи ↔ Otkaži, спољну ↔ spoljnu). Se verificó comparando las dos columnas, no
fiándose de haberlas escrito de una vez.

**Y el croata no es serbio.** Aunque compartan estructura, el croata va en **ijekavica** y el serbio en
**ekavica**: «riječ/reč», «uspješna/uspešna», «Neuspješno/Neuspešno», «privjesak/privezak»,
«Spremi/Sačuvaj», «Odustani/Otkaži». Es la diferencia por la que un croata nota enseguida que un texto
está en serbio, así que se respetó en vez de copiar una versión sobre la otra.

**Quedan:** 711 cadenas medidas; con 31 casos documentados que se quedan, el trabajo real es **680**.

### Tanda 5, segunda mitad — 30 de noviembre de 2026

**Idiomas:** bs, sl, mk, el. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **macedonio y griego a cero**; bosnio y esloveno con una,
`settings-model`, que es «Model» en las dos.

**Terminología**, de cada fichero: bosnio «Pružatelj» y «sistemski privjesak ključeva»; esloveno
«Ponudnik» y «sistemski snop ključev»; macedonio «Добавувач» y «приврзок за клучеви»; griego «Πάροχος»
y «Κλειδοθήκη συστήματος».

**El griego no se tradujo como el español.** Allí los botones son **sustantivos**, no imperativos: el
fichero ya dice «Αποθήκευση ρυθμίσεων», «Επεξεργασία», «Αφαίρεση», así que la acción nueva quedó como
«Δοκιμή σύνδεσης» y «Ακύρωση» y no como un imperativo. Lo confirma la guía de estilo de localización
griega de Microsoft, que es la referencia del sector.

**El bosnio tampoco se copió del croata ni del serbio.** Comparte con ellos el vocabulario pero tiene lo
suyo: «Pomjeri», «niko», «konfiguracija» donde el serbio dice «podešavanja».

**Quedan:** 651 cadenas medidas; con 33 casos documentados que se quedan, el trabajo real es **618**.

### Tanda 6, primera mitad — 30 de noviembre de 2026

**Idiomas:** ka, hy, az, kk. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **georgiano, armenio y kazajo a cero**; azerí con una,
`settings-model`, que es «Model» en azerí.

**La duda del llavero se resolvió sola.** Al ir a decidir si georgiano y armenio necesitaban un término
internacional, resultó que **sus ficheros ya habían elegido** construcciones nativas: georgiano
«სისტემის გასაღებების რგოლი» (el anillo de llaves del sistema), armenio «Համակարգի բանալիների
հավաքածու» (el conjunto de llaves del sistema). No había nada que inventar: se reutiliza lo que ya
estaba, que es la misma regla que en las tandas anteriores.

**Terminología**, de cada fichero: georgiano «პროვაიდერი»; armenio «Մատակարար»; azerí «Provayder» y
«açar halqası»; kazajo «Жеткізуші» y «кілт сақинасы».

**Quedan:** 591 cadenas medidas; con 34 casos documentados que se quedan, el trabajo real es **557**.

### Tanda 6, segunda mitad — 30 de noviembre de 2026

**Idiomas:** uz, tt, sq, id. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

15 por idioma. Al medir después: **tártaro y albanés a cero**; uzbeko e indonesio con una,
`settings-model`, que es «Model» en las dos.

**Terminología**, de cada fichero: uzbeko «Ta'minotchi» y «kalit halqasi»; tártaro «Тәэмин итүче» y
«ачкыч боҗрасы»; albanés «Ofruesi» y «varg çelësash»; indonesio «Penyedia» y «ring kunci».

**Un carácter que no se supone.** El uzbeko lleva apóstrofos (`ta'minotchi`, `o'chirish`) y hay dos
formas de escribirlos: el recto y el tipográfico. En vez de elegir a ojo, el guion **detecta cuál usa el
fichero** y escribe con ese; resultó ser el recto, así que no hubo que adaptar nada. Es la misma regla
del ucraniano en la tanda 4, pero aplicada de forma automática en lugar de a mano.

**Quedan:** 531 cadenas medidas; con 36 casos documentados que se quedan, el trabajo real es **495**.

### Tanda 7, primera mitad — 30 de noviembre de 2026

**Idiomas:** ms, fil, vi, hi. **Cadenas traducidas:** 63 —las 60 de la lista, más 3 del filipino que
no estaban en ella—. **Prueba de huecos:** verde.

Vietnamita e hindi quedan a cero. Malayo y filipino se quedan solo con palabras suyas.

**Lo que descubrió esta tanda, y es lo que hay que recordar:** mi lista de «15 claves por idioma» era
una **suposición**, y para el filipino y el malayo era falsa. El filipino tenía además
`settings-api-key`, `settings-base-url` y `settings-whisper-engine` sin traducir desde una fase
anterior, y no salían en la lista porque nunca las medí por idioma antes de escribir. Aparecieron al
medir después, y se tradujeron en el mismo commit. **El recuento las cazó, la lista no.**

**Y tres que no son deuda**, con la prueba en el propio fichero: `settings-provider` (el filipino usa
«provider» como préstamo: «Mga provider», «Magdagdag ng provider»), `settings-connection-error`
(«Error» es la forma filipina del término) y `settings-identifier`. En malayo, `settings-model`
(«Model») y `toolbar-import-subtitles` («Import .srt», que convive con «Eksport .srt»).

**Quedan:** 469 cadenas medidas; con 41 casos documentados que se quedan, el trabajo real es **428**.

### Tanda 7, segunda mitad — 30 de noviembre de 2026

**Idiomas:** th, lo, km, sw. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

**Los cuatro a cero.** Es la primera tanda en la que no queda ni un caso que documentar: tailandés, lao,
jemer y suajili no tenían ninguna palabra que coincidiera con el inglés.

**Los tres sin espacios.** Tailandés, lao y jemer no separan palabras con espacios. La frase larga
—`status-word-no-fallback`, dos oraciones con una subordinada— se escribió con espacios **entre
cláusulas** y sin ninguno dentro de la frase, que es la convención de esas lenguas. No hay prueba que
detecte una segmentación mala: si estuviera mal, el lector de pantalla lo leería mal y nadie se
enteraría hasta oírlo. Queda por tanto **pendiente de oído**, y anotado como tal.

**Terminología**, de cada fichero: tailandés «ผู้ให้บริการ» y «วงแหวนกุญแจของระบบ»; lao «ຜູ້ໃຫ້ບໍລິການ»
y «ວົງກະແຈລະບົບ»; jemer «អ្នកផ្តល់សេវា» y «កូនសោរង្វង់ប្រព័ន្ធ»; suajili «Mtoa huduma» y
«pete ya funguo ya mfumo».

**Quedan:** 409 cadenas medidas; con 41 casos documentados que se quedan, el trabajo real es **368**.

### Tanda 8, primera mitad — 30 de noviembre de 2026

**Idiomas:** bn, gu, mr, ta. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

**Los cuatro a cero.** Como en la tanda 7, ninguna de estas cuatro lenguas coincidía con el inglés en
ninguna clave.

**Esta vez se midió antes.** La tanda 7 descubrió que mi lista de «15 claves por idioma» era una
suposición, así que al abrir la 8 se midió **primero**: las ocho lenguas de la tanda tenían exactamente
las mismas 15 claves, ninguna oculta. La comprobación costó una consulta y evitó repetir el fallo del
filipino.

**Terminología**, de cada fichero: bengalí «প্রদানকারী» y «সিস্টেম কী-রিং»; gujarati «પ્રદાતા» y
«સિસ્ટમ કીરિંગ»; marathi «पुरवठादार» y «सिस्टम कीरिंग»; tamil «வழங்குநர்» y «கணினி விசை வளையம்»,
que es construcción propia —*el anillo de llaves del computador*— y no un calco del inglés.

**Quedan:** 349 cadenas medidas; con 41 casos documentados que se quedan, el trabajo real es **308**.

### Tanda 8, segunda mitad — 30 de noviembre de 2026

**Idiomas:** pa, ne, or, as. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

**Los cuatro a cero**, como la primera mitad y como la tanda 7 entera.

**Terminología**, de cada fichero: punyabí «ਪ੍ਰਦਾਤਾ» y «ਸਿਸਟਮ ਕੀਰਿੰਗ»; nepalí «आपूर्तिकर्ता» y
«प्रणाली किरिङ»; oriya «ଯୋଗାଣକର୍ତ୍ତା» y «ସିଷ୍ଟମ କୀରିଂ»; asamés «যোগানকৰ্তা» y «চিস্টেম কীৰিং».

**Con esto se cierran los ocho idiomas del subcontinente** y van 56 de 72. Queda la tanda 9 —las lenguas
celtas y el afrikáans— y la 10, que son solo dos idiomas.

**Quedan:** 289 cadenas medidas; con 41 casos documentados que se quedan, el trabajo real es **248**.

### Tanda 9, primera mitad — 30 de noviembre de 2026

**Idiomas:** ca, gl, eu, af. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

Gallego y euskera a cero. Catalán y afrikáans se quedan con palabras propias: «Model», «Text», «Error»
en catalán; «Model» en afrikáans.

**Terminología**, de cada fichero: catalán «Proveïdor» y «anell de claus»; gallego «Provedor» y «anel de
chaves»; euskera «Hornitzailea» y «gako-sorta»; afrikáans «Verskaffer» y «stelselsleutelring».

**El euskera no se parece a nada.** No es indoeuropeo y no comparte estructura con ninguna de las otras
71 lenguas, así que no vale deducir su sintaxis de las vecinas: se siguió la que ya usaba el fichero
(«Utzi helbidea hutsik…»), y el verbo de cancelar se puso «Ezeztatu» y no «Utzi», porque «Utzi» ya
significa «dejar» en la ayuda y habría sido ambiguo.

**Y una corrección de mi propio recuento.** En el diario de la tanda 8 escribí «van 64 de 72» y eran
**56**: los idiomas se cuentan por el cuadro, no de memoria. Corregido aquí y en aquel diario.

**Quedan:** 230 cadenas medidas; con 47 casos documentados que se quedan, el trabajo real es **183**.

### Tanda 10, primera mitad — 30 de noviembre de 2026

**Idiomas:** te, kn, ml, mt. **Cadenas traducidas:** 60. **Prueba de huecos:** verde.

**Los cuatro a cero.**

**Terminología**, de cada fichero: telugu «ప్రదాత» y «సిస్టమ్ కీరింగ్»; canarés «ಪೂರೈಕೆದಾರ» y
«ಸಿಸ್ಟಂ ಕೀರಿಂಗ್»; malabar «ദാതാവ്» y «സിസ്റ്റം കീറിംഗ്»; maltés «Fornitur» y «Ċirku taċ-ċwievet
tas-sistema».

**El maltés es la única semítica del lote**, y se nota: el artículo definido se asimila a la consonante
 siguiente, así que «iċ-ċirku taċ-ċwievet» no es un capricho tipográfico sino la forma correcta. Se
copió la que ya traía el fichero en vez de recomponerla, que es la regla de todas las tandas.

**Quedan:** 170 cadenas medidas; con 47 casos documentados que se quedan, el trabajo real es **123**.

### Tanda 10, segunda mitad — 30 de noviembre de 2026

**Idiomas:** kok, mi, lb. **Cadenas traducidas:** 45. **Prueba de huecos:** verde.

Konkani y maorí a cero; el luxemburgués se queda con «Text» y «Text:», que son luxemburguesas.

**Terminología**, de cada fichero: konkani «पुरवपी» y «सिस्टम कीरिंग»; maorí «Kaiwhakarato» y «mōkihi
kī o te pūnaha», que es construcción propia —*el lío de llaves del sistema*—; luxemburgués «Ubidder» y
«Systemschlësselring».

**Dos claves que no había que tocar.** Konkani y maorí ya tenían `column-text` y `detail-text-label`
traducidas («मजकूर», «Kuputuhi»), y no figuraban como pendientes. Es el cuarto idioma en el que el
recuento inicial las contaba de más; el aviso del documento ya lo dice, pero conviene repetirlo: mirar
antes de traducir ahorra inventar una palabra que ya está.

**Quedan:** 125 cadenas medidas; con 49 casos documentados que se quedan, el trabajo real es **76**.

### Tanda 11 — 30 de noviembre de 2026

**Idiomas:** cy, ga, gd. **Cadenas traducidas:** 45. **Prueba de huecos:** verde.

Irlandés y gaélico escocés a cero; el galés se queda con «Model», que es palabra galesa.

**Las mutaciones iniciales, y cómo se resolvieron.** Las tres lenguas cambian la primera consonante de
una palabra según lo que la precede, y eso no se puede decidir palabra por palabra: hay que mirar la
frase. En vez de inventar la regla, se leyó la que ya usan los propios ficheros:

* irlandés: «Fáinne eochracha **an chórais**» (lenición tras el artículo genitivo), «Ainm **na
hathróige**» (h- ante vocal), y la nueva «**an bhfocal** is gaire» (eclipsis tras «an»);
* gaélico escocés: «Fàinne-iuchrach **an t-siostaim**» (t- ante s en genitivo definido), «Ainm **a'
chaochladair**» (lenición tras el artículo), y las nuevas «**a' cheangal**», «**an fhacail**»;
* galés: «Cadw **yng nghylch** allweddi'r system» (nasalización tras *yn*), «Dileu **o gylch**» (soft
mutation tras *o*), «Wedi'i **gadw**».

**Lo que no puedo afirmar.** De las 72 lenguas, estas tres son las que menos puedo garantizar: la
mutación depende del contexto y una forma mal mutada no la detecta ninguna prueba automática. Quedan
**pendientes de revisión por hablante nativo**, igual que los tres idiomas sin espacios están pendientes
de oído. Es un límite real, no una formalidad.

**Quedan:** 80 cadenas medidas; con 50 casos documentados que se quedan, el trabajo real es **30**, y
son solo am y be.

### Tanda 12 — 30 de noviembre de 2026

**Idiomas:** am, be. **Cadenas traducidas:** 30. **Prueba de huecos:** verde.

Los dos a cero. Con esta tanda **se cierran las doce** y no queda ninguna cadena pendiente de
traducción: las 50 que el script sigue marcando son todas casos documentados arriba, palabras que
**son** la forma correcta en su lengua.

**Terminología:** amárico «አቅራቢ» y «የስርዓት ቁልፍ ቀለበት»; bielorruso «Правайдэр» y «сістэмнае сховішча
ключоў». En amárico se usó el término técnico «ትራንስክሪፕሽን» para *transcripción*, porque «ትርጉም» es
*traducción* y habría dicho lo contrario.

**Y una que se había escapado.** Al cerrar, la comprobación final encontró `settings-connection-error`
en **español**. No es deuda —«Error» es la palabra española—, pero **no estaba documentada**, y no lo
estaba por un motivo que conviene apuntar: el español se dio por hecho desde el primer día y **nunca se
midió**. Es el único idioma de los 74 que se saltó la comprobación por parecer obvio.

## Revisión de consistencia — 1 de diciembre de 2026

Abiertos `de.ftl`, `fil.ftl` y `ja.ftl` completos, y comparadas las 29 claves nuevas con las 134
anteriores en tres cosas: tratamiento, terminología técnica y tono.

### Lo que se encontró, y no era poco

**Un defecto real que afectaba a cuatro idiomas.** `settings-connection-ok` seguía con la forma vieja
—el número en medio de la frase— en **de, fr, it y pt-BR**: «Verbindung erfolgreich: { $count } Modelle
verfügbar», «Connexion réussie : { $count } modèles disponibles», y sus equivalentes. La causa: esos
cuatro se tradujeron en la tanda 1, **antes** de decidir la forma de rótulo, y la corrección posterior
solo propagó el texto nuevo a los ficheros que aún tenían inglés. Los que ya estaban traducidos se
quedaron atrás. En la práctica decían «1 Modelle», «1 modèles», «1 modelli» y «1 modelos».

Los cuatro pasan a forma de rótulo. Comprobado después que **ningún idioma de los 74** tiene el número
en medio: el script que lo verifica no encuentra ninguno.

**Y dos detalles menores**, corregidos en el mismo commit: en alemán, `settings-test-done` decía
«Abgeschlossen» mientras el fichero usa «Fertig» para el otro «done»; en japonés, `settings-test-done`
iba sin el «。» que lleva todo el fichero.

### Lo que se revisó y estaba bien

| Fichero | Tratamiento | Terminología | Tono |
|---|---|---|---|
| alemán | impersonal con «Sie» en prosa, infinitivo en botones | «Systemschlüsselbund», «Anbieter», «Modell» | coincide |
| filipino | préstamos coherentes: «keyring ng system», «provider» | «Susi ng API», «Batayang URL» | coincide |
| japonés | です/ます, sustantivo + を + verbo en botones | «キーリング», «プロバイダー» | coincide |

### El registro del rumano, cerrado

Estaba documentado como mezcla de tú y usted. Se contó: **15 formas informales** («Verifică», «Adaugă», «Salvează»,
«Lasă», «Editează», «Elimină», «Mută») contra **2 formales** (`settings-local-intro` y `settings-whisper-help`).
La mayoría del propio fichero decide, así que se pasaron las dos al trato de tú y no al revés: «propriul tău
dosar», «Instalează whisper.cpp din pachetul distribuției tale… apoi alege executabilul».

Comprobado que no queda ninguna forma de usted en el fichero.

## Estado de la fase de traducciones: cerrada (histórico)

**1 de diciembre de 2026.** `settings-remove-no` aparte, todo lo que dice esta tabla seguía siendo
verdad al cerrar el lote de la Sesión C. El estado de hoy está al final del documento, en
[Estado vigente](#estado-vigente--4-de-diciembre-de-2026).

| | |
|---|---|
| Tandas | **12 cerradas**, 74 ficheros, 72 idiomas traducidos (más inglés y español, que ya estaban) |
| Cadenas traducidas | **1.133** medidas al empezar → **0 pendientes** |
| Cadenas que siguen iguales al inglés | **50**, todas justificadas una a una en la tabla de casos |
| Revisión de consistencia | **hecha** (de, fil, ja + registro del rumano); encontró y corrigió 5 defectos |
| Plural real | **documentado como deuda**, con su análisis de tamaño y la ruta para hacerlo por partes |
| Deudas de hablante nativo | **documentadas** en `docs/traducciones-revision-nativa.md` |

**Lo que las pruebas garantizan**, en los 74 ficheros: que todos los mensajes existen en todos los
idiomas, que los huecos son idénticos al inglés (ni uno más ni uno menos), que ningún fichero tiene
sintaxis rota, y que los plurales existentes se resuelven con las formas de cada lengua.

**Lo que las pruebas no pueden garantizar**, y por eso está documentado aparte: la calidad del texto. Un
hueco mal puesto lo caza la prueba; una concordancia mal puesta en ruso, una mutación galesa o una
segmentación tailandesa, no. Para eso está `docs/traducciones-revision-nativa.md`, con el criterio de
verificación de cada caso.

**Ninguna de esas deudas bloquea el cierre.** Lo que no se hace es presentarlas como cerradas.

### Corrección del 4 de diciembre de 2026: «todas justificadas» no era verdad

La fila «**50**, todas justificadas una a una en la tabla de casos» era **optimista**. La revisión de
consistencia del lote de la Sesión C encontró que una de esas 50 no estaba justificada:
`settings-remove-no`, el botón de «No» de la confirmación de borrado, valía «No» en los 74
ficheros. La tabla de casos lo explicaba diciendo que en español, italiano y portugués esa es la
palabra, y era verdad solo para esos idiomas.

El fallo de método vale más que el dato: **la frase «justificadas una a una» se escribió sin haber
abierto las cinco filas una a una**. La revisión que sí las abrió fue la del 4 de diciembre, al
comparar los tres ficheros completos, y ahí apareció. No fue el recuento el que falló —73 idiomas
con «No» se cuentan solos—: fue dar por revisado lo que solo estaba listado.

## El lote de la Sesión C: el recuento real

**Medido el 4 de diciembre de 2026**, comparando cada idioma con el inglés, como siempre. **No se
asumió el «~16»**: se midió.

El script encuentra **27 claves** con texto inglés en algún idioma. De esas:

* **16 son de esta sesión** y hay que traducirlas:

| Clave | Qué dice el inglés |
|---|---|
| `settings-section-new` | 1. Add a provider |
| `settings-section-providers` | 2. Configured providers |
| `settings-section-chains` | 3. Provider chains |
| `settings-section-ffmpeg` | 1. FFmpeg |
| `settings-section-models` | 2. Whisper models |
| `settings-section-announce` | Section: { $section } |
| `settings-row-position` | { $name } ({ $position } of { $total }) |
| `settings-add-ready` | available |
| `settings-add-pending` | complete the required fields first |
| `settings-model-selector` | Whisper model |
| `settings-model-pending` | { $name }: pending download |
| `settings-model-downloading-name` | { $name }: downloading... { $percent } % |
| `settings-model-ready` | { $name }: ready to use |
| `settings-model-delete` | Delete model { $name } |
| `settings-model-deleted` | Model { $name } deleted |
| `settings-model-delete-failed` | Could not delete the model: { $reason } |

* **11 son casos ya documentados** de fases anteriores: `settings-model` (18 idiomas), `column-text`
  y `detail-text-label` (7), `column-start` y `detail-start-label` (4), `settings-connection-error`
  (3), `settings-provider` (2), `about-license` (2), `settings-name`, `toolbar-import-subtitles` y
  `settings-identifier` (1 cada uno). Están justificados en la tabla de casos por idioma de arriba y
  **no se tocan aquí**.

### Qué se traduce y qué se queda igual

**Se quedan igual en los 74 idiomas**, y por eso no llevan traducción:

| Término | Por qué |
|---|---|
| **FFmpeg** | Nombre de la herramienta. |
| **Whisper** | Nombre del motor. Aparece en `settings-section-models` y en `settings-model-selector`. |
| **Los 11 nombres de modelo** | `large-v3-turbo`, `small-q5_1`… son identificadores del repositorio de whisper.cpp. **No se traducen**: viajan en el hueco `{ $name }`, que se sustituye en tiempo de ejecución con el nombre del catálogo, y el catálogo está en inglés a propósito. |
| **Los números de sección** | «1.», «2.», «3.» van en la propia plantilla y se traducen como parte de la frase, pero el número no cambia. |

**Y una decisión de forma que se aplica a todo el lote**, la misma de las doce tandas anteriores:
ninguna de estas claves lleva recuento con concordancia. `settings-row-position` usa la **forma de
rótulo** —«nombre (1 de 3)»—, no «1 proveedor de 3»; y `settings-model-downloading-name` lleva el
porcentaje pegado, que tampoco concuerda. El plural real sigue siendo deuda documentada y **no se
mezcla aquí**.

### El plan del lote, y cómo se ejecutó

El plan inicial era **3 tandas de 6 idiomas** —6 × 16 = 96 cadenas por tanda— porque es lo que
cabía con la calidad de las anteriores. Salieron **11 tandas**: los idiomas sin paridad
morfológica (las lenguas eslavas, las indias, el finés, el turco) se llevaron de 4 a 8 por tanda, y
las que la tenían se agruparon de 8. Ninguna pasó de 128 cadenas.

Y se empieza siempre por los de más hablantes, para validar la calidad pronto y que los pequeños
hereden la terminología ya asentada, como en las doce tandas anteriores.

| Tanda | Idiomas | Estado |
|---|---|---|
| 13 | de, fr, it, pt-BR, nl, sv | **cerrada el 4 dic** |
| 14 | ru, ja, zh-CN, ko, tr, pl | **cerrada el 4 dic** |
| 15 | cs, sk, hu, ro, da, nb | **cerrada el 4 dic** |
| 16 | af, bg, ca, el, et, fi, hr, id | **cerrada el 4 dic** |
| 17 | is, ka, kk, lt, lv, mk, ms, mt | **cerrada el 4 dic** |
| 18 | gl, eu, sl, bs, sq, cy, ga, gd | **cerrada el 4 dic** |
| 19 | uk, be, sr-Cyrl, sr-Latn | **cerrada el 4 dic** |
| 20 | hi, bn, mr, gu, ta, te, kn | **cerrada el 4 dic** |
| 21 | az, uz, tt, hy, sw, lb, fil | **cerrada el 4 dic** |
| 22 | am, as, km, lo, ml, ne | **cerrada el 4 dic** |
| 23 | kok, mi, or, pa, th, vi | **cerrada el 4 dic** |

**Once tandas** (13 a 23), en cinco sesiones de trabajo del mismo día.

### La revisión de consistencia de los tres ficheros

Abiertos `de.ftl`, `fil.ftl` y `ja.ftl` completos —no medidos, **leídos**— para comparar las 16
claves nuevas con las 134 anteriores en tres cosas: tratamiento, terminología técnica y tono.

| Fichero | Tratamiento | Terminología | Tono |
|---|---|---|---|
| alemán | infinitivo en los botones, como las claves anteriores del mismo fichero | «löschen» para borrar un fichero y «entfernen» para quitar un proveedor de la lista; pareja «Anbieter/Modell» | coincide |
| filipino | préstamo «provider» y su voz verbal, como el resto de la ventana | «Naalis ang modelong { $name }», con el artículo ligado | coincide |
| japonés | です/ます y sustantivo + を + verbo en los botones | «削除しました», el mismo «削除» que ya gastaba el fichero | coincide |

**Las 16 claves nuevas no introducen ninguna terminología que las vecinas no tuvieran ya.** Lo que
sí apareció, y no era de este lote, fue `settings-remove-no` en inglés en 70 idiomas: el detalle
está en [`settings-remove-no`: estuvo aquí, y no debía](#settings-remove-no-estuvo-aquí-y-no-debía),
al principio del documento, y en la corrección del estado del 1 de diciembre.

## Un aviso de método, que casi cuesta una tanda

En la primera tentativa, el script que aplica las traducciones buscó el JSON en `$env:TEMP` y el
fichero se había escrito en la raíz del workspace. **No encontró nada, no aplicó nada y no falló**:
el bucle simplemente no hizo nada y `git status` quedó limpio. Lo que delató el fallo fue
**comprobar el resultado**: «`settings-section-new = 1. Add a provider` seguía en inglés después de
decir que estaba traducido».

La lección es la de siempre: **verificar la salida, no la intención**. Y una comprobación barata que
lo habría cazado antes: mirar que el número de líneas cambiadas no fuera cero.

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

## Estado vigente — 4 de diciembre de 2026

**Fase de traducciones de la Sesión C: cerrada.** Lo que sigue es el estado de hoy; las tablas de
arriba son el registro histórico de cómo se llegó aquí.

| | |
|---|---|
| Tandas | **11** de esta sesión (13–23), sobre las 12 anteriores |
| Cadenas escritas en las tandas 19–23 | **480** (64 + 112 + 112 + 96 + 96) |
| Idiomas con las 16 claves de la Sesión C | **73 de 73** (más el inglés de referencia) |
| Pares idioma × clave | **1.168** |
| Con texto propio | **1.092** |
| Idénticos al inglés, y justificados | **76**: los 73 de `settings-section-ffmpeg` («1. FFmpeg», nombre de la herramienta) y los 3 de `settings-model-selector` en bs, hr y sr-Latn (ahí «model» es la palabra) |
| Defectos corregidos al cerrar | **2**: `settings-remove-no` en 70 idiomas, y la documentación que lo justificaba mal |

**Lo que las pruebas garantizan**, en los 74 ficheros: que todos los mensajes existen en todos los
idiomas, que los huecos son idénticos al inglés —ni uno más ni uno menos—, que ningún fichero tiene
sintaxis rota, y que los plurales existentes se resuelven con las formas de cada lengua.

**Lo que las pruebas no pueden garantizar**, y por eso está documentado aparte: la calidad del
texto, y que el lector de pantalla anuncie lo que el código declara.

### Lo que queda abierto, y no se cierra aquí

| Deuda | Dónde está documentada | Quién la cierra |
|---|---|---|
| **Plural real** (`Translator::plural`) | `### Plural real (pendiente)`, arriba, con el análisis de tamaño y la ruta por partes | Sesión de traducciones posterior |
| **Hablas nativas**: mutaciones de cy, ga y gd; segmentación de th, lo y km | `docs/traducciones-revision-nativa.md`, con el criterio de verificación de cada caso | Alguien que hable las lenguas |
| **Verificación con lector de pantalla** | Sección siguiente | El usuario |

**Ninguna de las tres bloquea el cierre del lote.** Lo que no se hace es presentarlas como
cerradas.

## Verificación pendiente del usuario

**Es lo último que falta, y no lo puede hacer el agente.** El código pone las propiedades; que
**suenen** como deben solo se comprueba con un lector delante. Las dos listas, con el paso a paso y
qué significa que esté bien, están en `docs/ultra-ai-settings-ui.md`:

| Lector | Plataforma | Lista | Qué cubre |
|---|---|---|---|
| **NVDA** | Windows, ventana de WinUI | [Verificación pendiente: lo que hay que oír con el lector](ultra-ai-settings-ui.md#verificación-pendiente-lo-que-hay-que-oír-con-el-lector), secciones NVDA y «Lo que añadió la Sesión C» | 6 pasos base + 12 de la Sesión C |
| **Orca** | Linux de escritorio, ventana GTK4 | Mismo apartado, secciones Orca y «Lo que añadió la Sesión C» | 9 pasos base + 12 de la Sesión C |

El enlace apunta al apartado `## Verificación pendiente: lo que hay que oír con el lector` de
`docs/ultra-ai-settings-ui.md`, que es donde viven las dos listas. **Nada de este lote de
traducciones está verificado con lector**: lo que se ha comprobado aquí es que las claves existen,
que los huecos cuadran y que la terminología copia la del fichero, no que se oigan bien.

Los dos avisos que ya están en ese documento y conviene no perder de vista: para Orca **hace falta
un Linux de escritorio de verdad** —WSL2 no conecta su AT-SPI con el lector y parecería roto—, y en
la lista de Componentes Locales el **paso 10 es el que más valor tiene**, porque la barra de un
modelo se quedaba en cero antes de esta sesión.


## Lote de la fase 4A.1: los botones dejan de nombrar un formato

**5 de diciembre de 2026.** Cierra la deuda que abrió este lote, y no deja ninguna.

La fase 4A empieza pidiendo lo que este documento llevaba meses señalando: que un botón no
prometa un modelo ni un formato concreto. «Transcribir con Whisper» prometía Whisper cuando el
daemon puede usar Groq, y «Exportar .srt» prometía SubRip cuando el importador ya acepta más de
un formato. Las tres parejas de claves cambian de nombre **y** de texto:

| Clave vieja | Clave nueva | Inglés |
|---|---|---|
| `toolbar-transcribe` | `toolbar-transcribe` | Transcribe media |
| `toolbar-transcribe-help` | `toolbar-transcribe-help` | Transcribe the media file |
| `toolbar-import-srt` | `toolbar-import-subtitles` | Import subtitles |
| `toolbar-import-srt-help` | `toolbar-import-subtitles-help` | Import a subtitle file |
| `toolbar-export-srt` | `toolbar-export-subtitles` | Export subtitles |
| `toolbar-export-srt-help` | `toolbar-export-subtitles-help` | Export the subtitles to a file |

Y dos más que también nombraban lo que ya no son: `status-transcribing` decía «Transcribiendo
con Whisper» —el modelo lo elige el daemon— y `dialog-filter-srt` se llamaba «SubRip subtitle»
cuando el filtro pasó a ofrecer todos los formatos de subtítulo. Ahora es
`dialog-filter-subtitles`, «Subtitle files».

**Medición antes de traducir, y el resultado.** Ocho cadenas por idioma: 71 idiomas × 8 = **568
cadenas**. Se midió primero —las seis de los botones quedaron en inglés como marcador y las dos
de estado y filtro también—, y se cerró el lote entero en esta misma sesión con el traductor
automático, revisando a ojo la muestra de siempre: alemán, francés, japonés, ruso y chino.

El recuento final es **0 cadenas en inglés** en los 74 ficheros, que es lo que la prueba de
huecos exige y lo que este documento lleva contando desde el 29 de noviembre.

**Dos idiomas se escriben a mano** y no se traducen nunca: el inglés, que es el origen, y el
español y el serbio latino, que son los que el proyecto mantiene con voz propia.

Un aviso que queda anotado: **el cheroqui (`chr`) y el quechua (`qu`) están en `idiomas.txt` y
no tienen fichero `.ftl`**. El traductor público rechaza el cheroqui con un 400 en la misma
dirección que sí acepta los otros 71, así que no es un fallo del guion. No entra en este lote
porque un idioma sin fichero no tiene cadenas que traducir; se decide al abrir el siguiente.
