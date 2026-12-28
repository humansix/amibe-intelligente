//! A small physical world, and a body that learns to predict it.
//!
//! A ball rolls, slows down, and is pushed when the body runs into it. The body only smells the ball, on 12
//! receptors around it, and feels its own pushes. Each receptor learns to predict what it will smell next, and
//! learns only from its own error.

use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::dice::Dice;
use crate::engine::SIZE;

pub type Ring = [f32; SIZE];

/// How things move.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Laws {
    pub side: f32,
    /// Share of its speed the body keeps at each step.
    pub slides: f32,
    /// How many receptors aside its pushes lead.
    pub turned: usize,
    /// Share of its speed the ball keeps at each step.
    pub rolls: f32,
    /// Weight of the ball, that of the body being 1.
    pub weight: f32,
    /// How much of the speed of a shock is given back.
    pub bounces: f32,
    /// Random pushes on the ball: nobody can predict them.
    pub gusts: f32,
}

/// A light ball on a smooth ground.
pub const LAWS: Laws = Laws {
    side: 24.0,
    slides: 0.8,
    turned: 0,
    rolls: 0.95,
    weight: 0.5,
    bounces: 0.5,
    gusts: 0.01,
};

/// Mud: all slows down at once, and the ball is heavy.
pub const MUD: Laws = Laws {
    slides: 0.5,
    rolls: 0.7,
    weight: 4.0,
    ..LAWS
};

/// Ice: nothing stops.
pub const ICE: Laws = Laws {
    slides: 0.95,
    rolls: 0.99,
    ..LAWS
};

/// Its pushes lead a quarter turn aside, as if the body had been put together otherwise.
pub const TURNED: Laws = Laws { turned: 3, ..LAWS };

/// Speed a push gives.
const FORCE: f32 = 0.2;
/// Distance between centres at which they touch.
const TOUCH: f32 = 4.0;
/// How far the smell of the ball carries.
const RANGE: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub laws: Laws,
    /// From the body to the ball. The land has no edge.
    pub apart: (f32, f32),
    body: (f32, f32),
    ball: (f32, f32),
    pub shocks: u32,
    dice: Dice,
}

/// Where a receptor faces.
pub fn direction(place: usize) -> (f32, f32) {
    let (y, x) = (TAU * place as f32 / SIZE as f32).sin_cos();
    (x, y)
}

impl World {
    pub fn new(laws: Laws, seed: u64) -> Self {
        let mut dice = Dice::seed_from_u64(seed);
        let half = laws.side / 2.0;
        let apart = (
            dice.random_range(TOUCH..half),
            dice.random_range(-half..half),
        );
        Self {
            laws,
            apart,
            body: (0.0, 0.0),
            ball: (0.0, 0.0),
            shocks: 0,
            dice,
        }
    }

    /// What the 12 receptors smell of the ball: all the body knows of it.
    pub fn smells(&self) -> Ring {
        std::array::from_fn(|place| {
            let (x, y) = direction(place);
            let (dx, dy) = (self.apart.0 - 3.0 * x, self.apart.1 - 3.0 * y);
            (-dx.hypot(dy) / RANGE).exp()
        })
    }

    /// Without the gusts that nobody can foresee.
    pub fn calm(&self) -> Self {
        let mut calm = self.clone();
        calm.laws.gusts = 0.0;
        calm
    }

    pub fn step(&mut self, pushes: &Ring) {
        let laws = self.laws;
        let mut push = (0.0, 0.0);
        for (place, strength) in pushes.iter().enumerate() {
            let (x, y) = direction(place + laws.turned);
            push = (push.0 + x * strength, push.1 + y * strength);
        }
        let Laws {
            side,
            rolls,
            weight,
            bounces,
            gusts,
            slides,
            ..
        } = laws;
        self.body = (
            slides * self.body.0 + FORCE * push.0,
            slides * self.body.1 + FORCE * push.1,
        );
        let mut gust = || gusts * self.dice.random_range(-1.0..=1.0f32);
        self.ball = (rolls * self.ball.0 + gust(), rolls * self.ball.1 + gust());
        let far = self.apart.0.hypot(self.apart.1).max(1e-3);
        let out = (self.apart.0 / far, self.apart.1 / far);
        let closing = (self.body.0 - self.ball.0) * out.0 + (self.body.1 - self.ball.1) * out.1;
        if far - closing < TOUCH && closing > 0.0 {
            self.shocks += 1;
            let given = (1.0 + bounces) * closing / (1.0 + weight);
            self.body = (
                self.body.0 - given * weight * out.0,
                self.body.1 - given * weight * out.1,
            );
            self.ball = (self.ball.0 + given * out.0, self.ball.1 + given * out.1);
        }
        let wrap = |d: f32| (d + side / 2.0).rem_euclid(side) - side / 2.0;
        self.apart = (
            wrap(self.apart.0 + self.ball.0 - self.body.0),
            wrap(self.apart.1 + self.ball.1 - self.body.1),
        );
    }
}

