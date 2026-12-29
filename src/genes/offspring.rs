//! Bodies that reproduce as bodies: an egg, one cell, divides into a whole body.
//!
//! The egg is given the reserves of the four cells it becomes, for a cell alone hardly ever finds enough to divide.
//! Cells are stuck from birth, and only giving evolves. A division makes no perfect copy: cheats appear within a body.

use rand::prelude::*;

use crate::life::bodies::{Bodies, Genes, Member};

/// Cells of a body.
pub const CELLS: usize = 4;
/// Standard deviation of a mutation at each division. There are two between an egg and a cell of the body.
const MUTATION: f32 = 0.057;

pub type Body = [Genes; CELLS];

/// Whose life decides which bodies have offspring? One candidate cell is drawn in each body in any case.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Judged {
    /// That of the candidate.
    Cell,
    /// That of the whole body: the sum over its cells.
    Body,
    /// Nobody's: measures plain drift.
    Nobody,
}

/// Where do the cells of a new body come from?
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin {
    /// One egg: the candidate, drawn among the four cells.
    Egg,
    /// One egg: the cell of the body that lived best.
    BestCell,
    /// Each cell of the parent gives one: the body is copied without passing through a single cell.
    Cutting,
    /// As with cuttings, but the cells of all the new bodies are shuffled.
    Mixture,
}

#[derive(Debug, Clone, Copy)]
pub struct Offspring {
    pub bodies: Bodies,
    pub judged: Judged,
    pub origin: Origin,
    /// Among equal lengths of life, does the energy left decide, rather than chance?
    pub energy_counts: bool,
    /// Bodies of a generation: a quarter of them have four offspring each.
    pub population: usize,
    pub generations: usize,
}

impl Offspring {
    /// Evolves one lineage. `observe` gets each generation with its bodies and what became of their cells.
    /// Returns the last offspring.
    pub fn run(
        &self,
        seed: u64,
        mut population: Vec<Body>,
        mut observe: impl FnMut(usize, &[Body], &[[Member; CELLS]]),
    ) -> Vec<Body> {
        assert!(self.bodies.group == CELLS && population.len() == self.population);
        assert!((self.population * CELLS).is_multiple_of(self.bodies.size));
        assert!(self.population.is_multiple_of(4));
        let mut rng = StdRng::seed_from_u64(seed);
        for generation in 0..self.generations {
            let lived = self.live(&population, &mut rng);
            observe(generation, &population, &lived);
            let candidates: Vec<usize> = lived.iter().map(|_| rng.random_range(0..CELLS)).collect();
            let mut next: Vec<Body> = Vec::with_capacity(population.len());
            for parent in self.parents(&lived, &candidates, &mut rng) {
                let body = &population[parent];
                let egg = match self.origin {
                    Origin::BestCell => self.best_cell(&lived[parent], &mut rng),
                    _ => candidates[parent],
                };
                for _ in 0..4 {
                    next.push(match self.origin {
                        Origin::Egg | Origin::BestCell => divide(body[egg], &mut rng),
                        Origin::Cutting | Origin::Mixture => cut(body, &mut rng),
                    });
                }
            }
            if self.origin == Origin::Mixture {
                let mut cells: Vec<Genes> = next.into_iter().flatten().collect();
                cells.shuffle(&mut rng);
                next = cells
                    .chunks(CELLS)
                    .map(|cells| cells.try_into().expect("four"))
                    .collect();
            }
            // Offspring of one parent must not be each other's rivals more than others are.
            next.shuffle(&mut rng);
            population = next;
        }
        population
    }

    /// Length of a life, then the energy left if it counts.
    fn worth(&self, member: &Member) -> (u64, f32) {
        let counts = self.energy_counts;
        let energy = if counts { member.energy.max(0.0) } else { 0.0 };
        (member.age, energy)
    }

    /// The quarter of the bodies that have offspring.
    fn parents(
        &self,
        lived: &[[Member; CELLS]],
        candidates: &[usize],
        rng: &mut StdRng,
    ) -> Vec<usize> {
        let worth = |(cells, &candidate): (&[Member; CELLS], &usize)| match self.judged {
            Judged::Cell => self.worth(&cells[candidate]),
            Judged::Body => {
                let each = cells.iter().map(|cell| self.worth(cell));
                each.fold((0, 0.0), |sum, one| (sum.0 + one.0, sum.1 + one.1))
            }
            Judged::Nobody => (0, 0.0),
        };
        let worths: Vec<(u64, f32)> = lived.iter().zip(candidates).map(worth).collect();
        let mut order: Vec<usize> = (0..lived.len()).collect();
        // Shuffle first: equal lives are drawn at random.
        order.shuffle(rng);
        order.sort_by(|&a, &b| worths[b].partial_cmp(&worths[a]).expect("a number"));
        order.truncate(lived.len() / 4);
        order
    }

