# Revisión nativa pendiente

**Fecha: 1 de diciembre de 2026.**

Lo que queda en la fase de traducciones y **no puedo cerrar yo**: casos escritos con el mejor criterio
disponible, pero que necesitan a alguien que hable la lengua. No bloquean el cierre de la fase: están
identificados, uno a uno, con su criterio de verificación. Lo que no se hace es darlos por buenos.

---

## 1. Idiomas que no separan palabras con espacios

**th (tailandés), lo (lao), km (jemer).**

Estas tres lenguas no separan palabras con espacios; se usan espacios **entre cláusulas**, no dentro de
la frase. La clave larga es `status-word-no-fallback`, que tiene dos oraciones con una subordinada:

| Idioma | Clave afectada | Qué es dudoso |
|---|---|---|
| th | `status-word-no-fallback` | dónde cortar entre «การถอดความระดับคำ» y «ไม่มีการสำรองภายนอก», y si la subordinada necesita espacio propio |
| lo | `status-word-no-fallback` | igual, y además si «ຫາກ Groq ບໍ່ພ້ອມໃຊ້ງານ» debe ir separado de la principal |
| km | `status-word-no-fallback` | el jemer sí usa espacios entre sintagmas; lo dudoso es cuántos y dónde |

**Por qué no lo detecta ninguna prueba.** La prueba de huecos comprueba los `{ $count }`; no mira la
segmentación. Un corte mal puesto no rompe nada: lo lee mal un lector de pantalla y nadie se entera.

**Cómo se verifica.** Con un hablante nativo de cada lengua leyendo la interfaz en voz alta y
confirmando que (a) entiende la frase sin releerla, y (b) la pausa que marca el lector de pantalla cae
donde debe. Alternativamente, pasar el texto por un segmentador de palabras del idioma (ICU trae
diccionarios para th y km) y comparar la segmentación con los espacios escritos.

---

## 2. Lenguas con mutaciones iniciales

**cy (galés), ga (irlandés), gd (gaélico escocés).**

Las tres cambian la primera consonante de una palabra según lo que la precede. Se copió la pauta que ya
usaban los ficheros, pero hay puntos donde la regla depende del contexto y no puedo garantizarlos:

| Idioma | Clave | Forma escrita | Qué es dudoso |
|---|---|---|
| cy | `settings-api-key-save` | «Cadw **yng nghylch** allweddi'r system» | nasalización tras *yn* (yn → yng ante c, cylch → nghylch). Es la regla esperada, pero no verificada |
| cy | `settings-api-key-forget` | «Dileu **o gylch** allweddi'r system» | mutación suave tras *o* |
| cy | `settings-api-key-stored` | «Wedi'i **gadw** yng nghylch…» | mutación suave tras *i* |
| ga | `settings-api-key-save` | «Sábháil **i bhfáinne** eochracha an chórais» | eclipsis tras *i* (fáinne → bhfáinne) |
| ga | `settings-api-key-forget` | «Bain **de fháinne** eochracha an chórais» | lenición tras *de* |
| ga | `status-mark-snapped` | «chuig **an bhfocal** is gaire» | eclipsis tras *an* con f inicial |
| gd | `settings-api-key-save` | «Sàbhail **ann am fàinne-iuchrach** an t-siostaim» | *ann am* ante f, y el genitivo definido *an t-siostaim* |
| gd | `settings-api-key-forget` | «**bho fhàinne-iuchrach** an t-siostaim» | lenición tras *bho* |
| gd | `status-mark-snapped` | «chun **an fhacail** as fhaisge» | lenición en genitivo tras *an* |

**Cómo se verifica.** Un hablante nativo de cada una revisando las quince claves nuevas. No sirve un
corrector ortográfico: las formas mutadas son palabras válidas, solo que en otro contexto gramatical.

---

## 3. El plural real: por qué no está hecho

Está pedido y **no es un cambio de dos ficheros de código**. Al analizarlo resultó que convertir
`settings-connection-ok` a `{ $count -> … }` obliga a escribir las **formas de plural correctas en los 74
idiomas**, y no son las mismas: alemán y neerlandés usan one/other; ruso, polaco, checo y eslovaco usan
cuatro categorías; el rumano tres; el japonés y el coreano una sola. Son **74 decisiones lingüísticas**, no
un guion.

Y hay un acoplamiento que impide hacerlo por partes: **los `.ftl` son compartidos por las dos ventanas**, y
el GTK sustituye `{ $count }` como texto literal. En cuanto la plantilla pase a ser un `select`, esa
sustitución deja de encontrar el marcador y el GTK anunciaría el `select` en crudo. Es decir: plantillas y
las dos plataformas tienen que cambiar **en el mismo commit**, o no cambia ninguna.

**El camino que sí permite avanzar por partes**, para la próxima sesión:

1. Primer paso, seguro: las plantillas pasan a escribir el número con `{ $count_text }` en vez de `{ $count }`,
   y los puntos de llamada pasan **los dos** valores (`$count` como número y `$count_text` como texto). El GTK
   sigue funcionando porque su sustitución literal solo cambia de marcador, y desaparece el problema de
   formato de números en todos los idiomas.
2. Segundo paso: añadir el `select` por idioma, empezando por los cuatro que ya tienen verificación definida
   (inglés 1 model/2 models, español 1 modelo/2 modelos, ruso 1/2/5 модель/модели/моделей), y seguir con el
   resto. Aquí el GTK ya no necesita cambios: solo formatea el número.

**Criterio de verificación:** las formas de cada idioma, comprobadas con los números 1, 2 y 5. Si alguna no
es la correcta, el plural no está bien.

---

## 4. Lo que no entra aquí

El resto de las 74 lenguas no tiene deuda de hablante nativo conocida. Las 50 cadenas que siguen iguales al
inglés son **casos documentados y justificados** en `docs/traducciones-pendientes.md`: nombres propios y
palabras que son la forma correcta en su lengua («Model», «Text», «Start», «Error»).

**Estas deudas no bloquean el cierre de la fase de traducciones.** Están identificadas, con su criterio de
verificación, y lo que queda es que alguien que hable cada lengua las confirme.