# Idiomas: qué hace falta para añadir uno

Esta página existe porque se pidieron **~85 idiomas de interfaz**, y eso conviene mirarlo con
números antes de empezar.

## La cuenta

La interfaz tiene hoy **150 mensajes**. Un idioma nuevo necesita esos 150 traducidos, con la
misma clave cada uno. Ochenta y cinco idiomas son **unos 12.000 textos**.

Eso no es un problema de código: es un trabajo de traducción. Y aquí no vale rellenarlo con
lo que se pueda inventar. La razón es la misma que da sentido al proyecto: **en esta
aplicación el idioma es la voz del lector de pantalla**. Un texto mal traducido no se ve
raro —no hay nadie mirándolo—, se *oye* raro, y quien lo oye depende de él para trabajar. Una
traducción automática en amárico o en jemer, leída en voz alta por NVDA, es peor que el
inglés: no se entiende y encima parece un fallo del programa.

Por eso: **el código lo pongo yo, las traducciones las pone quien sabe el idioma.**

## Lo que sí puedo hacer yo, y es lo que hace falta antes

1. **El registro de idiomas**: código BCP-47, nombre en inglés, nombre **en su idioma** (que
   es el que se enseña en el botón, como hace Windows), y si se escribe de derecha a
   izquierda. Es un dato, se prueba, y no depende de las traducciones.
2. **La dirección de escritura**: quien decide es el idioma, y el mecanismo existe en las dos
   plataformas:
   - GTK: `gtk::Widget::set_default_direction(TextDirection::Rtl)`.
   - WinUI: `FlowDirection = RightToLeft` en la **raíz**. Ojo, no es solo alinear a la
     derecha: cambia el marco de referencia —la columna 0 de una rejilla pasa a ser la de la
     derecha—, así que se pone una vez arriba y no control a control.
3. **La prueba de CI del RTL**, que es la parte que pediste. Para que sea una prueba de
   verdad y no de mentira hace falta **al menos un idioma RTL de los de verdad** en el
   catálogo; mientras no lo haya, la prueba comprobaría el mecanismo con un caso inventado.
   La forma: una prueba del modelo (`is_rtl()` del idioma) y, en la interfaz de GTK, que se
   pueda lanzar en CI bajo `xvfb` con el idioma en árabe y se lea la dirección —que es la
   única prueba que demuestra que la ventana **entera** se da la vuelta, y no solo el texto.
4. **Los atajos de cada idioma**, que ya están empezados: la tabla vive en
   [`ultra_ui_model::shortcuts`](../crates/ultra-ui-model/src/lib.rs) y prueba que dos
   acciones del mismo idioma no compartan tecla.

## La política, que hay que decidir antes de traducir nada

Una lengua debería aparecer en el botón **solo cuando su fichero esté completo**. Fluent sabe
caer al inglés mensaje a mensaje, y eso es cómodo para traducir poco a poco, pero es malo
para quien usa el programa: una interfaz a medias en tu idioma, mezclada con inglés, se oye
peor que una entera en inglés, porque no sabes en qué idioma te van a contestar. La prueba de
paridad que ya existe (`i18n_parity.rs`) es el sitio donde comprobarlo.

## Huecos en la lista que me pasaste

La lista va por orden alfabético del nombre inglés y **faltan tres números**: el 21, el 72 y
el 73. Por el orden, encajan así:

| Hueco | Qué encaja ahí | Situación |
|---|---|---|
| 21 | **English** | ya está en la aplicación |
| 72 | **Spanish** | ya está en la aplicación |
| 73 | **Swahili** | imagino que se te pasó |

Y el serbio aparece **dos veces** a propósito —cirílico y latino—; la aplicación ya tiene
`sr-Latn`, así que la fila del cirílico (`sr-Cyrl`) es una traducción nueva, no un duplicado.

## Decidido, y por tanto ya no hace falta preguntarlo

1. **Traduce Google Translate, y el idioma que no esté en Google se cae de la lista.** Se
   acepta que salgan frases mal formadas: se corrigen con el tiempo y con los usuarios. Y
   como eso es cierto, cada fichero traducido **lo dice en su cabecera** —que es automática y
   que se agradecen correcciones—, para que nadie dé por buena una frase rara creyendo que la
   escribió una persona. El guion **falla en voz alta** si un idioma no se puede traducir: no
   se deja a medias en silencio, se cae de la lista.
