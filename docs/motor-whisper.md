# El motor de Whisper: por qué es externo, y qué haría falta para cambiarlo

## La decisión

**Opción C**: el motor de transcripción no se compila ni se enlaza con la suite. La aplicación
busca un ejecutable de `whisper.cpp` ya instalado —junto a sus propios ejecutables o en el
`PATH`— y lo invoca. Lo que la suite **sí** hace por su cuenta es descargar los **modelos GGML**
y **FFmpeg**, que no dependen del motor.

El código de la búsqueda es `find_whisper`, en `crates/ultra-ai/src/local.rs`, y ya existía:
lo que añade esta fase es la descarga automática de lo que rodea al motor.

## Por qué no se compila el motor

El proyecto decidió no compilar C en Windows, y está escrito en `crates/ultra-ai/Cargo.toml`:
el proveedor criptográfico de `rustls` compila C, y «compilar C en Windows depende de que el
entorno de Visual Studio esté bien puesto». Un usuario de escritorio que instala un editor de
subtítulos no tiene por qué tener un compilador, ni un SDK, ni CMake.

Un motor enlazado obligaría a todo eso **en cada equipo donde se compile la aplicación**, y
también en la integración continua de las dos plataformas.

## Lo que se investigó antes de decidir

### `oxiwhisper`: era justo lo que hacía falta, y ya no se puede usar

Se examinaron las versiones publicadas en crates.io, una por una:

| Versión | Retirada (*yanked*) | Licencia | Qué es |
|---|---|---|---|
| 0.1.0 | **sí** | Apache-2.0 | Motor de Whisper en Rust puro |
| 0.1.1 | **sí** | Apache-2.0 | Motor de Whisper en Rust puro |
| 0.1.2 | **sí** | Apache-2.0 | Motor de Whisper en Rust puro |
| 0.0.1 | no | **BUSL-1.1** | «Transitional release with no code» |

La 0.1.2 cumplía **todo** lo que se pedía: Apache-2.0 —compatible con la GPL-3.0 de este
proyecto—, «Pure Rust Whisper speech-to-text inference engine with zero C/C++ dependencies»,
carga de modelos **GGML**, y **marcas de tiempo por palabra** (`WordSegment` y
`WordTimedTranscript`, con un módulo `word_timestamps` y otro `dtw`).

El problema es la última columna: **las tres versiones útiles están retiradas**, y la única que
se puede instalar es la 0.0.1, que está bajo **BUSL-1.1** —una licencia que no es de código
abierto— y **no tiene código**. Es decir: el autor pasó de Apache-2.0 a BUSL y retiró lo
anterior.

La consecuencia práctica: `cargo` no puede resolver una versión retirada, y aunque pudiera,
depender de una versión que su autor ha retirado no es algo que se le haga a un proyecto que se
distribuye.

**Esto es una puerta que puede volver a abrirse.** El código existe y era Apache-2.0. Si el
autor publica una versión Apache otra vez —o si se toma el último commit con esa licencia—, la
Opción D sin compilar C vuelve a estar sobre la mesa, y es la mejor de todas. Conviene volver a
mirarlo de vez en cuando.

### Las otras candidatas que se descartaron

* `whisper-rs` (y por tanto `car-whisper`, que lo envuelve): compila `whisper.cpp` con CMake
  y, además, `car-whisper` fija `rustls` a mano en su `reqwest` —`default-features =
  false, features = ["rustls-tls"]`— y no tiene ninguna feature con la que apagarlo. Trae C por
  los dos lados.
* `candle`: Rust puro y licencia compatible, pero los pesos son **safetensors**, no GGML, y las
  marcas por palabra no vienen hechas: habría que implementar el alineado. Es otro proyecto, no
  una dependencia.

## Las marcas por palabra: quién las da, y cómo se sabe

La capacidad `speech-to-text+word` —subtítulos con tiempos **por palabra**, no por línea—
solo la puede servir quien de verdad devuelva ese dato. Pedirlo no es tenerlo: cada proveedor
decide si lo devuelve, y un `.srt` sin tiempos por palabra es un subtítulo que no sirve para
lo que se le pide. Por eso esto **se mide**, no se supone.

