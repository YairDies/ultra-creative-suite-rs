# ultra-ai-capabilities

Descubre **qué sabe hacer cada modelo** de un proveedor compatible con OpenAI: visión,
texto a voz, transcripción, **transcripción con marcas de tiempo por palabra**,
embeddings, generación de imágenes, herramientas y razonamiento. Lee el catálogo y, cuando
algo queda a medias, **prueba el modelo de verdad**.

La regla que gobierna todo: **«desconocido» nunca se convierte en «no»**. Un 401, un 402,
un 403, un 429 o un 5xx significan *no se pudo determinar*, jamás *no lo soporta*. El caso
que la inspiró: Mistral contesta 429 con `x-ratelimit-limit-req-minute: 0` para los modelos
que no están en tu plan, y 402 cuando la cuenta no tiene presupuesto. Nada de eso es «este
modelo no hace TTS».

## Las dos fases

1. **El catálogo** (`GET {base}/models`). El estándar OpenAI solo garantiza `id`; todo lo
   demás cada proveedor lo inventa. Se reconocen las variantes reales: el objeto
   `capabilities` de Mistral, `architecture.input_modalities` de OpenRouter, `task.name`
   de Cloudflare, las modalidades sueltas de DeepSeek y los campos de los agregadores.
2. **Las pruebas.** Solo se sondea lo que quedó desconocido, con la petición más pequeña
   posible: un PNG de 1×1 para visión, una herramienta trivial para `tools`, un WAV de 0,1 s
   de silencio para transcripción. Las familias de endpoints (TTS, STT, embeddings,
   imágenes) se comprueban **una sola vez por proveedor**: si `/audio/speech` no existe,
   ninguna capacidad TTS puede estar y se marcan todas de golpe.

### La tabla de veredictos

| Respuesta | Veredicto | Por qué |
|---|---|---|
| `200-299` | **sí** | funcionó |
| `400/422` que mencione la modalidad | **no** | el único negativo fiable |
| `404` con «unknown endpoint» | **no** | la familia no existe |
| `404` sin pista | **?** | puede ser el modelo, no la capacidad |
| `401`, `402`, `403`, `429`, `5xx` | **?** | no se pudo preguntar |

## Uso

```rust
use ultra_ai_capabilities::{Capability, DiscoveryOptions, Tri, discover};

let opciones = DiscoveryOptions::for_provider("https://api.mistral.ai/v1", clave);
let informe = discover(opciones).await?;

for modelo in &informe.models {
    if modelo.value(Capability::Vision) == Tri::Yes {
        // este modelo puede mirar imágenes, y no solo porque lo diga su nombre
    }
}
```

`discover` es `async` pero **no crea ningún runtime**: quien llama decide dónde se ejecuta.
El crate tampoco escribe por la salida estándar ni por la de error: los motivos viajan en el
informe (`warnings` y la evidencia de cada capacidad).

Para cancelar desde fuera, con la característica `cancel`:

```rust
let informe = discover_with_cancel(opciones, testigo).await;
```

## Las marcas de tiempo por palabra (`+word`)

Es la sub-habilidad que más caro sale confundir, así que tiene sonda propia y regla propia.

`probe_stt_words` repite la petición de transcripción con `response_format="verbose_json"`
y `timestamp_granularities[]="word"`. **No basta con que responda 2xx**: se mira el cuerpo, y
tiene que traer el campo de palabras (`words` o `word_segments`). Un proveedor puede aceptar
el parámetro y **ignorarlo en silencio**, y dar ese 200 por bueno llenaría la cadena `+word`
con quien no puede cumplirla. De ahí las tres respuestas posibles:

| Respuesta | Veredicto | Por qué |
|---|---|---|
| 2xx **con** campo de palabras | **sí** | hizo lo que se le pidió |
| 2xx **sin** campo de palabras | **?** | respondió, pero no consta que diera tiempos |
| 400 que nombra `timestamp`, `granularit` o `verbose_json` | **no** | el único negativo fiable |

Y una dependencia entre capacidades: sin transcripción base **no** puede haber marcas por
palabra. Si la base se niega, las marcas son un **no**, porque hay motivo. Si la base queda
**sin determinar** —un 401, un 429—, las marcas quedan **desconocidas**, no negadas: no se sabe,
y decir «no» sería justo colapsar lo desconocido en un no.

Esto es lo que permite alimentar `ultra-ai-config::Capability::SpeechToText`, que distingue
`TimestampNeed::Word` de `Segment` y de `None`.

## Lo que este crate no detecta

### Clonación de voz en TTS

La sonda de TTS comprueba que `/audio/speech` acepta el modelo con una voz `alloy`. La
clonación es una propiedad del **proveedor** (endpoints del tipo `/audio/voices` o
`/audio/voice-cloning`), no del modelo, así que no se mete en `Capability` como si lo fuera.
En el puente hacia la configuración se traduce a `voice_cloning: false`; subirlo a mano es
cosa de la interfaz, no del descubrimiento.

## Sobre el vocabulario

Este crate tiene su propio `Capability`, que es un **eje de detección** sin parámetros.
`ultra_ai_config::Capability` es otra cosa: un **requisito con parámetros** (transcribir
*con* marcas de palabra, TTS *con* clonación) cuyo nombre viaja por el canal entre procesos y
por tanto es contrato. No son el mismo tipo y no se fusionan a la ligera: el mapeo entre los
dos vive en `bridge.rs`, y su resultado se guarda en
`ultra_ai_config::SuiteConfig::model_capabilities`.

### Lo que falta, y es de la fase siguiente

**Nadie llama todavía a `discover()` desde la aplicación.** El crate está terminado y probado,
pero sin ese gancho el descubrimiento solo se puede lanzar a mano. El sitio es
`GuardarProveedor` en `ultra-ai-settings`: al guardar un proveedor con su clave, tendría que
lanzar el descubrimiento en un hilo propio (el crate **no** crea runtime), quedarse con
`model_capabilities_from_report` y escribirlo en `SuiteConfig::model_capabilities` antes de
guardar. A partir de ahí la validación empieza a ser por modelo sin que nadie configure nada.

## De dónde sale

Es la extracción de la herramienta `modelcap` (un binario aparte, sin los formatos de salida
ni la línea de órdenes) a una biblioteca del workspace. Al moverla aparecieron **dos fallos
reales** que el binario tenía y que aquí quedan corregidos y probados:

1. La detección por `task.name` de Cloudflare buscaba `speech-recognition`, con guion, pero
   Cloudflare publica `Automatic Speech Recognition`, con espacios: no reconocía la forma que
   su propio README daba como ejemplo.
2. `normalize_base` miraba `/v1` antes de quitar `/models`, así que una dirección pegada
   como `.../v1/models` se quedaba tal cual y se pedía `.../v1/models/models`.

## Licencia

GPL-3.0-or-later, la del workspace al que pertenece.
