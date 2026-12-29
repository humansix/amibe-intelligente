//! A body of two cells that must talk to eat: the nose smells but cannot push, the mover pushes but cannot
//! smell. All that passes between them is packets, and nothing says what a packet means.

use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::base::engine::SIZE;
use crate::life::nerves::{Nerves, PLASTICITY, Plasticity};
use crate::speech::gestures::{Change, INERTIA, Item, KINDS, REACH, SPEED, Shore};

/// Share of what is left between the cells that is still there one step later.
pub(crate) const LINGERS: f32 = 0.5;

/// The best of those tried on practice seeds, for two cells that learn together.
pub const TOGETHER: Plasticity = Plasticity {
    rate: 2.0,
    trace: 0.8,
    ..PLASTICITY
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pair {
    BothLearn,
    /// The nose stays as it was born, with links up to this strong.
    MoverLearns(f32),
    /// The mover stays as it was born, with links up to this strong.
    NoseLearns(f32),
    /// Packets are lost.
    Silent,
    /// Packets are drawn at random.
    Noise,
    /// No need to talk: the mover smells by itself.
    OneCell,
}

/// What happens at half-life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Nothing,
    /// Each compound of the nose now touches another compound of the mover, drawn at random.
    Rewired,
    /// The mover of another body, as old and as skilled, takes the place of this one.
    Stranger,
    /// A newborn takes the place of the mover.
    Child,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Talk {
    pub meals: Vec<u32>,
    pub poisons: Vec<u32>,
    /// The mover at the end.
    pub mover: Nerves,
}

impl Pair {
    /// `periods` must be even. Nobody dies.
    pub fn live(
        self,
        land: &Shore,
        seed: u64,
        event: Event,
        periods: usize,
        period: usize,
    ) -> Talk {
        let mut world = StdRng::seed_from_u64(seed);
        let mut rng = StdRng::seed_from_u64(world.random());
        let mut wires: [usize; SIZE] = std::array::from_fn(|i| i);
        let mut items: Vec<Item> = (0..2 * land.items)
            .map(|i| Item {
                at: land.somewhere(&mut world),
                food: i % 2 == 0,
            })
            .collect();
        let one = self == Pair::OneCell;
        let with = |newborn| Plasticity {
            newborn,
            ..TOGETHER
        };
        let born = |rng: &mut StdRng| match self {
            Pair::OneCell => Nerves::new(PLASTICITY, KINDS, rng),
            Pair::NoseLearns(newborn) => Nerves::new(with(newborn), 1, rng),
            _ => Nerves::new(TOGETHER, 1, rng),
        };
        let mut nose = match self {
            Pair::MoverLearns(newborn) => Nerves::new(with(newborn), KINDS, &mut rng),
            _ => Nerves::new(TOGETHER, KINDS, &mut rng),
        };
        let mut mover = born(&mut rng);
        let mut between = [0.0f32; SIZE];
        let mut at = (land.side / 2.0, land.side / 2.0);
        let mut moving = (0.0f32, 0.0f32);
        let (mut meals, mut poisons) = (vec![0; periods], vec![0; periods]);
        for step in 0..periods * period {
            if step == periods / 2 * period {
                match event {
                    Event::Nothing => {}
                    Event::Rewired => wires.shuffle(&mut world),
                    Event::Stranger => {
                        let other = !seed;
                        mover = self
                            .live(land, other, Event::Nothing, periods / 2, period)
                            .mover;
                    }
                    Event::Child => mover = born(&mut rng),
                }
            }
            let smells = land.smells(at, &items, Change::Nothing);
            let mut reward = 0.0;
            for item in &mut items {
                let (x, y) = land.toward(at, item.at);
                if x.hypot(y) <= REACH {
                    let (count, outcome) = match item.food {
                        true => (&mut meals, 1.0),
                        false => (&mut poisons, -1.0),
                    };
                    count[step / period] += 1;
                    reward += outcome;
                    item.at = land.somewhere(&mut world);
                }
            }
            // The two cells share what the body eats, and nothing else about it.
            if !matches!(self, Pair::MoverLearns(_)) {
                nose.reward(reward);
            }
            if !matches!(self, Pair::NoseLearns(_)) {
                mover.reward(reward);
            }
            let released = nose.act(&smells, &mut rng);
            for (from, &to) in wires.iter().enumerate() {
                let packet = match self {
                    Pair::Silent => false,
                    Pair::Noise => rng.random(),
                    _ => released[from],
                };
                between[to] = LINGERS * between[to] + (1.0 - LINGERS) * f32::from(packet);
            }
            let pushes = match one {
                true => mover.act(&smells, &mut rng),
                false => mover.act(&[between], &mut rng),
            };
            let mut push = (0.0, 0.0);
            for place in (0..SIZE).filter(|&place| pushes[place]) {
                let (sin, cos) = (TAU * place as f32 / SIZE as f32).sin_cos();
                push = (push.0 + cos, push.1 + sin);
            }
            let kept = |old: f32, new: f32| INERTIA * old + (1.0 - INERTIA) * new;
            moving = (kept(moving.0, push.0), kept(moving.1, push.1));
            let slowed = SPEED / moving.0.hypot(moving.1).max(SPEED);
            at.0 = (at.0 + slowed * moving.0).rem_euclid(land.side);
            at.1 = (at.1 + slowed * moving.1).rem_euclid(land.side);
        }
        Talk {
            meals,
            poisons,
            mover,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::gestures::shore;

    fn meals(pair: Pair, event: Event) -> [u32; 4] {
        let mut sum = [0; 4];
        for seed in 0..4 {
            let talk = pair.live(&shore(), seed, event, 4, 10_000);
            for (sum, meals) in sum.iter_mut().zip(talk.meals) {
                *sum += meals;
            }
        }
        sum
    }

    #[test]
    fn a_body_eats_if_packets_pass_and_a_cell_learns_beside_one_that_is_not_mute() {
        let both = meals(Pair::BothLearn, Event::Nothing)[3];
        for pair in [
            Pair::MoverLearns(0.3),
            Pair::NoseLearns(0.3),
            Pair::Silent,
            Pair::Noise,
        ] {
            let other = meals(pair, Event::Nothing)[3];
            assert!(both > 4 * other, "{pair:?} {both} {other}");
        }
        for pair in [Pair::OneCell, Pair::NoseLearns(8.0)] {
            assert!(meals(pair, Event::Nothing)[3] > both / 2, "{pair:?}");
        }
    }

    #[test]
    fn new_wires_stop_the_talk_until_it_is_learned_again() {
        let of = |pair: Pair, event, from: usize| -> u32 {
            let life = |seed| pair.live(&shore(), seed, event, 40, 1_000).meals;
            (0..4)
                .flat_map(|seed| life(seed)[from..][..2].to_vec())
                .sum()
        };
        let meals = |event, from| of(Pair::BothLearn, event, from);
        assert_eq!(meals(Event::Rewired, 18), meals(Event::Nothing, 18));
        for event in [Event::Rewired, Event::Stranger, Event::Child] {
            let fallen = meals(event, 20);
            assert!(fallen * 2 < meals(Event::Nothing, 20), "{event:?}");
            assert!(meals(event, 38) > 2 * fallen, "{event:?}");
        }
        // A stranger that needs no talk is as good at once: it is skilled, and only the code is missing.
        let steady = of(Pair::OneCell, Event::Nothing, 20);
        assert!(of(Pair::OneCell, Event::Stranger, 20) * 10 > steady * 7);
    }
}
