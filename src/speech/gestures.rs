//! An amibe alone on a land of food and poison. Either its pushes follow a rule written by hand, or it has
//! to learn what they do. Nobody dies here: this measures learning, not survival, unless asked.

use std::f32::consts::TAU;

use rand::{Rng, RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

use crate::base::engine::{Engine, SIZE, Sense, What};
use crate::life::body::Physiology;
use crate::life::nerves::{Nerves, PLASTICITY, Plasticity};
use crate::worlds::commons::sociable;

const RADIUS: f32 = 3.0;
pub(crate) const REACH: f32 = 4.0;
pub(crate) const SPEED: f32 = 1.0;
/// Share of its movement kept from one step to the next.
pub(crate) const INERTIA: f32 = 0.8;
pub(crate) const KINDS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mind {
    /// Turns towards the scents it expects good and away from the others. It learns which are good.
    Written {
        steering: f32,
        wander: f32,
        /// Forgets what scents mean when hungry, as learners forget their links.
        forgets: bool,
    },
    /// Wanders at full speed and senses nothing.
    Blind,
    /// Learns what to do from its own acts.
    Learned(Plasticity),
    /// The same links as a newborn, for life.
    Newborn,
    /// Each meal and each poison rewards or punishes at random.
    Misled,
}

/// The best of those tried, on practice seeds.
pub const WRITTEN: Mind = Mind::Written {
    steering: 0.1,
    wander: 0.3,
    forgets: false,
};
pub const LEARNED: Mind = Mind::Learned(PLASTICITY);

/// What happens at half-life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    Nothing,
    /// Each push goes the opposite way.
    Reversed,
    /// Each push goes the way of another compound, drawn at random.
    Scrambled,
    /// Six pushes, drawn at random, move nothing any more.
    Crippled,
    /// Food takes the scent of poison, and poison that of food.
    Swapped,
}

