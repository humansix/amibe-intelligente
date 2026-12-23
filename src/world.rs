//! A flat world without edges, where the amibe moves among food and poison.
//!
//! Everything has a scent. Which one announces food is drawn at random in each
//! world: no innate answer can work, it has to be learned.

use std::f32::consts::TAU;

use rand::prelude::*;
use serde::{Deserialize, Serialize};

use crate::engine::{Sense, What};
use crate::environment::Stimulus;
use crate::signals::Kind;

const SIDE: f32 = 60.0;
const ITEMS: usize = 8;
const RADIUS: f32 = 3.0;
/// Distance from the amibe's centre at which it absorbs an item.
const REACH: f32 = 4.0;
const SPEED: f32 = 1.0;
/// Distance over which a scent loses about two thirds of its intensity.
const SCENT_RANGE: f32 = 5.0;
const FAINTEST: f32 = 0.05;
/// Weight of the pushes against the amibe's momentum.
const STEERING: f32 = 0.1;
/// Irregularity of the spontaneous walk, in radians per step.
const WANDER: f32 = 0.3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Item {
    at: (f32, f32),
    food: bool,
    scent: usize,
}

/// What a scent says about an item.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Scents {
    /// Always the same scent for food, and the other one for poison.
    Informative,
    /// The two scents swap meanings every `every` steps: what was learned becomes wrong.
    Reversing { every: u64 },
    /// Random scent: there is nothing to learn.
    Meaningless,
}

pub struct World {
    rng: StdRng,
    /// Seed the generator last restarted from.
    seed: u64,
    scents: Scents,
    /// Scent of food in this world.
    food_scent: usize,
    items: Vec<Item>,
    names: [Kind; 2],
    pub at: (f32, f32),
    heading: f32,
    /// What the amibe absorbed, in order: `true` for food.
    pub eaten: Vec<bool>,
    /// Step at which each item was absorbed.
    pub eaten_at: Vec<u64>,
    clock: u64,
}

/// The state of a world, to look at or to save. The random generator cannot be part of it: call
/// [`World::reseed`] just before saving, and the world resumed goes on like the one that never stopped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldState {
    seed: u64,
    scents: Scents,
    food_scent: usize,
    items: Vec<Item>,
    at: (f32, f32),
    heading: f32,
    clock: u64,
}

impl WorldState {
    /// Scent of food and scent of poison, as scent numbers.
    pub fn answer_index(&self) -> [usize; 2] {
        [self.food_scent, 1 - self.food_scent]
    }
}

impl From<WorldState> for World {
    fn from(saved: WorldState) -> Self {
        Self {
            rng: StdRng::seed_from_u64(saved.seed),
            seed: saved.seed,
            scents: saved.scents,
            food_scent: saved.food_scent,
            items: saved.items,
            names: scent_names(),
            at: saved.at,
            heading: saved.heading,
            eaten: Vec::new(),
            eaten_at: Vec::new(),
            clock: saved.clock,
        }
    }
}

fn scent_names() -> [Kind; 2] {
    ["scent A".into(), "scent B".into()]
}

/// Shortest move from `a` to `b` in a world without edges.
fn toward(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let wrap = |d: f32| (d + SIDE / 2.0).rem_euclid(SIDE) - SIDE / 2.0;
    (wrap(b.0 - a.0), wrap(b.1 - a.1))
}