/// How a body learns to predict.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Foresight {
    pub rate: f32,
    /// A smell unlike all those remembered by more than this makes a new memory.
    pub near: f32,
    pub most: usize,
    /// Share of its last pushes still felt at the next step.
    pub feels: f32,
    /// How many memories it asks, the nearest having more to say.
    pub asks: usize,
    /// If not, it does not know what it does.
    pub knows_acts: bool,
}

/// The best of those tried on practice seeds.
pub const FORESIGHT: Foresight = Foresight {
    rate: 0.3,
    near: 0.1,
    most: 1_000,
    feels: 0.8,
    asks: 5,
    knows_acts: true,
};

const INPUTS: usize = 3 * SIZE + 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Memory {
    smell: Ring,
    /// `[receptor][input]`: how what it feels weighs on what each receptor expects.
    links: Vec<Vec<f32>>,
}

/// What a body holds in mind at one step.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Now {
    pub smell: Ring,
    pub change: Ring,
    pub felt: Ring,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Foresees {
    p: Foresight,
    memories: Vec<Memory>,
    pub now: Now,
}

impl Foresees {
    pub fn new(p: Foresight, smell: Ring) -> Self {
        Self {
            p,
            memories: Vec::new(),
            now: Now {
                smell,
                change: [0.0; SIZE],
                felt: [0.0; SIZE],
            },
        }
    }

    pub fn memories(&self) -> usize {
        self.memories.len()
    }

    fn inputs(&self, now: &Now, pushes: &Ring) -> [f32; INPUTS] {
        let act = if self.p.knows_acts { 0.1 } else { 0.0 };
        std::array::from_fn(|i| match i / SIZE {
            0 => now.change[i],
            1 => act * pushes[i - SIZE],
            2 => act * now.felt[i - 2 * SIZE],
            _ => 0.05,
        })
    }

    /// The nearest memories, how far they are and their share in the answer.
    fn nearest(&self, now: &Now) -> Vec<(usize, f32, f32)> {
        let gap = |a: &Ring, b: &Ring| a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f32>();
        let mut best: Vec<(usize, f32, f32)> = Vec::with_capacity(self.p.asks + 1);
        for (one, memory) in self.memories.iter().enumerate() {
            let far = gap(&memory.smell, &now.smell);
            if best.len() < self.p.asks || far < best[best.len() - 1].1 {
                let at = best.partition_point(|other| other.1 <= far);
                best.insert(at, (one, far, 0.0));
                best.truncate(self.p.asks);
            }
        }
        for one in &mut best {
            one.1 = one.1.sqrt();
            one.2 = 1.0 / (one.1 + 0.02).powi(2);
        }
        let all: f32 = best.iter().map(|one| one.2).sum();
        best.iter_mut().for_each(|one| one.2 /= all);
        best
    }

    fn change(&self, asked: &[(usize, f32, f32)], inputs: &[f32; INPUTS]) -> Ring {
        let mut change = [0.0; SIZE];
        for &(one, _, share) in asked {
            for (change, links) in change.iter_mut().zip(&self.memories[one].links) {
                *change += share * links.iter().zip(inputs).map(|(a, b)| a * b).sum::<f32>();
            }
        }
        change
    }

    /// What it expects next if it pushes so.
    pub fn expects(&self, now: &Now, pushes: &Ring) -> Now {
        let change = self.change(&self.nearest(now), &self.inputs(now, pushes));
        self.then(
            now,
            pushes,
            std::array::from_fn(|i| (now.smell[i] + change[i]).clamp(0.0, 1.0)),
        )
    }

    fn then(&self, now: &Now, pushes: &Ring, smell: Ring) -> Now {
        Now {
            smell,
            change: std::array::from_fn(|i| smell[i] - now.smell[i]),
            felt: std::array::from_fn(|i| {
                self.p.feels * now.felt[i] + (1.0 - self.p.feels) * pushes[i]
            }),
        }
    }

    /// It pushed so, and then smelled this. It learns nothing from it.
    pub fn feels(&mut self, pushes: &Ring, smell: Ring) {
        self.now = self.then(&self.now, pushes, smell);
    }