    fn best_cell(&self, lived: &[Member; CELLS], rng: &mut StdRng) -> usize {
        let mut cells: Vec<usize> = (0..CELLS).collect();
        cells.shuffle(rng);
        let better = |&a: &usize, &b: &usize| {
            let (a, b) = (self.worth(&lived[a]), self.worth(&lived[b]));
            a.partial_cmp(&b).expect("a number")
        };
        cells.into_iter().max_by(better).expect("a cell")
    }

    fn live(&self, population: &[Body], rng: &mut StdRng) -> Vec<[Member; CELLS]> {
        let mut lived = Vec::with_capacity(population.len());
        for world in population.chunks(self.bodies.size / CELLS) {
            let cells: Vec<Genes> = world.iter().flatten().copied().collect();
            let (members, _) = self
                .bodies
                .live_with(u64::from(rng.random::<u32>()), Some(&cells));
            let mut members = members.into_iter();
            for _ in world {
                lived.push(std::array::from_fn(|_| {
                    members.next().expect("a member per cell")
                }));
            }
        }
        lived
    }
}

/// An egg becomes two cells, then four: sisters share a mutation that cousins do not.
fn divide(egg: Genes, rng: &mut StdRng) -> Body {
    let halves = [copy(&egg, rng), copy(&egg, rng)];
    std::array::from_fn(|i| copy(&halves[i / 2], rng))
}

/// As many divisions as from an egg, but each cell keeps to its own line.
fn cut(body: &Body, rng: &mut StdRng) -> Body {
    body.map(|cell| copy(&copy(&cell, rng), rng))
}

