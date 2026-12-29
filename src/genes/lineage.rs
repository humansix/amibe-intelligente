//! Lineages of bodies that inherit genes and learn during a short life. Genes give each link its strength at
//! birth, and set how links learn. What a parent learned is not passed on.

use std::cmp::Reverse;

use rand::{Rng, RngExt, SeedableRng, rngs::StdRng};
use serde::{Deserialize, Serialize};

use crate::base::dice::Dice;
use crate::base::engine::SIZE;
use crate::life::nerves::{ENGRAVED, Memory, Nerves, PLASTICITY, Plasticity};
use crate::speech::gestures::Shore;
use crate::speech::phrase::{Changed, GRIP, Phrase, Pushes, Scene, Told, Upset};
use crate::speech::talk::TOGETHER;
use crate::storage::persistence::Keep;

/// What sets how links learn: name, minimum and maximum.
pub const SETTINGS: [(&str, f32, f32); 11] = [
    ("rate", 0.0, 8.0),
    ("trace", 0.0, 0.98),
    ("grip rate", 0.0, 8.0),
    ("grip trace", 0.0, 0.98),
    ("forgetting", 0.0, 0.004),
    ("engraves", 0.0, 1.0),
    ("shaken", 0.0, 1.0),
    // Links at birth are those of the sketch times this.
    ("strength", 0.0, 1.0),
    ("alert", 0.0, 1.0),
    ("focus", 0.0, 3.0),
    ("doubt", 0.0, 1.0),
];
/// How many of them evolve: learning only, then the strength of the sketch too, then attention too.
pub const LEARNING: usize = 7;
pub const STRENGTH: usize = 8;
pub const ATTENTION: usize = 10;
/// Which one is the doubt, the last. It evolves only if all settings do, and can be set by hand.
pub const DOUBT: usize = 10;

type Links = Vec<[[f32; SIZE]; SIZE]>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Genes {
    pub settings: [f32; SETTINGS.len()],
    /// Links at birth of the nose, of what pushes and of what holds.
    pub sketch: [Links; 3],
}

/// What a lineage passes on.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Way {
    /// If not, links are drawn at random at each birth.
    pub sketch: bool,
    /// If not, a body keeps for life the links it was born with.
    pub learns: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum World {
    /// The same for all, always.
    Stable,
    /// Which food needs which grip depends on the seed of the life: one way if it is even, the other if odd.
    Drawn,
    /// Each push goes the opposite way.
    Turned,
    /// Each push goes the way of another, drawn at each life.
    Scrambled,
    /// There is no food for this many periods, from birth. A life of the selection is a single period.
    Famine(usize),
    /// The grips, the scents and the pushes, in this order. Those that vary are reversed in one life out of
    /// two: with two of them, four lives whose seeds follow each other meet all four worlds.
    Varied {
        varies: [bool; 3],
        /// Reversed in all lives.
        reversed: [bool; 3],
    },
}

