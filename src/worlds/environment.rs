//! The environment: an actor that moves time forward and sends stimuli.

use std::time::Duration;

use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use rand::prelude::*;

use crate::base::compound::CompoundMsg;
use crate::speech::signals::{Kind, Signal};

/// A stimulus and the ring position of the compound it reaches.
pub struct Stimulus {
    pub target: usize,
    pub kind: Kind,
    pub intensity: f32,
}

impl Stimulus {
    pub fn touch(target: usize, kind: &str) -> Self {
        Self {
            target,
            kind: kind.into(),
            intensity: 1.0,
        }
    }
}

/// Decides the stimuli of each time step, given the pushes received from each compound since the
/// previous step. Every experiment is described this way.
pub type Scenario = Box<dyn FnMut(u64, &[f32], &mut StdRng) -> Vec<Stimulus> + Send>;

/// A simple world: often food, sometimes danger, often a light with no effect.
pub fn wild(size: usize) -> Scenario {
    Box::new(move |_, _, rng| {
        let mut stimuli = Vec::new();
        for (kind, probability) in [("food", 0.5), ("danger", 0.2), ("light", 0.5)] {
            if rng.random_bool(probability) {
                stimuli.push(Stimulus::touch(rng.random_range(0..size), kind));
            }
        }
        stimuli
    })
}

pub enum EnvironmentMsg {
    /// Plays `steps` time steps, then replies.
    Run {
        steps: u64,
        done: RpcReplyPort<()>,
    },
    Step,
    /// A compound pushes the amibe towards its own side.
    Push {
        place: usize,
        force: f32,
    },
}

pub struct Environment;

pub struct EnvironmentArgs {
    pub targets: Vec<ActorRef<CompoundMsg>>,
    pub scenario: Scenario,
    pub seed: u64,
    /// Last step already lived: time resumes right after it.
    pub clock: u64,
    /// Real duration of one step.
    pub pace: Duration,
}

pub struct EnvironmentState {
    args: EnvironmentArgs,
    rng: StdRng,
    pushes: Vec<f32>,
    run: Option<(u64, RpcReplyPort<()>)>,
}

impl Actor for Environment {
    type Msg = EnvironmentMsg;
    type State = EnvironmentState;
    type Arguments = EnvironmentArgs;

    async fn pre_start(
        &self,
        myself: ActorRef<Self::Msg>,
        args: EnvironmentArgs,
    ) -> Result<Self::State, ActorProcessingErr> {
        for (place, target) in args.targets.iter().enumerate() {
            let world = myself.clone();
            target.send_message(CompoundMsg::Attach { place, world })?;
        }
        let pushes = vec![0.0; args.targets.len()];
        // The resume step is part of the seed: a woken amibe does not relive the same day.
        let rng = StdRng::seed_from_u64(args.seed ^ args.clock);
        Ok(EnvironmentState {
            args,
            rng,
            pushes,
            run: None,
        })
    }

    async fn handle(
        &self,
        myself: ActorRef<Self::Msg>,
        message: EnvironmentMsg,
        state: &mut Self::State,
    ) -> Result<(), ActorProcessingErr> {
        match message {
            EnvironmentMsg::Run { steps, done } => {
                if state.run.is_some() {
                    return Err("a simulation is already running".into());
                }
                state.run = Some((steps, done));
                myself.send_message(EnvironmentMsg::Step)?;
            }
            EnvironmentMsg::Push { place, force } => state.pushes[place] += force,
            EnvironmentMsg::Step => {
                let Some((remaining, done)) = state.run.take() else {
                    return Ok(());
                };
                if remaining == 0 {
                    let _ = done.send(());
                    return Ok(());
                }
                state.run = Some((remaining - 1, done));
                state.args.clock += 1;
                let step = state.args.clock;
                for target in &state.args.targets {
                    target.send_message(CompoundMsg::Tick(step))?;
                }
                let stimuli = (state.args.scenario)(step, &state.pushes, &mut state.rng);
                state.pushes.fill(0.0);
                for Stimulus {
                    target,
                    kind,
                    intensity,
                } in stimuli
                {
                    let target = state
                        .args
                        .targets
                        .get(target)
                        .ok_or("stimulus outside the ring")?;
                    let signal = Signal::External {
                        kind,
                        step,
                        intensity,
                    };
                    target.send_message(CompoundMsg::Signal(signal))?;
                }
                myself.send_after(state.args.pace, || EnvironmentMsg::Step);
            }
        }
        Ok(())
    }
}

/// Runs compounds for `steps` time steps and waits for the end.
pub async fn live(
    args: EnvironmentArgs,
    steps: u64,
) -> Result<(), crate::storage::persistence::Error> {
    let pace = args.pace;
    let (environment, handle) = Actor::spawn(None, Environment, args).await?;
    let finished = environment
        .call(|done| EnvironmentMsg::Run { steps, done }, None)
        .await?;
    environment.stop(None);
    handle.await?;
    if !finished.is_success() {
        return Err("the environment stopped before the end".into());
    }
    // Lets the last cascades settle.
    tokio::time::sleep(pace.max(Duration::from_millis(50))).await;
    Ok(())
}
