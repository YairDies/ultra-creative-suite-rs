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