fn copy(cell: &Genes, rng: &mut StdRng) -> Genes {
    // Sum of 12 uniform draws: approximately normal, mean 0, standard deviation 1.
    let normal: f32 = (0..12).map(|_| rng.random_range(-0.5..0.5f32)).sum();
    Genes {
        give: (cell.give + normal * MUTATION).clamp(0.0, 1.0),
        ..*cell
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::bodies::{Pasture, Tie, Trades};
    use crate::worlds::commons::sociable;

    /// On a hard land most die, at different ages; on the other one all live, and only energy differs.
    fn offspring(judged: Judged, origin: Origin, hard: bool) -> Offspring {
        Offspring {
            bodies: Bodies {
                size: 16,
                group: CELLS,
                tie: Tie::Bond,
                sharing: true,
                in_step: false,
                knowing: false,
                physiology: sociable(),
                limit: if hard { 4_000 } else { 500 },
                pasture: Pasture {
                    foods: if hard { 0 } else { 10 },
                    preys: if hard { 2 } else { 8 },
                    ..Pasture::default()
                },
                trades: Some(Trades {
                    gain: 1.0,
                    born: &[],
                    calling: None,
                    nerves: true,
                }),
            },
            judged,
            origin,
            energy_counts: true,
            population: 16,
            generations: 1,
        }
    }

    /// Each cell is told by its mix, which passes unchanged from cell to cell. Half of them give.
    fn bodies() -> Vec<Body> {
        let cell = |body: usize, i: usize| Genes {
            stick: 1.0,
            give: (i % 2) as f32,
            calling: 0.0,
            mix: [100.0 + (body * CELLS + i) as f32, 100.0, 100.0],
            keeps_well: false,
        };
        (0..16)
            .map(|body| std::array::from_fn(|i| cell(body, i)))
            .collect()
    }

    /// The cells each body comes from.
    fn origins(bodies: &[Body]) -> Vec<[usize; CELLS]> {
        bodies
            .iter()
            .map(|body| body.map(|cell| cell.mix[0] as usize - 100))
            .collect()
    }

    type Lived = Vec<[Member; CELLS]>;

    fn one_generation(offspring: Offspring, seed: u64) -> (Vec<[usize; CELLS]>, Lived) {
        let mut lived = Vec::new();
        let next = offspring.run(seed, bodies(), |_, _, now| lived = now.to_vec());
        (origins(&next), lived)
    }

    fn worth(cells: &[Member]) -> (u64, f32) {
        let energy: f32 = cells.iter().map(|m| m.energy.max(0.0)).sum();
        (cells.iter().map(|m| m.age).sum(), energy)
    }

    #[test]
    fn the_best_bodies_have_four_offspring_each_from_one_egg() {
        for (hard, seed) in [(true, 1), (true, 2), (true, 3), (false, 1), (false, 2)] {
            for origin in [Origin::Egg, Origin::BestCell] {
                let (next, lived) = one_generation(offspring(Judged::Body, origin, hard), seed);
                let mut worths: Vec<(u64, f32)> = lived.iter().map(|body| worth(body)).collect();
                let mut had = [0; 16];
                for body in &next {
                    assert_eq!(*body, [body[0]; CELLS], "one egg");
                    had[body[0] / CELLS] += 1;
                    if origin == Origin::BestCell {
                        let own = &lived[body[0] / CELLS];
                        let egg = worth(&own[body[0] % CELLS..][..1]);
                        assert!(
                            own.iter()
                                .all(|cell| worth(std::slice::from_ref(cell)) <= egg)
                        );
                    }
                }
                let least = (0..16).filter(|&i| had[i] > 0).map(|i| worths[i]);
                let least = least.min_by(|a, b| a.partial_cmp(b).unwrap()).unwrap();
                worths.sort_by(|a, b| b.partial_cmp(a).unwrap());
                assert_eq!(least, worths[3]);
                assert!(had.iter().all(|&count| count == 0 || count == 4), "{had:?}");
            }
        }
    }

    /// Bodies whose cells lived so long, all with that energy.
    fn lives(ages: &[[u64; CELLS]], energy: f32) -> Lived {
        let member = |age| Member {
            age,
            energy,
            ..Member::default()
        };
        ages.iter().map(|body| body.map(member)).collect()
    }

    #[test]
    fn a_body_is_worth_all_its_cells_and_a_candidate_only_itself() {
        // Each body is the best by the cell of its rank; the last but one is the best by the sum.
        let ages = [
            [90, 1, 1, 1],
            [1, 91, 1, 1],
            [1, 1, 92, 1],
            [1, 1, 1, 93],
            [30, 30, 30, 30],
            [5, 5, 5, 5],
            [6, 6, 6, 6],
            [7, 7, 7, 7],
        ];
        let lived = lives(&ages, 0.0);
        let candidates = [3, 1, 0, 3, 0, 0, 0, 0];
        for seed in 0..10 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut chosen = |judged| {
                let offspring = offspring(judged, Origin::Egg, true);
                offspring.parents(&lived, &candidates, &mut rng)
            };
            assert_eq!(chosen(Judged::Body), [4, 3]);
            assert_eq!(chosen(Judged::Cell), [3, 1]);
        }
    }

    #[test]
    fn equals_are_drawn_at_random_and_debts_do_not_count() {
        let lived = lives(&[[9; CELLS]; 16], 5.0);
        let body = offspring(Judged::Body, Origin::BestCell, true);
        let mut rng = StdRng::seed_from_u64(1);
        let (mut bodies, mut cells) = ([0; 16], [0; CELLS]);
        for _ in 0..400 {
            for parent in body.parents(&lived, &[0; 16], &mut rng) {
                bodies[parent] += 1;
            }
            cells[body.best_cell(&lived[0], &mut rng)] += 1;
        }
        assert!(
            bodies.iter().all(|count| (60..140).contains(count)),
            "{bodies:?}"
        );
        assert!(
            cells.iter().all(|count| (60..140).contains(count)),
            "{cells:?}"
        );
        let mut member = lived[0][0].clone();
        member.energy = -3.0;
        assert_eq!(body.worth(&member), (9, 0.0));
    }

    #[test]
    fn the_candidate_that_was_judged_is_the_egg_and_any_cell_may_be_it() {
        let mut places = [0; CELLS];
        for seed in 0..12 {
            let (next, lived) = one_generation(offspring(Judged::Cell, Origin::Egg, true), seed);
            // Those drawn first by `run`, from the same seed, after the four worlds.
            let mut rng = StdRng::seed_from_u64(seed);
            for _ in 0..4 {
                rng.random::<u32>();
            }
            let drawn: Vec<usize> = lived.iter().map(|_| rng.random_range(0..CELLS)).collect();
            let mut best: Vec<usize> = (0..16).collect();
            let own = |body: usize| worth(&lived[body][drawn[body]..][..1]);
            best.sort_by(|&a, &b| own(b).partial_cmp(&own(a)).unwrap());
            for body in &next {
                assert_eq!(body[0] % CELLS, drawn[body[0] / CELLS]);
                assert!(own(body[0] / CELLS) >= own(best[3]));
                places[body[0] % CELLS] += 1;
            }
        }
        // Places in a body are not equal, but none is left out.
        assert!(places.iter().all(|&count| count > 0), "{places:?}");
    }

    #[test]
    fn generations_follow_each_other_and_offspring_are_scattered() {
        let long = Offspring {
            generations: 3,
            ..offspring(Judged::Nobody, Origin::Egg, false)
        };
        let mut seen = Vec::new();
        let end = long.run(1, bodies(), |generation, now, _| {
            assert_eq!(generation, seen.len());
            seen.push(origins(now));
        });
        seen.push(origins(&end));
        let parents = |bodies: &[[usize; CELLS]]| {
            let mut all: Vec<usize> = bodies.iter().map(|body| body[0]).collect();
            all.sort();
            all.dedup();
            all.len()
        };
        assert_eq!(seen.len(), 4);
        assert_eq!([parents(&seen[0]), parents(&seen[1])], [16, 4]);
        assert!(parents(&seen[2]) <= 4 && parents(&seen[3]) <= parents(&seen[2]));
        // Four brothers in a row would live in one world.
        let whole = seen[1]
            .chunks(4)
            .filter(|world| parents(world) == 1)
            .count();
        assert!(whole < 2);
        assert!(
            end.iter()
                .flatten()
                .all(|cell| (0.0..=1.0).contains(&cell.give))
        );
    }

    #[test]
    fn cuttings_keep_the_four_lines_and_a_mixture_parts_them() {
        let (next, _) = one_generation(offspring(Judged::Body, Origin::Cutting, true), 1);
        for body in &next {
            let first = body[0] / CELLS * CELLS;
            assert_eq!(*body, std::array::from_fn(|i| first + i));
        }
        let (mixed, _) = one_generation(offspring(Judged::Body, Origin::Mixture, true), 1);
        let sorted = |bodies: &[[usize; CELLS]]| {
            let mut cells: Vec<usize> = bodies.iter().flatten().copied().collect();
            cells.sort();
            cells
        };
        assert_eq!(sorted(&mixed), sorted(&next), "the same cells");
        let whole =
            |body: &&[usize; CELLS]| body.iter().all(|cell| cell / CELLS == body[0] / CELLS);
        assert!(mixed.iter().filter(whole).count() < 4);
    }

    #[test]
    fn a_line_mutates_as_much_with_an_egg_and_sisters_are_closer_than_cousins() {
        let egg = Genes {
            give: 0.5,
            ..bodies()[0][0]
        };
        let mut rng = StdRng::seed_from_u64(1);
        let bodies: Vec<Body> = (0..4_000).map(|_| divide(egg, &mut rng)).collect();
        let deviation = |far: &dyn Fn(&Body) -> f32| {
            (bodies.iter().map(|body| far(body).powi(2)).sum::<f32>() / 4_000.0).sqrt()
        };
        // Two divisions make the 0.08 of experiment 15.
        assert!((deviation(&|body| body[0].give - 0.5) - 0.08).abs() < 0.004);
        let cuttings: Vec<Body> = (0..4_000).map(|_| cut(&[egg; CELLS], &mut rng)).collect();
        let far = cuttings
            .iter()
            .map(|body| (body[3].give - 0.5).powi(2))
            .sum::<f32>();
        assert!(((far / 4_000.0).sqrt() - 0.08).abs() < 0.004);
        let sisters = deviation(&|body| body[0].give - body[1].give);
        let cousins = deviation(&|body| body[0].give - body[2].give);
        assert!((sisters - 0.08).abs() < 0.005 && (cousins - 0.114).abs() < 0.007);
    }

    #[test]
    fn nobody_judged_ignores_lives_and_energy_counts_only_if_asked() {
        let (hard, _) = one_generation(offspring(Judged::Nobody, Origin::Egg, true), 1);
        let (easy, _) = one_generation(offspring(Judged::Nobody, Origin::Egg, false), 1);
        assert_eq!(hard, easy);
        // Everybody lives to the end of the easy land.
        let length = Offspring {
            energy_counts: false,
            ..offspring(Judged::Body, Origin::Egg, false)
        };
        let (next, lived) = one_generation(length, 1);
        assert!(lived.iter().flatten().all(|m| m.age == 500));
        assert_eq!(next, easy);
    }
}
