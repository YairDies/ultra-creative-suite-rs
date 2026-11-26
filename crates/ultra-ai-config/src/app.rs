//! Registro de aplicaciones de la suite.
//!
//! **No hay ninguna lista de aplicaciones en el código**, y es lo que pide el diseño:
//! las ocho aplicaciones de hoy y las que vengan mañana se declaran con una entrada de
//! configuración, y el servicio les abre su canal sin recompilarse. Una lista fija en
//! el código obligaría a tocar el daemon cada vez que nace una aplicación, que es
//! justo lo que hay que evitar.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::capability::Capability;

/// Identificador de una aplicación de la suite.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AppId(String);

impl AppId {
    /// Crea el identificador. Devuelve `None` si está vacío, o si trae caracteres que
    /// no pueden formar parte del nombre de una región de memoria compartida: el
    /// identificador viaja al nombre de la región, y un nombre inválido fallaría más
    /// tarde y peor, dentro de la biblioteca de IPC.
    #[must_use]
    pub fn new(valor: impl Into<String>) -> Option<Self> {
        let valor = valor.into();
        let limpio = valor.trim();
        if limpio.is_empty() {
            return None;
        }
        let valido = limpio
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
        if !valido {
            return None;
        }
        Some(Self(limpio.to_ascii_lowercase()))
    }

    /// El identificador como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for AppId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Lo que una aplicación declara de sí misma.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRecord {
    /// Nombre para enseñar, no para identificar.
    pub display_name: String,
    /// Qué capacidades dice usar. Sirve para diagnóstico: permite responder «esta
    /// aplicación necesita TTS y ninguna cadena lo cubre» antes de que lo intente.
    #[serde(default)]
    pub capabilities: BTreeSet<Capability>,
    /// Si está desactivada, el daemon no le abre canal ni la tiene en cuenta.
    #[serde(default)]
    pub disabled: bool,
}

impl AppRecord {
    /// Una aplicación con lo mínimo.
    #[must_use]
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            capabilities: BTreeSet::new(),
            disabled: false,
        }
    }
}

/// El catálogo de aplicaciones, indexado por identificador.
///
/// Es un mapa ordenado y no una lista porque el orden del catálogo no debe depender
/// del orden en que se escribieron las entradas: dos arranques con el mismo fichero
/// tienen que abrir los canales en el mismo orden.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AppRegistry {
    apps: std::collections::BTreeMap<AppId, AppRecord>,
}

/// Prefijo de los nombres de región de memoria compartida.
///
/// Un canal por aplicación, y no uno compartido, por una razón medida: en `slotbus`
/// el lado que pregunta **posee** la región y se crea con `SlotBus::create`, y no hay
/// forma de que dos procesos la compartan. Un canal por aplicación es la única
/// topología segura con esa biblioteca; ver `docs/contrato-ipc.md`.
pub const BUS_PREFIX: &str = "ultra-ai";

impl AppRegistry {
    /// Un catálogo vacío. Se puede empezar sin ninguna aplicación: el daemon
    /// arranca igual y espera.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Da de alta una aplicación, o la reemplaza si ya estaba.
    pub fn register(&mut self, id: AppId, record: AppRecord) {
        self.apps.insert(id, record);
    }

    /// Quita una aplicación del catálogo.
    ///
    /// Devuelve lo que había, si había algo, para poder cerrar su canal.
    pub fn unregister(&mut self, id: &AppId) -> Option<AppRecord> {
        self.apps.remove(id)
    }

    /// Las aplicaciones activas, en orden estable.
    pub fn active(&self) -> impl Iterator<Item = (&AppId, &AppRecord)> {
        self.apps.iter().filter(|(_, r)| !r.disabled)
    }

    /// Cuántas hay, activas o no.
    #[must_use]
    pub fn len(&self) -> usize {
        self.apps.len()
    }

    /// Si el catálogo está vacío.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.apps.is_empty()
    }

    /// Busca una aplicación.
    #[must_use]
    pub fn get(&self, id: &AppId) -> Option<&AppRecord> {
        self.apps.get(id)
    }

    /// El nombre de la región de memoria compartida de una aplicación.
    ///
    /// Se deriva del identificador en vez de guardarse, para que no puedan
    /// desincronizarse: dos entradas con el mismo nombre de canal serían un choque
    /// silencioso entre dos aplicaciones.
    #[must_use]
    pub fn bus_name(id: &AppId) -> String {
        format!("{BUS_PREFIX}.{}", id.as_str())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn id(valor: &str) -> AppId {
        AppId::new(valor).expect("identificador de prueba válido")
    }

    #[test]
    fn el_identificador_rechaza_lo_que_no_vale_como_nombre_de_region() {
        assert!(AppId::new("").is_none());
        assert!(AppId::new("   ").is_none());
        // Una barra o un espacio romperían el nombre de la región de memoria.
        assert!(AppId::new("ultra/captions").is_none());
        assert!(AppId::new("ultra captions").is_none());
        assert!(AppId::new("ultra-captions").is_some());
    }

    #[test]
    fn el_identificador_se_normaliza_a_minusculas() {
        // Para que «Ultra-Captions» y «ultra-captions» no abran dos canales: sería la
        // misma aplicación ocupando dos regiones.
        assert_eq!(id("Ultra-Captions"), id("ultra-captions"));
    }

    #[test]
    fn sin_lista_fija_el_catalogo_acepta_cualquier_aplicacion() {
        let mut registro = AppRegistry::new();
        assert!(registro.is_empty());

        registro.register(id("ultra-captions"), AppRecord::new("Ultra Captions"));
        registro.register(id("ultra-doblaje"), AppRecord::new("Ultra Doblaje"));
        // Una aplicación que no existe todavía: el catálogo no la conoce y la acepta.
        registro.register(id("ultra-futura"), AppRecord::new("Ultra Futura"));

        assert_eq!(registro.len(), 3);
        assert_eq!(registro.active().count(), 3);
    }

    #[test]
    fn una_aplicacion_desactivada_no_cuenta_como_activa_pero_sigue_en_el_catalogo() {
        let mut registro = AppRegistry::new();
        let mut record = AppRecord::new("Ultra Captions");
        record.disabled = true;
        registro.register(id("ultra-captions"), record);

        assert_eq!(registro.len(), 1);
        assert_eq!(registro.active().count(), 0);
    }

    #[test]
    fn cada_aplicacion_tiene_su_propio_nombre_de_region() {
        assert_eq!(
            AppRegistry::bus_name(&id("ultra-captions")),
            "ultra-ai.ultra-captions"
        );
        assert_ne!(
            AppRegistry::bus_name(&id("ultra-captions")),
            AppRegistry::bus_name(&id("ultra-doblaje"))
        );
    }

    #[test]
    fn el_orden_del_catalogo_no_depende_del_orden_de_alta() {
        // Dos daemons que lean el mismo fichero escrito en distinto orden tienen que
        // abrir los canales en el mismo orden.
        let mut uno = AppRegistry::new();
        uno.register(id("ultra-captions"), AppRecord::new("A"));
        uno.register(id("ultra-doblaje"), AppRecord::new("B"));

        let mut otro = AppRegistry::new();
        otro.register(id("ultra-doblaje"), AppRecord::new("B"));
        otro.register(id("ultra-captions"), AppRecord::new("A"));

        let nombres = |r: &AppRegistry| {
            r.active()
                .map(|(id, _)| AppRegistry::bus_name(id))
                .collect::<Vec<_>>()
        };
        assert_eq!(nombres(&uno), nombres(&otro));
    }
}
