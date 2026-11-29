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
| **Mistral** | Se desconoce si devuelve `words` con `start`/`end` | **Sin medir: la cuenta no tiene facturación de transcripción** |
| **Whisper local** | **Sí las da desde el cambio de abajo**, con `--max-len 1` | Verificado en el código del motor |

### El motor local también las da, y no era obvio

La forma de pedírselas es `--max-len 1 --split-on-word`, y el nombre de la bandera engaña: en
el código de `whisper.cpp`, `token_timestamps` se activa cuando `max_len > 0`, así que
limitar el segmento a un carácter **es** la manera de pedir tiempos por palabra por línea de
comandos. Comprobado leyendo el propio `cli.cpp`, no por lo que sugiere el nombre.

El resultado es un `.srt` con **una palabra por subtítulo**: el dato bueno, y un subtítulo
ilegible. `ultra_core::en_lineas` los vuelve a juntar —corta en un hueco de 700 ms, en un
final de frase o a las doce palabras— y **la línea se queda con sus palabras dentro**. Los
tiempos de la línea salen de la primera y la última palabra, no de un cálculo aparte.

Así la cadena `+word` tiene **dos caminos reales**: Groq por HTTP y el motor local por
proceso. Sigue sin haber respaldo *entre proveedores distintos* —los dos modelos de Groq son el
mismo proveedor, y el local no releva a un remoto caído—, pero ya no depende de un solo camino.

La tabla de arriba es lo que dice la documentación. Lo que se **midió** está abajo, y no
coincide del todo con ella.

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

**Medida el 28 de noviembre de 2026**, con audio real (el fragmento de 13,86 MB) y las claves
del entorno, ejecutando el arnés.

| Proveedor | Resultado medido |
|---|---|
| **Groq** (`whisper-large-v3`) | ✅ **200**, **1527 palabras** con `start` y `end`; la primera fue «En» |
| **Mistral** (Voxtral) | ⚠️ **402** `billing_no_api_budget_configured` (código 2314) en todos sus modelos de transcripción |
| **Whisper local** | ❌ Su `.srt` no lleva marcas por palabra (formato, no defecto) |
| **OpenAI** | No medido: la cuenta no tiene clave de OpenAI |

**Consecuencia, y esta es la parte que importa:** la cadena `speech-to-text+word` tiene
**un solo proveedor: Groq**. Una capacidad que solo puede atender uno **no tiene respaldo**, y
eso no es un detalle: si Groq falla, no hay `+word`. Quien la pida tiene que poder saberlo, y
la aplicación debe decir «sin respaldo» en vez de fingir una cadena de dos.

**Sobre Mistral, con precisión.** El 402 **no** significa «no da marcas por palabra»: significa
que la llamada no llegó a transcribir. La cuenta **ve** los 17 modelos Voxtral —se comprobó
listándolos— pero el extremo de transcripción exige una suscripción que esta clave no tiene.
Así que Mistral queda **fuera de la cadena por no poder medirse**, que es distinto de quedar
fuera por no saber hacerlo, y no se puede afirmar ni lo uno ni lo otro hasta que la cuenta
tenga presupuesto de transcripción.

**Lo que falta para cerrarlo del todo:** repetir la medición de Mistral con una cuenta con
facturación de audio. El arnés ya está; es el mismo comando.

## El interruptor de la aplicación, y lo que bloquea

La aplicación de subtítulos pide al servicio la capacidad `speech-to-text+word` y hoy la
obtiene de Groq. Al conectar ese camino —paso 2.4— aparecieron **dos hechos** que hay que
resolver antes de dar el paso por bueno, y ninguno es de fontanería.

### 1. El modelo de datos no puede llevar las palabras

`CaptionEntry`, la línea de subtítulo de todo el programa, tiene **un inicio y un final, y
nada más** (`crates/ultra-core/src/caption.rs`). No hay dónde guardar una marca por palabra.

Consecuencia, dicha sin rodeos: si la aplicación pide `+word`, el servicio devuelve las
palabras —Groq devuelve 1527 en la medición— y la aplicación **las tira** al aplanar a líneas,
entonces la capacidad elegida **no cambia nada de lo que el usuario ve**. Pedir un dato para
descartarlo no es un respaldo: es una ilusión de respaldo.

**Decidido e implementado: la segunda.** Las palabras llegan al modelo.

* `CaptionEntry` tiene un campo `words` con las palabras y sus tiempos, y un tipo
  `CaptionWord`. Está **vacío** cuando la fuente no las da, y eso es el caso normal en cuanto
  se sale de Groq: el motor local produce un `.srt` y no las tiene.
* El analizador de `verbose_json` **ya no las tira**: las lee y las reparte entre las líneas
  por su intervalo —una palabra va a la línea donde **empieza** a decirse, que es lo que ve
  quien lee—, en un recorrido lineal porque los dos vienen ordenados.
* **La mejora que se nota**: al marcar un corte, si la línea trae palabras el tiempo se ajusta
  al borde de la palabra más cercana, así que el corte cae en el silencio entre palabras y
  nunca a mitad de una sílaba. Se **anuncia** con su hora: `status-mark-snapped`.

