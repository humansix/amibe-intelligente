//! Un monde plat et sans bord, où l'amibe se déplace parmi de la nourriture et du poison.
//!
//! Chaque chose a une odeur. Laquelle annonce la nourriture ? C'est tiré au sort dans chaque
//! monde : aucune réponse innée ne peut convenir, il faut l'apprendre.

use std::f32::consts::TAU;

use rand::prelude::*;

use crate::environment::Stimulus;
use crate::signals::Kind;

const SIDE: f32 = 60.0;
const ITEMS: usize = 8;
const RADIUS: f32 = 3.0;
/// Distance entre le centre de l'amibe et une chose qu'elle absorbe.
const REACH: f32 = 4.0;
const SPEED: f32 = 1.0;
/// Distance à laquelle une odeur perd les deux tiers de son intensité.
const SCENT_RANGE: f32 = 5.0;
const FAINTEST: f32 = 0.05;
/// Poids des poussées face à l'élan de l'amibe.
const STEERING: f32 = 0.1;
/// Irrégularité de la marche spontanée, en radians par pas.
const WANDER: f32 = 0.3;

struct Item {
    at: (f32, f32),
    food: bool,
    scent: usize,
}

/// Ce que l'odeur dit de la chose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scents {
    /// Toujours la même odeur pour la nourriture, l'autre pour le poison.
    Informative,
    /// Odeur au hasard : il n'y a rien à apprendre.
    Meaningless,
}

pub struct World {
    rng: StdRng,
    scents: Scents,
    /// Odeur de la nourriture dans ce monde.
    food_scent: usize,
    items: Vec<Item>,
    names: [Kind; 2],
    pub at: (f32, f32),
    heading: f32,
    /// Ce que l'amibe a absorbé, dans l'ordre : `true` pour la nourriture.
    pub eaten: Vec<bool>,
}

/// Plus court déplacement de `a` vers `b` dans un monde sans bord.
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
            scents,
            food_scent,
            items: Vec::new(),
            names: ["odeur A".into(), "odeur B".into()],
            at: (SIDE / 2.0, SIDE / 2.0),
            eaten: Vec::new(),
        };
        for i in 0..2 * ITEMS {
            let item = world.grow(i < ITEMS);
            world.items.push(item);
        }
        world
    }

    /// Odeur de la nourriture et odeur du poison (sans objet si les odeurs n'ont pas de sens).
    pub fn answer(&self) -> [Kind; 2] {
        [self.food_scent, 1 - self.food_scent].map(|scent| self.names[scent].clone())
    }

    /// Fait pousser une chose quelque part, hors de portée immédiate de l'amibe.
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
            Scents::Informative if food => self.food_scent,
            Scents::Informative => 1 - self.food_scent,
            Scents::Meaningless => random,
        };
        Item { at, food, scent }
    }

    /// Déplace l'amibe selon les poussées de ses composés, puis renvoie ce que chacun perçoit.
    ///
    /// La vitesse est constante : apprendre change la direction, jamais l'allure.
    pub fn step(&mut self, pushes: &[f32]) -> Vec<Stimulus> {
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

        let mut stimuli = Vec::new();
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
                    let kind = self.names[scent].clone();
                    // Compressée et non écrêtée : une odeur forte garde un sens de la pente.
                    let intensity = intensity / (1.0 + intensity);
                    stimuli.push(Stimulus {
                        target: place,
                        kind,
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
            stimuli.push(Stimulus::touch(
                target,
                if food { "food" } else { "danger" },
            ));
            self.eaten.push(food);
            self.items[i] = self.grow(food);
        }
        stimuli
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
}
