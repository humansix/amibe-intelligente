//! Lineages of bodies that inherit genes and learn during a short life. Genes give each link its strength at
//! birth, and set how links learn. What a parent learned is not passed on.

use std::cmp::Reverse;

use rand::{RngExt, SeedableRng, rngs::StdRng};

use crate::engine::SIZE;
use crate::gestures::Shore;
use crate::nerves::{ENGRAVED, Memory, Nerves, PLASTICITY, Plasticity};
use crate::phrase::{GRIP, Phrase, Scene, Told, Upset};
use crate::talk::TOGETHER;

/// What sets how links learn: name, minimum and maximum.
pub const SETTINGS: [(&str, f32, f32); 7] = [
    ("rate", 0.0, 8.0),
    ("trace", 0.0, 0.98),
    ("grip rate", 0.0, 8.0),
    ("grip trace", 0.0, 0.98),
    ("forgetting", 0.0, 0.004),
    ("engraves", 0.0, 1.0),
    ("shaken", 0.0, 1.0),
];

type Links = Vec<[[f32; SIZE]; SIZE]>;

#[derive(Debug, Clone, PartialEq)]
pub struct Genes {
    pub settings: [f32; SETTINGS.len()],
    /// Links at birth of the nose, of what pushes and of what holds.
    pub sketch: [Links; 3],
}