Lo que **no** cambia: el `.srt` exportado sigue llevando un inicio y un final por línea,
porque es lo que el formato tiene. Las palabras se usan para editar, no se escriben a disco, y
no hay cambio de formato ni de compatibilidad.

La vía descartada, y por qué: **aplanar a propósito** habría dejado la capacidad `+word`
pedida y luego tirada —el servicio devolviendo 1527 palabras para que el editor las ignorara—,
que es justo la ilusión de respaldo que este paso tenía que eliminar.

### 2. El respaldo de `+word` es de un solo proveedor

Groq es el único que las da hoy. Dentro de Groq sí hay **dos modelos** que las aceptan, lo que
da un respaldo parcial y conviene escribirlo con precisión:

| Modelo de Groq | Precio/hora | Velocidad | Tasa de error | Granularidades |
|---|---|---|---|---|
| `whisper-large-v3` | $0.111 | 189x | 10,3 % | segment, **word** |
| `whisper-large-v3-turbo` | $0.04 | 216x | 12 % | segment, **word** |

Son **el mismo proveedor con dos modelos**, así que no protegen contra que Groq falle o cambie
de condiciones: protegen contra que un modelo concreto desaparezca. Llamarlo «dos proveedores»
sería falso, y por eso la aplicación debe decir **«sin respaldo externo»** cuando la cadena
`+word` se apoya en un solo proveedor.

### El límite de 25 MB, y por qué no es un límite de duración

Groq impone **25 MB por petición** en el plan gratuito y 100 MB en el de pago; OpenAI, lo
mismo. Y no es un límite de tiempo: un WAV de 44,1 kHz y 16 bits gasta unos **10 MB por
minuto**, así que dos minutos y medio ya lo pasan, mientras que el mismo audio en MP3 de
32 kbps cabe holgado. Por eso lo primero no es partir, es **recodificar**.

El orden, en `ultra_tools::audio_largo`, y el orden importa:

1. **Recodificar** a 16 kHz mono y 32 kbps (`-ac 1 -ar 16000 -b:a 32k`). Es lo que el modelo
   usa de todas formas —Groq lo dice y lo hace por su cuenta— y baja el tamaño a una décima
   parte. Casi siempre basta, y no se toca nada si el audio ya cabe: recodificar lo que cabe
   solo añade una generación de pérdida.
2. **Partir**, solo si aun así no cabe, con **5 s de solapamiento** —más que la palabra más
   larga, menos que una frase— y los tiempos de cada trozo **desplazados por su principio**.
   Sin ese desplazamiento, cada trozo empezaría en cero y el subtítulo tendría todos los tiempos
   repetidos desde el principio: el fallo silencioso clásico del troceo.

Los trozos se sacan con `-c copy`, para no pagar una segunda generación de pérdida sobre voz
ya comprimida.

**Lo que queda pendiente, y se dice**: el corte es por tiempo fijo, no por silencios. Lo natural
sería usar `silencedetect` de `ffmpeg` y cortar en las pausas de quien habla, que es donde
una frase se puede partir sin que se note. Es una mejora declarada, no implementada.

### 3. La compatibilidad, con fecha

El camino antiguo —`providers.json` y el crate `ultra-ai`— **sigue funcionando** mientras se
conecta el nuevo. Se queda como **modo de compatibilidad hasta el 31 de marzo de 2027**, y el
acuerdo es este:

* la aplicación intenta **primero** el servicio central;
* si no está, y la fecha no ha pasado, usa el camino antiguo y **lo dice** en el estado: no es
  lo mismo «transcrito por el servicio» que «transcrito por el camino antiguo, que se retira»;
* pasada la fecha, el camino antiguo **deja de intentarse** y el mensaje explica qué hacer.

Una fecha y no un «por si acaso»: un modo de compatibilidad sin caducidad es un segundo camino
que nadie retira.

## Quién hace qué: la frontera del servicio

Hay una división que decide casi todo lo demás, y conviene tenerla escrita porque es fácil de
romper sin darse cuenta:

`@text
ultra-ai-settings  configura
ultra-ai-daemon    transporta y enruta
ultra-captions     edita y exporta
`@

**El servicio no monta subtítulos.** Devuelve el cuerpo del proveedor **tal como llegó** —sus
segmentos, sus palabras, sus tiempos— y nada más. No agrupa palabras en líneas, no decide dónde
corta una frase y **no produce un `.srt`**. Todo eso es edición, y la edición es de la
aplicación.

Esto no es purismo: si el servicio agrupara, la decisión de cómo se lee un subtítulo viajaría al
único sitio del que no puede salir, porque un cambio de criterio obligaría a tocar el daemon que
comparten todas las aplicaciones.

### Qué se corrigió

La primera versión de este paso hacía justo lo contrario en un punto: el adaptador del motor
local lo invocaba con `--output_format srt` y **devolvía el `.srt`** como respuesta. Eso
ponía la agrupación en líneas dentro del servicio.

