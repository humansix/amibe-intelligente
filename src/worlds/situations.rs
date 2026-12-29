//! Finding by oneself which situation one is in, from nothing but the air. Each kind of moment has an air of its
//! own, blurred at each step. A body is not told how many there are, nor when one ends: it remembers those it
//! meets, and makes a new memory when the air stays unlike all of them.

use rand::{RngExt, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::base::dice::Dice;
use crate::base::engine::SIZE;

type Smell = [f32; SIZE];

/// What a land smells of, whatever is around.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Air {
    pub kinds: Vec<Smell>,
    /// The most that each substance is above or below at one step.
    noise: f32,
    dice: Dice,
}

impl Air {
    pub fn new(kinds: usize, noise: f32, seed: u64) -> Self {
        let mut dice = Dice::seed_from_u64(seed);
        Self {
            kinds: (0..kinds).map(|_| dice.random()).collect(),
            noise,
            dice,
        }
    }

    pub fn blows(&mut self, kind: usize) -> Smell {
        self.kinds[kind].map(|level| level + self.noise * (2.0 * self.dice.random::<f32>() - 1.0))
    }
}

/// How situations are found.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Finds {
    pub noise: f32,
    /// Weight of a step in what the air smells of lately.
    pub lately: f32,
    /// How far from a memory the air may be to belong to it, by substance.
    pub near: f32,
    /// Steps of an air unlike all memories before a new one is made.
    pub patience: u32,
    /// How fast a memory follows the airs that belong to it.
    pub follows: f32,
    /// How many there may be.
    pub most: usize,
    /// All memories are there from birth, drawn at random, and never change.
    pub drawn: bool,
    /// Calls up the memory nearest to the air of this very step. Memories are still made of what lasts.
    pub hasty: bool,
}

