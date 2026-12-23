//! A flat world without edges, where the amibe moves among food and poison.
//!
//! Everything has a scent. Which one announces food is drawn at random in each
//! world: no innate answer can work, it has to be learned.

use std::f32::consts::TAU;

use rand::prelude::*;
use serde::{Deserialize, Serialize};

use crate::engine::{MAX_SCENTS, Sense, What};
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
    /// Many scents, some rare. They come in pairs, one for food and one for poison, equally frequent:
    /// pair `n`, counted from 1, is `n` times rarer than the first. `code` decides which of the two is
    /// food in each pair.
    Rich { pairs: u8, code: u64 },
}

impl Scents {
    pub fn count(self) -> usize {
        match self {
            Scents::Rich { pairs, .. } => {
                let count = 2 * usize::from(pairs);
                assert!((1..=MAX_SCENTS).contains(&count), "{pairs} pairs of scents");
                count
            }
            _ => 2,
        }
    }

    fn names(self) -> Vec<Kind> {
        match self {
            // The reference reads its memory in the order of the names.
            Scents::Rich { .. } => (0..self.count())
                .map(|scent| format!("scent {scent:02}").into())
                .collect(),
            _ => vec!["scent A".into(), "scent B".into()],
        }
    }

    /// The scent of food in each pair of a rich world.
    fn food_scents(self) -> Vec<usize> {
        let Scents::Rich { pairs, code } = self else {
            return Vec::new();
        };
        let mut rng = StdRng::seed_from_u64(code);
        (0..usize::from(pairs))
            .map(|pair| 2 * pair + rng.random_range(0..2))
            .collect()
    }
}

pub struct World {
    rng: StdRng,
    /// Seed the generator last restarted from.
    seed: u64,
    scents: Scents,
    /// Scent of food in this world, when it has only two scents.
    food_scent: usize,
    /// Scent of food in each pair of a rich world.
    food_scents: Vec<usize>,
    items: Vec<Item>,
    names: Vec<Kind>,
    pub at: (f32, f32),
    heading: f32,
    /// What the amibe absorbed, in order: `true` for food.
    pub eaten: Vec<bool>,
    /// Step at which each item was absorbed.
    pub eaten_at: Vec<u64>,
    /// Scent of each item absorbed.
    pub eaten_scents: Vec<usize>,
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
    pub fn scent_count(&self) -> usize {
        self.scents.count()
    }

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
            food_scents: saved.scents.food_scents(),
            names: saved.scents.names(),
            at: saved.at,
            heading: saved.heading,
            eaten: Vec::new(),
            eaten_at: Vec::new(),
            eaten_scents: Vec::new(),
            clock: saved.clock,
        }
    }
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
            food_scents: scents.food_scents(),
            names: scents.names(),
            at: (SIDE / 2.0, SIDE / 2.0),
            eaten: Vec::new(),
            eaten_at: Vec::new(),
            eaten_scents: Vec::new(),
            clock: 0,
        };
        for i in 0..2 * ITEMS {
            let item = world.grow(i < ITEMS);
            world.items.push(item);
        }
        world
    }

    /// Name of each scent, and whether it announces food (not applicable when scents are meaningless).
    pub fn answer(&self) -> impl Iterator<Item = (&Kind, bool)> {
        let names = self.names.iter().enumerate();
        names.map(|(scent, name)| (name, self.is_food(scent)))
    }

    pub fn is_food(&self, scent: usize) -> bool {
        match self.scents {
            Scents::Rich { .. } => self.food_scents[scent / 2] == scent,
            _ => self.food_scent == scent,
        }
    }

    pub fn scent_count(&self) -> usize {
        self.names.len()
    }

    /// Scent of food and scent of poison, in a world with two scents.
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

    /// Exchanges the meanings of the two scents, in a world with two scents.
    pub fn swap_scents(&mut self) {
        assert_eq!(self.scent_count(), 2, "a rich world has no scents to swap");
        self.food_scent = 1 - self.food_scent;
        for item in &mut self.items {
            item.scent = 1 - item.scent;
        }
    }

    /// Hands over what was absorbed since the last call, and forgets it.
    pub fn digest(&mut self) -> Vec<bool> {
        self.eaten_at.clear();
        self.eaten_scents.clear();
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
            Scents::Rich { pairs, .. } => {
                let pair = self.draw_pair(pairs);
                let good = self.food_scents[pair];
                // The two scents of a pair differ by their last bit.
                if food { good } else { good ^ 1 }
            }
            _ if food => self.food_scent,
            _ => 1 - self.food_scent,
        };
        Item { at, food, scent }
    }

    fn draw_pair(&mut self, pairs: u8) -> usize {
        let frequency = |pair: u8| 1.0 / (f32::from(pair) + 1.0);
        let mut left = self.rng.random_range(0.0..(0..pairs).map(frequency).sum());
        for pair in 0..pairs - 1 {
            left -= frequency(pair);
            if left < 0.0 {
                return pair.into();
            }
        }
        (pairs - 1).into()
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
            let mut smell = [0.0f32; MAX_SCENTS];
            for item in &self.items {
                let (x, y) = toward(skin, item.at);
                smell[item.scent] += (-x.hypot(y) / SCENT_RANGE).exp();
            }
            for (scent, &intensity) in smell[..self.names.len()].iter().enumerate() {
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
            self.eaten_scents.push(self.items[i].scent);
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
        let first = world.answer_index();
        for step in 1..=30 {
            world.step(&[0.0; 12]);
            let swapped = step / 10 % 2 == 1;
            assert_eq!(world.answer_index() != first, swapped, "step {step}");
            for item in &world.items {
                assert_eq!(item.scent == world.food_scent, item.food);
            }
        }
    }

    #[test]
    fn a_rich_world_has_rare_scents_that_always_mean_the_same() {
        let scents = Scents::Rich { pairs: 16, code: 5 };
        let mut world = World::new(1, scents);
        let mut count = [0; 32];
        for i in 0..40_000 {
            let item = world.grow(i % 2 == 0);
            assert_eq!(world.is_food(item.scent), item.food);
            count[item.scent] += 1;
        }
        let pair = |n: usize| (count[2 * n] + count[2 * n + 1]) as f32;
        assert!((pair(0) / pair(3) - 4.0).abs() < 0.4, "{count:?}");
        assert!((pair(0) / pair(15) - 16.0).abs() < 2.0, "{count:?}");
        let kinds = |scents| {
            let world = World::new(9, scents);
            (0..32).map(|s| world.is_food(s)).collect::<Vec<_>>()
        };
        let mine: Vec<_> = (0..32).map(|s| world.is_food(s)).collect();
        assert_eq!(kinds(scents), mine, "another territory, same code");
        assert_ne!(kinds(Scents::Rich { pairs: 16, code: 6 }), mine);
    }

    #[test]
    fn the_scent_recorded_is_that_of_the_item_absorbed() {
        let mut world = World::new(1, Scents::Rich { pairs: 16, code: 5 });
        let mut checked = 0;
        for _ in 0..20_000 {
            let (before, eaten) = (world.items.clone(), world.eaten_scents.len());
            world.step(&[0.0; 12]);
            let gone = before
                .iter()
                .zip(&world.items)
                .filter(|(a, b)| a.at != b.at);
            let gone: Vec<_> = gone.map(|(item, _)| item.scent).collect();
            assert_eq!(world.eaten_scents[eaten..], gone);
            checked += gone.len();
        }
        assert!(checked > 100);
    }
}
