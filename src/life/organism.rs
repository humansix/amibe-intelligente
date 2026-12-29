//! An organism: a whole amibe and its world in a single Ractor actor, on the numeric engine.
//!
//! Between actors go messages; inside one, only arrays. This is the unit to spread over a cluster: an
//! organism never waits for anyone while it lives. In a [`Tank`](crate::worlds::tank::Tank), it shares lessons.

use std::sync::Arc;

use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use serde::{Deserialize, Serialize};

use crate::base::engine::{Engine, Lesson, Sense};
use crate::life::body::Physiology;
use crate::storage::persistence::{Error, Store};
use crate::worlds::tank::TankMsg;
use crate::worlds::world::{Scents, World, WorldState};

/// Steps lived in one go, about a millisecond: between two bursts, the actor reads its messages.
const BURST: u64 = 256;
/// Shorter bursts in a tank, to hear the others sooner.
const SOCIAL_BURST: u64 = 32;
/// Strength of a lesson received, against 1 for one's own experience.
const LISTENING: f32 = 0.5;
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
    /// Exchanges the meanings of the scents drawn with the seed.
    pub swapped: bool,
}

/// A lesson on its way, with the age of its sender.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LateLesson {
    pub sent_at: u64,
    pub lesson: Lesson,
}

/// How late the lessons heard were, in steps, going by the ages of both amibes. A lesson from an amibe
/// older than its listener counts as 0.
#[derive(Debug, Clone, Copy, Default)]
pub struct Heard {
    pub lessons: u64,
    pub total_delay: u64,
    pub max_delay: u64,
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
    /// Lessons to release, when others can hear them.
    released: Option<Vec<LateLesson>>,
    /// Heard from this machine, and from the others.
    heard: [Heard; 2],
}

impl Living {
    fn born(birth: Birth) -> Self {
        let mut world = World::new(birth.seed, birth.scents);
        if birth.swapped {
            world.swap_scents();
        }
        Self {
            age: 0,
            died: false,
            food: 0,
            poison: 0,
            engine: Engine::new(birth.physiology, world.scent_count()),
            world,
            senses: Vec::new(),
            released: None,
            heard: Default::default(),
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
            released: None,
            heard: Default::default(),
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
            if let Some(released) = &mut self.released {
                let sent_at = self.age;
                let lessons = self.engine.lessons.iter();
                released.extend(lessons.map(|&lesson| LateLesson { sent_at, lesson }));
            }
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

impl Living {
    fn hear(&mut self, lessons: &[LateLesson], far: bool) {
        if self.died {
            return;
        }
        for LateLesson { sent_at, lesson } in lessons {
            let delay = self.age.saturating_sub(*sent_at);
            let heard = &mut self.heard[usize::from(far)];
            heard.lessons += 1;
            heard.total_delay += delay;
            heard.max_delay = heard.max_delay.max(delay);
            self.engine.listen(*lesson, LISTENING);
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
    /// Starts sharing lessons with the others in this tank.
    Enter {
        tank: ActorRef<TankMsg>,
        place: usize,
    },
    Hear {
        lessons: Vec<LateLesson>,
        /// Do they come from another machine?
        far: bool,
    },
    /// How late were the lessons heard so far, from this machine and from the others?
    Delays(RpcReplyPort<[Heard; 2]>),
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
    tank: Option<(ActorRef<TankMsg>, usize)>,
}

impl OrganismState {
    /// Hands the lessons of the last burst to the tank.
    fn release(&mut self) {
        let (Some((tank, from)), Some(released)) = (&self.tank, &mut self.life.released) else {
            return;
        };
        if !released.is_empty() {
            let from = *from;
            let lessons = std::mem::take(released);
            // If the tank has stopped, the amibe goes on alone.
            let _ = tank.send_message(TankMsg::Release { from, lessons });
        }
    }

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
            tank: None,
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
                let burst = if state.tank.is_some() {
                    SOCIAL_BURST
                } else {
                    BURST
                };
                let steps = left.min(burst).min(until_save);
                state.life.live(steps);
                state.release();
                if !state.life.died && steps == until_save {
                    state.save()?;
                }
                if left == steps || state.life.died {
                    let _ = done.send(state.life.state());
                } else {
                    state.run = Some((left - steps, done));
                    myself.send_message(OrganismMsg::Burst)?;
                    // Without this, the actors woken by this one can wait behind it for thousands of
                    // steps, on the same core: Tokio only interrupts a task that lets it.
                    tokio::task::yield_now().await;
                }
            }
            OrganismMsg::Enter { tank, place } => {
                state.tank = Some((tank, place));
                state.life.released = Some(Vec::new());
            }
            OrganismMsg::Hear { lessons, far } => state.life.hear(&lessons, far),
            OrganismMsg::Delays(reply) => {
                let _ = reply.send(state.life.heard);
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
