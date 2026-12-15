//! Las variables de entorno del usuario: ponerlas, quitarlas y saber si están.
//!
//! # Qué resuelve
//!
//! La configuración puede apuntar a una variable de entorno, y hasta ahora la interfaz solo
//! sabía **nombrarla**: si no existía, el usuario tenía que irse al sistema a crearla, y
//! teclearla en un sitio y en otro es donde se cuelan los errores. Aquí está el crearla desde
//! la ventana.
//!
//! # Dónde se escribe, y por qué no es lo mismo en las dos plataformas
//!
//! No hay una API portable para esto, así que cada plataforma hace lo suyo:
//!
//! * **Windows**: el registro del usuario (`HKCU\Environment`), que es donde el sistema
//!   guarda las variables, más un aviso a las ventanas abiertas para que las que ya están en
//!   marcha se enteren sin cerrar sesión.
//! * **Linux**: un fichero en `~/.config/environment.d/`, que es lo que systemd lee al
//!   iniciar sesión, más una importación al gestor de usuario para que valga ya.
//!
//! # El valor queda en claro, y se dice
//!
//! Es inevitable: una variable de entorno es texto plano, en el registro o en un fichero del
//! usuario. Quien quiera la clave cifrada tiene el almacén del sistema, que es la otra opción de
//! la ventana. Lo que **no** se hace es inventar un cifrado propio sobre el fichero: daría una
//! falsa sensación de seguridad —la clave para descifrarlo tendría que estar al lado— y no
//! protegería de nada.
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as plataforma;
#[cfg(windows)]
use windows as plataforma;

/// Deja una variable de entorno puesta para este proceso y para las próximas sesiones.
///
/// Además de escribirla donde el sistema la guarda, se pone en el entorno de este proceso y se
/// pide al sistema que lo difunda: sin eso, lo que ya está en marcha seguiría con el entorno
/// viejo hasta reiniciar la sesión, y el servicio central es justo lo que hay que reiniciar
/// después de configurar un proveedor.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el nombre no vale o si el sistema rechaza la escritura.
/// **Nunca** incluye el valor en el mensaje: el valor es la clave.
pub fn definir(nombre: &str, valor: &str) -> Result<(), String> {
    plataforma::definir(nombre, valor)
}

/// Quita una variable de entorno de este proceso y de las próximas sesiones.
///
/// Quitar lo que no existe **no es un error**: el resultado que se busca —que no esté— ya se
/// tiene.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el sistema rechaza el borrado.
pub fn quitar(nombre: &str) -> Result<(), String> {
    plataforma::quitar(nombre)
}

/// El valor guardado para las próximas sesiones, si lo hay.
///
/// Se lee de donde el sistema guarda, y no del entorno de este proceso, a propósito: lo que
/// interesa saber es si la variable está puesta **en el sistema**, que es lo que verá el
/// servicio dentro de un rato.
#[must_use]
pub fn valor_guardado(nombre: &str) -> Option<String> {
    plataforma::valor_guardado(nombre)
}

/// Si la variable está puesta en el sistema, con un valor que no sea vacío.
#[must_use]
pub fn existe(nombre: &str) -> bool {
    valor_guardado(nombre).is_some()
}

/// Lo que separa una entrada de otra en el PATH. El estándar de Windows y el de Unix no
/// coinciden, y confundirlos parte una sola entrada en dos.
#[cfg(windows)]
pub(crate) const SEPARADOR_DEL_PATH: char = ';';
/// Lo que separa una entrada de otra en el PATH.
#[cfg(target_os = "linux")]
pub(crate) const SEPARADOR_DEL_PATH: char = ':';

/// Lo que pasó al dejar una carpeta en el PATH.
///
/// Lleva el recuento de entradas **antes y después** a propósito: es la comprobación que se pide
/// y la que permite decir «no se perdió ninguna». Si los números no cuadraran, la operación se
/// deshace y se devuelve el motivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumenDelPath {
    /// La carpeta que se quería dejar en el PATH.
    pub carpeta: PathBuf,
    /// Si se añadió de verdad. Falso quiere decir que ya estaba, y entonces no se escribió nada.
    pub anadida: bool,
    /// Cuántas entradas había antes.
    pub entradas_antes: usize,
    /// Cuántas quedaron.
    pub entradas_despues: usize,
    /// La copia de seguridad del valor anterior, si se escribió algo.
    pub copia: Option<PathBuf>,
}

impl ResumenDelPath {
    /// El resumen de «ya estaba»: no se tocó nada.
    #[must_use]
    pub fn ya_estaba(carpeta: &Path) -> Self {
        let entradas = std::env::var("PATH")
            .map(|valor| cuantas_entradas(&valor))
            .unwrap_or(0);
        Self {
            carpeta: carpeta.to_path_buf(),
            anadida: false,
            entradas_antes: entradas,
            entradas_despues: entradas,
            copia: None,
        }
    }
}

/// Cuántas entradas tiene un valor del PATH, sin contar los huecos.
///
/// Los huecos existen: un PATH puede acabar en separador, y en Windows hay quien deja `;;`. No
/// son entradas y contarlas daría un recuento que no cuadra con el que ve el usuario.
#[must_use]
pub(crate) fn cuantas_entradas(valor: &str) -> usize {
    valor
        .split(SEPARADOR_DEL_PATH)
        .filter(|entrada| !entrada.trim().is_empty())
        .count()
}