Ahora:

* el motor local se invoca con `--output_format json` (`-oj`), y el servicio entrega ese JSON
  sin tocarlo;
* los tiempos por palabra se siguen pidiendo con `--max-len 1 --split-on-word`, que además
  **activa `token_timestamps`** en whisper.cpp;
* **agrupar en líneas es del cliente**: `ultra_core::en_lineas`, con sus criterios —pausas de
  700 ms, final de frase, doce palabras—, y da igual que las palabras vengan de Groq sin
  segmentos o del motor local como un segmento por palabra;
* **exportar a SRT es solo de la aplicación**, y solo al guardar.

El contrato queda escrito en `ultra_ai_proto::TranscriptionBody`, con las dos formas que hay
que saber leer: `OpenAiVerboseJson` (`segments` y `words`) y `WhisperCppJson`
(`transcription` con `offsets` en milisegundos). El cliente acepta las dos.

### Lo que esto deja pendiente, y es de otro sitio

La interfaz de edición actual —lista de tiempos con una caja de texto por línea— está pensada
para un subtítulo por líneas. Con marcas por palabra, el modelo editable natural sería un árbol
—audio, segmentos, palabras—, y eso **cambia la interfaz de edición**. Es trabajo de
ultra-captions y no del servicio: lo que el servicio debe hacer, y hace desde ahora, es entregar
el JSON estructurado para que esa decisión se pueda tomar sin volver a tocar el transporte.

## La verificación con el motor de verdad: lo que se midió, y lo que se aprendió

### Cómo descargarlo, para poder repetirlo

El binario y el modelo **no se versionan**: viven en `target/whisper-test/`, que ya está
ignorado por git. Para reproducirlo:

`@powershell
New-Item -ItemType Directory -Force -Path target/whisper-test | Out-Null
Invoke-WebRequest -Uri https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip -OutFile target/whisper-test/whisper-bin-x64.zip
Expand-Archive target/whisper-test/whisper-bin-x64.zip -DestinationPath target/whisper-test/bin
Invoke-WebRequest -Uri https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin -OutFile target/whisper-test/ggml-base.bin
`@

Y para transcribir:

`@powershell
target/whisper-test/bin/Release/whisper-cli.exe -m target/whisper-test/ggml-base.bin \
  -f <audio.wav> -oj -of target/whisper-test/salida/charla -ml 1 -sow -l es
`@

Son 8,7 MB de binario y 141 MB del modelo `base`. Con el fragmento de 7m33s tardó **59,9 s** en
un equipo sin GPU.

### Dos cosas que estaban mal y se vieron al ejecutarlo

**1. Las banderas de salida no son las que creía.** `--output_format json --output_dir X` **no
existen** en el motor actual: la salida se elige con banderas booleanas (`-oj`) y el destino con
`-of`. Con las que tenía escritas, el binario **imprime la ayuda y no escribe nada** — que es
peor que fallar, porque parece que funciona. Corregido en el adaptador.

**2. El JSON no está anidado donde supuse.** `transcription` va en la **raíz**, y `result`
solo lleva `language`:

`@json
{"systeminfo": "...", "model": {...}, "params": {...},
 "result": {"language": "es"},
 "transcription": [{"timestamps": {...}, "offsets": {"from": 50, "to": 430}, "text": " En"}]}
`@

El analizador acepta **las dos formas** —la de raíz y la anidada—, y esa decisión fue la que
salvó el paso cuando la segunda suposición resultó falsa.

Los `offsets` vienen en **milisegundos** (el motor multiplica por diez unos centisegundos), y con
`--max-len 1` hay **un segmento por palabra**: 1541 en el fragmento.

### Lo medido, por los dos caminos

| Camino | Lo que devuelve | Palabras | Líneas del cliente |
|---|---|---|---|
| **Groq** (`whisper-large-v3`) | `words` sin `segments` | 1527 | **173** |
| **Local** (`ggml-base`, `-ml 1 -sow`) | `transcription` con 1541 segmentos | 1541 | **165** |

Los dos producen líneas **con** palabras, y el número difiere —173 frente a 165— porque **la
agrupación es del cliente** y los dos motores cortan distinto. Eso no es un fallo: es
exactamente la frontera que se buscaba.

Se comprobó además, sobre el resultado real, que **cada palabra cae dentro del intervalo de su
línea**: si los tiempos se desplazaran mal al agrupar, eso lo delataría.

### La frontera, otra vez y con datos

`@text
daemon   devuelve el JSON del proveedor, sin tocarlo  (ni líneas ni SRT)
cliente  agrupa las palabras en líneas               (ultra_core::en_lineas)
app      exporta a .srt                              (solo al guardar)
`@

### Lo que queda sin medir

El camino local **no se ejecuta en la integración continua**: no hay binario ni modelo allí, y
descargar 150 MB en cada compilación no es razonable. Hay una prueba que lee el JSON real si
existe y **se salta sola si no** —así no falla por lo que no depende del código—, y la verificación
de verdad es la de esta página, hecha a mano.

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