//! Whole bodies that reproduce. Genes set what a body is made of, how much it can remember and how it learns.
//! They say nothing of what it will meet: which food feeds when is drawn at each birth, and has to be learned.

use rand::{Rng, RngExt, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::base::dice::Dice;
use crate::life::nerves::{Memory, Plasticity};
use crate::speech::gestures::Shore;
use crate::speech::jobs::{Body, DOUBTS, Doubt, HEEDS, Hears, Heed, LEGS, MOUTHS, Scene, body};
use crate::worlds::situations::{FINDS, Finds};
use crate::worlds::versions::{TURNS, Turns};

/// Name, least, most, and whether steps are by ratio rather than by difference.
pub const GENES: [(&str, f32, f32, bool); 13] = [
    ("legs", 1.0, 12.0, false),
    ("mouths", 1.0, 12.0, false),
    ("memories", 1.0, 6.0, false),
    ("versions", 1.0, 4.0, false),
    ("leg rate", 0.1, 10.0, true),
    ("mouth rate", 0.1, 10.0, true),
    ("loud", 0.02, 3.0, true),
    ("swayed", 0.005, 8.0, true),
    ("least", 0.001, 0.5, true),
    ("near", 0.04, 1.0, true),
    ("patience", 5.0, 500.0, true),
    ("forgetting", 0.00001, 0.01, true),
    ("doubt", 0.0005, 0.1, true),
];
/// The first ones set what a body is made of. They are whole numbers.
pub const STRUCTURE: usize = 4;

/// Each from 0 to 1, between the least and the most.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Genes(pub [f32; GENES.len()]);

impl Genes {
    pub fn drawn(dice: &mut impl Rng) -> Self {
        Self(std::array::from_fn(|_| dice.random()))
    }

    /// These values, each in the unit of its gene.
    pub fn of(values: [f32; GENES.len()]) -> Self {
        Self(std::array::from_fn(|i| {
            let (_, least, most, ratio) = GENES[i];
            match ratio {
                true => (values[i] / least).ln() / (most / least).ln(),
                // The middle of what rounds to it.
                false => (values[i] - least + 0.5) / (most - least + 1.0),
            }
        }))
    }

    /// The settings tuned by hand in the experiments before.
    pub fn by_hand(versions: bool) -> Self {
        Self::of([
            4.0,
            4.0,
            // More than 5 are never made with these settings: there are 4 kinds of moments.
            GENES[2].2,
            if versions { TURNS.most as f32 } else { 1.0 },
            LEGS.rate,
            MOUTHS.rate,
            HEEDS.loud,
            HEEDS.swayed,
            HEEDS.least,
            FINDS.near,
            FINDS.patience as f32,
            HEEDS.forgetting[0],
            GENES[12].1,
        ])
    }

    /// What each gene says, in its own unit.
    pub fn values(&self) -> [f32; GENES.len()] {
        std::array::from_fn(|i| {
            let (_, least, most, ratio) = GENES[i];
            match ratio {
                true => least * (most / least).powf(self.0[i]),
                false => (least + (self.0[i] * (most - least + 1.0)).floor()).min(most),
            }
        })
    }

    pub fn body(&self) -> Body {
        let [
            legs,
            mouths,
            memories,
            versions,
            leg_rate,
            mouth_rate,
            loud,
            swayed,
            least,
            near,
            patience,
            forgetting,
            doubt,
        ] = self.values();
        let versions = versions as usize;
        let acts = [(LEGS, leg_rate), (MOUTHS, mouth_rate)]
            .map(|(usual, rate)| Plasticity { rate, ..usual });
        let ratio = HEEDS.forgetting[1] / HEEDS.forgetting[0];
        Body {
            legs: legs as usize,
            mouths: mouths as usize,
            acts,
            hears: Hears::Own(Heed {
                loud,
                swayed,
                least,
                forgetting: [forgetting, forgetting * ratio],
                doubt: Doubt {
                    // At its least, a body never doubts.
                    forgets: if self.0[12] > 0.0 { doubt } else { 0.0 },
                    ..DOUBTS
                },
                ..HEEDS
            }),
            finds: Some(Finds {
                near,
                patience: patience.round() as u32,
                most: memories as usize,
                ..FINDS
            }),
            turns: (versions > 1).then_some(Turns {
                most: versions,
                ..TURNS
            }),
            shelves: versions > 1,
            ..body()
        }
    }

    /// What the body is made of comes from these genes, how it learns from the others.
    pub fn learning_as(&self, other: &Self) -> Self {
        Self(std::array::from_fn(|i| {
            if i < STRUCTURE { self.0[i] } else { other.0[i] }
        }))
    }

    /// Takes each gene from one of its parents, then each may change a little.
    pub fn child(&self, other: &Self, mutation: f32, dice: &mut impl Rng) -> Self {
        Self(std::array::from_fn(|i| {
            let gene = if dice.random() { self.0[i] } else { other.0[i] };
            let normal = (0..12).map(|_| dice.random::<f32>() - 0.5).sum::<f32>();
            (gene + mutation * normal).clamp(0.0, 1.0)
        }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum World {
    /// What feeds in each moment stays so for life.
    Calm,
    /// All of it changes after each quarter of life, back and forth between two meanings.
    Restless,
}

/// Quarters of a life.
pub const QUARTERS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Costs {
    /// Foods per 1,000 steps that each cell burns, and each set of choices in use: a memory, or a version of one.
    pub cell: f32,
    pub memory: f32,
}

pub const COSTS: Costs = Costs {
    cell: 0.3,
    memory: 0.1,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Life {
    /// Foods held well per 1,000 steps, by quarter.
    pub held: [f32; QUARTERS],
    pub cells: usize,
    /// Sets of choices used at least once.
    pub memories: usize,
}

impl Life {
    /// Foods per 1,000 steps, less what the body burns.
    pub fn worth(&self, costs: Costs) -> f32 {
        self.held.iter().sum::<f32>() / QUARTERS as f32
            - costs.cell * self.cells as f32
            - costs.memory * self.memories as f32
    }
}

/// The same body, whose links never change.
pub fn unable_to_learn(body: Body) -> Body {
    let Hears::Own(heed) = body.hears else {
        panic!("each cell has its own choices");
    };
    Body {
        acts: body.acts.map(|acts| Plasticity {
            rate: 0.0,
            memory: Memory {
                forgetting: 0.0,
                ..acts.memory
            },
            ..acts
        }),
        hears: Hears::Own(Heed {
            loud: 0.0,
            swayed: 0.0,
            ..heed
        }),
        ..body
    }
}

/// A life from birth. A body is born of its genes and of the seed only.
pub fn live(body: &Body, world: World, land: &Shore, seed: u64, steps: usize) -> Life {
    live_watched(body, world, land, seed, steps, |_| {})
}

fn live_watched(
    body: &Body,
    world: World,
    land: &Shore,
    seed: u64,
    steps: usize,
    mut watch: impl FnMut(&Scene),
) -> Life {
    let quarter = steps / QUARTERS;
    let mut living = body.born(land, seed);
    // Drawn apart, so that the same meanings come for all bodies born from this seed.
    let mut dice = Dice::seed_from_u64(seed ^ 0xd0b7);
    let mut used = Vec::new();
    let mut other = living.meanings();
    let mut which = Vec::new();
    let held = std::array::from_fn(|now| {
        match (world, now) {
            (World::Calm, _) | (_, 0) => {}
            (World::Restless, 1) => which = living.upset(crate::speech::jobs::MOMENTS, &mut dice),
            (World::Restless, _) => living.turns(&which, &mut other),
        }
        let told = living.live((1, quarter), None, |scene| {
            if !used.contains(&scene.taken) {
                used.push(scene.taken);
            }
            watch(&scene);
        });
        told.held[0] as f32 * 1_000.0 / quarter as f32
    });
    Life {
        held,
        cells: body.legs + body.mouths,
        memories: used.len(),
    }
}

/// Bodies that live, then leave their place to the children of the best.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Species {
    /// Not yet tried.
    pub bodies: Vec<Genes>,
    pub parents: usize,
    pub mutation: f32,
    dice: Dice,
}

impl Species {
    pub fn founded(bodies: usize, parents: usize, mutation: f32, seed: u64) -> Self {
        assert!(0 < parents && parents <= bodies);
        let mut dice = Dice::seed_from_u64(seed);
        Self {
            bodies: (0..bodies).map(|_| Genes::drawn(&mut dice)).collect(),
            parents,
            mutation,
            dice,
        }
    }

    /// The first of the seeds of the lives to come, never the same.
    pub fn next_lives(&mut self) -> u64 {
        self.dice.random::<u64>() >> 8
    }

    /// `worths` are those of `bodies`, in the same order. Returns the parents, the best first.
    pub fn reproduce(&mut self, worths: &[f32]) -> Vec<Genes> {
        let best = best(&self.bodies, worths, self.parents);
        for child in &mut self.bodies {
            let one = &best[self.dice.random_range(0..best.len())];
            let other = &best[self.dice.random_range(0..best.len())];
            *child = one.child(other, self.mutation, &mut self.dice);
        }
        best
    }
}

/// The `most` bodies whose lives are worth most, the best first.
pub fn best(bodies: &[Genes], worths: &[f32], most: usize) -> Vec<Genes> {
    assert_eq!(bodies.len(), worths.len());
    let mut ranked: Vec<usize> = (0..bodies.len()).collect();
    ranked.sort_by(|&a, &b| worths[b].total_cmp(&worths[a]));
    ranked.iter().take(most).map(|&i| bodies[i]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::gestures::shore;

    #[test]
    fn genes_set_by_hand_make_the_body_of_before() {
        let made = Genes::by_hand(false).body();
        let known = Body {
            finds: Some(FINDS),
            ..body()
        };
        assert_eq!((made.legs, made.mouths, made.turns), (4, 4, None));
        let (Hears::Own(made_heed), Hears::Own(heed)) = (made.hears, known.hears) else {
            panic!("own");
        };
        assert_eq!(made_heed.doubt.forgets, 0.0);
        for (a, b) in [
            (made_heed.loud, heed.loud),
            (made_heed.swayed, heed.swayed),
            (made_heed.least, heed.least),
            (made_heed.forgetting[0], heed.forgetting[0]),
            (made_heed.forgetting[1], heed.forgetting[1]),
            (made.acts[0].rate, known.acts[0].rate),
            (made.acts[1].rate, known.acts[1].rate),
            (made.finds.unwrap().near, FINDS.near),
        ] {
            assert!((a / b - 1.0).abs() < 1e-3, "{a} {b}");
        }
        assert_eq!(made.finds.unwrap().patience, FINDS.patience);
        assert_eq!(made.finds.unwrap().most, 6);
        assert_eq!(Genes::by_hand(true).body().turns.unwrap().most, TURNS.most);
    }

    #[test]
    fn all_genes_make_a_body_within_bounds() {
        for gene in [0.0, 0.5, 1.0] {
            let values = Genes([gene; GENES.len()]).values();
            for (value, (name, least, most, _)) in values.into_iter().zip(GENES) {
                assert!(value >= 0.999 * least && value <= 1.001 * most, "{name}");
            }
        }
        // Each whole number is as likely as another.
        let legs = |gene| Genes([gene; GENES.len()]).values()[0];
        assert_eq!((legs(0.0), legs(0.99), legs(1.0)), (1.0, 12.0, 12.0));
    }

    #[test]
    fn a_life_depends_on_genes_and_seed_only() {
        let body = Genes::by_hand(true).body();
        let life = |seed| live(&body, World::Restless, &shore(), seed, 4_000);
        let first = life(1);
        life(2);
        assert_eq!(life(1), first);
    }

    #[test]
    fn worlds_differ_after_the_first_quarter_only() {
        let body = Genes::by_hand(false).body();
        let of = |world| live(&body, world, &shore(), 5, 40_000).held;
        let (calm, restless) = (of(World::Calm), of(World::Restless));
        assert_eq!(calm[0], restless[0]);
        assert!(calm[1..] != restless[1..]);
    }

    #[test]
    fn structure_and_learning_come_apart() {
        let (one, other) = (Genes([0.1; GENES.len()]), Genes([0.9; GENES.len()]));
        let mixed = one.learning_as(&other).0;
        assert!(mixed[..STRUCTURE].iter().all(|&gene| gene == 0.1));
        assert!(mixed[STRUCTURE..].iter().all(|&gene| gene == 0.9));
    }

    #[test]
    fn one_unable_to_learn_does_not_get_better() {
        let body = Genes::by_hand(false).body();
        let of = |body| live(&body, World::Calm, &shore(), 9, 40_000).held[QUARTERS - 1];
        let (learns, stays) = (of(body), of(unable_to_learn(body)));
        assert!(learns > 5.0 && stays < 3.0, "{learns} {stays}");
    }

    #[test]
    fn each_gene_sets_its_own_part_of_a_body() {
        let made = Genes::of([
            3.0, 5.0, 2.0, 4.0, 0.7, 6.0, 0.05, 1.5, 0.03, 0.4, 33.0, 0.002, 0.02,
        ])
        .body();
        let Hears::Own(heed) = made.hears else {
            panic!("own");
        };
        let (finds, turns) = (made.finds.unwrap(), made.turns.unwrap());
        assert_eq!((made.legs, made.mouths), (3, 5));
        assert_eq!((finds.most, turns.most, finds.patience), (2, 4, 33));
        assert!(made.shelves);
        let got = [
            made.acts[0].rate,
            made.acts[1].rate,
            heed.loud,
            heed.swayed,
            heed.least,
            finds.near,
            heed.forgetting[0],
            heed.doubt.forgets,
        ];
        for (got, set) in got
            .into_iter()
            .zip([0.7, 6.0, 0.05, 1.5, 0.03, 0.4, 0.002, 0.02])
        {
            assert!((got / set - 1.0).abs() < 1e-3, "{got} {set}");
        }
    }

    #[test]
    fn a_life_tells_cells_and_memories() {
        let mut values = Genes::by_hand(false).values();
        (values[0], values[1]) = (3.0, 2.0);
        let of = |memories: f32| {
            let mut values = values;
            values[2] = memories;
            live(&Genes::of(values).body(), World::Calm, &shore(), 4, 20_000)
        };
        assert_eq!((of(1.0).cells, of(1.0).memories), (5, 1));
        assert_eq!(of(6.0).memories, 4);
    }

    #[test]
    fn a_restless_world_goes_back_and_forth() {
        let body = Genes::by_hand(false).body();
        let mut fed = vec![vec![None; crate::speech::jobs::MOMENTS]; QUARTERS];
        let quarter = 10_000;
        let mut step = 0;
        live_watched(
            &body,
            World::Restless,
            &shore(),
            6,
            QUARTERS * quarter,
            |scene| {
                fed[step / quarter][scene.moment] = Some((scene.feeds, scene.tells));
                step += 1;
            },
        );
        assert_eq!(step, QUARTERS * quarter);
        assert!(fed.iter().flatten().all(Option::is_some));
        assert_eq!((&fed[0], &fed[1]), (&fed[2], &fed[3]));
        for (one, other) in fed[0].iter().zip(&fed[1]) {
            let (one, other) = (one.unwrap(), other.unwrap());
            assert!(one.0 != other.0 && one.1 != other.1);
        }
    }

    #[test]
    fn nothing_changes_in_one_unable_to_learn() {
        let body = unable_to_learn(Genes::by_hand(true).body());
        let Hears::Own(heed) = body.hears else {
            panic!("own");
        };
        assert_eq!((heed.loud, heed.swayed), (0.0, 0.0));
        for acts in body.acts {
            assert_eq!((acts.rate, acts.memory.forgetting), (0.0, 0.0));
        }
    }

    #[test]
    fn the_best_are_those_worth_most() {
        let of = |gene: f32| Genes([gene; GENES.len()]);
        let bodies = [of(0.1), of(0.2), of(0.3)];
        assert_eq!(best(&bodies, &[1.0, 3.0, 2.0], 2), [of(0.2), of(0.3)]);
    }

    #[test]
    fn children_come_from_several_parents_and_mutate() {
        let mut species = Species::founded(40, 4, 0.01, 3);
        let worths: Vec<f32> = (0..40).map(|i| i as f32).collect();
        let first = species.next_lives();
        assert!(species.next_lives() != first);
        let parents = species.reproduce(&worths);
        for parent in &parents {
            let near = |child: &Genes| (child.0[4] - parent.0[4]).abs() < 0.05;
            assert!(species.bodies.iter().any(near));
        }
        assert!(species.bodies.iter().all(|child| !parents.contains(child)));
    }

    #[test]
    fn cells_and_memories_cost() {
        let life = Life {
            held: [10.0; QUARTERS],
            cells: 8,
            memories: 4,
        };
        let costs = Costs {
            cell: 0.5,
            memory: 0.25,
        };
        assert_eq!(life.worth(costs), 5.0);
    }

    #[test]
    fn children_take_after_the_best() {
        let mut species = Species::founded(40, 4, 0.0, 3);
        let bodies = species.bodies.clone();
        let worths: Vec<f32> = bodies.iter().map(|genes| genes.0[0]).collect();
        let parents = species.reproduce(&worths);
        assert_eq!(parents, best(&bodies, &worths, 4));
        for child in &species.bodies {
            for (i, gene) in child.0.iter().enumerate() {
                assert!(parents.iter().any(|parent| parent.0[i] == *gene));
            }
        }
    }

    #[test]
    fn a_child_has_genes_of_both_parents() {
        let of = |gene: f32| Genes([gene; GENES.len()]);
        let mut species = Species::founded(20, 2, 0.0, 3);
        species.bodies = (0..20).map(|i| of(i as f32 / 20.0)).collect();
        let worths: Vec<f32> = (0..20).map(|i| i as f32).collect();
        species.reproduce(&worths);
        let mixed = |child: &Genes| child.0.contains(&0.95) && child.0.contains(&0.9);
        assert!(species.bodies.iter().any(mixed));
    }

    #[test]
    fn mutations_stay_within_bounds_and_move() {
        let mut dice = Dice::seed_from_u64(1);
        let parent = Genes([0.02; GENES.len()]);
        let child = parent.child(&parent, 0.1, &mut dice);
        assert!(child.0.iter().all(|gene| (0.0..=1.0).contains(gene)));
        assert!(child != parent);
    }
}
