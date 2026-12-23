//! Le laboratoire : fait vivre une amibe dans un monde, sans acteurs, pas à pas.
//!
//! Les règles sont exactement celles des acteurs ([`Body`]), mais l'ordre des messages est fixe : la
//! même graine donne toujours la même vie, ce qui permet de comparer des amibes à monde égal.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::amibe::{Amibe, is_alive};
use crate::body::{Effect, Physiology, Trace};
use crate::environment::Stimulus;
use crate::signals::Signal;
use crate::world::{Scents, World};

pub const SIZE: usize = 12;

/// Physiologie d'une amibe qui doit trouver elle-même sa nourriture.
///
/// Réglée sans jamais regarder l'amibe qui apprend (voir `docs/experiences.md`).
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
    /// Pas vécus.
    pub age: u64,
    pub died: bool,
    pub eaten: Vec<bool>,
}

/// Une expérience : quel monde, quelle amibe, combien de temps.
#[derive(Debug, Clone, Copy)]
pub struct Trial {
    pub scents: Scents,
    pub physiology: Physiology,
    /// Oracle : l'amibe naît en connaissant le sens des odeurs. Mesure ce que le corps permet.
    pub innate_knowledge: bool,
    pub limit: u64,
    /// La mort est constatée à cet intervalle. À 1, toute amibe épuisée meurt aussitôt.
    pub check_every: u64,
}

/// Fait vivre une amibe jusqu'à sa mort ou jusqu'à `limit`.
pub fn live(seed: u64, trial: &Trial) -> Life {
    let Trial {
        scents,
        physiology: ref p,
        limit,
        ..
    } = *trial;
    let mut world = World::new(seed, scents);
    let mut bodies = Amibe::ring(0, SIZE, p);
    if trial.innate_knowledge {
        let [food, poison] = world.answer();
        for body in &mut bodies {
            for (scent, strength) in [(&food, p.food_gain), (&poison, -p.danger_loss)] {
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
            };
        }
    }
    Life {
        age: limit,
        died: false,
        eaten: world.eaten,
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

/// Une vie par graine, dans l'ordre des graines.
pub fn live_many(seeds: std::ops::Range<u64>, trial: &Trial) -> Vec<Life> {
    let jobs: Vec<_> = seeds.map(|seed| (seed, *trial)).collect();
    live_all(&jobs)
}

/// Répartit des vies sur les cœurs de la machine et les rend dans l'ordre demandé.
pub fn live_all(jobs: &[(u64, Trial)]) -> Vec<Life> {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut lives: Vec<(usize, Life)> = std::thread::scope(|scope| {
        let work = || {
            let mut mine = Vec::new();
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some((seed, trial)) = jobs.get(index) else {
                    return mine;
                };
                mine.push((index, live(*seed, trial)));
            }
        };
        let threads: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().expect("une vie a paniqué"))
            .collect()
    });
    lives.sort_by_key(|(index, _)| *index);
    lives.into_iter().map(|(_, life)| life).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