    /// It pushed so, and then smelled this. Each receptor corrects its links by its own error.
    pub fn learns(&mut self, pushes: &Ring, smell: Ring) {
        let now = self.now;
        let mut asked = self.nearest(&now);
        if asked.first().is_none_or(|one| one.1 > self.p.near) && self.memories.len() < self.p.most
        {
            // Starts from what the nearest one knows.
            let links = asked.first().map_or(vec![vec![0.0; INPUTS]; SIZE], |one| {
                self.memories[one.0].links.clone()
            });
            self.memories.push(Memory {
                smell: now.smell,
                links,
            });
            asked = self.nearest(&now);
        }
        let inputs = self.inputs(&now, pushes);
        let strength = 1e-4 + inputs.iter().map(|one| one * one).sum::<f32>();
        let expected = self.change(&asked, &inputs);
        for (one, _, share) in asked {
            for (place, links) in self.memories[one].links.iter_mut().enumerate() {
                let error = smell[place] - now.smell[place] - expected[place];
                for (link, input) in links.iter_mut().zip(&inputs) {
                    *link += self.p.rate * share * error * input / strength;
                }
            }
        }
        self.feels(pushes, smell);
    }
}

/// Pushes at random, the same way for a while.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Babble {
    dice: Dice,
    pushes: Ring,
}

impl Babble {
    pub fn new(seed: u64) -> Self {
        Self {
            dice: Dice::seed_from_u64(seed),
            pushes: [0.0; SIZE],
        }
    }

