//! Evolution of bodies: each cell inherits how it sticks and gives, and reproduces if it lives long.
//!
//! What a body is made of is the only thing that changes: cells born of one parent, or of many.
//! Nobody is rewarded for its body: a cell is chosen for its own life.

use rand::prelude::*;

use crate::bodies::{Bodies, Genes, Member};

/// Standard deviation of a mutation: genes go from 0 to 1.
const MUTATION: f32 = 0.08;

/// Who lives with whom?
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mates {
    /// The children of one parent.
    Kin,
    /// Children of any parents.
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Choice {
    /// The quarter that lives longest and, with equal lives, ends with the most energy.
    OwnLife,
    /// A random quarter: measures plain drift.
    Random,
}

#[derive(Debug, Clone, Copy)]
pub struct Heredity {
    pub bodies: Bodies,
    pub mates: Mates,
    pub choice: Choice,
    /// Cells of a generation: as many as fill whole worlds.
    pub population: usize,
    /// Lives of each cell, with the same mates.
    pub lives: usize,
    pub generations: usize,
    /// Do sticking and giving mutate?
    pub mutates: bool,
}

impl Heredity {
    /// Evolves one lineage. `observe` gets each generation with its cells and their lives, `lives` in a row for each.
    /// Returns the last children.
    pub fn run(
        &self,
        seed: u64,
        mut population: Vec<Genes>,
        mut observe: impl FnMut(usize, &[Genes], &[Member]),
    ) -> Vec<Genes> {
        assert!(self.bodies.group == 4 && population.len() == self.population);
        assert!(self.population.is_multiple_of(self.bodies.size));
        let mut rng = StdRng::seed_from_u64(seed);
        for generation in 0..self.generations {
            let members = self.live(&population, &mut rng);
            observe(generation, &population, &members);
            let lives = || members.chunks(self.lives);
            let ages: Vec<u64> = lives().map(|own| own.iter().map(|m| m.age).sum()).collect();
            let energies: Vec<f32> = lives()
                .map(|own| own.iter().map(|m| m.energy.max(0.0)).sum())
                .collect();
            let mut order: Vec<usize> = (0..population.len()).collect();
            // Shuffle first: with equal lives, no rank is favoured.
            order.shuffle(&mut rng);
            if self.choice == Choice::OwnLife {
                order.sort_by(|&a, &b| {
                    let ages = ages[b].cmp(&ages[a]);
                    ages.then(energies[b].total_cmp(&energies[a]))
                });
            }
            let parents = &order[..population.len() / 4];
            // The four children of a parent follow each other: a body of kin.
            let mut children: Vec<Genes> = Vec::with_capacity(population.len());
            for &parent in parents {
                children.extend((0..4).map(|_| self.child(&population[parent], &mut rng)));
            }
            if self.mates == Mates::Mixed {
                children.shuffle(&mut rng);
            }
            population = children;
        }
        population
    }

    /// The lives of each cell, one after the other. Neighbours in the population are mates.
    fn live(&self, population: &[Genes], rng: &mut StdRng) -> Vec<Member> {
        let mut members = vec![Member::default(); population.len() * self.lives];
        for life in 0..self.lives {
            for (rank, world) in population.chunks(self.bodies.size).enumerate() {
                let seed = u64::from(rng.random::<u32>());
                let (lived, _) = self.bodies.live_with(seed, Some(world));
                for (place, member) in lived.into_iter().enumerate() {
                    let cell = rank * self.bodies.size + place;
                    members[cell * self.lives + life] = member;
                }
            }
        }
        members
    }

    fn child(&self, parent: &Genes, rng: &mut StdRng) -> Genes {
        let mut child = *parent;
        if self.mutates {
            for gene in [&mut child.stick, &mut child.give] {
                // Sum of 12 uniform draws: approximately normal, mean 0, standard deviation 1.
                let normal: f32 = (0..12).map(|_| rng.random_range(-0.5..0.5f32)).sum();
                *gene = (*gene + normal * MUTATION).clamp(0.0, 1.0);
            }
        }
        child
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bodies::{Pasture, Tie, Trades};
    use crate::commons::sociable;

    const GENES: Genes = Genes {
        stick: 0.5,
        give: 0.5,
        calling: 0.0,
        mix: [1.0, 1.0, 1.0],
    };

    fn heredity(mates: Mates, choice: Choice) -> Heredity {
        Heredity {
            bodies: Bodies {
                size: 16,
                group: 4,
                tie: Tie::Bond,
                sharing: true,
                in_step: false,
                knowing: false,
                physiology: sociable(),
                limit: 1_500,
                pasture: Pasture::default(),
                trades: Some(Trades {
                    gain: 1.0,
                    born: &[],
                    calling: None,
                    nerves: true,
                }),
            },
            mates,
            choice,
            population: 32,
            lives: 2,
            generations: 1,
            mutates: false,
        }
    }

    /// Each cell is told by its mix, which it hands down.
    fn cells() -> Vec<Genes> {
        let mix = |i: u8| [10.0 + f32::from(i), 10.0, 10.0];
        (0..32)
            .map(|i| Genes {
                mix: mix(i),
                ..GENES
            })
            .collect()
    }

    fn parents(children: &[Genes]) -> Vec<usize> {
        children
            .iter()
            .map(|child| child.mix[0] as usize - 10)
            .collect()
    }

    #[test]
    fn the_quarter_that_lives_best_has_four_children_each() {
        let mut lived = Vec::new();
        let kin = heredity(Mates::Kin, Choice::OwnLife);
        let children = kin.run(1, cells(), |_, _, members| lived = members.to_vec());
        let worth = |i: usize| {
            let own = &lived[2 * i..2 * i + 2];
            let energy: f32 = own.iter().map(|m| m.energy.max(0.0)).sum();
            (own.iter().map(|m| m.age).sum::<u64>(), energy)
        };
        let mut best: Vec<usize> = (0..32).collect();
        best.sort_by(|&a, &b| worth(b).partial_cmp(&worth(a)).unwrap());
        let parents = parents(&children);
        for (body, parent) in parents.chunks(4).zip(&best) {
            assert_eq!(body, [*parent; 4]);
        }
        assert_eq!(kin.run(1, cells(), |_, _, _| ()), children);
    }

    #[test]
    fn mixing_changes_the_mates_only() {
        let run = |mates| parents(&heredity(mates, Choice::OwnLife).run(1, cells(), |_, _, _| ()));
        let (mut kin, mut mixed) = (run(Mates::Kin), run(Mates::Mixed));
        let united = |cells: &[usize]| {
            cells
                .chunks(4)
                .filter(|b| b.iter().all(|c| *c == b[0]))
                .count()
        };
        assert_eq!((united(&kin), united(&mixed)), (8, 0));
        kin.sort();
        mixed.sort();
        assert_eq!(kin, mixed);
    }

    #[test]
    fn mutations_stay_in_range_and_chance_ignores_lives() {
        let chance = |bodies| Heredity {
            bodies,
            mutates: true,
            generations: 30,
            ..heredity(Mates::Kin, Choice::Random)
        };
        let short = Bodies {
            limit: 5,
            ..heredity(Mates::Kin, Choice::Random).bodies
        };
        let shorter = Bodies { limit: 2, ..short };
        let children = chance(short).run(1, cells(), |_, _, _| ());
        assert_eq!(children, chance(shorter).run(1, cells(), |_, _, _| ()));
        assert!(
            children
                .iter()
                .all(|c| (0.0..=1.0).contains(&c.stick) && (0.0..=1.0).contains(&c.give))
        );
        assert!(children.iter().any(|c| c.stick != 0.5) && children.iter().any(|c| c.give != 0.5));
    }
}
