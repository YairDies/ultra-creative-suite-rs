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

Con eso la lista pasa de 85 a **81 idiomas**, más los tres que ya hay.

Un aviso sobre el noruego, porque tu duda era razonable: bokmål y nynorsk **no son variantes
del mismo idioma, son dos estándares escritos distintos**, con gramática y vocabulario
propios. Se parecen en la pantalla, pero no son lo mismo. Aplico tu regla y me quedo con
bokmål; si algún día quieres los dos, es legítimo y solo es una fila más.