impl World {
    /// What differs from the usual world in the life of this seed.
    pub fn upset(self, seed: u64) -> Upset {
        match self {
            World::Drawn if seed.is_multiple_of(2) => Upset::Swapped,
            World::Turned => Upset::Turned,
            World::Famine(long) => Upset::Famine(long),
            World::Scrambled => Upset::Changed(Changed {
                grips: false,
                scents: false,
                pushes: Pushes::Scrambled(seed),
            }),
            World::Varied { varies, reversed } => {
                let mut left = seed;
                let [grips, scents, pushes] = std::array::from_fn(|i| {
                    if !varies[i] {
                        return reversed[i];
                    }
                    let odd = !left.is_multiple_of(2);
                    left /= 2;
                    odd
                });
                Upset::Changed(Changed {
                    grips,
                    scents,
                    pushes: Pushes::Turned(if pushes { SIZE / 2 } else { 0 }),
                })
            }
            World::Stable | World::Drawn => Upset::Nothing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lineage {
    pub phrase: Phrase,
    pub way: Way,
    pub world: World,
    pub bodies: usize,
    /// How many reproduce.
    pub parents: usize,
    /// Lives of each body, each on a new land. Their seeds follow each other: two lives meet both grips.
    pub lives: usize,
    pub steps: usize,
    /// Share of the links that mutate at each birth, and by how much.
    pub mutates: f32,
    pub mutation: f32,
    /// Spread of a mutation of a setting, as a share of its range.
    pub shift: f32,
    /// How many settings evolve, the first ones. The others stay those of the ancestor.
    pub settings: usize,
    /// If not, parents are drawn at random.
    pub selected: bool,
}

/// About normal, of spread 1.
fn normal(rng: &mut impl Rng) -> f32 {
    (0..12).map(|_| rng.random_range(-0.5..0.5f32)).sum()
}

impl Genes {
    /// Settings tuned by hand, links at random.
    pub fn ancestor(phrase: &Phrase, rng: &mut impl Rng) -> Self {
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
                1.0,
                0.0,
                0.0,
                0.0,
            ],
            sketch,
        }
    }

    /// Each compound takes all the links it receives from one parent or the other.
    fn child(&self, other: &Self, lineage: &Lineage, rng: &mut impl Rng) -> Self {
        let mut child = self.clone();
        for (i, (_, min, max)) in SETTINGS.into_iter().enumerate().take(lineage.settings) {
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
            strength,
            alert,
            focus,
            doubt,
        ] = self.settings;
        let kept = f32::from(way.learns);
        let memory = Memory {
            forgetting: kept * forgetting,
            engraves: kept * engraves,
            shaken: kept * shaken,
            doubt,
            ..ENGRAVED
        };
        let with = |rate: f32, trace| Plasticity {
            rate: kept * rate,
            trace,
            alert,
            focus,
            memory,
            ..PLASTICITY
        };
        let plasticities = [
            with(rate, trace),
            with(rate, trace),
            with(grip_rate, grip_trace),
        ];
        std::array::from_fn(|i| match way.sketch {
            true => {
                let mut links = self.sketch[i].clone();
                for link in links.iter_mut().flatten().flatten() {
                    *link *= strength;
                }
                Nerves::inborn(plasticities[i], links)
            }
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
        let upset = lineage.world.upset(seed);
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
    /// Mean worth of the lives of a body.
    fn worth(&self, genes: &Genes, land: &Shore, first: u64) -> f32 {
        let lives = first..first + self.lives as u64;
        let life = |seed| worth(&genes.live(self, land, seed, (1, self.steps), |_| {}));
        lives.map(life).sum::<f32>() / self.lives as f32
    }

    /// The bodies of the last generation, not yet tried. `seen` is given those of each generation and the
    /// mean worth of their lives.
    pub fn run(
        &self,
        land: &Shore,
        seed: u64,
        generations: usize,
        mut seen: impl FnMut(&[Genes], f32),
    ) -> Vec<Genes> {
        let mut population = self.founded(seed);
        for _ in 0..generations {
            let parents = population.bodies.clone();
            let worth = population.reproduce(land);
            seen(&parents, worth);
        }
        population.bodies
    }

    /// Bodies that descend from nobody.
    pub fn founded(&self, seed: u64) -> Population {
        let mut dice = Dice::seed_from_u64(seed);
        Population {
            lineage: *self,
            bodies: (0..self.bodies)
                .map(|_| Genes::ancestor(&self.phrase, &mut dice))
                .collect(),
            generation: 0,
            dice,
        }
    }
}

/// A lineage on its way. As saved, it goes on evolving as if it had never stopped, if given the same land.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Population {
    pub lineage: Lineage,
    /// Not yet tried.
    pub bodies: Vec<Genes>,
    pub generation: u64,
    dice: Dice,
}

impl Keep for Population {
    const KIND: &'static str = "lineage";

    /// In generations.
    fn age(&self) -> u64 {
        self.generation
    }
}

impl Population {
    /// All bodies live, then their children take their place. Returns the mean worth of these lives.
    pub fn reproduce(&mut self, land: &Shore) -> f32 {
        let Self {
            lineage,
            bodies,
            generation,
            dice,
        } = self;
        // All live on the same lands. Half of the lives need one grip, half the other.
        let first = dice.random::<u64>() >> 8;
        let mut ranked: Vec<(f32, usize)> = bodies
            .iter()
            .enumerate()
            .map(|(i, genes)| (lineage.worth(genes, land, first), i))
            .collect();
        let total = ranked.iter().map(|(worth, _)| worth).sum::<f32>();
        if lineage.selected {
            ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        } else {
            ranked.sort_by_cached_key(|_| Reverse(dice.random::<u64>()));
        }
        *bodies = (0..lineage.bodies)
            .map(|_| {
                let mut parent = || &bodies[ranked[dice.random_range(0..lineage.parents)].1];
                let (one, other) = (parent(), parent());
                one.child(other, lineage, dice)
            })
            .collect();
        *generation += 1;
        total / lineage.bodies as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::gestures::shore;
    use crate::speech::phrase::{By, both};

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
            settings: LEARNING,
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
        // Nobody hears the nose: it learns nothing.
        assert_eq!(live(BOTH).nose.links(), genes.sketch[0]);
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
            let long = (4, 5_000);
            let told = genes.live(&Lineage { world, ..lineage }, &shore(), seed, long, |_| {});
            (told.arrivals, told.right, told.poisons)
        };
        // These bodies do not learn: the same life, but for what the grips are worth.
        let (stable, drawn) = (live(World::Stable, 2), live(World::Drawn, 2));
        assert_eq!((&stable.0, &stable.2), (&drawn.0, &drawn.2));
        assert!(
            (0..4).all(|i| stable.1[i] + drawn.1[i] <= stable.0[i] && stable.1[i] != drawn.1[i])
        );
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
        let wild = Lineage {
            mutates: 1.0,
            mutation: 100.0,
            ..lineage
        };
        let child = one.child(&one, &wild, &mut rng);
        let mut links = child.sketch.iter().flatten().flatten().flatten();
        assert!(links.all(|link| link.abs() <= PLASTICITY.strongest));
        let other = Genes {
            settings: [0.002; SETTINGS.len()],
            ..one.clone()
        };
        let mut from = [false; 2];
        for _ in 0..5 {
            let child = one.child(&other, &lineage, &mut rng);
            for (i, setting) in child.settings.iter().enumerate() {
                assert!([one.settings[i], 0.002].contains(setting));
                from[usize::from(*setting == 0.002)] = true;
            }
        }
        assert_eq!(from, [true; 2]);
    }

    #[test]
    fn each_part_is_born_with_its_own_links_and_settings() {
        let lineage = lineage(BOTH);
        let mut rng = StdRng::seed_from_u64(5);
        let mut genes = Genes::ancestor(&lineage.phrase, &mut rng);
        genes.settings = [1.0, 0.1, 2.0, 0.2, 0.003, 0.4, 0.6, 1.0, 0.0, 0.0, 0.0];
        let seen = |way, rng: &mut StdRng| {
            genes.born(way, rng).map(|nerves| {
                let p = nerves.plasticity();
                let memory = [p.memory.forgetting, p.memory.engraves, p.memory.shaken];
                (nerves.links().to_vec(), p.rate, p.trace, memory)
            })
        };
        let memory = [0.003, 0.4, 0.6];
        let [nose, pusher, holder] = genes.sketch.clone();
        assert_eq!(
            seen(BOTH, &mut rng),
            [
                (nose, 1.0, 0.1, memory),
                (pusher, 1.0, 0.1, memory),
                (holder, 2.0, 0.2, memory)
            ]
        );
        for (_, rate, _, memory) in seen(GENES, &mut rng) {
            assert_eq!((rate, memory), (0.0, [0.0; 3]));
        }
    }

    #[test]
    fn a_body_meets_both_grips_and_each_generation_new_lands() {
        let lineage = Lineage {
            world: World::Drawn,
            lives: 2,
            ..lineage(GENES)
        };
        let genes = Genes::ancestor(&lineage.phrase, &mut StdRng::seed_from_u64(6));
        let one = |seed| worth(&genes.live(&lineage, &shore(), seed, (1, 1_500), |_| {}));
        assert_ne!(one(8), one(9));
        let mean = lineage.worth(&genes, &shore(), 8);
        assert!((mean - (one(8) + one(9)) / 2.0).abs() < 1e-4);
        let same = Lineage {
            bodies: 1,
            parents: 1,
            mutates: 0.0,
            shift: 0.0,
            ..lineage
        };
        let mut worths = Vec::new();
        same.run(&shore(), 1, 4, |_, worth| worths.push(worth));
        assert!(worths[1..].iter().any(|worth| *worth != worths[0]));
    }

    #[test]
    fn four_lives_meet_the_four_worlds_and_the_third_change_is_apart() {
        let turned = |varies, reversed, seed| {
            let world = World::Varied { varies, reversed };
            let Upset::Changed(changed) = world.upset(seed) else {
                panic!("something may change");
            };
            let turned = match changed.pushes {
                Pushes::Turned(6) => true,
                Pushes::Turned(0) => false,
                other => panic!("{other:?}"),
            };
            (changed.grips, changed.scents, turned)
        };
        let changed = |reversed, seed| turned([true, false, true], reversed, seed);
        let met: Vec<_> = (8..12).map(|seed| changed([false; 3], seed)).collect();
        for (grips, turned) in [(false, false), (false, true), (true, false), (true, true)] {
            assert!(met.contains(&(grips, false, turned)));
        }
        assert!((8..12).all(|seed| changed([false, true, false], seed).1));
        // Grips, scents and pushes, in this order.
        let first = |seed| turned([true, true, false], [false; 3], seed);
        assert!((8..12).all(|seed| !first(seed).2));
        assert!((8..12).any(|seed| first(seed).0) && (8..12).any(|seed| first(seed).1));
        let never = [false; 3];
        assert_eq!(turned(never, [true, false, false], 9), (true, false, false));
        assert_eq!(turned(never, [false, false, true], 9), (false, false, true));
        for seed in [3, 4] {
            let Upset::Changed(changed) = World::Scrambled.upset(seed) else {
                panic!("pushes change");
            };
            assert!(!changed.grips && !changed.scents);
            assert_eq!(changed.pushes, Pushes::Scrambled(seed));
        }
        assert_eq!(World::Famine(2).upset(1), Upset::Famine(2));
    }

    #[test]
    fn the_strength_of_the_sketch_and_attention_reach_the_nerves() {
        let mut genes = Genes::ancestor(&lineage(BOTH).phrase, &mut StdRng::seed_from_u64(7));
        assert_eq!(genes.settings[7..], [1.0, 0.0, 0.0, 0.0]);
        genes.settings[7..].copy_from_slice(&[0.5, 0.2, 1.5, 0.4]);
        for (part, nerves) in genes
            .born(BOTH, &mut StdRng::seed_from_u64(1))
            .iter()
            .enumerate()
        {
            assert_eq!(nerves.links()[0][1][2], 0.5 * genes.sketch[part][0][1][2]);
            let p = nerves.plasticity();
            assert_eq!([p.alert, p.focus, p.memory.doubt], [0.2, 1.5, 0.4]);
        }
        let few = Lineage {
            settings: STRENGTH,
            shift: 0.1,
            ..lineage(BOTH)
        };
        let child = genes.child(&genes, &few, &mut StdRng::seed_from_u64(2));
        assert_ne!(child.settings[..STRENGTH], genes.settings[..STRENGTH]);
        assert_eq!(child.settings[STRENGTH..], genes.settings[STRENGTH..]);
    }

    #[test]
    fn children_have_two_parents() {
        let lineage = Lineage {
            mutates: 0.0,
            shift: 0.0,
            ..lineage(GENES)
        };
        let mut parents = Vec::new();
        let children = lineage.run(&shore(), 1, 1, |bodies, _| parents = bodies.to_vec());
        let mixed = children.iter().filter(|child| !parents.contains(child));
        assert!(mixed.count() > lineage.bodies / 2);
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

    #[test]
    fn a_lineage_goes_on_evolving_once_saved() {
        let lineage = Lineage {
            bodies: 6,
            parents: 3,
            steps: 300,
            ..lineage(BOTH)
        };
        let whole = lineage.run(&shore(), 5, 4, |_, _| {});
        let mut population = lineage.founded(5);
        for _ in 0..4 {
            population.reproduce(&shore());
            let saved = serde_json::to_string(&population).unwrap();
            let woken: Population = serde_json::from_str(&saved).unwrap();
            assert_eq!(woken, population);
            population = woken;
        }
        assert_eq!(population.generation, 4);
        assert_eq!(population.bodies, whole);
    }
}
