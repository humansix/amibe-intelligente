//! Ce qui circule entre les composés.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Identité stable d'un composé. Elle survit aux redémarrages, contrairement à l'`ActorId` de Ractor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CompoundId(pub u64);

/// Nature d'un signal : « food », « danger », « light »…
pub type Kind = Arc<str>;

/// Identifie une cascade : le composé qui l'a déclenchée et son numéro d'émission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CascadeId {
    pub origin: CompoundId,
    pub seq: u64,
}

#[derive(Debug, Clone)]
pub enum Signal {
    /// Vient de l'environnement.
    External {
        kind: Kind,
        step: u64,
        /// De 0 à 1. Un contact vaut 1, une odeur faiblit avec la distance.
        intensity: f32,
    },
    /// Énergie cédée par un voisin de membrane.
    Nutrient { amount: f32 },
    /// Relayé par un autre composé.
    Internal {
        kind: Kind,
        step: u64,
        cascade: CascadeId,
        from: CompoundId,
        strength: f32,
        /// Nombre de sauts restants, celui-ci compris.
        ttl: u8,
    },
}
