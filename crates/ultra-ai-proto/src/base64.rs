//! Base64 estándar, para que los bytes crucen el contrato sin multiplicarse.
//!
//! # Por qué hace falta
//!
//! `serde_json` escribe un `Vec<u8>` como un **array de números**: cada byte pasa a ocupar entre
//! dos y cuatro caracteres. Y lo peor no es eso, sino que **cada nivel de JSON lo vuelve a
//! hacer**: una petición de transcripción va envuelta tres veces (sobre → petición de inferencia
//! → petición del adaptador), así que el audio salía multiplicado por **45**.
//!
//! Medido el 13 de diciembre de 2026 con el fichero que lo destapó: un MP4 de 40,7 MiB producía
//! un sobre de **1,85 GB** contra un límite de 64 MiB en el transporte. La transcripción no podía
//! funcionar nunca, y el síntoma era una ventana que se quedaba en «Transcribiendo…» mientras
//! armaba gigabytes de texto que iban a ser rechazados.
//!
//! En base64 el factor es 4/3 por nivel, 2,37 para los tres. Con eso, y con el audio ya
//! comprimido, un sobre cabe de sobra.
//!
//! # Por qué se escribe aquí y no se trae una crate
//!
//! Son unas sesenta líneas, y una dependencia nueva en el candado hay que justificarla: el
//! candado es también el del paquete de Flatpak. La misma razón por la que el codificador vivía
//! en `ultra-ai-bus` hasta ahora; se ha movido aquí porque **lo necesitan los dos lados** —quien
//! escribe el sobre y quien lo lee—, y dos copias de la misma regla acaban discrepando.

