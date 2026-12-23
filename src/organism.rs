//! An organism: a whole amibe and its world in a single Ractor actor, on the numeric engine.
//!
//! Between actors go messages; inside one, only arrays. This is the unit to spread over a cluster: an
//! organism never waits for anyone while it lives.

use std::sync::Arc;

use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use serde::{Deserialize, Serialize};

use crate::body::Physiology;
use crate::engine::{Engine, Sense};
use crate::persistence::{Error, Store};
use crate::world::{Scents, World, WorldState};

/// Steps lived in one go, about a millisecond: between two bursts, the actor reads its messages.
const BURST: u64 = 256;
/// Steps between two saves. Counted in steps, not in seconds, so that saving is part of a
/// reproducible life.
pub const SAVE_EVERY: u64 = 10_000;

/// The state of an organism. As saved, it is all it takes to resume the life where it stopped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Life {
    pub age: u64,
    pub died: bool,
    pub food: u64,
    pub poison: u64,
    pub engine: Engine,
    pub world: WorldState,
}

#[derive(Debug, Clone, Copy)]
pub struct Birth {
    pub seed: u64,
    pub scents: Scents,
    pub physiology: Physiology,
}

/// An organism while it lives.
struct Living {
    age: u64,
    died: bool,
    food: u64,
    poison: u64,
    engine: Engine,
    world: World,
    senses: Vec<Sense>,
}

impl Living {
    fn born(birth: Birth) -> Self {
        Self {
            age: 0,
            died: false,
            food: 0,
            poison: 0,
            engine: Engine::new(birth.physiology),
            world: World::new(birth.seed, birth.scents),
            senses: Vec::new(),
        }
    }

    fn resumed(life: Life) -> Self {
        Self {
            age: life.age,
            died: life.died,
            food: life.food,
            poison: life.poison,
            engine: life.engine,
            world: life.world.into(),
            senses: Vec::new(),
        }
    }

    fn state(&self) -> Life {
        Life {
            age: self.age,
            died: self.died,
            food: self.food,
            poison: self.poison,
            engine: self.engine.clone(),
            world: self.world.state(),
        }
    }

    /// Lives up to `steps` more steps, or until death.
    fn live(&mut self, steps: u64) {
        for _ in 0..steps {
            if self.died {
                break;
            }
            self.age += 1;
            self.world.sense(&self.engine.pushes, &mut self.senses);
            self.engine.step(&self.senses);
            self.died = !self.engine.is_alive();
        }
        for food in self.world.digest() {
            *(if food {
                &mut self.food
            } else {
                &mut self.poison
            }) += 1;
        }
    }
}

pub enum OrganismMsg {
    /// Lives `steps` more steps, then replies with the state reached. Refused, without a reply, while
    /// a previous request is running.
    Live {
        steps: u64,
        done: RpcReplyPort<Life>,
    },
    Burst,
    Inspect(RpcReplyPort<Life>),
}

pub struct Organism;

pub struct OrganismArgs {
    pub name: Arc<str>,
    /// The life to resume, or a birth.
    pub start: Result<Life, Birth>,
    pub store: Store,
}

pub struct OrganismState {
    name: Arc<str>,
    life: Living,
    store: Store,
    run: Option<(u64, RpcReplyPort<Life>)>,
}

impl OrganismState {
    fn save(&mut self) -> Result<(), Error> {
        self.life.world.reseed();
        self.store.save_life(&self.name, self.life.state())
    }
}

impl Organism {
    /// Wakes the organism `name` if the database has it, otherwise gives birth to it.
    /// Returns its actor, and whether it was resumed.
    pub async fn awaken(
        name: &str,
        store: Store,
        birth: Birth,
    ) -> Result<(ActorRef<OrganismMsg>, bool), Error> {
        let saved = store.load_life(name).await?;
        let resumed = saved.is_some();
        let args = OrganismArgs {
            name: name.into(),
            start: saved.ok_or(birth),
            store,
        };
        let (actor, _) = Actor::spawn(None, Organism, args).await?;
        Ok((actor, resumed))
    }
}

/// Asks an organism to live `steps` more steps and waits for the state it reaches.
pub async fn live(organism: &ActorRef<OrganismMsg>, steps: u64) -> Result<Life, Error> {
    let answer = organism
        .call(|done| OrganismMsg::Live { steps, done }, None)
        .await?;
    answer.success_or("the organism stopped before the end, or was already living".into())
}

impl Actor for Organism {
    type Msg = OrganismMsg;
    type State = OrganismState;
    type Arguments = OrganismArgs;

    async fn pre_start(
        &self,
        _myself: ActorRef<Self::Msg>,
        args: OrganismArgs,
    ) -> Result<Self::State, ActorProcessingErr> {
        let OrganismArgs { name, start, store } = args;
        Ok(OrganismState {
            name,
            life: start.map_or_else(Living::born, Living::resumed),
            store,
            run: None,
        })
    }

    async fn handle(
        &self,
        myself: ActorRef<Self::Msg>,
        message: OrganismMsg,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        match message {
            OrganismMsg::Live { steps, done } => {
                if state.run.is_some() {
                    // An error here would stop the actor and lose its life since the last save.
                    // Dropping `done` tells the caller.
                    return Ok(());
                }
                state.run = Some((steps, done));
                myself.send_message(OrganismMsg::Burst)?;
            }
            OrganismMsg::Burst => {
                let Some((left, done)) = state.run.take() else {
                    return Ok(());
                };
                let until_save = SAVE_EVERY - state.life.age % SAVE_EVERY;
                let steps = left.min(BURST).min(until_save);
                state.life.live(steps);
                if !state.life.died && steps == until_save {
                    state.save()?;
                }
                if left == steps || state.life.died {
                    let _ = done.send(state.life.state());
                } else {
                    state.run = Some((left - steps, done));
                    myself.send_message(OrganismMsg::Burst)?;
                }
            }
            OrganismMsg::Inspect(reply) => {
                let _ = reply.send(state.life.state());
            }
        }
        Ok(())
    }

    async fn post_stop(
        &self,
        _myself: ActorRef<Self::Msg>,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        state.save()
    }
}
