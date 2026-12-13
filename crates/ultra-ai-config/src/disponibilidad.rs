//! Quién puede atender una capacidad, y con cuánto respaldo.
//!
//! # Por qué esto no es un detalle
//!
//! La política de este proyecto es conmutar ante ciertos fallos y no ante otros. Eso hace que
//! **una capacidad con un solo proveedor no sea una capacidad con respaldo**, aunque el
//! enrutado funcione: si a ese proveedor le falta la clave, se le acaba la cuota o cambia de
//! condiciones, la aplicación se queda sin nada y el usuario no sabe por qué.
//!
//! Aquí se responde a esa pregunta **antes** de intentarlo, para que la interfaz pueda decirlo
//! en vez de fallar. Y se distingue lo que de verdad es distinto: dos modelos del mismo
//! proveedor no son dos proveedores.
use crate::{Capability, ProviderId, ProviderLocation, SuiteConfig, TimestampNeed};

/// Quién puede atender una capacidad, y de qué clase son.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Disponibilidad {
    /// Los proveedores que la atienden, en el orden en que se recorre la configuración.
    pub proveedores: Vec<ProviderId>,
    /// Cuántos de esos son remotos, que son los que dan respaldo de verdad.
    pub remotos: usize,
    /// Cuántos son locales: no dependen de nadie, pero tampoco sirven si la máquina no puede.
    pub locales: usize,
}

impl Disponibilidad {
    /// Si hay alguien que pueda atenderla.
    #[must_use]
    pub fn hay(&self) -> bool {
        !self.proveedores.is_empty()
    }

    /// Si la atiende **un solo proveedor remoto**, que es lo mismo que no tener respaldo.
    ///
    /// Un proveedor local no cuenta como respaldo de un remoto ni al revés: no están en la
    /// misma cadena salvo que se configuren juntos, y no hacen lo mismo.
    #[must_use]
    pub fn sin_respaldo_externo(&self) -> bool {
        // Menos de dos remotos es no tener respaldo, y da igual que haya un local: el local
        // no releva a un remoto caído, porque no están en la misma cadena y no hacen lo mismo.
        self.remotos < 2
    }
}

/// Si un proveedor **satisface** una capacidad pedida.
///
/// No basta con que la declare: para las marcas de tiempo hacen falta al menos las que se
/// piden. Un proveedor que declara marcas por **línea** no sirve para una petición de marcas
/// por **palabra**, y tratarlo como si sirviera llenaría la cadena de un proveedor que devuelve
/// un subtítulo sin los tiempos que se le pidieron.
#[must_use]
pub fn satisface(declarada: &Capability, pedida: &Capability) -> bool {
    match (declarada, pedida) {
        (
            Capability::SpeechToText { timestamps: tiene },
            Capability::SpeechToText { timestamps: quiere },
        ) => orden(tiene) >= orden(quiere),
        // Las demás se comparan por igualdad: no tienen matices ordenables.
        _ => declarada == pedida,
    }
}

/// La posición de una necesidad de tiempos, para poder compararlas.
const fn orden(necesidad: &TimestampNeed) -> u8 {
    match necesidad {
        TimestampNeed::None => 0,
        TimestampNeed::Segment => 1,
        TimestampNeed::Word => 2,
    }
}