2. **Donde haya duplicados, se queda el más hablado.** Aplicado a tu lista:

| Se queda | Se cae | Por qué |
|---|---|---|
| Chino **simplificado** (简体中文) | Chino tradicional (繁體中文) | Es el que más hablantes tiene |
| Francés **de Francia** | Francés (Canadá) | Francia tiene muchos más hablantes |
| Portugués **de Brasil** | Portugués (Portugal) | Brasil tiene muchos más hablantes |
| Noruego **bokmål** | Noruego nynorsk | Bokmål lo usa la gran mayoría |

Con eso la lista pasa de 85 a **81 idiomas**. Y de ahí a **76**, porque se quitaron los cinco
de derecha a izquierda (árabe, hebreo, persa, urdú y uigur): dar la vuelta a la ventana entera
—en WinUI cambia hasta lo que significa la columna 0 de una rejilla— no compensa por cinco
idiomas. La lista definitiva está en `scripts/traducir.ps1`, que es quien la usa.

Un aviso sobre el noruego, porque tu duda era razonable: bokmål y nynorsk **no son variantes
del mismo idioma, son dos estándares escritos distintos**, con gramática y vocabulario
propios. Se parecen en la pantalla, pero no son lo mismo. Aplico tu regla y me quedo con
bokmål; si algún día quieres los dos, es legítimo y solo es una fila más.

---

## Paso 2: el registro de idiomas — el plan, ya mirado

El terreno está preparado: la prueba de paridad ya recorre **todo** el directorio, así que
cualquier `.ftl` que se genere queda vigilado desde el momento en que existe.

Lo que hay que cambiar, y por qué no es trivial:

1. **El enumerado se va.** `Language` es hoy un enumerado de tres variantes
   (`crates/ultra-i18n/src/lib.rs:43`) con `ALL`, `next()`, `tag()`, `native_name()`,
   `from_code`, `from_system_locale` y `try_from_system_locale`, y se usa en las dos
   interfaces además del modelo. Con 79 idiomas no se sostiene: pasa a ser un valor de una
   tabla.
   - La migración más llevadera: `Language` se queda como tipo, pero sus variantes pasan a
     ser **constantes** (`Language::EN`, `Language::ES`, `Language::SR`), de modo que los
     sitios que hoy escriben `Language::En` pasan a `Language::EN` y el resto del código casi
     no se entera.
   - `Language::ALL` desaparece: la lista es la tabla del registro.
2. **La carga de los mensajes.** Hoy es un `match` con tres `include_str!` (`lib.rs:137`).
   Con 79 idiomas hay que generarlo —una línea por idioma— y conviene mantenerlo **incrustado
   en el binario**, no como fichero suelto: el ZIP portátil y el Flatpak esperan un ejecutable
   que no dependa de ficheros de al lado.
3. **La tabla y el directorio tienen que coincidir, y eso se prueba.** Es la única forma de
   que dos listas no se separen: una prueba que recorra el registro y compruebe que **cada
   idioma del registro tiene su fichero** y que **cada fichero está en el registro**. Sin esa
   prueba, la duplicación es una trampa.
4. **El selector.** `ComboBoxText` está **obsoleto desde GTK 4.10**, así que va con `DropDown`
   y un `StringList`, escuchando `notify::selected`. En Windows, el `ComboBox` de Reactor o una
   lista. Se enseña el **nombre en su idioma** («Español», «Deutsch»), que es lo que hace
   Windows, y el nombre accesible lleva los dos.
5. **Dos pruebas cambian de sentido, y eso es la señal de que funciona.** Las que afirman que
   `fr-FR`, `de` y `ja-JP` **caen en inglés** pasan a afirmar que devuelven su idioma. Si al
   añadir el registro esas pruebas siguen pasando, es que el registro no hace nada.
6. **Para emparejar etiquetas del sistema, `icu_locale`.** Ya está en el árbol (lo usa el
   formato de números) y hace lo que hoy se hace a mano con `split`: canonicalizar, y `es-MX`
   → `es`. Menos código propio y menos casos raros.