impl World {
    pub fn new(seed: u64, scents: Scents) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let food_scent = rng.random_range(0..2);
        let mut world = Self {
            heading: rng.random_range(0.0..TAU),
            rng,
            seed,
            scents,
            food_scent,
            items: Vec::new(),
            names: scent_names(),
            at: (SIDE / 2.0, SIDE / 2.0),
            eaten: Vec::new(),
            eaten_at: Vec::new(),
            clock: 0,
        };
        for i in 0..2 * ITEMS {
            let item = world.grow(i < ITEMS);
            world.items.push(item);
        }
        world
    }

    /// Scent of food and scent of poison (not applicable when scents are meaningless).
    pub fn answer(&self) -> [Kind; 2] {
        self.answer_index().map(|scent| self.names[scent].clone())
    }

    /// The same answer, as scent numbers.
    pub fn answer_index(&self) -> [usize; 2] {
        [self.food_scent, 1 - self.food_scent]
    }

    pub fn state(&self) -> WorldState {
        WorldState {
            seed: self.seed,
            scents: self.scents,
            food_scent: self.food_scent,
            items: self.items.clone(),
            at: self.at,
            heading: self.heading,
            clock: self.clock,
        }
    }

    /// Restarts the random generator from a seed it draws itself, so that the seed says it all.
    pub fn reseed(&mut self) {
        self.seed = self.rng.random();
        self.rng = StdRng::seed_from_u64(self.seed);
    }

    /// Exchanges the meanings of the two scents.
    pub fn swap_scents(&mut self) {
        self.food_scent = 1 - self.food_scent;
        for item in &mut self.items {
            item.scent = 1 - item.scent;
        }
    }

    /// Hands over what was absorbed since the last call, and forgets it.
    pub fn digest(&mut self) -> Vec<bool> {
        self.eaten_at.clear();
        std::mem::take(&mut self.eaten)
    }

    /// Grows an item somewhere, out of the amibe's immediate reach.
    fn grow(&mut self, food: bool) -> Item {
        let at = loop {
            let at = (
                self.rng.random_range(0.0..SIDE),
                self.rng.random_range(0.0..SIDE),
            );
            let (x, y) = toward(self.at, at);
            if x.hypot(y) > 2.0 * REACH {
                break at;
            }
        };
        let random = self.rng.random_range(0..2);
        let scent = match self.scents {
            Scents::Meaningless => random,
            _ if food => self.food_scent,
            _ => 1 - self.food_scent,
        };
        Item { at, food, scent }
    }

    /// Moves the amibe according to its compounds' pushes, then returns what each one perceives.
    ///
    /// Speed is constant: learning changes the direction, never the pace.
    pub fn step(&mut self, pushes: &[f32]) -> Vec<Stimulus> {
        let mut senses = Vec::new();
        self.sense(pushes, &mut senses);
        let stimulus = |sense: Sense| match sense.what {
            What::Food => Stimulus::touch(sense.place, "food"),
            What::Danger => Stimulus::touch(sense.place, "danger"),
            What::Scent(scent) => Stimulus {
                target: sense.place,
                kind: self.names[scent].clone(),
                intensity: sense.intensity,
            },
        };
        senses.into_iter().map(stimulus).collect()
    }

    /// The same as [`World::step`], in numeric form, written over `senses`.
    pub fn sense(&mut self, pushes: &[f32], senses: &mut Vec<Sense>) {
        senses.clear();
        self.clock += 1;
        if let Scents::Reversing { every } = self.scents
            && self.clock.is_multiple_of(every)
        {
            self.swap_scents();
        }

        let places = pushes.len();
        let angle = |place: usize| TAU * place as f32 / places as f32;

        let wander = self.rng.random_range(-WANDER..WANDER);
        let (mut y, mut x) = (self.heading + wander).sin_cos();
        for (place, force) in pushes.iter().enumerate() {
            x += STEERING * force * angle(place).cos();
            y += STEERING * force * angle(place).sin();
        }
        self.heading = y.atan2(x);
        self.at.0 = (self.at.0 + SPEED * self.heading.cos()).rem_euclid(SIDE);
        self.at.1 = (self.at.1 + SPEED * self.heading.sin()).rem_euclid(SIDE);

        for place in 0..places {
            let (sin, cos) = angle(place).sin_cos();
            let skin = (self.at.0 + RADIUS * cos, self.at.1 + RADIUS * sin);
            let mut smell = [0.0f32; 2];
            for item in &self.items {
                let (x, y) = toward(skin, item.at);
                smell[item.scent] += (-x.hypot(y) / SCENT_RANGE).exp();
            }
            for (scent, intensity) in smell.into_iter().enumerate() {
                if intensity >= FAINTEST {
                    // Compressed, not clipped: a strong scent still has a gradient.
                    let intensity = intensity / (1.0 + intensity);
                    senses.push(Sense {
                        place,
                        what: What::Scent(scent),
                        intensity,
                    });
                }
            }
        }
        for i in 0..self.items.len() {
            let (x, y) = toward(self.at, self.items[i].at);
            if x.hypot(y) > REACH {
                continue;
            }
            let place = (y.atan2(x) / TAU * places as f32).round() as isize;
            let food = self.items[i].food;
            let target = place.rem_euclid(places as isize) as usize;
            senses.push(Sense {
                place: target,
                what: if food { What::Food } else { What::Danger },
                intensity: 1.0,
            });
            self.eaten.push(food);
            self.eaten_at.push(self.clock);
            self.items[i] = self.grow(food);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushes_steer_the_amibe() {
        for (place, direction) in [(0, (1.0, 0.0)), (3, (0.0, 1.0)), (6, (-1.0, 0.0))] {
            let mut world = World::new(1, Scents::Informative);
            let mut pushes = [0.0; 12];
            pushes[place] = 100.0;
            let start = world.at;
            for _ in 0..10 {
                world.step(&pushes);
            }
            let (x, y) = toward(start, world.at);
            assert!(x * direction.0 + y * direction.1 > 9.0, "{x} {y}");
        }
    }

    #[test]
    fn scents_mean_something_only_when_informative() {
        let matches = |scents| {
            let world = World::new(3, scents);
            let good = |i: &&Item| (i.scent == world.food_scent) == i.food;
            world.items.iter().filter(good).count()
        };
        assert_eq!(matches(Scents::Informative), 2 * ITEMS);
        assert!(matches(Scents::Meaningless) < 2 * ITEMS);
    }

    #[test]
    fn scents_swap_meanings_on_schedule() {
        let mut world = World::new(3, Scents::Reversing { every: 10 });
        let first = world.answer();
        for step in 1..=30 {
            world.step(&[0.0; 12]);
            let swapped = step / 10 % 2 == 1;
            assert_eq!(world.answer() != first, swapped, "step {step}");
            for item in &world.items {
                assert_eq!(item.scent == world.food_scent, item.food);
            }
        }
    }
}
