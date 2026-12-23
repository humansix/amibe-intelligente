//! L'environnement : un acteur qui fait avancer le temps et envoie des stimuli.

use std::time::Duration;

use ractor::{Actor, ActorProcessingErr, ActorRef, RpcReplyPort};
use rand::prelude::*;

use crate::compound::CompoundMsg;
use crate::signals::{Kind, Signal};

/// Un stimulus et la position, dans l'anneau, du composé touché.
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

/// Décide des stimuli de chaque pas de temps, selon les poussées reçues de chaque composé depuis le
/// pas précédent. Toute expérience se décrit ainsi.
pub type Scenario = Box<dyn FnMut(u64, &[f32], &mut StdRng) -> Vec<Stimulus> + Send>;

/// Un monde simple : souvent de la nourriture, parfois un danger, souvent une lumière sans effet.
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
    /// Joue `steps` pas de temps, puis répond.
    Run {
        steps: u64,
        done: RpcReplyPort<()>,
    },
    Step,
    /// Un composé pousse l'amibe de son côté.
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
    /// Dernier pas déjà vécu : le temps reprend juste après.
    pub clock: u64,
    /// Durée réelle d'un pas.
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
        // Le pas de reprise entre dans la graine : une amibe réveillée ne revit pas la même journée.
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
                    return Err("une simulation est déjà en cours".into());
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
                        .ok_or("stimulus hors de l'anneau")?;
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

/// Fait vivre `steps` pas de temps à des composés, et attend la fin.
pub async fn live(args: EnvironmentArgs, steps: u64) -> Result<(), crate::persistence::Error> {
    let pace = args.pace;
    let (environment, handle) = Actor::spawn(None, Environment, args).await?;
    let finished = environment
        .call(|done| EnvironmentMsg::Run { steps, done }, None)
        .await?;
    environment.stop(None);
    handle.await?;
    if !finished.is_success() {
        return Err("l'environnement s'est arrêté avant la fin".into());
    }
    // Laisse retomber les dernières cascades.
    tokio::time::sleep(pace.max(Duration::from_millis(50))).await;
    Ok(())
}