    /// The next ones.
    pub fn pushes(&mut self) -> Ring {
        if self.dice.random_range(0..8) == 0 {
            self.pushes = [0.0; SIZE];
            if self.dice.random_range(0..5) > 0 {
                self.pushes[self.dice.random_range(0..SIZE)] = 1.0;
            }
        }
        self.pushes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gap(a: &Ring, b: &Ring) -> f32 {
        a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum()
    }

    fn one(place: usize) -> Ring {
        std::array::from_fn(|i| f32::from(i == place))
    }

    fn lives(p: Foresight, seed: u64, steps: usize) -> (World, Babble, Foresees) {
        let mut world = World::new(LAWS, seed);
        let mut babble = Babble::new(seed);
        let mut mind = Foresees::new(p, world.smells());
        for _ in 0..steps {
            let pushes = babble.pushes();
            world.step(&pushes);
            mind.learns(&pushes, world.smells());
        }
        (world, babble, mind)
    }

    /// Error of what is foreseen that many steps ahead, and of expecting no change.
    fn errors(p: Foresight, ahead: usize) -> (f32, f32) {
        let (mut world, mut babble, mut mind) = lives(p, 5, 40_000);
        let (mut error, mut still) = (0.0, 0.0);
        for _ in 0..400 {
            let (mut later, mut next, mut now) = (world.clone(), babble.clone(), mind.now);
            for _ in 0..ahead {
                let pushes = next.pushes();
                later.step(&pushes);
                now = mind.expects(&now, &pushes);
            }
            error += gap(&later.smells(), &now.smell);
            still += gap(&later.smells(), &mind.now.smell);
            for _ in 0..20 {
                let pushes = babble.pushes();
                world.step(&pushes);
                mind.learns(&pushes, world.smells());
            }
        }
        (error, still)
    }

    #[test]
    fn a_ball_left_alone_slows_down_and_a_shock_moves_it() {
        let mut world = World::new(LAWS, 1).calm();
        world.apart = (6.0, 0.0);
        let still = [0.0; SIZE];
        world.step(&still);
        assert_eq!(world.apart, (6.0, 0.0));
        while world.shocks == 0 {
            world.step(&one(0));
        }
        let speed = world.ball.0;
        assert!(speed > 0.0 && world.ball.1.abs() < 1e-3);
        // It goes away faster than the body.
        assert!(speed > world.body.0);
        world.step(&still);
        assert!((world.ball.0 - speed * LAWS.rolls).abs() < 1e-6);
    }

    #[test]
    fn a_shock_keeps_momentum_and_a_heavy_ball_moves_less() {
        let speed = |laws: Laws| {
            let mut world = World::new(laws, 1).calm();
            world.apart = (4.1, 0.0);
            world.body = (1.0, 0.0);
            world.step(&[0.0; SIZE]);
            assert_eq!(world.shocks, 1);
            // The body had slowed down to 0.8 when it ran into the ball.
            assert!((world.body.0 + laws.weight * world.ball.0 - laws.slides).abs() < 1e-5);
            world.ball.0
        };
        assert!(speed(MUD) < speed(LAWS) / 2.0);
    }

    #[test]
    fn laws_rule_the_body_too() {
        let after = |laws: Laws| {
            let mut world = World::new(laws, 1).calm();
            world.apart = (0.0, 11.0);
            (0..10).for_each(|_| world.step(&one(0)));
            world.body
        };
        let (usual, mud, ice, turned) = (after(LAWS), after(MUD), after(ICE), after(TURNED));
        assert!(mud.0 < usual.0 && usual.0 < ice.0);
        assert!((turned.1 - usual.0).abs() < 1e-5 && turned.0.abs() < 1e-5);
    }

    #[test]
    fn it_goes_on_learning_when_the_laws_change() {
        let error = |learns: bool| {
            let (mut world, mut babble, mut mind) = lives(FORESIGHT, 5, 40_000);
            world.laws = TURNED;
            let mut error = 0.0;
            for step in 0..40_000 {
                let pushes = babble.pushes();
                world.step(&pushes);
                if step >= 30_000 {
                    error += gap(&mind.expects(&mind.now, &pushes).smell, &world.smells());
                }
                if learns {
                    mind.learns(&pushes, world.smells());
                } else {
                    mind.feels(&pushes, world.smells());
                }
            }
            error
        };
        assert!(error(true) < 0.7 * error(false));
    }

    #[test]
    fn the_receptor_that_faces_the_ball_smells_it_most() {
        for place in 0..SIZE {
            let mut world = World::new(LAWS, 1);
            let (x, y) = direction(place);
            world.apart = (7.0 * x, 7.0 * y);
            let smells = world.smells();
            assert!((0..SIZE).all(|i| i == place || smells[i] < smells[place]));
        }
    }

    #[test]
    fn it_foresees_much_better_than_expecting_no_change() {
        for ahead in [1, 5] {
            let (error, still) = errors(FORESIGHT, ahead);
            assert!(error < 0.45 * still, "{ahead}: {error} {still}");
        }
    }

    #[test]
    fn it_needs_to_know_what_it_does() {
        let blind = Foresight {
            knows_acts: false,
            ..FORESIGHT
        };
        assert!(errors(FORESIGHT, 5).0 < 0.7 * errors(blind, 5).0);
        let (_, _, mind) = lives(blind, 5, 5_000);
        assert_eq!(
            mind.expects(&mind.now, &one(0)).smell,
            mind.expects(&mind.now, &one(6)).smell
        );
    }

    #[test]
    fn a_push_brings_nearer_what_is_there() {
        let (mut world, _, mind) = lives(FORESIGHT, 5, 60_000);
        // The ball is still, on the side of the first receptor.
        world.apart = (9.0, 0.0);
        let mut now = Now {
            smell: world.smells(),
            change: [0.0; SIZE],
            felt: [0.0; SIZE],
        };
        let mut away = now;
        for _ in 0..4 {
            now = mind.expects(&now, &one(0));
            away = mind.expects(&away, &one(6));
        }
        assert!(now.smell[0] > away.smell[0] + 0.05);
    }

    #[test]
    fn imagining_changes_nothing() {
        let (world, _, mind) = lives(FORESIGHT, 5, 3_000);
        let before = mind.clone();
        let mut now = mind.now;
        for place in 0..SIZE {
            now = mind.expects(&now, &one(place));
        }
        assert_eq!(mind, before);
        assert_ne!(now.smell, mind.now.smell);
        assert_eq!(world.calm().apart, world.apart);
    }

    #[test]
    fn only_smells_and_pushes_reach_it() {
        // Two worlds that smell the same, though the ball rolls in one only.
        let (mut world, _, mind) = lives(FORESIGHT, 5, 3_000);
        let expected = mind.expects(&mind.now, &one(2));
        world.ball = (1.0, -1.0);
        world.laws = TURNED;
        let mut other = mind.clone();
        other.now.smell = world.smells();
        assert_eq!(other.expects(&other.now, &one(2)), expected);
    }

    #[test]
    fn it_makes_memories_as_it_meets_new_smells_and_no_more_than_it_may() {
        let few = Foresight {
            most: 7,
            ..FORESIGHT
        };
        assert_eq!(lives(few, 5, 5_000).2.memories(), 7);
        let (_, _, mind) = lives(FORESIGHT, 5, 20_000);
        assert!(mind.memories() > 50 && mind.memories() < 500);
        for (i, a) in mind.memories.iter().enumerate() {
            assert!(
                mind.memories[..i]
                    .iter()
                    .all(|b| gap(&a.smell, &b.smell).sqrt() > FORESIGHT.near)
            );
        }
    }

    #[test]
    fn it_goes_on_as_it_was_once_saved() {
        let (mut world, mut babble, mut mind) = lives(FORESIGHT, 5, 3_000);
        let saved = serde_json::to_string(&(&world, &babble, &mind)).unwrap();
        let mut woken: (World, Babble, Foresees) = serde_json::from_str(&saved).unwrap();
        for _ in 0..500 {
            let pushes = babble.pushes();
            assert_eq!(woken.1.pushes(), pushes);
            world.step(&pushes);
            woken.0.step(&pushes);
            mind.learns(&pushes, world.smells());
            woken.2.learns(&pushes, woken.0.smells());
        }
        assert_eq!((world, babble, mind), woken);
    }
}