Orden recomendado: primero el registro y la migración de constantes (con sus pruebas y sin
tocar la interfaz), después la carga de los mensajes, después el selector, y **al final** la
traducción masiva — porque hasta que el selector no exista, 76 ficheros nuevos no se pueden
probar arrancando la aplicación.

El paso 4 de la lista —`Property::KeyShortcuts` en GTK— es independiente de todo esto y se
puede hacer en cualquier momento.

### Lo que se averiguó mirando el 2.2, antes de tocarlo

La migración de `Language` a constantes toca **unos 60 sitios en 6 ficheros** (`ultra-i18n`,
`ultra-ui-model`, las dos interfaces y sus pruebas), y **a medias rompe las dos interfaces**:
hay que hacerla de una tirada y con margen.

Tres cosas que ahorran el margen:

1. **Los dos `match` que hay que reescribir a mano**, porque no valen patrones con constantes:
   - En `ultra-i18n`, el que elige el `include_str!` de cada idioma.
   - En `ultra_ui_model::shortcuts`, el que reparte las teclas por idioma.

   Las constantes asociadas en patrones tienen restricciones reales en Rust
   ([E0158 y `#[structural_match]`](https://rust-lang.github.io/rfcs/1445-restrict-constants-in-patterns.html)),
   y averiguarlo a base de compilaciones cuesta más que hacerlo bien de primeras: **los dos
   `match` deben comparar por cadena** (`language.tag()`), que sí se puede usar en un patrón.
2. **El resto de los sitios son un renombrado mecánico**: `Language::En` → `Language::EN`, y
   lo mismo con `Sr` y `Es`. Se puede hacer de una pasada con una expresión que respete el
   límite de palabra (`Language::En\b`), y conviene revisar que no caiga en documentación.
3. **Las pruebas de resolución, invertidas al final del trabajo.** Mientras solo había tres
   idiomas, `fr-FR`, `de` y `ja-JP` caían en inglés, y la prueba lo afirmaba. El día que esos
   ficheros existieron, la afirmación dejó de ser verdad y se cambió: ahora `de-DE` resuelve al
   alemán, y quien comprueba que un idioma ausente cae en inglés usa lenguas que de verdad no
   están en la lista —el hebreo, el árabe y el persa, excluidos a propósito por escribirse de
   derecha a izquierda—. Una prueba que se invierte «cuando toque» sin decirlo es una prueba que
   acaba afirmando lo contrario de lo que dice el código.

4. **La negociación con el sistema consulta el registro.** `try_from_system_locale` miraba solo
   `en`, `sr` y `es`, así que un Windows en alemán arrancaba en inglés aunque `de.ftl` llevara
   tiempo en el repositorio: 70 traducciones que la aplicación no llegaba a usar por sí sola.
   Ahora busca el **idioma principal** de la etiqueta en el registro y exige fichero, con lo que
   `de-DE`, `fr_FR.UTF-8` o `ja-JP` se reconocen solos, y `pt_PT` y `zh-TW` se resuelven por el
   principal a `pt-BR` y `zh-CN`, que son los únicos que hay de cada uno.

Y el criterio concreto de que el registro sirve ya está puesto en `locales.rs`: cada código del
registro se resuelve a sí mismo —lo que caza las colisiones de normalización, como `pt-BR` y
`zh-CN`, que se normalizan a `pt` y `zh`— y los **76 códigos de la lista** se resuelven todos.

### Cómo se guarda el idioma, y qué es legado

`language.txt` guarda **la etiqueta del registro** (`en-US`, `sr-Latn`, `es`, `de`). Es el
mismo texto que sirve de código BCP-47 y de nombre del fichero de mensajes, así que no hay
que traducir entre formas ni ramificar según el idioma: se escribe una cosa y se lee la
misma.

Los ficheros escritos **antes** de que existiera el selector llevan el código corto (`en`,
`sr`, `es`), porque eran los únicos tres que había. `Language::from_code` existe solo para
leerlos:

- es un **puente, no una deuda**: su limpieza pendiente es **borrarlo cuando no queden
  ficheros viejos**, no quitar la llamada que lo intenta;
- mientras siga ahí, quien ya usaba la aplicación conserva su idioma al actualizar;
- un fichero con un código que no se reconoce no se inventa: se sigue con el idioma del
  sistema, que es lo que se hacía antes.

### Quién traduce ahora: el agente, no un servicio

Los `.ftl` los traduce **el agente directamente**, un idioma por turno, a partir de
`en-US.ftl` y de la lista del registro. No hay servicio externo por medio.

`scripts/traducir.ps1` **se queda en el repositorio, pero no se usa**. Era el camino por API
(el traductor público de Google) y en este entorno resultó un callejón sin salida: el cliente
TLS de PowerShell dejó de poder negociar con el extremo —`curl.exe` sí respondía al mismo
sitio— y, además, el `q` múltiple **no garantiza el orden** de las respuestas, así que una
traducción podía caer en la fila de otro texto. Queda como referencia para un futuro backend
por API, con lo que ya está escrito en él: la comprobación por fichas —cada una lleva el
número del texto— y el reintento individual cuando una no vuelve.

Al añadir un `.ftl` hay que **volver a generar** `crates/ultra-i18n/src/recursos.rs` con
`pwsh -File scripts/generar-recursos.ps1`. Sin eso el idioma no se carga, y las pruebas del
2.3 lo dicen en voz alta en vez de dejarlo pasar. El fichero no se edita a mano.

**Los plurales no se copian de un idioma a otro.** Cada `.ftl` decide qué ramas de `{ $count ->`
lleva, y las lenguas del proyecto no coinciden: el inglés y media lista usan `one`/`other`; las
eslavas usan además `few` (y algunas `many`); el irlandés tiene cinco formas, el gaélico escocés
y el esloveno cuatro, y el letón `zero`. **Copiar las ramas de otro idioma es un error**, no un
atajo: el checo y el eslovaco tienen `few` para 2, 3 y 4 exactos —sin la regla del último
dígito—, así que pasarles la regla rusa metería una forma incorrecta donde ahora hay una correcta.

Tres casos merecen decirse en voz alta porque son **observaciones, no hechos verificados**:

- **Bielorruso y lituano.** Con 1234 eligen la rama por defecto, mientras que la regla que les
  atribuyo en CLDR los llevaría a `few`. O la biblioteca de plurales que usa el proyecto aplica
  una tabla simplificada a estas dos lenguas, o mi lectura de CLDR es incorrecta. El gráfico de
  CLDR **no se deja extraer** en este entorno (ya pasó con el rumano), así que queda anotado en
  sus cabeceras como observado. Si alguien lo comprueba y resulta ser la biblioteca, ese arreglo
  es de otra naturaleza.
- **Las ramas `[two]` (dual) de irlandés, gaélico y esloveno y la `[many]` del irlandés** están
  escritas con criterio y, al principio, sin verlas funcionar: la comprobación de la aplicación
  solo pasaba 1, 3 y 1234 por cada mensaje. **Ya no es así**: la prueba de `i18n_parity.rs` pasa
  0, 2, 7 y 11 por los cuatro mensajes con plural de **todos** los idiomas, así que el dual
  irlandés, gaélico y esloveno, el «zero» letón y las cuatro formas del maltés están vistos
  funcionar con su número. Esa prueba destapó de paso que el separador de millares del lituano es
  un espacio duro (U+00A0) y no el de la barra espaciadora.
- **`chr` (cheroqui) y `qu` (quechua) no se han traducido** a propósito. Escribir sus 88 líneas
  con una terminología de interfaz que no se puede respaldar sería peor que el inglés: en esta
  aplicación un texto así no se lee, **se oye** por un lector de pantalla, y quien lo oye depende
  de él. Quedan para quien hable esas lenguas.

Lo que sí es deuda cerrada: `de`, `fr` e `it` rehicieron sus cuatro mensajes con plural a mano,
y el plural se completó con sus formas propias en `ru`, `pl`, `uk`, `cs`, `sk`, `be`, `hr`, `bs`,
`lt`, `ga`, `gd`, `sl`, `lv` y `mt`. El detalle de cada lengua está en la cabecera de su `.ftl`.

### La ventana de componentes locales

La pestaña «Componentes locales» trae **18 claves nuevas**, con prefijo `settings-local-`,
`settings-ffmpeg-`, `settings-whisper-` y `settings-model-`.

**Estado: traducidas en los 74 idiomas.** Se hicieron en seis tandas —de diez idiomas cada una,
y los dos últimos en la séptima— como las anteriores: sin tocar una línea de código, solo los
ficheros `.ftl`. Mientras una tanda estaba a medias, los idiomas que aún no la tenían llevaban
el inglés como marcador, para que la prueba de paridad pasara y nadie viera un hueco vacío.

Los dos marcadores —`{ $path }` y `{ $percent }`— se comprobaron **uno a uno en cada
tanda**, no por muestra: el del porcentaje importa especialmente, porque el texto del avance se
anuncia y un hueco a la vista se oiría.

Dos palabras quedaron sin fuente la primera vez y se contrastaron después: **letón**
«kešatmiņa» —el glosario letón de WordPress traduce «Opcode cache» como «Opkoda kešatmiņa»— y
**lituano** «podėlis» —el Wikcionario da «podėlis {m}, talpykla {f}» para la acepción
informática—. Las dos eran correctas, y la fuente queda anotada en el comentario de su `.ftl`
para que nadie tenga que volver a dudarlo.

Una de ellas, `settings-ffmpeg-installed`, **lleva un valor dentro** —la ruta donde quedó
instalada la herramienta—, así que está declarada en `NECESITAN_ARGUMENTOS`, la lista de
mensajes que no se pueden pedir sin argumento. Si se pidiera así, el lector de pantalla
anunciaría el hueco a la vista.

### Estado final

**74 idiomas traducidos de los 76 de la lista**, y ninguno a medias: las 88 claves del inglés, en su
orden, con los 25 marcadores intactos. Los dos que faltan, `chr` y `qu`, no están por decisión, no
por olvido, y el motivo está escrito arriba.

Esa limpieza ya está hecha: `Language::ALL` —la constante de tres— desapareció, el ciclo del botón
y el idioma del sistema recorren el registro entero, y las cuatro pruebas que decían «los tres
idiomas» recorren ahora los 74. El detalle está en el commit del arreglo, no aquí.

### El orden de la lista

**El inglés va primero, por ser el idioma de origen al que se recurre cuando falta una
traducción; el resto va alfabético por el nombre en inglés.**

Se ordena por el nombre en inglés y no por el código ni por el nombre nativo porque es la única
clave que ordena igual a 76 idiomas escritos en alfabetos distintos: alfabetizar «Русский» junto a
«日本語» y «አማርኛ» necesita saber leerlos, y ordenar por código daría una lista que nadie reconoce
(que «zh-CN» caiga junto a «cy» no le dice nada a quien busca «Chinese»). El nombre inglés es el
criterio que un traductor, un revisor o quien informa de un fallo usa para encontrar un idioma,
aunque no lo hable.

Las 76 filas de `idiomas.txt` llevan ese orden, incluidas `chr` y `qu`, que no tienen fichero: el
registro documenta los 76 y el selector enseña solo los traducidos, así que una fila sin `.ftl`
ocupa su sitio sin aparecer en la lista.

### El selector de la ventana de Windows

Es un `ComboBox` de WinUI. Sus elementos son los nombres **nativos** («Español», «Русский»,
«ᏣᎳᎩ»), no los ingleses: es lo que oye el lector al llegar, y es también lo que busca la búsqueda
por teclado. Quien busque «Spanish» no lo encontrará —en la lista pone «Español»—, y eso es
deliberado: un serbio debe encontrar «Srpski», y el inglés ya va primero para ser el fallback.

Su **búsqueda por teclado** (`IsTextSearchEnabled`, activada por defecto en WinUI desde Windows 10
1607, y que este código no desactiva) salta al idioma que empieza por lo que se teclee, y por eso
sirve para los nombres escritos en **alfabeto latino**; con un teclado latino no encuentra «日本語»
ni «Русский», y eso no es un fallo que se pueda arreglar desde aquí. La vía principal, y la que hay
que anunciar como tal, son las **flechas** y el lector de pantalla: el control expone su valor (el
idioma puesto) y `scripts/verificar-accesibilidad.ps1` lo comprueba.

Y el selector ofrece **solo los idiomas que ya tienen `.ftl`** (`Language::available`), no
los 76 de la lista: un idioma sin traducir aparecería con su nombre y hablaría en inglés,
que es peor que no poder elegirlo. La lista crece sola según se traducen.