El arnés está en `crates/ultra-ai-providers/tests/marcas_por_palabra.rs`, marcado
`#[ignore]` porque sale a internet y gasta cuota: una prueba que necesita una clave ajena y
una red libre no es una prueba, es una lotería. Se ejecuta a mano:

`@text
cargo test -p ultra-ai-providers --test marcas_por_palabra -- --ignored --nocapture
`@

Hace la llamada real con el adaptador de verdad —no con una petición escrita a mano—, así que
mide lo que el programa hará y no una idea de lo que hace. El audio se toma de
`ULTRA_AI_AUDIO_PRUEBA` o del fragmento con el que se verificó, y es voz real: un tono
sintético puede transcribirse como nada y falsear el resultado.

### Lo que se sabe de cada uno

| Proveedor | Cómo devuelve las palabras | Estado |
|---|---|---|
| **Groq** | `verbose_json` **y** `timestamp_granularities[]=word`; con `response_format=json` el campo `words` no aparece | Documentado por Groq |
| **OpenAI** | `verbose_json` **y** `timestamp_granularities=["word"]`, **fijando `whisper-1`**: es el único modelo que acepta granularidades | Documentado por OpenAI |
| **Mistral** | Se desconoce si devuelve `words` con `start`/`end` | **Sin medir** |
| **Whisper local** | **No las da**: el `.srt` lleva un principio y un final **por línea** | Medido: es su formato |

Dos consecuencias que no se dejan implícitas:

* **El local queda fuera de la cadena `+word`** salvo que se cambie el formato de salida.
  No es un defecto del motor: el `.srt` es el formato correcto para un subtítulo, y
  precisamente por eso no lleva más tiempos de los que un reproductor necesita. Para entrar
  habría que pedirle al motor `--output_format json` y leer su campo `tokens`, que sí trae
  tiempos por token; eso es un cambio de formato, no de motor, y va anotado en
  `ultra_ai_providers::local`;
* **Mistral no entra hasta que se mida.** Su documentación no lo aclara, y darlo por bueno
  por parecido con OpenAI es exactamente el fallo silencioso que esto existe para evitar: la
  cadena `+word` se llenaría de un proveedor que devuelve segmentos, y el subtítulo saldría
  sin marcas por palabra sin que nadie supiera por qué.

### Estado de la medición

**Pendiente. No ejecutada todavía.**

La última vez que se intentó, `GROQ_API_KEY`, `MISTRAL_API_KEY` y `TOKENHARBOR_API_KEY`
**no estaban en el entorno**: el arnés lo dice («ausente: no se mide») y no falla, que es el
comportamiento correcto. En ese mismo entorno sí había un `OPENAI_BASE_URL` apuntando a un
servicio compatible de terceros, que respondió **401** sin clave.

Cuando se ejecute, el resultado se escribe **aquí y en el registro de proveedores**, con la
fecha. Si Mistral no devuelve `words`, queda fuera de la cadena `+word` y se dice; si
resulta que la cadena `+word` se queda con un solo proveedor, también se dice, porque una
capacidad que solo puede atender uno no es una capacidad de respaldo.

## Qué haría falta para pasar a un motor enlazado (Opción D)

1. **Decidir que se acepta compilar C y C++**, y escribirlo: hoy la decisión contraria está
   documentada y esta la revierte.
2. **Preparar los tres entornos**: Visual Studio con la carga de trabajo de C++ en Windows —ver
   `docs/entorno-windows.md`—, y CMake más `libclang` en Linux para los `-sys` que usan
   `bindgen`.
3. **Añadir esos pasos a la integración continua**, que hoy no los tiene porque no le hacen
   falta.
4. **Medir cuánto tarda la compilación** y decidir si compensa en cada cambio.
5. Sustituir `find_whisper` por el motor enlazado, conservando el respaldo externo mientras
   convivan.
6. Comprobar que las **marcas por palabra** siguen saliendo: es el requisito que hace falta para
   cortar frases, y no todos los motores lo dan.

## Lo que no cambia con la decisión

La descarga de **modelos GGML** desde `ggerganov/whisper.cpp` en Hugging Face es independiente
del motor, y se hace con `reqwest` + `native-tls`, sin compilar C. Los mismos ficheros que
descarga la aplicación son los que consume cualquier motor que hable GGML, así que el día que se
cambie de motor, los modelos ya descargados siguen sirviendo.