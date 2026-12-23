//! What travels between compounds.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Stable identity of a compound. It survives restarts, unlike Ractor's `ActorId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CompoundId(pub u64);

/// Kind of a signal: "food", "danger", "light"...
pub type Kind = Arc<str>;

/// Identifies a cascade: the compound that started it and its emission number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CascadeId {
    pub origin: CompoundId,
    pub seq: u64,
}

#[derive(Debug, Clone)]
pub enum Signal {
    /// Comes from the environment.
    External {
        kind: Kind,
        step: u64,
        /// From 0 to 1. A contact is 1; a scent fades with distance.
        intensity: f32,
    },
    /// Energy given by a membrane neighbour.
    Nutrient { amount: f32 },
    /// Relayed by another compound.
    Internal {
        kind: Kind,
        step: u64,
        cascade: CascadeId,
        from: CompoundId,
        strength: f32,
        /// Number of hops left, including this one.
        ttl: u8,
    },
}
