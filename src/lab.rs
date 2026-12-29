//! The lab: runs an amibe in a world step by step, without actors.
//!
//! The rules are exactly those of the actors, but the message order is fixed: the
//! same seed always gives the same life, so amibes can be compared in the same worlds.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::base::engine::Engine;
use crate::life::amibe::{Amibe, is_alive};
use crate::life::body::{Effect, Physiology, Trace};
use crate::speech::signals::Signal;
use crate::worlds::environment::Stimulus;
use crate::worlds::world::{Scents, World};

pub use crate::base::engine::SIZE;

/// Physiology of an amibe that has to find its own food.
///
/// How it was tuned: see `docs/experiments.md`.
pub fn free_living() -> Physiology {
    Physiology {
        basal_cost: 0.05,
        fire_cost: 0.001,
        food_gain: 30.0,
        danger_loss: 30.0,
        ..Physiology::default()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Life {
    /// Steps lived.
    pub age: u64,
    pub died: bool,
    pub eaten: Vec<bool>,
    /// Step at which each item was absorbed.
    pub eaten_at: Vec<u64>,
    /// Scent of each item absorbed.
    pub eaten_scents: Vec<usize>,
}

/// One trial: which world, which amibe, for how long.
#[derive(Debug, Clone, Copy)]
pub struct Trial {
    pub scents: Scents,
    pub physiology: Physiology,
    /// Oracle: the amibe is born knowing what the scents mean. Measures what the body allows.
    pub innate_knowledge: bool,
    pub limit: u64,
    /// Death is checked at this interval. At 1, an exhausted amibe dies at once.
    pub check_every: u64,
}

/// Runs an amibe until it dies or reaches `limit`, on the numeric engine.
pub fn live(seed: u64, trial: &Trial) -> Life {
    let p = trial.physiology;
    let mut world = World::new(seed, trial.scents);
    let mut engine = Engine::new(p, world.scent_count());
    if trial.innate_knowledge {
        for scent in 0..world.scent_count() {
            let food = world.is_food(scent);
            engine.teach(scent, if food { p.food_gain } else { -p.danger_loss });
        }
    }
    let mut senses = Vec::new();
    let mut age = 0;
    let mut died = false;
    while age < trial.limit && !died {
        age += 1;
        world.sense(&engine.pushes, &mut senses);
        engine.step(&senses);
        died = age % trial.check_every == 0 && !engine.is_alive();
    }
    Life {
        age,
        died,
        eaten: world.eaten,
        eaten_at: world.eaten_at,
        eaten_scents: world.eaten_scents,
    }
}

/// The same life, played by the [`Body`](crate::life::body::Body) of the actors, one message at a time.
/// Slow: it is the reference the numeric engine is checked against.
pub fn live_reference(seed: u64, trial: &Trial) -> Life {
    let Trial {
        scents,
        physiology: ref p,
        limit,
        ..
    } = *trial;
    let mut world = World::new(seed, scents);
    let mut bodies = Amibe::ring(0, SIZE, p);
    if trial.innate_knowledge {
        for body in &mut bodies {
            for (scent, food) in world.answer() {
                let strength = if food { p.food_gain } else { -p.danger_loss };
                let trace = Trace {
                    strength,
                    ..Trace::default()
                };
                body.memory.insert(scent.clone(), trace);
            }
        }
    }
    let mut pushes = [0.0f32; SIZE];
    let mut mail: VecDeque<(usize, Signal)> = VecDeque::new();
    let mut effects = Vec::new();

    for step in 1..=limit {
        let stimuli = world.step(&pushes);
        pushes.fill(0.0);
        for (place, body) in bodies.iter_mut().enumerate() {
            body.tick(step, p, &mut effects);
            deliver(place, &mut effects, &mut mail, &mut pushes);
        }
        mail.extend(stimuli.into_iter().map(
            |Stimulus {
                 target,
                 kind,
                 intensity,
             }| {
                (
                    target,
                    Signal::External {
                        kind,
                        step,
                        intensity,
                    },
                )
            },
        ));
        while let Some((place, signal)) = mail.pop_front() {
            bodies[place].receive(signal, p, &mut effects);
            deliver(place, &mut effects, &mut mail, &mut pushes);
        }
        if step % trial.check_every == 0 && !is_alive(&bodies) {
            return Life {
                age: step,
                died: true,
                eaten: world.eaten,
                eaten_at: world.eaten_at,
                eaten_scents: world.eaten_scents,
            };
        }
    }
    Life {
        age: limit,
        died: false,
        eaten: world.eaten,
        eaten_at: world.eaten_at,
        eaten_scents: world.eaten_scents,
    }
}

fn deliver(
    place: usize,
    effects: &mut Vec<Effect>,
    mail: &mut VecDeque<(usize, Signal)>,
    pushes: &mut [f32],
) {
    for effect in effects.drain(..) {
        match effect {
            Effect::Emit { to, signal } => mail.push_back((to.0 as usize, signal)),
            Effect::Push(force) => pushes[place] += force,
            Effect::Persist => {}
        }
    }
}

/// One life per seed, in seed order.
pub fn live_many(seeds: std::ops::Range<u64>, trial: &Trial) -> Vec<Life> {
    let jobs: Vec<_> = seeds.map(|seed| (seed, *trial)).collect();
    live_all(&jobs)
}

/// Spreads lives over the machine's cores and returns them in the requested order.
pub fn live_all(jobs: &[(u64, Trial)]) -> Vec<Life> {
    in_parallel(jobs, |(seed, trial)| live(*seed, trial))
}

/// Applies `work` to each job on all the machine's cores. Results come in the order of the jobs.
pub fn in_parallel<J: Sync, R: Send>(jobs: &[J], work: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut results: Vec<(usize, R)> = std::thread::scope(|scope| {
        let worker = || {
            let mut mine = Vec::new();
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(index) else {
                    return mine;
                };
                mine.push((index, work(job)));
            }
        };
        let threads: Vec<_> = (0..workers).map(|_| scope.spawn(worker)).collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().expect("a life panicked"))
            .collect()
    });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use rand::prelude::*;

    use super::*;
    use crate::genes::evolution::{GENES, Genome};

    #[test]
    fn the_same_seed_gives_the_same_life() {
        let trial = Trial {
            scents: Scents::Informative,
            physiology: free_living(),
            innate_knowledge: false,
            limit: 500,
            check_every: 1,
        };
        assert_eq!(live(7, &trial), live(7, &trial));
    }

    /// Random genomes, in every kind of world: the engine must give the same lives, bit for bit.
    #[test]
    fn the_engine_lives_exactly_like_the_reference() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut genome = Genome::from_physiology(&free_living());
        let worlds = [
            Scents::Informative,
            Scents::Reversing { every: 100 },
            Scents::Meaningless,
            Scents::Rich { pairs: 16, code: 3 },
            Scents::Regions {
                regions: 4,
                here: 2,
                pairs: 4,
                code: 3,
            },
            Scents::Contrary {
                regions: 4,
                here: 2,
                pairs: 16,
                code: 3,
            },
        ];
        let mut steps = 0;
        for seed in 0..120 {
            let trial = Trial {
                scents: worlds[seed as usize % worlds.len()],
                physiology: genome.physiology(),
                innate_knowledge: seed % 7 == 0,
                limit: 600,
                check_every: 1 + seed % 2 * 99,
            };
            let life = live(seed, &trial);
            assert_eq!(
                life,
                live_reference(seed, &trial),
                "seed {seed}, {genome:?}"
            );
            steps += life.age;
            genome = genome.mutated(GENES, &mut rng);
        }
        assert!(steps > 20_000, "lives too short to prove anything: {steps}");
    }
}