impl Change {
    /// The way a compound pushes, as the place that faces it. `routes` is a random order of the places.
    fn route(self, compound: usize, routes: &[usize; SIZE]) -> Option<usize> {
        match self {
            Change::Reversed => Some((compound + SIZE / 2) % SIZE),
            Change::Scrambled => Some(routes[compound]),
            Change::Crippled => (routes[compound] >= SIZE / 2).then_some(compound),
            Change::Nothing | Change::Swapped => Some(compound),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Shore {
    pub side: f32,
    /// Items of each kind.
    pub items: usize,
    /// How far a scent carries.
    pub range: f32,
    /// If not, energy is refilled at each step.
    pub mortal: bool,
    pub physiology: Physiology,
}

pub fn shore() -> Shore {
    Shore {
        side: 80.0,
        items: 8,
        range: 6.0,
        mortal: false,
        physiology: sociable(),
    }
}

/// Meals and poisons absorbed in each period, and the age reached.
#[derive(Debug, Clone, PartialEq)]
pub struct Days {
    pub meals: Vec<u32>,
    pub poisons: Vec<u32>,
    pub age: usize,
}

pub struct Item {
    pub at: (f32, f32),
    pub food: bool,
}

impl Shore {
    pub fn live(
        &self,
        seed: u64,
        mind: Mind,
        change: Change,
        periods: usize,
        period: usize,
    ) -> Days {
        // The world does not depend on the mind.
        let mut world = StdRng::seed_from_u64(seed);
        let mut rng = StdRng::seed_from_u64(world.random());
        let mut routes: [usize; SIZE] = std::array::from_fn(|i| i);
        routes.shuffle(&mut world);
        let mut items: Vec<Item> = (0..2 * self.items)
            .map(|i| Item {
                at: self.somewhere(&mut world),
                food: i % 2 == 0,
            })
            .collect();
        let plasticity = match mind {
            Mind::Learned(plasticity) => plasticity,
            _ => PLASTICITY,
        };
        let mut nerves = Nerves::new(plasticity, KINDS, &mut rng);
        let mut engine = Engine::new(self.physiology, KINDS);
        let mut at = (self.side / 2.0, self.side / 2.0);
        let mut heading = rng.random_range(0.0..TAU);
        let mut moving = (0.0f32, 0.0f32);
        let mut days = Days {
            meals: vec![0; periods],
            poisons: vec![0; periods],
            age: 0,
        };
        for step in 0..periods * period {
            let change = if step < periods * period / 2 {
                Change::Nothing
            } else {
                change
            };
            let smells = self.smells(at, &items, change);
            let mut senses = Vec::new();
            for (scent, smells) in smells.iter().enumerate() {
                for (place, &intensity) in smells.iter().enumerate() {
                    senses.push(Sense {
                        place,
                        what: What::Scent(scent),
                        intensity,
                    });
                }
            }
            let mut reward = 0.0;
            for item in &mut items {
                let (x, y) = self.toward(at, item.at);
                if x.hypot(y) > REACH {
                    continue;
                }
                let side = (y.atan2(x).rem_euclid(TAU) / TAU * SIZE as f32).round() as usize;
                let (what, count, outcome) = if item.food {
                    (What::Food, &mut days.meals, 1.0)
                } else {
                    (What::Danger, &mut days.poisons, -1.0)
                };
                count[step / period] += 1;
                senses.push(Sense {
                    place: side % SIZE,
                    what,
                    intensity: 1.0,
                });
                reward += match mind {
                    Mind::Misled if rng.random() => -outcome,
                    _ => outcome,
                };
                item.at = self.somewhere(&mut world);
            }
            // Rewards what it did before, not what it is about to do.
            if mind != Mind::Newborn {
                nerves.reward(reward);
            }
            if let Mind::Written { forgets: true, .. } = mind {
                engine.fade(nerves.kept());
            }
            if !self.mortal {
                engine.energy = [self.physiology.initial_energy; SIZE];
            }
            engine.step(&senses);
            if !engine.is_alive() {
                break;
            }
            days.age = step + 1;
            let sum = |pushes: [f32; SIZE]| {
                pushes
                    .iter()
                    .enumerate()
                    .fold((0.0, 0.0), |sum, (i, push)| {
                        let Some(way) = change.route(i, &routes) else {
                            return sum;
                        };
                        let (sin, cos) = (TAU * way as f32 / SIZE as f32).sin_cos();
                        (sum.0 + push * cos, sum.1 + push * sin)
                    })
            };
            let turning = match mind {
                Mind::Written {
                    steering, wander, ..
                } => Some((steering, wander)),
                Mind::Blind => Some((0.0, 0.3)),
                _ => None,
            };
            moving = if let Some((steering, wander)) = turning {
                let push = sum(engine.pushes);
                heading += rng.random_range(-wander..=wander);
                let (sin, cos) = heading.sin_cos();
                heading = (sin + steering * push.1).atan2(cos + steering * push.0);
                let (sin, cos) = heading.sin_cos();
                (SPEED * cos, SPEED * sin)
            } else {
                let push = sum(nerves.act(&smells, &mut rng).map(f32::from));
                let kept = |old: f32, new: f32| INERTIA * old + (1.0 - INERTIA) * new;
                (kept(moving.0, push.0), kept(moving.1, push.1))
            };
            let slowed = SPEED / moving.0.hypot(moving.1).max(SPEED);
            at.0 = (at.0 + slowed * moving.0).rem_euclid(self.side);
            at.1 = (at.1 + slowed * moving.1).rem_euclid(self.side);
        }
        days
    }

    pub(crate) fn somewhere(&self, rng: &mut impl Rng) -> (f32, f32) {
        (
            rng.random_range(0.0..self.side),
            rng.random_range(0.0..self.side),
        )
    }

    /// The shortest way: the land has no edge.
    pub(crate) fn toward(&self, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
        let wrap = |d: f32| (d + self.side / 2.0).rem_euclid(self.side) - self.side / 2.0;
        (wrap(b.0 - a.0), wrap(b.1 - a.1))
    }

    /// What each place smells of things that are all alike.
    pub(crate) fn smell(&self, at: (f32, f32), things: &[(f32, f32)]) -> [f32; SIZE] {
        let mut smell = [0.0f32; SIZE];
        let ways: [_; SIZE] =
            std::array::from_fn(|place| (TAU * place as f32 / SIZE as f32).sin_cos());
        for &thing in things {
            let (x, y) = self.toward(at, thing);
            // Beyond, it is too faint to matter.
            if x.hypot(y) > RADIUS + 4.0 * self.range {
                continue;
            }
            for ((sin, cos), smell) in ways.iter().zip(&mut smell) {
                let far = (x - RADIUS * cos).hypot(y - RADIUS * sin);
                *smell += (-far / self.range).exp();
            }
        }
        smell.map(|smell| smell / (1.0 + smell))
    }

    pub(crate) fn smells(
        &self,
        at: (f32, f32),
        items: &[Item],
        change: Change,
    ) -> [[f32; SIZE]; KINDS] {
        let mut smells = [[0.0f32; SIZE]; KINDS];
        let ways: [_; SIZE] =
            std::array::from_fn(|place| (TAU * place as f32 / SIZE as f32).sin_cos());
        for item in items {
            let (x, y) = self.toward(at, item.at);
            // Beyond, it is too faint to matter.
            if x.hypot(y) > RADIUS + 4.0 * self.range {
                continue;
            }
            let scent = usize::from(item.food == (change == Change::Swapped));
            for ((sin, cos), smell) in ways.iter().zip(&mut smells[scent]) {
                let far = (x - RADIUS * cos).hypot(y - RADIUS * sin);
                *smell += (-far / self.range).exp();
            }
        }
        smells.map(|smells| smells.map(|smell| smell / (1.0 + smell)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::nerves::{FADING, Memory};

    fn total(mind: Mind, change: Change) -> [[u32; 2]; 2] {
        let mut sum = [[0; 2]; 2];
        for seed in 0..4 {
            let days = shore().live(seed, mind, change, 4, 2_500);
            for (half, sum) in sum.iter_mut().enumerate() {
                sum[0] += days.meals[2 * half..][..2].iter().sum::<u32>();
                sum[1] += days.poisons[2 * half..][..2].iter().sum::<u32>();
            }
        }
        sum
    }

    #[test]
    fn an_amibe_learns_to_reach_food_only_if_its_rewards_are_its_own() {
        let learned = total(LEARNED, Change::Nothing);
        assert!(learned[1][0] > 2 * learned[0][0], "{learned:?}");
        assert!(learned[1][0] > 5 * learned[1][1], "{learned:?}");
        for mind in [Mind::Newborn, Mind::Misled] {
            let other = total(mind, Change::Nothing);
            assert!(learned[1][0] > 4 * other[1][0], "{mind:?} {other:?}");
        }
    }

    #[test]
    fn changes_wait_for_half_life_and_do_what_they_say() {
        let steady = total(WRITTEN, Change::Nothing);
        assert!(steady[1][0] > 5 * steady[1][1]);
        for change in [
            Change::Reversed,
            Change::Scrambled,
            Change::Crippled,
            Change::Swapped,
        ] {
            let changed = total(WRITTEN, change);
            assert_eq!(changed[0], steady[0]);
            assert_ne!(changed[1], steady[1]);
        }
        let reversed = total(WRITTEN, Change::Reversed);
        assert!(reversed[1][1] > 5 * reversed[1][0]);
        // A rule sure of its scents goes to the poison at first.
        let swapped = shore().live(0, WRITTEN, Change::Swapped, 60, 100);
        assert!(swapped.poisons[30..36].iter().sum::<u32>() > swapped.meals[30..36].iter().sum());
    }

    #[test]
    fn each_change_sends_pushes_its_own_way() {
        let routes = [3, 0, 7, 11, 5, 1, 2, 10, 9, 4, 8, 6];
        let ways =
            |change: Change| -> [_; SIZE] { std::array::from_fn(|i| change.route(i, &routes)) };
        assert_eq!(ways(Change::Swapped), std::array::from_fn(Some));
        assert_eq!(ways(Change::Reversed)[..2], [Some(6), Some(7)]);
        assert_eq!(ways(Change::Scrambled), routes.map(Some));
        let left: Vec<usize> = ways(Change::Crippled).into_iter().flatten().collect();
        assert_eq!(left, [2, 3, 7, 8, 10, 11]);
    }

    #[test]
    fn only_an_amibe_that_forgets_learns_again_after_a_reversal() {
        let ends = |mind| {
            (0..4).fold([0, 0], |sum, seed| {
                let meals = shore().live(seed, mind, Change::Reversed, 4, 8_000).meals;
                [sum[0] + meals[1], sum[1] + meals[3]]
            })
        };
        let [before, after] = ends(LEARNED);
        // It has not had time to recover all.
        assert!(after * 2 > before, "{before} {after}");
        let lasting = Mind::Learned(Plasticity {
            memory: Memory {
                forgetting: 0.0,
                ..FADING
            },
            ..PLASTICITY
        });
        let [before, after] = ends(lasting);
        assert!(after * 20 < before, "{before} {after}");
    }

    #[test]
    fn a_written_rule_that_forgets_learns_swapped_scents_again() {
        let meals = |forgets| {
            let mind = Mind::Written {
                steering: 0.1,
                wander: 0.3,
                forgets,
            };
            shore().live(5, mind, Change::Swapped, 4, 5_000).meals[3]
        };
        assert!(meals(true) > 200 && meals(false) < 20);
    }

    #[test]
    fn smells_are_stronger_on_the_side_of_the_food() {
        let land = shore();
        let items = [Item {
            at: (50.0, 40.0),
            food: true,
        }];
        let smells = land.smells((40.0, 40.0), &items, Change::Nothing);
        assert!(smells[0][0] > smells[0][3] && smells[0][3] > smells[0][6]);
        assert_eq!(smells[1], [0.0; SIZE]);
        let swapped = land.smells((40.0, 40.0), &items, Change::Swapped);
        assert_eq!([swapped[1], swapped[0]], smells);
    }

    #[test]
    fn hunger_kills_only_mortals() {
        let mut land = shore();
        assert_eq!(
            land.live(1, Mind::Newborn, Change::Nothing, 2, 2_500).age,
            5_000
        );
        land.mortal = true;
        let short = land.live(1, Mind::Newborn, Change::Nothing, 2, 2_500);
        assert!((1_000..5_000).contains(&short.age));
        assert_eq!(
            land.live(1, Mind::Newborn, Change::Nothing, 2, 2_500),
            short
        );
    }
}