/// Si dos rutas son la misma carpeta, para no añadir dos veces la misma.
///
/// Se comparan sin el separador final y, en Windows, sin distinguir mayúsculas: el sistema de
/// ficheros tampoco las distingue, y `C:\Herramientas` y `c:\herramientas\` son la misma.
#[must_use]
pub(crate) fn misma_carpeta(una: &Path, otra: &Path) -> bool {
    let limpiar = |ruta: &Path| {
        let texto = ruta.to_string_lossy();
        let texto = texto.trim_end_matches(['\\', '/']).to_string();
        if cfg!(windows) {
            texto.to_lowercase()
        } else {
            texto
        }
    };
    !limpiar(una).is_empty() && limpiar(una) == limpiar(otra)
}

/// Si una carpeta está en el PATH **efectivo** de este proceso.
///
/// Se mira el PATH del proceso, que es el que el sistema compuso al arrancar: el del usuario
/// **y** el de la máquina. Mirar solo la clave del usuario del registro dejaría fuera lo que
/// instala el sistema —en este equipo, FFmpeg está en el PATH de máquina— y se concluiría que
/// falta lo que está delante.
#[must_use]
pub fn carpeta_en_el_path(carpeta: &Path) -> bool {
    let Some(camino) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&camino).any(|entrada| misma_carpeta(&entrada, carpeta))
}

/// Deja una carpeta en el PATH del **usuario**, sin duplicar y sin tocar ninguna otra entrada.
///
/// Nunca se reescribe el PATH entero a partir de una lectura que no se entiende: si la lectura
/// falla, no se escribe y se dice. Y nunca se usa `setx`, que trunca el valor a 1024 caracteres:
/// en este equipo el PATH pasa de 2000 y borraría decenas de entradas de otras herramientas sin
/// avisar.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se puede leer el PATH, si no se puede escribir el
/// fichero o el registro, o si el recuento de entradas no cuadra después (en cuyo caso se
/// restaura lo que había).
pub fn anadir_carpeta_al_path(carpeta: &Path) -> Result<ResumenDelPath, String> {
    plataforma::anadir_carpeta_al_path(carpeta)
}

/// Comprueba que el nombre vale como variable de entorno.
///
/// Letras, cifras y guion bajo, sin empezar por cifra: es lo que aceptan las dos plataformas, y
/// una variable que el sistema no pueda leer no sirve de nada. Se comprueba **antes** de
/// escribir para poder decirlo en palabras, en vez de dejar un fichero o una entrada que el
/// sistema ignora en silencio.
#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn nombre_valido(nombre: &str) -> Result<(), String> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err("una variable de entorno necesita nombre".to_string());
    }
    if nombre.starts_with(|caracter: char| caracter.is_ascii_digit()) {
        return Err(format!("el nombre {nombre} no puede empezar por cifra"));
    }
    if !nombre
        .chars()
        .all(|caracter| caracter.is_ascii_alphanumeric() || caracter == '_')
    {
        return Err(format!(
            "el nombre {nombre} solo admite letras, cifras y guion bajo"
        ));
    }
    Ok(())
}

/// La carpeta de configuración del usuario, con la regla de XDG.
#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn ruta_de_configuracion() -> Result<PathBuf, String> {
    if let Some(base) = std::env::var_os("XDG_CONFIG_HOME").filter(|valor| !valor.is_empty()) {
        return Ok(PathBuf::from(base));
    }
    let casa = std::env::var_os("HOME")
        .ok_or("no se sabe cuál es la carpeta del usuario: falta HOME".to_string())?;
    Ok(PathBuf::from(casa).join(".config"))
}

/// Envuelve un valor para que systemd lo lea tal cual.
///
/// Se usa la **comilla simple**, que desactiva la expansión y los escapes: un valor con un
/// dólar se guarda como el dólar, y no como el resultado de expandir lo que venga detrás, que es
/// lo que corrompería una clave que lo llevara. La comilla simple no se puede escapar dentro de
/// su propio estilo, así que un valor que la contenga se envuelve en comillas dobles, donde sí
/// se escapan con barra invertida los cuatro caracteres que systemd trata de forma especial.
#[cfg_attr(windows, allow(dead_code))]
pub(crate) fn comillas(valor: &str) -> String {
    if !valor.contains('\'') {
        return format!("'{valor}'");
    }
    let mut salida = String::with_capacity(valor.len() + 2);
    salida.push('"');
    for caracter in valor.chars() {
        if matches!(caracter, '"' | '\\' | '$' | '`') {
            salida.push('\\');
        }
        salida.push(caracter);
    }
    salida.push('"');
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_nombre_que_no_vale_se_dice_en_palabras() {
        assert!(nombre_valido("GROQ_API_KEY").is_ok());
        assert!(
            nombre_valido("  MISTRAL_KEY  ").is_ok(),
            "los espacios de fuera sobran"
        );
        assert!(nombre_valido("").is_err());
        assert!(nombre_valido("   ").is_err());
        assert!(
            nombre_valido("1CLAVE").is_err(),
            "no puede empezar por cifra"
        );
        assert!(
            nombre_valido("CON-GUION").is_err(),
            "el guion medio no vale"
        );
        assert!(nombre_valido("CON ESPACIO").is_err());
    }

    #[test]
    fn un_valor_normal_va_sin_que_nada_lo_expanda() {
        // La comilla simple es lo que impide que systemd expanda lo que haya dentro.
        assert_eq!(comillas("sk-abc123"), "'sk-abc123'");
        assert_eq!(comillas("con espacio"), "'con espacio'");
        assert_eq!(comillas("con$dolar"), "'con$dolar'");
        assert_eq!(comillas("con`backtick"), "'con`backtick'");
    }

    #[test]
    fn un_valor_con_comilla_simple_se_escapa_con_dobles() {
        // La comilla simple no se puede escapar dentro de su propio estilo: se cambia de estilo.
        assert_eq!(comillas("don't"), "\"don't\"");
        // Y dentro de las dobles sí se escapan los cuatro caracteres especiales.
        assert_eq!(comillas("a'b$c"), "\"a'b\\$c\"");
    }
}
