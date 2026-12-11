# ultra-ai-capabilities

Descubre **qué sabe hacer cada modelo** de un proveedor compatible con OpenAI: visión,
texto a voz, transcripción, embeddings, generación de imágenes, herramientas y
razonamiento. Lee el catálogo y, cuando algo queda a medias, **prueba el modelo de
verdad**.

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

## Lo que este crate no detecta todavía

Dos sub-habilidades quedan **fuera de alcance**, y conviene que no se pierda el motivo:

### 1. Transcripción con marcas de palabra (`+word`)

La sonda de STT comprueba que `POST /audio/transcriptions` responde 2xx con un WAV de
silencio. **No** envía `timestamp_granularities=["word"]`, así que un proveedor que
transcribe pero no da tiempos por palabra sale como «sí, transcribe». Para cerrar el hueco
hace falta una sonda extra que repita la petición con `timestamp_granularities=["word"]` y
`response_format="verbose_json"`, o un indicador manual en la configuración. Es barato y
está pendiente.

Esto importa porque `ultra-ai-config::Capability::SpeechToText` distingue
`TimestampNeed::Word` de `Segment` y de `None`, y hoy el descubrimiento no puede
alimentar esa distinción.

### 2. Clonación de voz en TTS

La sonda de TTS comprueba que `/audio/speech` acepta el modelo con una voz `alloy`. La
clonación es una propiedad del **proveedor** (endpoints del tipo `/audio/voices` o
`/audio/voice-cloning`), no del modelo, así que no se mete en `Capability` como si lo fuera.
Se resolverá en la capa de proveedor, junto a la política de enrutado.

## Sobre el vocabulario

Este crate tiene su propio `Capability`, que es un **eje de detección** sin parámetros.
`ultra_ai_config::Capability` es otra cosa: un **requisito con parámetros** (transcribir
*con* marcas de palabra, TTS *con* clonación) cuyo nombre viaja por el canal entre procesos y
por tanto es contrato. No son el mismo tipo y no se fusionan a la ligera: el mapeo entre los
dos llega cuando haya quien lo use.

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