/// What a lineage passes on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Way {
    /// If not, links are drawn at random at each birth.
    pub sketch: bool,
    /// If not, a body keeps for life the links it was born with.
    pub learns: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum World {
    /// The same for all, always.
    Stable,
    /// Each life draws which food needs which grip.
    Drawn,
    /// Each push goes the opposite way.
    Turned,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lineage {
    pub phrase: Phrase,
    pub way: Way,
    pub world: World,
    pub bodies: usize,
    /// How many reproduce.
    pub parents: usize,
    /// Lives of each body, each on a new land.
    pub lives: usize,
    pub steps: usize,
    /// Share of the links that mutate at each birth, and by how much.
    pub mutates: f32,
    pub mutation: f32,
    /// Spread of a mutation of a setting, as a share of its range.
    pub shift: f32,
    /// If not, parents are drawn at random.
    pub selected: bool,
}

/// About normal, of spread 1.
fn normal(rng: &mut StdRng) -> f32 {
    (0..12).map(|_| rng.random_range(-0.5..0.5f32)).sum()
}

impl Genes {
    /// Settings tuned by hand, links at random.
    pub fn ancestor(phrase: &Phrase, rng: &mut StdRng) -> Self {
        let newborn = PLASTICITY.newborn;
        let sketch = phrase.kinds().map(|kinds| {
            let mut links = vec![[[0.0; SIZE]; SIZE]; kinds];
            for link in links.iter_mut().flatten().flatten() {
                *link = rng.random_range(-newborn..=newborn);
            }
            links
        });
        Self {
            settings: [
                TOGETHER.rate,
                TOGETHER.trace,
                GRIP.rate,
                GRIP.trace,
                ENGRAVED.forgetting,
                ENGRAVED.engraves,
                ENGRAVED.shaken,
            ],
            sketch,
        }
    }

    /// Each compound takes all the links it receives from one parent or the other.
    fn child(&self, other: &Self, lineage: &Lineage, rng: &mut StdRng) -> Self {
        let mut child = self.clone();
        for (i, (_, min, max)) in SETTINGS.into_iter().enumerate() {
            if rng.random() {
                child.settings[i] = other.settings[i];
            }
            let moved = child.settings[i] + normal(rng) * lineage.shift * (max - min);
            child.settings[i] = moved.clamp(min, max);
        }
        for (mine, other) in child.sketch.iter_mut().zip(&other.sketch) {
            for to in 0..SIZE {
                let swaps: bool = rng.random();
                for (mine, other) in mine.iter_mut().flatten().zip(other.iter().flatten()) {
                    if swaps {
                        mine[to] = other[to];
                    }
                    if rng.random::<f32>() < lineage.mutates {
                        let strongest = PLASTICITY.strongest;
                        let moved = mine[to] + normal(rng) * lineage.mutation;
                        mine[to] = moved.clamp(-strongest, strongest);
                    }
                }
            }
        }
        child
    }

    fn born(&self, way: Way, rng: &mut StdRng) -> [Nerves; 3] {
        let [
            rate,
            trace,
            grip_rate,
            grip_trace,
            forgetting,
            engraves,
            shaken,
        ] = self.settings;
        let kept = f32::from(way.learns);
        let memory = Memory {
            forgetting: kept * forgetting,
            engraves: kept * engraves,
            shaken: kept * shaken,
            ..ENGRAVED
        };
        let with = |rate: f32, trace| Plasticity {
            rate: kept * rate,
            trace,
            memory,
            ..PLASTICITY
        };
        let plasticities = [
            with(rate, trace),
            with(rate, trace),
            with(grip_rate, grip_trace),
        ];
        std::array::from_fn(|i| match way.sketch {
            true => Nerves::inborn(plasticities[i], self.sketch[i].clone()),
            false => Nerves::new(plasticities[i], self.sketch[i].len(), rng),
        })
    }

    /// One life on a new land, in `periods` parts.
    pub fn live(
        &self,
        lineage: &Lineage,
        land: &Shore,
        seed: u64,
        (periods, period): (usize, usize),
        watch: impl FnMut(Scene),
    ) -> Told {
        let upset = match lineage.world {
            World::Drawn if seed.is_multiple_of(2) => Upset::Swapped,
            World::Turned => Upset::Turned,
            World::Stable | World::Drawn => Upset::Nothing,
        };
        let phrase = Phrase {
            upset,
            ..lineage.phrase
        };
        phrase.live_from(
            land,
            seed,
            [periods, period, 0],
            |rng| self.born(lineage.way, rng),
            watch,
        )
    }
}

/// What a life brought: 1 for a food held right, 0.3 for one held wrong, -1 for a poison.
pub fn worth(told: &Told) -> f32 {
    let sum = |counts: &[u32]| counts.iter().sum::<u32>() as f32;
    0.3 * sum(&told.arrivals) + 0.7 * sum(&told.right) - sum(&told.poisons)
}

impl Lineage {
    /// The bodies of the last generation, not yet tried. `seen` is given those of each generation and the
    /// mean worth of their lives.
    pub fn run(
        &self,
        land: &Shore,
        seed: u64,
        generations: usize,
        mut seen: impl FnMut(&[Genes], f32),
    ) -> Vec<Genes> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut bodies: Vec<Genes> = (0..self.bodies)
            .map(|_| Genes::ancestor(&self.phrase, &mut rng))
            .collect();
        for _ in 0..generations {
            // All live on the same lands. Half of the lives need one grip, half the other.
            let first = rng.random::<u64>() >> 8;
            let mut ranked: Vec<(f32, usize)> = bodies
                .iter()
                .enumerate()
                .map(|(i, genes)| {
                    let life = |k| {
                        let long = (1, self.steps);
                        worth(&genes.live(self, land, first + k as u64, long, |_| {}))
                    };
                    ((0..self.lives).map(life).sum::<f32>(), i)
                })
                .collect();
            let total = ranked.iter().map(|(worth, _)| worth).sum::<f32>();
            seen(&bodies, total / (self.bodies * self.lives) as f32);
            if self.selected {
                ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
            } else {
                ranked.sort_by_cached_key(|_| Reverse(rng.random::<u64>()));
            }
            bodies = (0..self.bodies)
                .map(|_| {
                    let mut parent = || &bodies[ranked[rng.random_range(0..self.parents)].1];
                    let (one, other) = (parent(), parent());
                    one.child(other, self, &mut rng)
                })
                .collect();
        }
        bodies
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gestures::shore;
    use crate::phrase::{By, both};

    const BOTH: Way = Way {
        sketch: true,
        learns: true,
    };
    const GENES: Way = Way {
        learns: false,
        ..BOTH
    };

    fn lineage(way: Way) -> Lineage {
        // One cell evolves faster.
        let phrase = Phrase {
            pushes: By::Senses,
            grip: By::Senses,
            ..both(SIZE)
        };
        Lineage {
            phrase,
            way,
            world: World::Stable,
            bodies: 24,
            parents: 6,
            lives: 1,
            steps: 1_500,
            mutates: 0.03,
            mutation: 2.0,
            shift: 0.03,
            selected: true,
        }
    }

    fn end(lineage: Lineage, generations: usize) -> f32 {
        let mut worths = Vec::new();
        lineage.run(&shore(), 1, generations, |_, worth| worths.push(worth));
        assert_eq!(worths.len(), generations);
        worths[generations - 5..].iter().sum::<f32>() / 5.0
    }

    #[test]
    fn selection_finds_links_that_feed_and_chance_does_not() {
        let selected = lineage(GENES);
        let drifting = Lineage {
            selected: false,
            ..selected
        };
        let (selected, drifting) = (end(selected, 40), end(drifting, 40));
        assert!(selected > 5.0 && drifting < 3.0, "{selected} {drifting}");
    }

    #[test]
    fn a_life_changes_links_only_if_the_body_learns_and_genes_never() {
        let lineage = lineage(BOTH);
        let mut rng = StdRng::seed_from_u64(1);
        let genes = Genes::ancestor(&lineage.phrase, &mut rng);
        let live = |way| {
            let long = (1, 3_000);
            genes.live(&Lineage { way, ..lineage }, &shore(), 1, long, |_| {})
        };
        let links = |told: &Told| told.mover[0].links().to_vec();
        assert_eq!(links(&live(GENES)), genes.sketch[1]);
        assert_ne!(links(&live(BOTH)), genes.sketch[1]);
        let without = |learns| Way {
            sketch: false,
            learns,
        };
        assert_ne!(links(&live(without(false))), genes.sketch[1]);
    }

    #[test]
    fn a_drawn_world_swaps_grips_in_one_life_out_of_two() {
        let lineage = lineage(GENES);
        let genes = Genes::ancestor(&lineage.phrase, &mut StdRng::seed_from_u64(2));
        let live = |world, seed| {
            let long = (1, 20_000);
            let told = genes.live(&Lineage { world, ..lineage }, &shore(), seed, long, |_| {});
            (told.arrivals, told.right, told.poisons)
        };
        // These bodies do not learn: the same life, but for what the grips are worth.
        let (stable, drawn) = (live(World::Stable, 2), live(World::Drawn, 2));
        assert_eq!((&stable.0, &stable.2), (&drawn.0, &drawn.2));
        assert!(stable.1[0] + drawn.1[0] <= stable.0[0] && stable.1 != drawn.1);
        assert_eq!(live(World::Stable, 3), live(World::Drawn, 3));
        assert_ne!(live(World::Stable, 3).0, live(World::Turned, 3).0);
    }

    #[test]
    fn a_child_mixes_its_parents_compound_by_compound() {
        let lineage = Lineage {
            mutates: 0.0,
            shift: 0.0,
            ..lineage(BOTH)
        };
        let mut rng = StdRng::seed_from_u64(3);
        let [one, other] = [(); 2].map(|()| Genes::ancestor(&lineage.phrase, &mut rng));
        let child = one.child(&other, &lineage, &mut rng);
        let mut from = [0; 2];
        for part in 0..3 {
            for to in 0..SIZE {
                let all = |genes: &Genes| {
                    let rows = genes.sketch[part].iter().flatten();
                    rows.map(|row| row[to]).collect::<Vec<_>>()
                };
                let mine = usize::from(all(&child) == all(&other));
                assert!(mine == 1 || all(&child) == all(&one));
                from[mine] += 1;
            }
        }
        assert!(from[0] > 5 && from[1] > 5, "{from:?}");
        let mutated = Lineage {
            mutates: 0.5,
            shift: 0.1,
            ..lineage
        };
        let child = one.child(&one, &mutated, &mut rng);
        let pairs = child.sketch[0].iter().flatten().flatten();
        let moved = pairs.zip(one.sketch[0].iter().flatten().flatten());
        let moved = moved.filter(|(a, b)| a != b).count();
        assert!((170..262).contains(&moved), "{moved} of 432");
        for (setting, (_, min, max)) in child.settings.iter().zip(SETTINGS) {
            assert!((min..=max).contains(setting));
        }
        assert_ne!(child.settings, one.settings);
    }

    #[test]
    fn what_is_worth_counts_grips_and_poisons() {
        let lineage = lineage(GENES);
        let genes = Genes::ancestor(&lineage.phrase, &mut StdRng::seed_from_u64(4));
        let long = (2, 10);
        let mut told = genes.live(&lineage, &shore(), 1, long, |_| {});
        (told.arrivals, told.right, told.poisons) = (vec![3, 2], vec![1, 2], vec![0, 1]);
        assert!((worth(&told) - (3.0 + 2.0 * 0.3 - 1.0)).abs() < 1e-5);
    }
}