/// El alfabeto estándar de base64, con `+` y `/`.
const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Codifica en base64 estándar, con relleno.
#[must_use]
pub fn codificar(datos: &[u8]) -> String {
    let mut salida = String::with_capacity(datos.len().div_ceil(3) * 4);
    for trozo in datos.chunks(3) {
        let b = [
            trozo[0],
            *trozo.get(1).unwrap_or(&0),
            *trozo.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);

        salida.push(ALFABETO[(n >> 18) as usize & 63] as char);
        salida.push(ALFABETO[(n >> 12) as usize & 63] as char);
        salida.push(if trozo.len() > 1 {
            ALFABETO[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        salida.push(if trozo.len() > 2 {
            ALFABETO[n as usize & 63] as char
        } else {
            '='
        });
    }
    salida
}

/// Descodifica base64 estándar, y **rechaza** lo que no lo sea.
///
/// Es estricto a propósito: esto lee lo que llega por el canal, y un texto mal formado tiene que
/// salir como un motivo en palabras y no como bytes a medias que luego revientan más lejos, donde
/// ya no se sabe de dónde venían.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el texto no mide un múltiplo de cuatro, si trae un
/// carácter que no es de base64, o si el relleno no está al final.
pub fn decodificar(texto: &str) -> Result<Vec<u8>, String> {
    let crudo = texto.as_bytes();
    if !crudo.len().is_multiple_of(4) {
        return Err(format!(
            "el texto en base64 mide {} caracteres, y tiene que ser múltiplo de cuatro",
            crudo.len()
        ));
    }

    let (trozos, resto) = crudo.as_chunks::<4>();
    debug_assert!(resto.is_empty(), "ya se comprobó que es múltiplo de cuatro");

    let mut salida = Vec::with_capacity(trozos.len() * 3);

    for (numero, trozo) in trozos.iter().enumerate() {
        let es_el_ultimo = numero + 1 == trozos.len();
        let mut relleno = 0_usize;
        let mut n: u32 = 0;

        for (indice, caracter) in trozo.iter().enumerate() {
            // El relleno solo puede estar en las dos últimas posiciones del último trozo; en
            // cualquier otro sitio no está rellenando nada.
            let valor = match caracter {
                b'A'..=b'Z' => caracter - b'A',
                b'a'..=b'z' => caracter - b'a' + 26,
                b'0'..=b'9' => caracter - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' if es_el_ultimo && indice >= 2 => {
                    relleno += 1;
                    0
                }
                _ => {
                    return Err(format!(
                        "«{}» no es un carácter de base64 (trozo {numero}, posición {indice})",
                        *caracter as char
                    ));
                }
            };
            n = (n << 6) | u32::from(valor);
        }

        // Un solo `=` rellena la última posición; dos, las dos últimas. Cualquier otra
        // colocación deja el trozo incompleto, y decodificarlo daría bytes que nadie escribió.
        let bien_rellenado = match relleno {
            0 => true,
            1 => trozo[3] == b'=',
            _ => trozo[2] == b'=' && trozo[3] == b'=',
        };
        if !bien_rellenado {
            return Err(format!(
                "el relleno de base64 del trozo {numero} está mal colocado"
            ));
        }

        let bytes = [
            ((n >> 16) & 0xFF) as u8,
            ((n >> 8) & 0xFF) as u8,
            (n & 0xFF) as u8,
        ];
        salida.extend_from_slice(&bytes[..3 - relleno]);
    }

    Ok(salida)
}

/// El módulo que se pone en `#[serde(with = ...)]` para que un `Vec<u8>` viaje en base64.
///
/// Se usa como:
///
/// ```ignore
/// #[serde(default, with = "crate::base64::en_base64")]
/// pub body: Vec<u8>,
/// ```
pub mod en_base64 {
    use serde::{Deserialize, Deserializer, Serializer};

    /// Escribe los bytes como una cadena en base64.
    ///
    /// # Errors
    ///
    /// Devuelve el error del serializador, que es quien sabe qué salió mal.
    pub fn serialize<S: Serializer>(datos: &[u8], serializador: S) -> Result<S::Ok, S::Error> {
        serializador.serialize_str(&super::codificar(datos))
    }

    /// Lee una cadena en base64 y devuelve sus bytes.
    ///
    /// # Errors
    ///
    /// Devuelve el motivo ya en palabras si no es una cadena o si no es base64 válido.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializador: D) -> Result<Vec<u8>, D::Error> {
        let texto = String::deserialize(deserializador)?;
        super::decodificar(&texto).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde::{Deserialize, Serialize};

    /// Lo que se espera de un vector de bytes conocido.
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct ConBytes {
        #[serde(with = "crate::base64::en_base64")]
        datos: Vec<u8>,
    }

    #[test]
    fn los_vectores_de_la_rfc_van_y_vuelven() {
        // Son los ejemplos del RFC 4648: si esto falla, la implementación no es base64.
        for (datos, esperado) in [
            (&b""[..], ""),
            (&b"f"[..], "Zg=="),
            (&b"fo"[..], "Zm8="),
            (&b"foo"[..], "Zm9v"),
            (&b"foob"[..], "Zm9vYg=="),
            (&b"fooba"[..], "Zm9vYmE="),
            (&b"foobar"[..], "Zm9vYmFy"),
        ] {
            assert_eq!(codificar(datos), esperado, "codificando {datos:?}");
            assert_eq!(
                decodificar(esperado).expect("vuelve"),
                datos,
                "el caso {esperado}"
            );
        }
    }

    #[test]
    fn todo_byte_posible_va_y_vuelve() {
        // El caso que importa de verdad: **audio y vídeo**, que no son texto. Se prueba la
        // tabla entera de bytes y cada longitud de resto, que es donde se rompen los trozos.
        let todos: Vec<u8> = (0..=255).collect();
        for largo in 0..=todos.len() {
            let datos = &todos[..largo];
            let vuelta = decodificar(&codificar(datos)).expect("vuelve");
            assert_eq!(vuelta, datos, "se rompió con {largo} bytes");
        }
    }

    #[test]
    fn un_texto_que_no_es_base64_se_rechaza_con_motivo() {
        // Cada uno de estos es una forma distinta de estar mal, y el mensaje tiene que decir cuál.
        for malo in ["Zm9vY", "Zm9v=", "Z!9v", "=m9v", "Zm9v=", "Zm=v"] {
            let motivo = decodificar(malo).expect_err("«{malo}» no es base64");
            assert!(!motivo.is_empty(), "un rechazo sin motivo no sirve de nada");
        }
    }

    #[test]
    fn el_relleno_solo_vale_al_final_del_ultimo_trozo() {
        // `Zg==` es válido; los mismos caracteres en otro sitio, no.
        assert_eq!(decodificar("Zg==").expect("vale"), b"f");
        assert_eq!(decodificar("Zm8=").expect("vale"), b"fo");
        assert!(
            decodificar("Zg==Zg==").is_err(),
            "el relleno va solo al final"
        );
        assert!(
            decodificar("=Zg=").is_err(),
            "un relleno al principio no es base64"
        );
    }

    #[test]
    fn en_json_los_bytes_ocupan_poco_y_vuelven() {
        // La razón de todo esto: el mismo vector, en número y en base64. Se comprueba que el
        // texto es más corto y que los bytes vuelven intactos.
        let datos: Vec<u8> = (0..=255).cycle().take(4096).collect();
        let texto = serde_json::to_string(&ConBytes {
            datos: datos.clone(),
        })
        .expect("serializa");
        assert!(
            texto.len() < 6000,
            "4096 bytes no pueden ocupar {} caracteres",
            texto.len()
        );
        let vuelta: ConBytes = serde_json::from_str(&texto).expect("se lee");
        assert_eq!(vuelta.datos, datos, "los bytes tienen que volver iguales");
    }

    #[test]
    fn un_cuerpo_vacio_se_escribe_como_cadena_vacia() {
        // Es lo que hace que un sobre sin cuerpo siga leyéndose: `""`, no `[]`.
        let texto = serde_json::to_string(&ConBytes { datos: Vec::new() }).expect("serializa");
        assert_eq!(texto, r#"{"datos":""}"#);
    }
}
