//! Cadenas de respaldo: en qué orden se intenta y **cuándo se pasa al siguiente**.

use serde::{Deserialize, Serialize};

use crate::capability::Capability;
use crate::provider::ProviderId;

/// Cómo falló un intento.
///
/// Es un enumerado cerrado a propósito: obliga a decidir, para cada forma de fallo,
/// si se conmuta o no. Un `Other(String)` habría dejado la decisión al azar de
/// quien lo rellene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FailureKind {
    /// El proveedor respondió con un 5xx.
    ServerError,
    /// La petición no llegó o se cortó: DNS, conexión rechazada, TLS.
    Network,
    /// Se agotó el tiempo.
    Timeout,
    /// La sonda de disponibilidad lo da por caído.
    Unhealthy,
    /// Respondió 429.
    RateLimited,
    /// La clave no vale: respondió 401 o 403.
    ///
    /// Es distinto de los demás porque **no se arregla reintentando**: la clave seguirá sin
    /// valer dentro de un segundo. Conmuta por defecto, y por un motivo concreto: en una
    /// cadena de varios proveedores lo normal es que a uno solo le falte la clave, y los
    /// demás sí puedan atender.
    Authentication,
}

/// Qué fallos hacen pasar al siguiente de la cadena.
///
/// Los valores por defecto son los que pidió la suite: 5xx, red y sonda caída.
/// `rate_limited` nace **apagado** por un motivo concreto: conmutar ante un 429 suele
/// gastar cuota del respaldo y empeorar el problema, así que encenderlo tiene que ser
/// una decisión del usuario y no un descuido del programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", default)]
pub struct FailureSet {
    /// 5xx.
    pub server_error: bool,
    /// Fallo de red.
    pub network: bool,
    /// Tiempo agotado.
    pub timeout: bool,
    /// Proveedor marcado como caído por su sonda.
    pub unhealthy: bool,
    /// 429. Apagado por defecto; ver la nota del tipo.
    pub rate_limited: bool,
    /// 401 o 403. Encendido por defecto: a un proveedor le puede faltar la clave y a los
    /// demás no.
    pub authentication: bool,
}

impl Default for FailureSet {
    fn default() -> Self {
        Self {
            server_error: true,
            network: true,
            timeout: true,
            unhealthy: true,
            rate_limited: false,
            authentication: true,
        }
    }
}

impl FailureSet {
    /// Ningún fallo conmuta: el primer intento es el único.
    #[must_use]
    pub fn none() -> Self {
        Self {
            server_error: false,
            network: false,
            timeout: false,
            unhealthy: false,
            rate_limited: false,
            authentication: false,
        }
    }

    /// Si este fallo concreto hace pasar al siguiente.
    #[must_use]
    pub fn switches_on(&self, fallo: FailureKind) -> bool {
        match fallo {
            FailureKind::ServerError => self.server_error,
            FailureKind::Network => self.network,
            FailureKind::Timeout => self.timeout,
            FailureKind::Unhealthy => self.unhealthy,
            FailureKind::RateLimited => self.rate_limited,
            FailureKind::Authentication => self.authentication,
        }
    }
}

/// Un escalón de la cadena: qué proveedor, con qué modelo y con qué regla de salida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainStep {
    /// Proveedor al que se llama.
    pub provider: ProviderId,
    /// Vacío significa el modelo por defecto del proveedor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Qué fallos hacen pasar al siguiente escalón.
    #[serde(default)]
    pub on: FailureSet,
}

/// La cadena de una capacidad, **en orden de prioridad**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallbackChain {
    /// Capacidad que cubre esta cadena.
    pub capability: Capability,
    /// Los intentos, del primero al último.
    pub steps: Vec<ChainStep>,
}

impl FallbackChain {
    /// La cadena vacía no se puede construir: una capacidad sin ningún intento no es
    /// una cadena, es una promesa que nadie va a cumplir.
    #[must_use]
    pub fn new(capability: Capability, steps: Vec<ChainStep>) -> Option<Self> {
        if steps.is_empty() {
            return None;
        }
        Some(Self { capability, steps })
    }

    /// Cuántos intentos tiene.
    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Nunca es vacía, por construcción; está para no silenciar el aviso del compilador
    /// sobre `len` sin `is_empty`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn por_defecto_conmuta_con_5xx_red_tiempo_y_sonda() {
        let on = FailureSet::default();
        assert!(on.switches_on(FailureKind::ServerError));
        assert!(on.switches_on(FailureKind::Network));
        assert!(on.switches_on(FailureKind::Timeout));
        assert!(on.switches_on(FailureKind::Unhealthy));
    }

    #[test]
    fn el_limite_de_cuota_no_conmuta_salvo_que_se_pida() {
        let por_defecto = FailureSet::default();
        assert!(!por_defecto.switches_on(FailureKind::RateLimited));
        // Una clave que no vale sí conmuta: a un proveedor le puede faltar y a los demás no.
        assert!(por_defecto.switches_on(FailureKind::Authentication));

        let explicito = FailureSet {
            rate_limited: true,
            ..FailureSet::none()
        };
        assert!(explicito.switches_on(FailureKind::RateLimited));
        assert!(!explicito.switches_on(FailureKind::ServerError));
    }

    #[test]
    fn una_cadena_sin_escalones_no_se_construye() {
        assert!(FallbackChain::new(Capability::TextGeneration, Vec::new()).is_none());
    }
}
