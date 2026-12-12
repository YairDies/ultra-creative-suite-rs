# ultra-ai-providers

Los adaptadores que hablan con cada proveedor: el repartidor decide si un escalón es local o
remoto, y cada adaptador sabe cómo se le pide a ese dialecto.

## El idioma de la tarea

La aplicación que pide una tarea puede decir en qué idioma quiere el resultado
(`InferenceRequest.language`, ISO-639-1 de dos letras). El servicio lo valida y lo pasa a los
adaptadores como argumento de `Backend::call`, **fuera** del cuerpo del proveedor: el cuerpo
es del proveedor, y el idioma es una decisión de quien pide.

Qué hace cada uno:

| Operación | Qué se hace con el idioma |
|---|---|
| Transcripción | Se manda como `language` en el multipart. **Solo si está**: mandarlo vacío o con «auto» hace que unos proveedores devuelvan 400 y que otros se confundan, así que la auto-detección se pide callando. |
| Conversación (visión) | Se añade «Responde en {lang}.» al mensaje de sistema, o se crea uno si no lo hay. Sin esto, una ventana en español describe la imagen en inglés, porque el modelo contesta en el idioma que le parece. |
| Síntesis de voz | El idioma **llega** al adaptador y **no se manda**. Ver abajo. |

Si la tarea no trae idioma, no se inventa ninguno: cada adaptador hace lo que hacía antes.

### La limitación de la síntesis de voz, sin adornos

El dialecto compatible con OpenAI **no declara un parámetro de idioma** en `/audio/speech`: el
idioma se deduce del texto que se le da, y las voces no están repartidas por idioma de forma
fiable. Por eso el adaptador:

* **No manda** `language` en el cuerpo. Un campo que el proveedor no conoce no se ignora:
  devuelve 400, y ese 400 gastaría un escalón de la cadena —conmutaría a otro proveedor— por un
  dato que nadie iba a leer. Hay una prueba que lo fija, para que nadie lo «arregle» mandándolo.
* **No elige la voz por idioma.** Las voces de este dialecto no están segmentadas por idioma, y
  un mapa nuestro acertaría unas veces y fallaría otras en silencio. La voz se pide explícita
  (`voz`) y, si no, se usa `alloy`.

**Lo que sí queda resuelto**: el idioma ya viaja hasta ese punto. El día que un proveedor acepte
un parámetro de idioma en la síntesis, se añade en el adaptador y **no hay que reabrir el
contrato** ni tocar a las aplicaciones, porque el dato ya está ahí.

Para voces en otros idiomas, hoy: elegir un proveedor cuyo TTS lo soporte, o pedir la voz
explícitamente.

### Lo que no hay todavía

El adaptador de síntesis **existe** (`Peticion::Sintetizar` → `/audio/speech`, con
modelo, texto y voz), pero **no hay ninguna aplicación que lo use**: `ultra-doblaje` está
en el catálogo de aplicaciones y todavía no pide nada. La pieza que hacía falta para que el
idioma no obligue a reabrir nada es esta; la aplicación es su propia fase.
