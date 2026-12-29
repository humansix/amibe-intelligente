//! The organic compound: a Ractor actor around a [`Body`].

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};

use crate::life::body::{Body, Effect, Physiology};
use crate::speech::signals::{CompoundId, Signal};
use crate::storage::persistence::Store;
use crate::worlds::environment::EnvironmentMsg;

/// Directory: finds the living actor behind a stable identity.
pub type Directory = Arc<HashMap<CompoundId, ActorRef<CompoundMsg>>>;

pub enum CompoundMsg {
    Signal(Signal),
    /// Time passes, even without a stimulus.
    Tick(u64),
    Wire(Directory),
    /// Connects the compound to the world: its place in the ring, and who receives its pushes.
    Attach {
        place: usize,
        world: ActorRef<EnvironmentMsg>,
    },
    Save,
    Inspect(RpcReplyPort<Body>),
}

pub struct Compound;

pub struct CompoundArgs {
    pub amibe: Arc<str>,
    pub body: Body,
    pub physiology: Physiology,
    pub store: Store,
    pub save_every: Duration,
}

pub struct CompoundState {
    amibe: Arc<str>,
    body: Body,
    physiology: Physiology,
    store: Store,
    directory: Directory,
    world: Option<(usize, ActorRef<EnvironmentMsg>)>,
    effects: Vec<Effect>,
    dirty: bool,
}

impl CompoundState {
    fn apply(&mut self) -> Result<(), ActorProcessingErr> {
        self.dirty = true;
        let mut persist = false;
        for effect in self.effects.drain(..) {
            match effect {
                // A neighbour that is dead or stopping simply misses the signal.
                Effect::Emit { to, signal } => {
                    if let Some(peer) = self.directory.get(&to) {
                        let _ = peer.send_message(CompoundMsg::Signal(signal));
                    }
                }
                Effect::Push(force) => {
                    if let Some((place, world)) = &self.world {
                        let _ = world.send_message(EnvironmentMsg::Push {
                            place: *place,
                            force,
                        });
                    }
                }
                Effect::Persist => persist = true,
            }
        }
        if persist {
            self.save()?
        }
        Ok(())
    }

    fn save(&mut self) -> Result<(), ActorProcessingErr> {
        self.store.save(&self.amibe, self.body.clone())?;
        self.dirty = false;
        Ok(())
    }
}

impl Actor for Compound {
    type Msg = CompoundMsg;
    type State = CompoundState;
    type Arguments = CompoundArgs;

    async fn pre_start(
        &self,
        myself: ActorRef<Self::Msg>,
        args: CompoundArgs,
    ) -> Result<Self::State, ActorProcessingErr> {
        myself.send_interval(args.save_every, || CompoundMsg::Save);
        Ok(CompoundState {
            amibe: args.amibe,
            body: args.body,
            physiology: args.physiology,
            store: args.store,
            directory: Directory::default(),
            world: None,
            effects: Vec::new(),
            dirty: true,
        })
    }

    async fn handle(
        &self,
        _myself: ActorRef<Self::Msg>,
        message: CompoundMsg,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        match message {
            CompoundMsg::Signal(signal) => {
                state
                    .body
                    .receive(signal, &state.physiology, &mut state.effects);
                state.apply()?;
            }
            CompoundMsg::Tick(step) => {
                state.body.tick(step, &state.physiology, &mut state.effects);
                state.apply()?;
            }
            CompoundMsg::Attach { place, world } => state.world = Some((place, world)),
            CompoundMsg::Wire(directory) => state.directory = directory,
            CompoundMsg::Save => {
                if state.dirty {
                    state.save()?;
                }
            }
            CompoundMsg::Inspect(reply) => {
                let _ = reply.send(state.body.clone());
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