/// The best of those tried on practice seeds.
pub const FINDS: Finds = Finds {
    noise: 1.0,
    lately: 0.07,
    near: 0.18,
    patience: 60,
    follows: 0.02,
    most: 12,
    drawn: false,
    hasty: false,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Situations {
    p: Finds,
    pub known: Vec<Smell>,
    lately: Smell,
    strange: u32,
}

fn apart(one: &Smell, other: &Smell) -> f32 {
    let squares = one.iter().zip(other).map(|(a, b)| (a - b).powi(2));
    (squares.sum::<f32>() / SIZE as f32).sqrt()
}

impl Situations {
    pub fn new(p: Finds, dice: &mut Dice) -> Self {
        let drawn = if p.drawn { p.most } else { 0 };
        Self {
            p,
            known: (0..drawn).map(|_| dice.random()).collect(),
            lately: [0.5; SIZE],
            strange: 0,
        }
    }

    /// Which memory this air calls up: the nearest, even if it is far. The first one if there is none yet.
    pub fn feels(&mut self, air: &Smell) -> usize {
        let one = self.follows(air);
        if self.p.hasty {
            return self.nearest(air).map_or(0, |(one, _)| one);
        }
        one
    }

    fn nearest(&self, air: &Smell) -> Option<(usize, f32)> {
        let far = self.known.iter().map(|known| apart(known, air));
        far.enumerate().min_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn follows(&mut self, air: &Smell) -> usize {
        for (lately, now) in self.lately.iter_mut().zip(air) {
            *lately += self.p.lately * (now - *lately);
        }
        let nearest = self.nearest(&self.lately);
        if self.p.drawn {
            return nearest.map_or(0, |(one, _)| one);
        }
        if let Some((one, far)) = nearest
            && far < self.p.near
        {
            self.strange = 0;
            for (known, lately) in self.known[one].iter_mut().zip(self.lately) {
                *known += self.p.follows * (lately - *known);
            }
            return one;
        }
        self.strange += 1;
        if self.strange >= self.p.patience && self.known.len() < self.p.most {
            self.strange = 0;
            self.known.push(self.lately);
            return self.known.len() - 1;
        }
        nearest.map_or(0, |(one, _)| one)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feels these kinds of air, 500 steps each. Returns what was called up at the end of each.
    fn meets(one: &mut Situations, air: &mut Air, kinds: &[usize]) -> Vec<usize> {
        let mut meet = |&kind: &usize| (0..500).fold(0, |_, _| one.feels(&air.blows(kind)));
        kinds.iter().map(&mut meet).collect()
    }

    fn born(p: Finds) -> Situations {
        Situations::new(p, &mut Dice::seed_from_u64(1))
    }

    #[test]
    fn each_kind_of_air_gets_a_memory_that_comes_back_with_it() {
        let mut alike = 0;
        for seed in 0..20 {
            let (mut one, mut air) = (born(FINDS), Air::new(6, 1.0, seed));
            let first = meets(&mut one, &mut air, &[2, 0, 3, 1]);
            let again = meets(&mut one, &mut air, &[1, 3, 0, 2, 2, 1]);
            let kept = [first[3], first[2], first[1], first[0], first[0], first[3]];
            // Others come: they get new memories and the first ones stay.
            let later = meets(&mut one, &mut air, &[4, 5, 2, 4]);
            let fine = first == [0, 1, 2, 3]
                && again == kept
                && later == [4, 5, 0, 4]
                && one.known.len() == 6;
            alike += u32::from(fine);
        }
        // Some airs are too much alike to be told apart.
        assert!(alike >= 16, "{alike}");
    }

    #[test]
    fn a_strange_air_that_does_not_last_is_not_remembered() {
        let calm = Finds {
            noise: 0.0,
            ..FINDS
        };
        let mut airs = (0..).map(|seed| Air::new(2, 0.0, seed));
        let unlike = |air: &Air| apart(&air.kinds[0], &air.kinds[1]) > 2.0 * FINDS.near;
        let mut air = airs.find(unlike).expect("two airs unlike each other");
        let mut one = born(calm);
        meets(&mut one, &mut air, &[0]);
        for _ in 0..10 {
            for _ in 0..50 {
                one.feels(&air.blows(1));
            }
            for _ in 0..200 {
                one.feels(&air.blows(0));
            }
        }
        assert_eq!(one.known.len(), 1);
        assert_eq!(meets(&mut one, &mut air, &[1]), [1]);
    }

    #[test]
    fn there_are_no_more_memories_than_allowed_and_drawn_ones_never_change() {
        let mut few = born(Finds { most: 2, ..FINDS });
        meets(&mut few, &mut Air::new(6, 1.0, 1), &[0, 1, 2, 3, 4, 5]);
        assert_eq!(few.known.len(), 2);
        let mut drawn = born(Finds {
            drawn: true,
            ..FINDS
        });
        let before = drawn.known.clone();
        assert_eq!(before.len(), 12);
        meets(&mut drawn, &mut Air::new(6, 1.0, 1), &[0, 1, 2]);
        assert_eq!(drawn.known, before);
    }

    #[test]
    fn a_memory_follows_an_air_that_drifts() {
        let mut one = born(FINDS);
        let mut air = Air::new(1, 0.2, 1);
        meets(&mut one, &mut air, &[0]);
        for _ in 0..100 {
            air.kinds[0][3] += 0.01;
            assert_eq!(meets(&mut one, &mut air, &[0]), [0]);
        }
        assert_eq!(one.known.len(), 1);
        assert!((one.known[0][3] - air.kinds[0][3]).abs() < 0.1);
    }

    #[test]
    fn what_is_far_from_all_memories_calls_up_the_nearest() {
        let mut one = born(FINDS);
        one.known = vec![[0.0; SIZE], [0.6; SIZE], [2.0; SIZE]];
        one.lately = [1.0; SIZE];
        assert_eq!(one.feels(&[1.0; SIZE]), 1);
        assert_eq!(one.strange, 1);
        // Judging by this very step gives another answer, and changes nothing else.
        let mut hasty = one.clone();
        hasty.p.hasty = true;
        assert_eq!(one.feels(&[3.0; SIZE]), 1);
        assert_eq!(hasty.feels(&[3.0; SIZE]), 2);
        assert_eq!((hasty.known, hasty.strange), (one.known, one.strange));
    }

    #[test]
    fn patience_goes_on_once_saved() {
        let mut one = born(FINDS);
        for _ in 0..40 {
            one.feels(&[0.9; SIZE]);
        }
        let saved = serde_json::to_string(&one).unwrap();
        let mut woken: Situations = serde_json::from_str(&saved).unwrap();
        for _ in 0..20 {
            one.feels(&[0.9; SIZE]);
            woken.feels(&[0.9; SIZE]);
        }
        assert_eq!(one.known.len(), 1);
        assert_eq!(woken, one);
    }
}
