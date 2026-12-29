//! The tank: the part of a colony's soup that lives on one machine.
//!
//! It passes the lessons of each organism to the other local ones and to the other machines. Nobody
//! waits: an organism reads what has arrived between two bursts.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use tokio::sync::mpsc::UnboundedSender;

use crate::base::link::Frame;
use crate::life::organism::{LateLesson, OrganismMsg};

pub enum TankMsg {
    /// An organism enters the tank. Once `done` is answered, whatever it is asked next, it does as a
    /// member.
    Join {
        organism: ActorRef<OrganismMsg>,
        done: RpcReplyPort<()>,
    },
    /// Lessons released by a local organism.
    Release {
        from: usize,
        lessons: Vec<LateLesson>,
    },
    /// Lessons from another machine. They are not sent further: every machine links to all others.
    Arrive(Vec<LateLesson>),
}

pub struct Tank;

pub struct TankState {
    colony: u32,
    members: Vec<ActorRef<OrganismMsg>>,
    links: Vec<UnboundedSender<Frame>>,
}

impl TankState {
    /// `from` is the place of the sender, or nothing if it lives on another machine.
    fn pass(&self, from: Option<usize>, lessons: &[LateLesson]) {
        for (i, member) in self.members.iter().enumerate() {
            if Some(i) != from {
                // A stopped organism simply misses the lesson.
                let _ = member.send_message(OrganismMsg::Hear {
                    lessons: lessons.to_vec(),
                    far: from.is_none(),
                });
            }
        }
    }
}

impl Actor for Tank {
    type Msg = TankMsg;
    type State = TankState;
    /// Number of the colony, and links to the other machines.
    type Arguments = (u32, Vec<UnboundedSender<Frame>>);

    async fn pre_start(
        &self,
        _myself: ActorRef<Self::Msg>,
        (colony, links): Self::Arguments,
    ) -> Result<Self::State, ActorProcessingErr> {
        Ok(TankState {
            colony,
            members: Vec::new(),
            links,
        })
    }

    async fn handle(
        &self,
        myself: ActorRef<Self::Msg>,
        message: TankMsg,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        match message {
            TankMsg::Join { organism, done } => {
                let place = state.members.len();
                organism.send_message(OrganismMsg::Enter {
                    tank: myself,
                    place,
                })?;
                state.members.push(organism);
                let _ = done.send(());
            }
            TankMsg::Release { from, lessons } => {
                state.pass(Some(from), &lessons);
                for link in &state.links {
                    let colony = state.colony;
                    let lessons = lessons.clone();
                    // A closed link must not stop the local colony.
                    let _ = link.send(Frame::Lessons { colony, lessons });
                }
            }
            TankMsg::Arrive(lessons) => state.pass(None, &lessons),
        }
        Ok(())
    }
}

/// The tanks of this machine, by colony, to hand over what arrives from the network.
#[derive(Clone, Default)]
pub struct Tanks(Arc<Mutex<HashMap<u32, ActorRef<TankMsg>>>>);

impl Tanks {
    pub fn insert(&self, colony: u32, tank: ActorRef<TankMsg>) {
        self.lock().insert(colony, tank);
    }

    pub fn remove(&self, colony: u32) {
        self.lock().remove(&colony);
    }

    /// Lessons for a colony that is not here, or no longer, are dropped.
    pub fn arrive(&self, colony: u32, lessons: Vec<LateLesson>) {
        if let Some(tank) = self.lock().get(&colony) {
            let _ = tank.send_message(TankMsg::Arrive(lessons));
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u32, ActorRef<TankMsg>>> {
        self.0
            .lock()
            .expect("no code panics while holding the tanks")
    }
}