/// Quién puede atender una capacidad, mirando la configuración.
///
/// Los proveedores deshabilitados no cuentan: están en el fichero, pero no se les va a llamar.
#[must_use]
pub fn disponibilidad(config: &SuiteConfig, pedida: &Capability) -> Disponibilidad {
    let mut disponible = Disponibilidad::default();

    for (id, proveedor) in &config.providers {
        if proveedor.disabled {
            continue;
        }
        if !proveedor
            .capabilities
            .iter()
            .any(|declarada| satisface(declarada, pedida))
        {
            continue;
        }
        match proveedor.location {
            ProviderLocation::RemoteApi { .. } | ProviderLocation::RemoteGpu { .. } => {}
            ProviderLocation::Local { .. } => {}
        }
        disponible.proveedores.push(id.clone());
        if matches!(proveedor.location, ProviderLocation::Local { .. }) {
            disponible.locales += 1;
        } else {
            disponible.remotos += 1;
        }
    }

    disponible
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::{CredentialRef, LocalRuntime, Provider, WeightsState};
    use std::collections::BTreeSet;

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("válido")
    }

    fn con_marcas(nombre: &str, marcas: TimestampNeed, local: bool) -> (ProviderId, Provider) {
        let ubicacion = if local {
            ProviderLocation::Local {
                runtime: LocalRuntime::Whisper,
                weights: WeightsState::Ready,
                program: None,
            }
        } else {
            ProviderLocation::RemoteApi {
                base_url: format!("https://{nombre}.ejemplo.invalido"),
                flavour: crate::ApiFlavour::OpenAiCompatible,
            }
        };
        (
            id(nombre),
            Provider {
                display_name: nombre.to_string(),
                location: ubicacion,
                capabilities: BTreeSet::from([Capability::SpeechToText { timestamps: marcas }]),
                credential: CredentialRef::None,
                default_model: None,
                timeout_seconds: 30,
                disabled: false,
            },
        )
    }

    fn palabra() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        }
    }

    #[test]
    fn un_proveedor_de_lineas_no_satisface_una_peticion_de_palabras() {
        // Es el error que este módulo existe para impedir: llenar la cadena +word con quien
        // devuelve un subtítulo sin los tiempos que se le pidieron.
        let declarada = Capability::SpeechToText {
            timestamps: TimestampNeed::Segment,
        };
        assert!(!satisface(&declarada, &palabra()));
    }

    #[test]
    fn un_proveedor_de_palabras_si_satisface_una_peticion_de_lineas() {
        // Al revés sí: quien puede más puede menos.
        let declarada = palabra();
        let pedida = Capability::SpeechToText {
            timestamps: TimestampNeed::Segment,
        };
        assert!(satisface(&declarada, &pedida));
    }

    #[test]
    fn un_solo_remoto_es_no_tener_respaldo() {
        let mut cfg = SuiteConfig::default();
        let (clave, proveedor) = con_marcas("groq", TimestampNeed::Word, false);
        cfg.providers.insert(clave, proveedor);

        let d = disponibilidad(&cfg, &palabra());
        assert!(d.hay());
        assert_eq!(d.remotos, 1);
        assert!(d.sin_respaldo_externo(), "uno solo no es respaldo");
    }

    #[test]
    fn dos_remotos_ya_son_respaldo() {
        let mut cfg = SuiteConfig::default();
        for nombre in ["groq", "otro"] {
            let (clave, proveedor) = con_marcas(nombre, TimestampNeed::Word, false);
            cfg.providers.insert(clave, proveedor);
        }
        let d = disponibilidad(&cfg, &palabra());
        assert_eq!(d.remotos, 2);
        assert!(!d.sin_respaldo_externo());
    }

    #[test]
    fn un_local_solo_no_es_respaldo_externo() {
        let mut cfg = SuiteConfig::default();
        let (clave, proveedor) = con_marcas("local", TimestampNeed::Word, true);
        cfg.providers.insert(clave, proveedor);
        let d = disponibilidad(&cfg, &palabra());
        assert!(d.hay(), "el motor local sí atiende");
        assert!(d.sin_respaldo_externo(), "pero no es respaldo de nadie");
    }

    #[test]
    fn un_proveedor_deshabilitado_no_cuenta() {
        // Está en el fichero, pero no se le va a llamar: contarlo sería prometer respaldo que
        // no existe.
        let mut cfg = SuiteConfig::default();
        let (clave, proveedor) = con_marcas("groq", TimestampNeed::Word, false);
        cfg.providers.insert(clave, proveedor);
        let (clave2, mut apagado) = con_marcas("apagado", TimestampNeed::Word, false);
        apagado.disabled = true;
        cfg.providers.insert(clave2, apagado);

        let d = disponibilidad(&cfg, &palabra());
        assert_eq!(d.remotos, 1, "el apagado no cuenta");
        assert!(d.sin_respaldo_externo());
    }

    #[test]
    fn sin_nadie_la_capacidad_no_esta_disponible() {
        let cfg = SuiteConfig::default();
        let d = disponibilidad(&cfg, &palabra());
        assert!(!d.hay());
        assert!(d.proveedores.is_empty());
    }
}
