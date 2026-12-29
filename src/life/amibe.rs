//! An amibe (amoeba): compounds linked in a ring, plus the connections they learn.

use std::sync::Arc;
use std::time::Duration;

use ractor::{Actor, ActorRef, call_t};

use crate::base::compound::{Compound, CompoundArgs, CompoundMsg, Directory};
use crate::life::body::{Body, Physiology};
use crate::speech::signals::CompoundId;
use crate::storage::persistence::{Error, Store};

const SAVE_EVERY: Duration = Duration::from_secs(2);
const TIMEOUT: Duration = Duration::from_secs(10);

pub struct Amibe {
    pub name: Arc<str>,
    /// True if the amibe was reloaded from the database.
    pub resumed: bool,
    /// Last time step lived.
    pub clock: u64,
    compounds: Vec<(CompoundId, ActorRef<CompoundMsg>)>,
    store: Store,
}

impl Amibe {
    /// Wakes the amibe `name` if the database has it (`size` is then ignored), otherwise creates it.
    pub async fn awaken(
        name: &str,
        size: usize,
        physiology: Physiology,
        store: Store,
    ) -> Result<Self, Error> {
        let mut bodies = store.load(name).await?;
        let resumed = !bodies.is_empty();
        if !resumed {
            bodies = Self::ring(store.reserve_ids(size as u64).await?, size, &physiology);
        }
        let clock = bodies.iter().map(|b| b.clock).max().unwrap_or(0);

        let name: Arc<str> = name.into();
        let mut compounds = Vec::with_capacity(bodies.len());
        for body in bodies {
            let id = body.id;
            let args = CompoundArgs {
                amibe: name.clone(),
                body,
                physiology,
                store: store.clone(),
                save_every: SAVE_EVERY,
            };
            let (actor, _) = Actor::spawn(None, Compound, args).await?;
            compounds.push((id, actor));
        }
        let directory: Directory = Arc::new(compounds.iter().cloned().collect());
        for (_, actor) in &compounds {
            actor.send_message(CompoundMsg::Wire(directory.clone()))?;
        }
        Ok(Self {
            name,
            resumed,
            clock,
            compounds,
            store,
        })
    }

    /// New compounds, each linked to its two membrane neighbours.
    pub fn ring(first_id: u64, size: usize, physiology: &Physiology) -> Vec<Body> {
        let id = |i: usize| CompoundId(first_id + (i % size) as u64);
        (0..size)
            .map(|i| {
                let mut body = Body::new(id(i), physiology);
                body.link_innate(id(i + 1));
                body.link_innate(id(i + size - 1));
                body
            })
            .collect()
    }

    pub fn actors(&self) -> Vec<ActorRef<CompoundMsg>> {
        self.compounds
            .iter()
            .map(|(_, actor)| actor.clone())
            .collect()
    }

    /// A copy of each compound's state, in ring order.
    pub async fn inspect(&self) -> Result<Vec<Body>, Error> {
        let mut bodies = Vec::with_capacity(self.compounds.len());
        for (id, actor) in &self.compounds {
            let body = call_t!(actor, CompoundMsg::Inspect, TIMEOUT.as_millis() as u64)
                .map_err(|e| format!("compound {} unreachable: {e}", id.0))?;
            bodies.push(body);
        }
        Ok(bodies)
    }

    /// Puts the amibe to sleep: each compound finishes its messages, saves itself and stops.
    pub async fn sleep(self) -> Result<(), Error> {
        for (id, actor) in &self.compounds {
            actor
                .drain_and_wait(Some(TIMEOUT))
                .await
                .map_err(|e| format!("stopping compound {}: {e}", id.0))?;
        }
        self.store.flush().await
    }
}

/// An amibe lives as long as the total energy of its compounds is positive.
pub fn is_alive(bodies: &[Body]) -> bool {
    bodies.iter().map(|b| b.energy).sum::<f32>() > 0.0
}
