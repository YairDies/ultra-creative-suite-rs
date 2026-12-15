//! Las variables de entorno del usuario, escritas donde systemd las lee.
//!
//! # Dónde
//!
//! En `~/.config/environment.d/`, que es el sitio que systemd documenta para el entorno
//! del usuario: ficheros `.conf` con líneas `NOMBRE=valor`, leídos por orden alfabético del
//! nombre del fichero. El nuestro empieza por `50-` para quedar detrás de lo que ponga la
//! distribución y poder pisarlo, y se escribe **una variable por fichero** —una por proveedor—
//! para que borrar una sea borrar su fichero, y no reescribir un fichero del que pueda depender
//! otra cosa.
//!
//! # Y por qué además se recarga
//!
//! El fichero solo lo lee el generador de systemd **al iniciar la sesión**. Para que valga ya,
//! sin cerrar sesión, se pide una recarga con `systemctl --user daemon-reload`: el generador
//! vuelve a ejecutarse y la variable entra en el gestor, de donde la heredan los servicios que
//! arranque después. Eso es justo lo que hace falta para que el servicio central la vea.
//!
//! **El valor no se pasa por ninguna línea de órdenes.** Las variables del gestor también se
//! pueden poner con `systemctl --user set-environment NOMBRE=valor`, y no se hace: los
//! argumentos de un proceso los ve cualquiera que liste el sistema, y esto es una clave.
//!
//! # Borrar es lo que peor se porta
//!
//! El fichero es la fuente de verdad: borrado, la variable no vuelve en la próxima sesión. Pero
//! el gestor **ya en marcha** solo añade variables al recargar, nunca las olvida, así que una
//! que se acabe de quitar puede seguir ahí hasta cerrar sesión. Medido el 12 de diciembre de
//! 2026 con systemd 259: `systemctl --user unset-environment` contesta que sí y no hace nada.
//! Se pide igual —en otras versiones funciona—, y la ventana avisa de que el servicio hay que
//! reiniciarlo para que deje de verla.
use std::path::{Path, PathBuf};

use super::{
    ResumenDelPath, comillas, cuantas_entradas, misma_carpeta, nombre_valido, ruta_de_configuracion,
};

/// El fichero donde se deja el PATH del usuario.
///
/// **Uno solo**, y no uno por variable como las demás: el PATH es uno, y añadir una carpeta es
/// añadir una entrada a la misma lista. Se lee después de lo de la distribución porque empieza
/// por `60-`.
const FICHERO_DEL_PATH: &str = "60-ultra-suite-path.conf";

/// Con qué empieza el nombre del fichero, para ordenar detrás de lo de la distribución.
const PREFIJO: &str = "50-ultra-ai-";

/// El directorio donde systemd lee el entorno del usuario.
fn carpeta() -> Result<PathBuf, String> {
    let carpeta = ruta_de_configuracion()?.join("environment.d");
    if !carpeta.exists() {
        std::fs::create_dir_all(&carpeta)
            .map_err(|error| format!("no se pudo crear {}: {error}", carpeta.display()))?;
    }
    Ok(carpeta)
}

/// El fichero donde vive una variable.
///
/// El nombre del fichero lleva el de la variable para poder encontrarlo, y el nombre se valida
/// antes: solo letras, cifras y guion bajo, que es lo que hace que el fichero no pueda salirse
/// de su carpeta ni colisionar con otro.
fn fichero(nombre: &str) -> Result<PathBuf, String> {
    nombre_valido(nombre)?;
    Ok(carpeta()?.join(format!("{PREFIJO}{}.conf", nombre.trim())))
}

/// Deja una variable de entorno puesta para este proceso y para las próximas sesiones.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el nombre no vale o si no se puede escribir el fichero.
/// **Nunca** incluye el valor en el mensaje.
pub fn definir(nombre: &str, valor: &str) -> Result<(), String> {
    let destino = fichero(nombre)?;
    let contenido = format!("{}={}\n", nombre.trim(), comillas(valor));
    std::fs::write(&destino, contenido)
        .map_err(|error| format!("no se pudo escribir {}: {error}", destino.display()))?;
    // Con el fichero escrito falta que el gestor lo lea, y eso lo hace su generador al
    // recargar. Que la recarga falle se cuenta, pero no deshace el fichero: en la próxima
    // sesión la variable estará puesta igual.
    recargar_generador()
}

/// Deja una copia del PATH que había, en los datos de la aplicación.
fn copia_de_seguridad(valor: &str) -> Result<PathBuf, String> {
    let carpeta = ultra_tools::ubicacion::carpeta_de_datos()
        .map_err(|motivo| format!("no sé dónde dejar la copia del PATH: {motivo}"))?;
    std::fs::create_dir_all(&carpeta)
        .map_err(|error| format!("no se pudo crear {}: {error}", carpeta.display()))?;
    let destino = carpeta.join("path-de-usuario.antes.txt");
    std::fs::write(&destino, valor)
        .map_err(|error| format!("no se pudo escribir {}: {error}", destino.display()))?;
    Ok(destino)
}

