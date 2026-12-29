//! Evolution: amibes are born, live, and those that live long reproduce.
//!
//! Genes set how an amibe learns and reacts, never the energy rules: otherwise
//! evolution would simply make life free.

use std::cmp::Reverse;

use rand::prelude::*;

use crate::lab::{Trial, free_living, live_all};
use crate::life::body::Physiology;
use crate::worlds::world::Scents;

pub const GENES: usize = 7;

/// Name, minimum and maximum of each gene.
pub const RANGES: [(&str, f32, f32); GENES] = [
    ("learning", 0.0, 1.0),
    ("drive", -3.0, 3.0),
    ("scent memory", 0.0, 0.95),
    ("habituation", 0.0, 1.0),
    ("message reach", 0.3, 1.0),
    ("links", 0.0, 10.0),
    ("surprise", 0.0, 1.0),
];

/// Standard deviation of a mutation, as a share of the gene's range.
const MUTATION: f32 = 0.08;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Genome(pub [f32; GENES]);

impl Genome {
    pub fn from_physiology(p: &Physiology) -> Self {
        Self([
            p.association_rate,
            p.drive,
            p.scent_retention,
            p.habituation_rate,
            p.attenuation,
            p.max_learned_links as f32,
            p.surprise,
        ])
    }

    /// The ancestor: it does not learn, and what it expects from a scent does not move it.
    pub fn ancestor() -> Self {
        Self::from_physiology(&Physiology {
            association_rate: 0.0,
            drive: 0.0,
            ..free_living()
        })
    }

    pub fn physiology(&self) -> Physiology {
        let [learning, drive, scent, habituation, reach, links, surprise] = self.0;
        Physiology {
            association_rate: learning,
            drive,
            scent_retention: scent,
            habituation_rate: habituation,
            attenuation: reach,
            max_learned_links: links.round() as usize,
            surprise,
            ..free_living()
        }
    }

    /// A copy whose first `genes` genes have mutated.
    pub fn mutated(&self, genes: usize, rng: &mut StdRng) -> Self {
        let mut child = *self;
        for (gene, (_, min, max)) in child.0.iter_mut().zip(RANGES).take(genes) {
            // Sum of 12 uniform draws: approximately normal, mean 0, standard deviation 1.
            let normal: f32 = (0..12).map(|_| rng.random_range(-0.5..0.5f32)).sum();
            *gene = (*gene + normal * MUTATION * (max - min)).clamp(min, max);
        }
        child
    }

    pub fn mean(population: &[Self]) -> Self {
        let mean = |gene: usize| {
            population.iter().map(|g| g.0[gene]).sum::<f32>() / population.len() as f32
        };
        Self(std::array::from_fn(mean))
    }
}

/// Who reproduces?
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Selection {
    /// The quarter that lives longest.
    Survival,
    /// The same, and with equal ages the best balance of food minus poison.
    SurvivalThenFood,
    /// A random quarter: measures plain drift.
    Random,
}

#[derive(Debug, Clone, Copy)]
pub struct Evolution {
    pub ancestor: Genome,
    /// Only the first genes mutate, in the order of [`RANGES`].
    pub genes: usize,
    pub population: usize,
    pub generations: usize,
    /// Worlds each amibe lives in; the same for a whole generation, new for the next one.
    pub worlds: u64,
    pub limit: u64,
    pub scents: Scents,
    pub selection: Selection,
}

impl Evolution {
    /// Evolves one lineage. `observe` gets each generation, its mean age and its mean genome.
    /// Returns the final population.
    pub fn run(&self, seed: u64, mut observe: impl FnMut(usize, f64, Genome)) -> Vec<Genome> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut population = vec![self.ancestor; self.population];
        for generation in 0..self.generations {
            let worlds: Vec<u64> = (0..self.worlds).map(|_| rng.random()).collect();
            let jobs: Vec<_> = population
                .iter()
                .flat_map(|genome| {
                    let trial = Trial {
                        scents: self.scents,
                        physiology: genome.physiology(),
                        innate_knowledge: false,
                        limit: self.limit,
                        check_every: 1,
                    };
                    worlds.iter().map(move |&world| (world, trial))
                })
                .collect();
            let lives = live_all(&jobs);
            let families = || lives.chunks(worlds.len());
            let ages: Vec<u64> = families()
                .map(|lives| lives.iter().map(|life| life.age).sum())
                .collect();
            let mean = ages.iter().sum::<u64>() as f64 / jobs.len() as f64;
            observe(generation, mean, Genome::mean(&population));

            let mut order: Vec<usize> = (0..population.len()).collect();
            // Shuffle first: with equal ages, no rank is favoured.
            order.shuffle(&mut rng);
            match self.selection {
                Selection::Random => {}
                Selection::Survival => order.sort_by_key(|&i| Reverse(ages[i])),
                Selection::SurvivalThenFood => {
                    let balance: Vec<i64> = families()
                        .map(|lives| {
                            let items = lives.iter().flat_map(|life| &life.eaten);
                            items.map(|&food| if food { 1 } else { -1 }).sum()
                        })
                        .collect();
                    order.sort_by_key(|&i| Reverse((ages[i], balance[i])));
                }
            }
            let parents = &order[..population.len().div_ceil(4)];
            population = (0..population.len())
                .map(|i| population[parents[i % parents.len()]].mutated(self.genes, &mut rng))
                .collect();
        }
        population
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genes_stay_in_range_and_round_trip() {
        let hand = Genome::from_physiology(&free_living());
        assert_eq!(Genome::from_physiology(&hand.physiology()), hand);
        let mut rng = StdRng::seed_from_u64(1);
        let mut genome = Genome::ancestor();
        for _ in 0..1000 {
            genome = genome.mutated(GENES, &mut rng);
            for (gene, (name, min, max)) in genome.0.iter().zip(RANGES) {
                assert!((min..=max).contains(gene), "{name} = {gene}");
            }
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_lineage() {
        let evolution = Evolution {
            ancestor: Genome::ancestor(),
            genes: GENES,
            population: 4,
            generations: 2,
            worlds: 1,
            limit: 100,
            scents: Scents::Informative,
            selection: Selection::Survival,
        };
        assert_eq!(
            evolution.run(3, |_, _, _| ()),
            evolution.run(3, |_, _, _| ())
        );
    }
}