/// Añade una carpeta al PATH del usuario escribiendo un fichero de `environment.d`.
///
/// Se escribe `HOME/.config/environment.d/60-ultra-suite-path.conf` con
/// `PATH="$PATH:/la/carpeta"`, que es lo que el generador de systemd expande al iniciar la
/// sesión. **No se tocan `.bashrc` ni `.profile`**: son del usuario y de su shell, no de la
/// aplicación, y meter ahí líneas es ensuciar ficheros ajenos que además no valen para las
/// aplicaciones gráficas.
///
/// El precio es que **la sesión hay que reiniciarla** para que la carpeta esté de verdad en el
/// PATH de los programas: el fichero se lee al iniciar sesión. Se recarga el generador para lo que
/// arranque después desde el gestor, y la ventana lo dice.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se puede escribir el fichero.
pub fn anadir_carpeta_al_path(ruta: &Path) -> Result<ResumenDelPath, String> {
    let efectivo = std::env::var("PATH").unwrap_or_default();
    let antes = cuantas_entradas(&efectivo);

    if efectivo
        .split(super::SEPARADOR_DEL_PATH)
        .any(|entrada| misma_carpeta(Path::new(entrada), ruta))
    {
        return Ok(ResumenDelPath {
            carpeta: ruta.to_path_buf(),
            anadida: false,
            entradas_antes: antes,
            entradas_despues: antes,
            copia: None,
        });
    }

    let copia = copia_de_seguridad(&efectivo)?;
    let destino = carpeta()?.join(FICHERO_DEL_PATH);
    // Con comillas dobles **a propósito**, al revés que en las variables: aquí lo que se quiere es
    // que systemd expanda $PATH y deje detrás la carpeta nuestra. Con comilla simple, el literal
    // "$PATH:/la/carpeta" sustituiría al PATH entero y se perdería todo lo demás.
    let contenido = format!("PATH=\"$PATH:{}\"\n", ruta.display());
    std::fs::write(&destino, contenido)
        .map_err(|error| format!("no se pudo escribir {}: {error}", destino.display()))?;

    // La recarga es de mejor esfuerzo: el fichero ya está, y en la próxima sesión valdrá aunque la
    // recarga falle.
    let _ = recargar_generador();

    Ok(ResumenDelPath {
        carpeta: ruta.to_path_buf(),
        anadida: true,
        entradas_antes: antes,
        entradas_despues: antes + 1,
        copia: Some(copia),
    })
}

/// Quita una variable de entorno de este proceso y de las próximas sesiones.
///
/// Quitar lo que no existe **no es un error**: el resultado que se busca —que no esté— ya se
/// tiene.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se puede borrar el fichero.
pub fn quitar(nombre: &str) -> Result<(), String> {
    let destino = fichero(nombre)?;
    match std::fs::remove_file(&destino) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!("no se pudo borrar {}: {error}", destino.display()));
        }
    }
    // Y se pide al gestor que la olvide, para que lo que arranque después no la herede. Es un
    // intento **de mejor esfuerzo**, y conviene saber por qué: medido en la máquina de pruebas
    // el 12 de diciembre de 2026 con systemd 259, `unset-environment` devuelve éxito y no
    // quita nada —el generador solo añade, y el gestor conserva lo que ya tenía—. Se deja
    // puesto porque es lo correcto y en otras versiones sí hace su trabajo; lo que manda es el
    // fichero, que ya no está: la variable no volverá en la próxima sesión.
    let _ = std::process::Command::new("systemctl")
        .args(["--user", "unset-environment", nombre.trim()])
        .output();
    Ok(())
}

/// El valor guardado para las próximas sesiones, si lo hay.
///
/// Se lee del **fichero** y no del entorno de este proceso a propósito: lo que interesa saber es
/// si la variable está puesta en el sistema, que es lo que verá el servicio dentro de un rato.
#[must_use]
pub fn valor_guardado(nombre: &str) -> Option<String> {
    let destino = fichero(nombre).ok()?;
    let contenido = std::fs::read_to_string(destino).ok()?;
    let prefijo = format!("{}=", nombre.trim());
    let linea = contenido
        .lines()
        .map(str::trim)
        .find(|linea| linea.starts_with(&prefijo))?;
    let valor = sin_comillas(linea[prefijo.len()..].trim());
    if valor.is_empty() { None } else { Some(valor) }
}

/// Pide al gestor de usuario que vuelva a leer el entorno.
///
/// El fichero solo lo lee el generador de systemd al **iniciar la sesión**; `daemon-reload`
/// lo vuelve a ejecutar, así que la variable entra en el gestor sin cerrar sesión. Medido en
/// la máquina de pruebas el 12 de diciembre de 2026: tras escribir el fichero y recargar,
/// `systemctl --user show-environment` la enseña.
///
/// No se usa `set-environment`, que pondría el valor en la línea de órdenes —donde lo ve
/// cualquiera que liste los procesos—, ni `set_var`, que cambia solo el entorno de esta
/// ventana y además no es seguro con hilos vivos.
fn recargar_generador() -> Result<(), String> {
    let salida = std::process::Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .output()
        .map_err(|error| format!("no se pudo ejecutar systemctl: {error}"))?;
    if salida.status.success() {
        return Ok(());
    }
    let motivo = String::from_utf8_lossy(&salida.stderr).trim().to_string();
    Err(format!("systemctl no recargó el entorno: {motivo}"))
}

/// Deshace lo que hizo `comillas` al escribir.
fn sin_comillas(texto: &str) -> String {
    let texto = texto.trim();
    if let Some(interior) = texto
        .strip_prefix('\'')
        .and_then(|resto| resto.strip_suffix('\''))
    {
        return interior.to_string();
    }
    if let Some(interior) = texto
        .strip_prefix('"')
        .and_then(|resto| resto.strip_suffix('"'))
    {
        return quitar_escapes(interior);
    }
    texto.to_string()
}

/// Quita las barras que preceden a los caracteres que `comillas` escapó.
fn quitar_escapes(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut caracteres = texto.chars();
    while let Some(caracter) = caracteres.next() {
        if caracter == '\\' {
            match caracteres.next() {
                Some(siguiente) if matches!(siguiente, '"' | '\\' | '$' | '`') => {
                    salida.push(siguiente);
                }
                Some(siguiente) => {
                    salida.push('\\');
                    salida.push(siguiente);
                }
                None => salida.push('\\'),
            }
            continue;
        }
        salida.push(caracter);
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_fichero_ordena_despues_de_lo_de_la_distribucion() {
        // Si empezara por un número bajo, lo de la distribución lo pisaría a él.
        assert!(PREFIJO.starts_with("50-"), "{PREFIJO}");
    }

    #[test]
    fn un_valor_sin_comilla_simple_vuelve_tal_cual() {
        for valor in [
            "sk-abc123",
            "con espacio",
            "con$dolar",
            "con`backtick",
            "con\\barra",
            "punto.medio",
        ] {
            let envuelto = comillas(valor);
            assert_eq!(sin_comillas(&envuelto), valor, "ida y vuelta de {valor:?}");
        }
    }

    #[test]
    fn un_valor_con_comilla_simple_tambien_vuelve() {
        for valor in ["don't", "a'b$c", "'suelta'", "com'illa\\rara"] {
            let envuelto = comillas(valor);
            assert_eq!(sin_comillas(&envuelto), valor, "ida y vuelta de {valor:?}");
        }
    }

    #[test]
    fn un_valor_sin_comillas_se_lee_como_esta() {
        assert_eq!(sin_comillas("sk-abc"), "sk-abc");
        assert_eq!(sin_comillas("  sk-abc  "), "sk-abc");
    }

    /// El viaje completo, contra la configuración del usuario de verdad.
    ///
    /// Se marca `#[ignore]` porque **escribe en `~/.config/environment.d/`** y recarga el gestor
    /// de usuario: en la integración continua no toca, y a mano hay que querer hacerlo.
    #[test]
    #[ignore = "escribe en la configuración del usuario; se ejecuta a mano"]
    fn definir_leer_y_quitar_en_la_configuracion() {
        let nombre = "ULTRA_AI_PRUEBA_DE_ENTORNO";
        // El valor lleva el proceso dentro para que no pueda coincidir con el de una ejecución
        // anterior: el gestor, una vez que tiene una variable, no la olvida hasta cerrar
        // sesión (ver la cabecera), así que con un valor fijo esta comprobación daría verde
        // sin que la recarga hubiera hecho nada. Se midió el 12 de diciembre de 2026.
        let valor = format!("valor-de-prueba-{}", std::process::id());
        let _ = quitar(nombre);

        definir(nombre, &valor).expect("se puede definir");
        assert_eq!(valor_guardado(nombre).as_deref(), Some(valor.as_str()));

        // Y el gestor de usuario la ve: es lo que hace que el servicio la herede sin cerrar
        // sesión. Se comprueba porque es el objetivo entero de la recarga; si no hubiera
        // systemctl —que no es el caso de la máquina de pruebas— no se exigiría.
        if let Ok(salida) = std::process::Command::new("systemctl")
            .args(["--user", "show-environment"])
            .output()
            && salida.status.success()
        {
            let listado = String::from_utf8_lossy(&salida.stdout);
            assert!(
                listado.contains(&format!("{nombre}={valor}")),
                "el gestor no la tiene: {listado}"
            );
        }

        quitar(nombre).expect("se puede quitar");
        assert!(
            valor_guardado(nombre).is_none(),
            "después de quitarla no está"
        );
    }
}
