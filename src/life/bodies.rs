//! Bodies: amibes that can stick to each other, in a world with prey too big for one.
//!
//! Each amibe keeps its own engine and pulls its own way. A bond only holds two of them side by side: how
//! the body moves results from what all its cells do. Amibes take up room and cannot cross each other.

use std::f32::consts::TAU;

use rand::prelude::*;

use crate::base::engine::{Engine, Lesson, MAX_SCENTS, SIZE, Sense, What};
use crate::life::body::Physiology;

/// Scents of small food and of prey.
const FOOD: usize = 0;
const PREY: usize = 1;

const RADIUS: f32 = 3.0;
const REACH: f32 = 4.0;
/// Two amibes closer than this touch, and stick if they can.
const TOUCH: f32 = 2.0 * RADIUS + 0.5;
const SPEED: f32 = 1.0;
const STEERING: f32 = 0.1;
const WANDER: f32 = 0.3;
const FAINTEST: f32 = 0.05;
/// Passes to settle bonds and collisions at each step.
const SETTLING: usize = 8;

/// What holds a group together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tie {
    Nothing,
    /// An innate wish to stay together, without any bond.
    Herd(Herd),
    /// Members stick for good when they touch.
    Bond,
}

/// Strengths are against 1 for an amibe's own momentum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Herd {
    /// Pull towards the middle of the others, when it is further than `near`.
    pub pull: f32,
    pub near: f32,
    /// Wish to go the way the others go.
    pub follow: f32,
    /// Distance at which it sees the others.
    pub sight: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Bodies {
    /// Amibes in the world, a multiple of `group`.
    pub size: usize,
    /// Consecutive amibes born side by side. Ties and sharing are only between them.
    pub group: usize,
    pub tie: Tie,
    /// Do members even out their energy? With bonds, only within what is stuck together.
    pub sharing: bool,
    /// Do all the members stuck together pull the same way, that of their sum? An ideal, not a local rule.
    pub in_step: bool,
    /// Are they born knowing that both scents announce food?
    pub knowing: bool,
    pub physiology: Physiology,
    pub limit: u64,
    pub pasture: Pasture,
    /// Without trades, all amibes do everything alike.
    pub trades: Option<Trades>,
}

/// What an amibe devotes itself to: sensing, moving and digesting, in shares that add up to 1.
pub type Shares = [f32; 3];
pub const SENSING: usize = 0;
pub const MOVING: usize = 1;
pub const DIGESTING: usize = 2;
const GENERALIST: Shares = [1.0 / 3.0; 3];

/// How amibes divide labour, and what crosses from one member of a group to another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trades {
    /// A share gives the capacity `(3 * share)^gain`: 1 for a generalist. Above 1, devoting oneself pays.
    pub gain: f32,
    /// Shares at birth, by rank in the group. Generalists if empty.
    pub born: &'static [Shares],
    pub calling: Option<Calling>,
    /// Do pushes and the news of meals cross? With `sharing`, meals are digested together too.
    pub nerves: bool,
}

/// A local rule by which an amibe changes its shares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Calling {
    pub rate: f32,
    /// Taste for what it already does.
    pub habit: f32,
    /// Distaste for what others do.
    pub brake: f32,
    /// Does the brake spread to the whole circle, or only to those it is stuck to?
    pub spreads: bool,
    /// Taste for digesting when hungry, and distaste when well fed.
    pub hunger: f32,
    /// Taste for digesting, hungry or not.
    pub leaning: f32,
}

/// What an amibe inherits, from 0 to 1, but for `mix` which only counts by its proportions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Genes {
    /// Two that touch stick at each step with the product of their genes as probability.
    pub stick: f32,
    /// Part of its meals it lets its body digest, and of its surplus of energy it lets go. Taking is free.
    pub give: f32,
    /// How much it follows its calling, against the full rate.
    pub calling: f32,
    /// Weight of each share at birth.
    pub mix: Shares,
    /// A control: what it keeps of a meal, it digests at least as well as a generalist, whatever its trade.
    pub keeps_well: bool,
}

/// What does not depend on the amibes.
#[derive(Debug, Clone, Copy)]
pub struct Pasture {
    pub side: f32,
    /// Places for small food. Each empties and fills again elsewhere every `lasts` steps.
    pub foods: usize,
    pub preys: usize,
    pub lasts: u64,
    /// Amibes that must touch a prey during the same step to catch it.
    pub hunters: usize,
    /// Distance at which an amibe touches a prey.
    pub prey_reach: f32,
    /// Meals in a prey, shared out among those that touch it when it is caught.
    pub meals: usize,
    /// Steps of plenty, then of famine, when nothing grows.
    pub plenty: u64,
    pub famine: u64,
    pub food_range: f32,
    pub prey_range: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Member {
    pub age: u64,
    pub died: bool,
    /// Small food eaten.
    pub foods: u32,
    /// Meals had from prey.
    pub meals: u32,
    /// Ground covered, in total, and by stretches of 50 steps in a straight line.
    pub walked: f32,
    pub crossed: f32,
    /// Steps spent stuck to at least another.
    pub bonded: u64,
    /// Sum over steps of the distance to the nearest member of its group, and steps when there was one.
    pub apart: f32,
    pub accompanied: u64,
    /// Energy received from the others.
    pub received: f32,
    /// Energy drawn from meals that others touched.
    pub fed: f32,
    /// Energy others drew from meals it touched.
    pub treated: f32,
    /// Energy it let go.
    pub given: f32,
    /// Energy left at the end.
    pub energy: f32,
    /// What it devoted itself to when it died, or at the end.
    pub shares: Shares,
    /// Sum of its shares over the steps it lived.
    pub devoted: Shares,
}

/// What can be seen of a world at the end of a step.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub step: u64,
    pub plenty: bool,
    pub foods: Vec<(f32, f32)>,
    pub preys: Vec<(f32, f32)>,
    /// The living, and `None` for the dead.
    pub amibes: Vec<Option<Look>>,
}

/// What can be seen of an amibe. Arrays go around its ring of compounds.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub at: (f32, f32),
    pub heading: f32,
    pub energy: [f32; SIZE],
    pub active: [bool; SIZE],
    /// How strongly it smells food and prey, together.
    pub smells: [f32; SIZE],
    /// Its own pushes, and those it follows: with nerves, the sum of its body's.
    pub pushes: [f32; SIZE],
    pub follows: [f32; SIZE],
    /// What it expects from the scents of food and of prey, on average.
    pub expects: [f32; 2],
    pub shares: Shares,
    pub stuck_to: Vec<usize>,
    pub foods: u32,
    pub meals: u32,
    /// Energy that came from others, evened out or drawn from their meals.
    pub received: f32,
}

struct Cell {
    engine: Engine,
    rng: StdRng,
    at: (f32, f32),
    heading: f32,
    bonds: Vec<usize>,
    /// Displacement since the last stretch of 50 steps.
    stretch: (f32, f32),
    shares: Shares,
    genes: Option<Genes>,
    member: Member,
}

struct Item {
    at: (f32, f32),
    here: bool,
}

/// Prey that three must catch together, and seasons as long as each other.
impl Default for Pasture {
    fn default() -> Pasture {
        Pasture {
            side: 160.0,
            foods: 10,
            preys: 8,
            lasts: 200,
            hunters: 3,
            prey_reach: 10.0,
            meals: 12,
            plenty: 1_000,
            famine: 1_000,
            food_range: 5.0,
            prey_range: 15.0,
        }
    }
}

impl Pasture {
    fn toward(&self, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
        let side = self.side;
        let wrap = |d: f32| (d + side / 2.0).rem_euclid(side) - side / 2.0;
        (wrap(b.0 - a.0), wrap(b.1 - a.1))
    }

    fn wrap(&self, at: (f32, f32)) -> (f32, f32) {
        (at.0.rem_euclid(self.side), at.1.rem_euclid(self.side))
    }

    fn is_plenty(&self, step: u64) -> bool {
        step % (self.plenty + self.famine) < self.plenty
    }

    /// Empties and fills the places whose turn it is. Draws the same numbers whatever the amibes did.
    fn grow(&self, items: &mut [Item], step: u64, rng: &mut StdRng) {
        let count = items.len() as u64;
        for (i, item) in items.iter_mut().enumerate() {
            let shift = i as u64 * self.lasts / count;
            if step == 0 || (step + shift).is_multiple_of(self.lasts) {
                item.at = (
                    rng.random_range(0.0..self.side),
                    rng.random_range(0.0..self.side),
                );
                item.here = self.is_plenty(step);
            }
        }
    }
}

fn angle(place: usize) -> f32 {
    TAU * place as f32 / SIZE as f32
}

impl Bodies {
    /// What became of each amibe, and the number of prey caught.
    pub fn live(&self, seed: u64) -> (Vec<Member>, u32) {
        self.live_with(seed, None)
    }

    /// The same life, shown step by step.
    pub fn watch(&self, seed: u64, mut show: impl FnMut(Scene)) -> (Vec<Member>, u32) {
        self.run(seed, None, |step, cells, foods, preys| {
            let here = |items: &[Item]| {
                let here = items.iter().filter(|item| item.here);
                here.map(|item| item.at).collect()
            };
            let nerves = self.nerves(cells);
            let look = |(cell, follows): (&Cell, &[f32; SIZE])| {
                let (food, prey) = (cell.engine.smelled(FOOD), cell.engine.smelled(PREY));
                (!cell.member.died).then(|| Look {
                    at: cell.at,
                    heading: cell.heading,
                    energy: cell.engine.energy,
                    active: std::array::from_fn(|i| cell.engine.is_active(i)),
                    smells: std::array::from_fn(|i| food[i].max(prey[i])),
                    pushes: cell.engine.pushes,
                    follows: *follows,
                    expects: [FOOD, PREY]
                        .map(|scent| cell.engine.meaning(scent).iter().sum::<f32>() / SIZE as f32),
                    shares: cell.shares,
                    stuck_to: cell.bonds.clone(),
                    foods: cell.member.foods,
                    meals: cell.member.meals,
                    received: cell.member.received + cell.member.fed,
                })
            };
            show(Scene {
                step,
                plenty: self.pasture.is_plenty(step),
                foods: here(foods),
                preys: here(preys),
                amibes: cells.iter().zip(&nerves).map(look).collect(),
            });
        })
    }

    /// Lives with these genes, one set per amibe. They then decide on sticking and sharing within groups,
    /// so it takes `Tie::Bond` and `sharing`, which are what genes at 1 give.
    pub fn live_with(&self, seed: u64, genes: Option<&[Genes]>) -> (Vec<Member>, u32) {
        self.run(seed, genes, |_, _, _, _| ())
    }

    fn run(
        &self,
        seed: u64,
        genes: Option<&[Genes]>,
        mut observe: impl FnMut(u64, &[Cell], &[Item], &[Item]),
    ) -> (Vec<Member>, u32) {
        assert!(self.group > 0 && self.size.is_multiple_of(self.group));
        let land = &self.pasture;
        let mut rng = StdRng::seed_from_u64(seed * 10_000);
        let place = |_| Item {
            at: (0.0, 0.0),
            here: false,
        };
        let mut foods: Vec<Item> = (0..land.foods).map(place).collect();
        let mut preys: Vec<Item> = (0..land.preys).map(place).collect();
        land.grow(&mut foods, 0, &mut rng);
        land.grow(&mut preys, 0, &mut rng);
        let mut cells = self.births(seed);
        if let Some(genes) = genes {
            assert!(genes.len() == self.size && self.tie == Tie::Bond && self.sharing);
            for (cell, genes) in cells.iter_mut().zip(genes) {
                // On top of the small differences of birth: without them, nobody would find a trade first.
                let shares: Shares = std::array::from_fn(|i| cell.shares[i] * genes.mix[i]);
                let sum: f32 = shares.iter().sum();
                cell.shares = shares.map(|share| share / sum);
                cell.genes = Some(*genes);
            }
        }
        if self.tie == Tie::Bond {
            self.stick(&mut cells);
        }
        let mut caught = 0;
        let mut senses = vec![Vec::new(); self.size];

        for step in 1..=self.limit {
            land.grow(&mut foods, step, &mut rng);
            land.grow(&mut preys, step, &mut rng);
            self.walk(&mut cells);
            for (cell, senses) in cells.iter().zip(&mut senses) {
                senses.clear();
                if !cell.member.died {
                    self.smell(cell, &foods, &preys, senses);
                }
            }
            self.eat(&mut cells, &mut foods, step, &mut senses);
            caught += self.hunt(&mut cells, &mut preys, &mut senses);
            if self.trades.is_some() {
                self.digest(&mut cells, &mut senses);
            }
            for (cell, senses) in cells.iter_mut().zip(&senses) {
                if !cell.member.died {
                    cell.engine.step(senses);
                }
            }
            if self.sharing {
                self.share(&mut cells);
            }
            self.follow_callings(&mut cells);
            self.count(&mut cells, step);
            observe(step, &cells, &foods, &preys);
            if cells.iter().all(|cell| cell.member.died) {
                break;
            }
        }
        (cells.into_iter().map(|cell| cell.member).collect(), caught)
    }

    fn births(&self, seed: u64) -> Vec<Cell> {
        let land = &self.pasture;
        let mut middle = (0.0, 0.0);
        (0..self.size)
            .map(|i| {
                let mut rng = StdRng::seed_from_u64(seed * 10_000 + 1 + i as u64);
                if i.is_multiple_of(self.group) {
                    middle = (
                        rng.random_range(0.0..land.side),
                        rng.random_range(0.0..land.side),
                    );
                }
                // Side by side, in rows, as if born from one another.
                let row = (self.group as f32).sqrt().ceil() as usize;
                let rank = i % self.group;
                let away = |count: usize| 2.0 * RADIUS * count as f32;
                let at = land.wrap((middle.0 + away(rank % row), middle.1 + away(rank / row)));
                let mut engine = Engine::new(self.physiology, 2);
                if self.knowing {
                    engine.teach(FOOD, self.physiology.food_gain);
                    engine.teach(PREY, self.physiology.food_gain);
                }
                Cell {
                    engine,
                    at,
                    heading: rng.random_range(0.0..TAU),
                    rng,
                    bonds: Vec::new(),
                    stretch: (0.0, 0.0),
                    shares: self.shares_at_birth(seed, i),
                    genes: None,
                    member: Member::default(),
                }
            })
            .collect()
    }

    /// The living members of the group of `i`, itself aside.
    fn others<'a>(&self, cells: &'a [Cell], i: usize) -> impl Iterator<Item = &'a Cell> + use<'a> {
        let first = i / self.group * self.group;
        let group = cells.iter().enumerate().skip(first).take(self.group);
        group
            .filter(move |(j, cell)| *j != i && !cell.member.died)
            .map(|(_, cell)| cell)
    }

    /// Where each amibe pulls, then where bonds and collisions let it go, and whom it sticks to there.
    fn walk(&self, cells: &mut [Cell]) {
        let land = &self.pasture;
        let nerves = self.nerves(cells);
        let mut pulls = Vec::with_capacity(cells.len());
        for i in 0..cells.len() {
            let mut pull = (0.0, 0.0);
            if let Tie::Herd(herd) = self.tie {
                let (mut middle, mut way, mut count) = ((0.0, 0.0), (0.0, 0.0), 0.0);
                for other in self.others(cells, i) {
                    let (x, y) = land.toward(cells[i].at, other.at);
                    if x.hypot(y) > herd.sight {
                        continue;
                    }
                    let (sin, cos) = other.heading.sin_cos();
                    middle = (middle.0 + x, middle.1 + y);
                    way = (way.0 + cos, way.1 + sin);
                    count += 1.0;
                }
                let far = middle.0.hypot(middle.1);
                if count > 0.0 {
                    pull = (herd.follow * way.0 / count, herd.follow * way.1 / count);
                    if far > herd.near * count {
                        pull.0 += herd.pull * middle.0 / far;
                        pull.1 += herd.pull * middle.1 / far;
                    }
                }
            }
            let cell = &mut cells[i];
            let wander = cell.rng.random_range(-WANDER..WANDER);
            let (sin, cos) = (cell.heading + wander).sin_cos();
            pull = (pull.0 + cos, pull.1 + sin);
            for (place, force) in nerves[i].iter().enumerate() {
                let (sin, cos) = angle(place).sin_cos();
                pull.0 += STEERING * force * cos;
                pull.1 += STEERING * force * sin;
            }
            pulls.push(pull);
        }
        if self.in_step {
            for body in bodies(cells) {
                let sum = body.iter().fold((0.0, 0.0), |sum, &i| {
                    (sum.0 + pulls[i].0, sum.1 + pulls[i].1)
                });
                for i in body {
                    pulls[i] = sum;
                }
            }
        }
        // Positions are followed without wrapping, so that displacements stay simple.
        let mut moved = vec![(0.0f32, 0.0f32); cells.len()];
        let alive: Vec<usize> = (0..cells.len())
            .filter(|&i| !cells[i].member.died)
            .collect();
        for &i in &alive {
            let (sin, cos) = pulls[i].1.atan2(pulls[i].0).sin_cos();
            let speed = SPEED * self.capacity(&cells[i], MOVING);
            moved[i] = (speed * cos, speed * sin);
        }
        if self.trades.is_some() && self.tie == Tie::Bond {
            // Those who do not move are carried: a body goes at the mean of what its members do.
            for body in bodies(cells) {
                let count = body.len() as f32;
                let mean = body.iter().fold((0.0, 0.0), |mean, &i| {
                    (mean.0 + moved[i].0 / count, mean.1 + moved[i].1 / count)
                });
                for i in body {
                    moved[i] = mean;
                }
            }
        }
        for _ in 0..SETTLING {
            for (rank, &i) in alive.iter().enumerate() {
                for &j in &alive[rank + 1..] {
                    let (x, y) = land.toward(cells[i].at, cells[j].at);
                    let (x, y) = (x + moved[j].0 - moved[i].0, y + moved[j].1 - moved[i].1);
                    let far = x.hypot(y);
                    let rest = 2.0 * RADIUS;
                    if far > 0.0 && (far < rest || cells[i].bonds.contains(&j)) {
                        let half = 0.5 * (far - rest) / far;
                        moved[i] = (moved[i].0 + half * x, moved[i].1 + half * y);
                        moved[j] = (moved[j].0 - half * x, moved[j].1 - half * y);
                    }
                }
            }
        }
        for i in alive {
            let (x, y) = moved[i];
            let cell = &mut cells[i];
            // It goes on the way it really went: this is what lets a body find a common direction.
            if x.hypot(y) > 1e-3 {
                cell.heading = y.atan2(x);
            }
            cell.at = land.wrap((cell.at.0 + x, cell.at.1 + y));
            cell.stretch = (cell.stretch.0 + x, cell.stretch.1 + y);
            cell.member.walked += x.hypot(y);
        }
        if self.tie == Tie::Bond {
            self.stick(cells);
        }
    }

    /// Two members that touch stick, unless they already belong to the same body.
    fn stick(&self, cells: &mut [Cell]) {
        for i in 0..cells.len() {
            let end = (i / self.group + 1) * self.group;
            for j in i + 1..end {
                if cells[i].member.died || cells[j].member.died {
                    continue;
                }
                let (x, y) = self.pasture.toward(cells[i].at, cells[j].at);
                if x.hypot(y) <= TOUCH && !body_of(cells, i).contains(&j) {
                    if let (Some(a), Some(b)) = (cells[i].genes, cells[j].genes) {
                        let willing = f64::from(a.stick * b.stick);
                        if !cells[i].rng.random_bool(willing) {
                            continue;
                        }
                    }
                    cells[i].bonds.push(j);
                    cells[j].bonds.push(i);
                }
            }
        }
    }

    fn smell(&self, cell: &Cell, foods: &[Item], preys: &[Item], senses: &mut Vec<Sense>) {
        let land = &self.pasture;
        let mut smell = [[0.0f32; MAX_SCENTS]; SIZE];
        for (scent, items, range) in [
            (FOOD, foods, land.food_range),
            (PREY, preys, land.prey_range),
        ] {
            // Its capacity is the area it can smell.
            let range = range * self.capacity(cell, SENSING).sqrt();
            if range == 0.0 {
                continue;
            }
            for item in items.iter().filter(|item| item.here) {
                let (x, y) = land.toward(cell.at, item.at);
                // Beyond, it is too faint to matter.
                if x.hypot(y) > RADIUS + 4.0 * range {
                    continue;
                }
                for (place, smell) in smell.iter_mut().enumerate() {
                    let (sin, cos) = angle(place).sin_cos();
                    let far = (x - RADIUS * cos).hypot(y - RADIUS * sin);
                    smell[scent] += (-far / range).exp();
                }
            }
        }
        for (place, smell) in smell.iter().enumerate() {
            for (scent, &intensity) in smell[..=PREY].iter().enumerate() {
                if intensity >= FAINTEST {
                    senses.push(Sense {
                        place,
                        what: What::Scent(scent),
                        intensity: intensity / (1.0 + intensity),
                    });
                }
            }
        }
    }

    fn eat(&self, cells: &mut [Cell], foods: &mut [Item], step: u64, senses: &mut [Vec<Sense>]) {
        for turn in 0..cells.len() {
            // Nobody is always first.
            let i = (turn + step as usize) % cells.len();
            let cell = &mut cells[i];
            if cell.member.died {
                continue;
            }
            for food in foods.iter_mut().filter(|food| food.here) {
                let (x, y) = self.pasture.toward(cell.at, food.at);
                if x.hypot(y) <= REACH {
                    food.here = false;
                    cell.member.foods += 1;
                    senses[i].push(meal(x, y, 0));
                }
            }
        }
    }

    /// Catches the prey that enough amibes touch, and shares it out among them.
    fn hunt(&self, cells: &mut [Cell], preys: &mut [Item], senses: &mut [Vec<Sense>]) -> u32 {
        let land = &self.pasture;
        let mut caught = 0;
        for prey in preys.iter_mut().filter(|prey| prey.here) {
            let mut hunters = Vec::new();
            for (i, cell) in cells.iter().enumerate() {
                let (x, y) = land.toward(cell.at, prey.at);
                if !cell.member.died && x.hypot(y) <= land.prey_reach {
                    hunters.push((i, x, y));
                }
            }
            if hunters.is_empty() || hunters.len() < land.hunters {
                continue;
            }
            prey.here = false;
            caught += 1;
            for portion in 0..land.meals {
                let (i, x, y) = hunters[portion % hunters.len()];
                cells[i].member.meals += 1;
                senses[i].push(meal(x, y, portion / hunters.len()));
            }
        }
        caught
    }

    /// Those who have more give to those who have less, a little at each step.
    fn share(&self, cells: &mut [Cell]) {
        const RATE: f32 = 0.05;
        let groups = self.circles(cells);
        for group in groups.iter().filter(|group| group.len() > 1) {
            let energy = |i: usize| cells[i].engine.energy.iter().sum::<f32>();
            let each: Vec<f32> = group.iter().map(|&i| energy(i)).collect();
            let mean = each.iter().sum::<f32>() / each.len() as f32;
            // What those above the mean let go, out of all they could: all of it without genes.
            let surplus = |energy: f32| (energy - mean).max(0.0);
            let give = |i: usize| cells[i].genes.map_or(1.0, |genes| genes.give);
            let all: f32 = each.iter().map(|&energy| surplus(energy)).sum();
            let let_go = group.iter().zip(&each);
            let let_go: f32 = let_go.map(|(&i, &energy)| give(i) * surplus(energy)).sum();
            let has_genes = cells[group[0]].genes.is_some();
            let part = if has_genes && all > 0.0 {
                let_go / all
            } else {
                1.0
            };
            let parts: Vec<f32> = group.iter().map(|&i| give(i)).collect();
            for ((&i, energy), give) in group.iter().zip(each).zip(parts) {
                let mut received = RATE * (mean - energy);
                if has_genes {
                    received *= if energy > mean { give } else { part };
                }
                for compound in &mut cells[i].engine.energy {
                    *compound += received / SIZE as f32;
                }
                cells[i].member.received += received.max(0.0);
                cells[i].member.given += (-received).max(0.0);
            }
        }
    }

    fn shares_at_birth(&self, seed: u64, i: usize) -> Shares {
        let Some(trades) = self.trades else {
            return GENERALIST;
        };
        let mut shares = match trades.born {
            [] => GENERALIST,
            born => born[i % self.group % born.len()],
        };
        if trades.calling.is_some() {
            // Nobody is born quite like another. A generator of its own leaves all the rest unchanged.
            let mut rng = StdRng::seed_from_u64(seed * 10_000 + 5_000 + i as u64);
            for share in &mut shares {
                *share *= rng.random_range(0.95..1.05);
            }
            let sum: f32 = shares.iter().sum();
            shares = shares.map(|share| share / sum);
        }
        shares
    }

    fn capacity(&self, cell: &Cell, trade: usize) -> f32 {
        self.trades
            .map_or(1.0, |trades| (3.0 * cell.shares[trade]).powf(trades.gain))
    }

    /// Who exchanges with whom: the living, body by body, or group by group without bonds.
    fn circles(&self, cells: &[Cell]) -> Vec<Vec<usize>> {
        if self.tie == Tie::Bond {
            return bodies(cells);
        }
        let all: Vec<usize> = (0..cells.len()).collect();
        let alive = |group: &[usize]| {
            let alive = group.iter().copied();
            alive.filter(|&i| !cells[i].member.died).collect()
        };
        all.chunks(self.group).map(alive).collect()
    }

    /// What pushes each amibe: its own compounds, and with nerves those of its whole circle.
    fn nerves(&self, cells: &[Cell]) -> Vec<[f32; SIZE]> {
        let mut pushes: Vec<_> = cells.iter().map(|cell| cell.engine.pushes).collect();
        if self.trades.is_some_and(|trades| trades.nerves) {
            for circle in self.circles(cells) {
                let sum = std::array::from_fn(|place| {
                    circle.iter().map(|&i| cells[i].engine.pushes[place]).sum()
                });
                for i in circle {
                    pushes[i] = sum;
                }
            }
        }
        pushes
    }

    /// Meals are digested by all those who share, each its part, or else by the one that touched them. The
    /// news crosses with nerves: each links it to what itself has just smelled.
    fn digest(&self, cells: &mut [Cell], senses: &mut [Vec<Sense>]) {
        const NEWS: f32 = 0.5;
        let gain = self.physiology.food_gain;
        for circle in self.circles(cells) {
            for &eater in &circle {
                let all = senses[eater].len();
                senses[eater].retain(|sense| sense.what != What::Food);
                for _ in senses[eater].len()..all {
                    let one = [eater];
                    let give = match cells[eater].genes {
                        Some(genes) => genes.give,
                        None => f32::from(u8::from(self.sharing)),
                    };
                    for (guests, meal) in [(&circle[..], give), (&one[..], 1.0 - give)] {
                        if meal == 0.0 {
                            continue;
                        }
                        for &i in guests {
                            let kept = guests.len() == 1 && give < 1.0;
                            let well = kept && cells[i].genes.is_some_and(|genes| genes.keeps_well);
                            let least = if well { 1.0 } else { 0.0 };
                            let capacity = self.capacity(&cells[i], DIGESTING).max(least);
                            let part = meal * gain * capacity / guests.len() as f32;
                            for compound in &mut cells[i].engine.energy {
                                let more = *compound + part / SIZE as f32;
                                *compound = more.min(self.physiology.max_energy);
                            }
                            if i != eater {
                                cells[i].member.fed += part;
                                cells[eater].member.treated += part;
                            }
                        }
                    }
                    let nerves = self.trades.is_some_and(|trades| trades.nerves);
                    let told: &[usize] = if nerves { &circle } else { &one };
                    for &i in told {
                        let news = Lesson {
                            outcome: gain,
                            scents: None,
                        };
                        cells[i].engine.listen(news, NEWS);
                    }
                }
            }
        }
    }

    /// Each strengthens what it does most, what the others do least, and digestion when hungry.
    fn follow_callings(&self, cells: &mut [Cell]) {
        let Some(calling) = self.trades.and_then(|trades| trades.calling) else {
            return;
        };
        let before: Vec<Shares> = cells.iter().map(|cell| cell.shares).collect();
        let mut others: Vec<Vec<usize>> = cells.iter().map(|cell| cell.bonds.clone()).collect();
        if calling.spreads {
            for circle in self.circles(cells) {
                for &i in &circle {
                    others[i] = circle.iter().copied().filter(|&j| j != i).collect();
                }
            }
        }
        let born_with = self.physiology.initial_energy * SIZE as f32;
        for (cell, others) in cells.iter_mut().zip(others) {
            if cell.member.died {
                continue;
            }
            let rate = calling.rate * cell.genes.map_or(1.0, |genes| genes.calling);
            let around = others.len().max(1) as f32;
            let mut taste: Shares = std::array::from_fn(|trade| {
                let theirs: f32 = others.iter().map(|&j| before[j][trade]).sum();
                calling.habit * cell.shares[trade] - calling.brake * theirs / around
            });
            let energy: f32 = cell.engine.energy.iter().sum();
            taste[DIGESTING] += calling.leaning + calling.hunger * (1.0 - energy / born_with);
            let mean: f32 = taste.iter().zip(cell.shares).map(|(t, s)| t * s).sum();
            for (share, taste) in cell.shares.iter_mut().zip(taste) {
                *share = (*share * (1.0 + rate * (taste - mean))).max(1e-3);
            }
            let sum: f32 = cell.shares.iter().sum();
            cell.shares = cell.shares.map(|share| share / sum);
        }
    }

    fn count(&self, cells: &mut [Cell], step: u64) {
        for i in 0..cells.len() {
            if cells[i].member.died {
                continue;
            }
            let far = |other: &Cell| {
                let (x, y) = self.pasture.toward(cells[i].at, other.at);
                x.hypot(y)
            };
            let nearest = self.others(cells, i).map(far).reduce(f32::min);
            let cell = &mut cells[i];
            if let Some(nearest) = nearest {
                cell.member.apart += nearest;
                cell.member.accompanied += 1;
            }
            cell.member.age += 1;
            cell.member.shares = cell.shares;
            cell.member.energy = cell.engine.energy.iter().sum();
            for (devoted, share) in cell.member.devoted.iter_mut().zip(cell.shares) {
                *devoted += share;
            }
            cell.member.bonded += u64::from(!cell.bonds.is_empty());
            if step.is_multiple_of(50) {
                cell.member.crossed += cell.stretch.0.hypot(cell.stretch.1);
                cell.stretch = (0.0, 0.0);
            }
            if !cell.engine.is_alive() {
                // The dead drop off. The body may break in two.
                cell.member.died = true;
                for other in std::mem::take(&mut cell.bonds) {
                    cells[other].bonds.retain(|&bond| bond != i);
                }
            }
        }
    }
}

/// A meal towards `(x, y)`. Several meals at once are felt by neighbouring compounds.
fn meal(x: f32, y: f32, rank: usize) -> Sense {
    let place = (y.atan2(x) / TAU * SIZE as f32).round() as isize;
    let side = if rank.is_multiple_of(2) { 1 } else { -1 };
    let place = place + side * rank.div_ceil(2) as isize;
    Sense {
        place: place.rem_euclid(SIZE as isize) as usize,
        what: What::Food,
        intensity: 1.0,
    }
}

/// Everyone stuck to `i`, directly or not, itself included.
fn body_of(cells: &[Cell], i: usize) -> Vec<usize> {
    let mut body = vec![i];
    let mut next = 0;
    while let Some(&member) = body.get(next) {
        next += 1;
        for &other in &cells[member].bonds {
            if !body.contains(&other) {
                body.push(other);
            }
        }
    }
    body
}

/// The living, body by body. An amibe on its own is a body.
fn bodies(cells: &[Cell]) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        if !cell.member.died && !all.iter().any(|body| body.contains(&i)) {
            all.push(body_of(cells, i));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worlds::commons::sociable;

    const HERD: Herd = Herd {
        pull: 1.0,
        near: 8.0,
        follow: 1.0,
        sight: 30.0,
    };

    fn four(tie: Tie) -> Bodies {
        Bodies {
            size: 4,
            group: 4,
            tie,
            sharing: false,
            in_step: false,
            knowing: false,
            physiology: sociable(),
            limit: 500,
            pasture: Pasture::default(),
            trades: None,
        }
    }

    fn far(world: &Bodies, cells: &[Cell], i: usize, j: usize) -> f32 {
        let (x, y) = world.pasture.toward(cells[i].at, cells[j].at);
        x.hypot(y)
    }

    fn energy(cell: &Cell) -> f32 {
        cell.engine.energy.iter().sum()
    }

    #[test]
    fn a_prey_takes_enough_hunters_and_is_shared_out() {
        let world = four(Tie::Nothing);
        let mut cells = world.births(1);
        let mut senses = vec![Vec::new(); 4];
        let mut preys = [Item {
            at: (50.0, 50.0),
            here: true,
        }];
        for (i, cell) in cells.iter_mut().enumerate() {
            cell.at = if i < 2 { (45.0, 50.0) } else { (90.0, 90.0) };
        }
        assert_eq!(world.hunt(&mut cells, &mut preys, &mut senses), 0);
        assert!(preys[0].here && senses.iter().all(Vec::is_empty));
        cells[2].at = (55.0, 50.0);
        assert_eq!(world.hunt(&mut cells, &mut preys, &mut senses), 1);
        assert!(!preys[0].here);
        let meals: Vec<u32> = cells.iter().map(|cell| cell.member.meals).collect();
        assert_eq!(meals, [4, 4, 4, 0]);
        assert_eq!(senses[0].len(), 4);
        // The dead do not hunt.
        preys[0].here = true;
        cells[2].member.died = true;
        assert_eq!(world.hunt(&mut cells, &mut preys, &mut senses), 0);
    }

    #[test]
    fn a_bond_holds_and_nobody_crosses_anybody() {
        for tie in [Tie::Bond, Tie::Nothing] {
            let world = four(tie);
            let mut cells = world.births(2);
            world.stick(&mut cells);
            let pairs = |cells: &[Cell]| -> Vec<(usize, usize)> {
                let bonds = |i: usize| cells[i].bonds.iter().map(move |&j| (i, j));
                (0..4).flat_map(bonds).collect()
            };
            let bonds = pairs(&cells);
            assert_eq!(bonds.len(), 6, "a tree of four, seen from both ends");
            for _ in 0..300 {
                world.walk(&mut cells);
                for i in 0..4 {
                    for j in 0..i {
                        assert!(far(&world, &cells, i, j) > 2.0 * RADIUS - 1.0);
                    }
                }
                if tie == Tie::Bond {
                    for &(i, j) in &bonds {
                        assert!(far(&world, &cells, i, j) < 2.0 * RADIUS + 1.0);
                    }
                } else {
                    cells.iter_mut().for_each(|cell| cell.bonds.clear());
                }
            }
            if tie == Tie::Nothing {
                assert!((1..4).any(|i| far(&world, &cells, 0, i) > 20.0));
            }
        }
    }

    #[test]
    fn the_dead_drop_off_and_the_body_breaks() {
        let world = four(Tie::Bond);
        let mut cells = world.births(3);
        for (i, j) in [(0, 1), (1, 2), (2, 3)] {
            cells[i].bonds.push(j);
            cells[j].bonds.push(i);
        }
        assert_eq!(bodies(&cells), [[0, 1, 2, 3]]);
        cells[1].engine.energy = [-1.0; SIZE];
        world.count(&mut cells, 1);
        assert!(cells[1].member.died);
        assert_eq!(bodies(&cells), [vec![0], vec![2, 3]]);
    }

    #[test]
    fn sharing_evens_out_energy_without_making_any() {
        let world = four(Tie::Bond);
        let mut cells = world.births(4);
        cells[0].bonds.push(1);
        cells[1].bonds.push(0);
        cells[0].engine.energy = [90.0; SIZE];
        let before: Vec<f32> = cells.iter().map(energy).collect();
        for _ in 0..300 {
            world.share(&mut cells);
        }
        let after: Vec<f32> = cells.iter().map(energy).collect();
        assert!((after[0] - after[1]).abs() < 0.1);
        let total = |all: &[f32]| all[0] + all[1];
        assert!((total(&after) - total(&before)).abs() < 0.1);
        assert_eq!(after[2..], before[2..], "not stuck, not shared");
        assert_eq!(cells[0].member.received, 0.0);
        let received = after[1] - before[1];
        assert!((cells[1].member.received - received).abs() < 0.1);
        // Without bonds, the whole group shares.
        four(Tie::Nothing).share(&mut cells);
        assert!(energy(&cells[2]) > before[2]);
    }

    #[test]
    fn a_herd_keeps_together_only_if_it_sees_itself() {
        let apart = |tie| {
            let world = Bodies {
                size: 16,
                ..four(tie)
            };
            let (members, _) = world.live(5);
            let sum = |f: fn(&Member) -> f32| members.iter().map(f).sum::<f32>();
            sum(|m| m.apart) / sum(|m| m.accompanied as f32)
        };
        assert!(apart(Tie::Herd(HERD)) < 10.0);
        assert!(apart(Tie::Nothing) > 20.0);
        let blind = Herd { sight: 1.0, ..HERD };
        assert_eq!(apart(Tie::Herd(blind)), apart(Tie::Nothing));
    }

    #[test]
    fn nothing_grows_in_a_famine_and_growth_ignores_amibes() {
        let land = Pasture::default();
        let place = |_| Item {
            at: (0.0, 0.0),
            here: false,
        };
        let mut eaten: Vec<Item> = (0..8).map(place).collect();
        let mut left: Vec<Item> = (0..8).map(place).collect();
        let mut rngs = [0, 0].map(StdRng::seed_from_u64);
        for step in 0..4_000 {
            land.grow(&mut eaten, step, &mut rngs[0]);
            land.grow(&mut left, step, &mut rngs[1]);
            for (a, b) in eaten.iter().zip(&left) {
                assert_eq!(a.at, b.at);
            }
            // A last growth stays for a while after the season turns.
            match step % 2_000 {
                199..1_000 => assert!(left.iter().all(|item| item.here)),
                1_200..2_000 => assert!(left.iter().all(|item| !item.here)),
                _ => {}
            }
            eaten.iter_mut().for_each(|item| item.here = false);
        }
    }

    #[test]
    fn in_step_a_body_goes_faster_than_when_each_pulls_its_way() {
        let walked = |in_step| {
            let world = Bodies {
                in_step,
                ..four(Tie::Bond)
            };
            let one = |seed| world.live(seed).0.iter().map(|m| m.walked).sum::<f32>();
            (0..5).map(one).sum::<f32>()
        };
        assert!(walked(true) > 1.005 * walked(false));
    }

    #[test]
    fn the_same_seed_gives_the_same_lives() {
        let world = four(Tie::Bond);
        assert_eq!(world.live(6), world.live(6));
        assert_ne!(world.live(6), world.live(7));
    }

    /// Two living amibes, the others far away and dead.
    fn two(world: &Bodies, a: (f32, f32), b: (f32, f32)) -> Vec<Cell> {
        let mut cells = world.births(8);
        for (cell, at) in cells.iter_mut().zip([a, b, (100.0, 100.0), (120.0, 120.0)]) {
            cell.at = at;
        }
        for cell in &mut cells[2..] {
            cell.member.died = true;
        }
        cells
    }

    #[test]
    fn only_members_that_touch_stick() {
        let world = Bodies {
            size: 4,
            group: 2,
            ..four(Tie::Bond)
        };
        let mut cells = world.births(9);
        for (cell, x) in cells.iter_mut().zip([20.0, 30.0, 36.0, 42.0]) {
            cell.at = (x, 20.0);
        }
        world.stick(&mut cells);
        assert!(cells[0].bonds.is_empty(), "too far from its only relative");
        assert!(cells[1].bonds.is_empty(), "touches a stranger");
        assert_eq!((&cells[2].bonds, &cells[3].bonds), (&vec![3], &vec![2]));
    }

    #[test]
    fn amibes_that_meet_on_their_way_stick() {
        let world = four(Tie::Bond);
        let mut cells = two(&world, (20.0, 20.0), (28.0, 20.0));
        (cells[0].heading, cells[1].heading) = (0.0, TAU / 2.0);
        world.walk(&mut cells);
        assert_eq!((&cells[0].bonds, &cells[1].bonds), (&vec![1], &vec![0]));
    }

    #[test]
    fn an_amibe_goes_on_the_way_it_was_really_moved() {
        let world = four(Tie::Bond);
        let mut cells = two(&world, (20.0, 20.0), (26.0, 20.0));
        world.stick(&mut cells);
        // One pulls up, the other along the bond, away.
        (cells[0].heading, cells[1].heading) = (TAU / 4.0, 0.0);
        let before = cells[0].at;
        world.walk(&mut cells);
        let (x, y) = world.pasture.toward(before, cells[0].at);
        assert!(x > 0.2, "dragged by the other");
        assert!((cells[0].heading - y.atan2(x)).abs() < 1e-3);
    }

    #[test]
    fn in_step_all_go_the_way_of_their_sum() {
        let world = Bodies {
            in_step: true,
            ..four(Tie::Bond)
        };
        let mut cells = two(&world, (20.0, 20.0), (26.0, 20.0));
        world.stick(&mut cells);
        (cells[0].heading, cells[1].heading) = (0.0, TAU / 4.0);
        world.walk(&mut cells);
        assert!((cells[0].heading - cells[1].heading).abs() < 1e-3);
        assert!((cells[0].heading - TAU / 8.0).abs() < 2.0 * WANDER);
        assert!(cells[0].heading > 0.3 && cells[0].heading < 1.3);
    }

    #[test]
    fn compounds_steer_and_a_herd_follows_the_living_only() {
        let world = four(Tie::Nothing);
        let mut cells = two(&world, (20.0, 20.0), (60.0, 20.0));
        cells[0].heading = 0.0;
        cells[0].engine.pushes[SIZE / 4] = 1_000.0;
        world.walk(&mut cells);
        assert!((cells[0].heading - TAU / 4.0).abs() < 0.1);

        let follow = four(Tie::Herd(Herd {
            pull: 0.0,
            follow: 100.0,
            ..HERD
        }));
        let mut cells = two(&follow, (20.0, 20.0), (40.0, 20.0));
        (cells[0].heading, cells[1].heading) = (0.0, TAU / 4.0);
        // Dead, close and going the other way.
        cells[2].at = (20.0, 30.0);
        cells[2].heading = -TAU / 4.0;
        follow.walk(&mut cells);
        assert!((cells[0].heading - TAU / 4.0).abs() < 0.1);
    }

    #[test]
    fn prey_and_food_smell_different_and_food_goes_to_each_in_turn() {
        let world = four(Tie::Nothing);
        let mut cells = two(&world, (20.0, 20.0), (22.0, 20.0));
        let near = || {
            [Item {
                at: (21.0, 20.0),
                here: true,
            }]
        };
        let scents = |foods: &[Item], preys: &[Item]| {
            let mut senses = Vec::new();
            world.smell(&cells[0], foods, preys, &mut senses);
            senses.iter().map(|s| s.what).collect::<Vec<_>>()
        };
        assert_eq!(scents(&near(), &[]), [What::Scent(FOOD); SIZE]);
        assert_eq!(scents(&[], &near()), [What::Scent(PREY); SIZE]);
        for step in 4..6 {
            let mut senses = vec![Vec::new(); 4];
            world.eat(&mut cells, &mut near(), step, &mut senses);
            let first = step as usize % 4;
            assert_eq!(senses[first].len(), 1);
            assert_eq!(cells[first].member.foods, 1);
            assert!(senses[1 - first].is_empty());
        }
    }

    #[test]
    fn sharing_and_what_is_known_at_birth_change_lives() {
        let total = |sharing, knowing, f: fn(&Member) -> f32| -> f32 {
            let world = Bodies {
                size: 16,
                sharing,
                knowing,
                limit: 1_500,
                ..four(Tie::Bond)
            };
            let one = |seed| world.live(seed).0.iter().map(f).sum::<f32>();
            (0..10).map(one).sum()
        };
        assert_eq!(total(false, false, |m| m.received), 0.0);
        assert!(total(true, false, |m| m.received) > 100.0);
        let fed = |m: &Member| (m.foods + m.meals) as f32;
        assert!(total(false, true, fed) > 1.05 * total(false, false, fed));
    }

    const S: Shares = [1.0, 0.0, 0.0];
    const M: Shares = [0.0, 1.0, 0.0];
    const D: Shares = [0.0, 0.0, 1.0];
    const TRADES: Trades = Trades {
        gain: 1.0,
        born: &[S, M, D, D],
        calling: None,
        nerves: true,
    };

    fn trading(trades: Trades) -> Bodies {
        Bodies {
            sharing: true,
            trades: Some(trades),
            ..four(Tie::Bond)
        }
    }

    /// Four stuck in a row, by rank: one senses, one moves, two digest.
    fn row(world: &Bodies) -> Vec<Cell> {
        let mut cells = world.births(1);
        for (i, cell) in cells.iter_mut().enumerate() {
            cell.at = (20.0 + 6.0 * i as f32, 20.0);
        }
        world.stick(&mut cells);
        cells
    }

    #[test]
    fn a_generalist_can_do_what_an_amibe_without_trades_can() {
        for gain in [1.0, 1.5, 2.0] {
            let world = trading(Trades {
                gain,
                born: &[],
                ..TRADES
            });
            let cells = world.births(1);
            for trade in [SENSING, MOVING, DIGESTING] {
                assert!((world.capacity(&cells[0], trade) - 1.0).abs() < 1e-5);
            }
        }
        let world = trading(Trades {
            gain: 2.0,
            ..TRADES
        });
        let cells = world.births(1);
        let of = |trade| world.capacity(&cells[0], trade);
        assert_eq!([of(SENSING), of(MOVING), of(DIGESTING)], [9.0, 0.0, 0.0]);
    }

    #[test]
    fn those_who_do_not_move_are_carried_only_if_stuck() {
        let world = trading(TRADES);
        let mut cells = row(&world);
        world.walk(&mut cells);
        for cell in &cells {
            // One moves three times as fast as a generalist, for four.
            assert!((cell.member.walked - 0.75).abs() < 0.01);
        }
        let loose = Bodies {
            tie: Tie::Nothing,
            ..world
        };
        let mut cells = row(&loose);
        for (i, cell) in cells.iter_mut().enumerate() {
            cell.at = (20.0 + 30.0 * i as f32, 20.0);
            cell.bonds.clear();
        }
        loose.walk(&mut cells);
        assert!(cells[1].member.walked > 2.0);
        assert!(cells[3].member.walked < 0.01);
        // Nor does a herd carry anybody.
        let still = Herd {
            pull: 0.0,
            follow: 0.0,
            ..HERD
        };
        let herd = Bodies {
            tie: Tie::Herd(still),
            ..world
        };
        cells[3].member.walked = 0.0;
        herd.walk(&mut cells);
        assert!(cells[3].member.walked < 0.01);
    }

    #[test]
    fn a_nose_smells_further_and_the_others_nothing() {
        let world = trading(TRADES);
        let cells = row(&world);
        let smells = |i: usize, far: f32| {
            let food = [Item {
                at: (cells[i].at.0, cells[i].at.1 + far),
                here: true,
            }];
            let mut senses = Vec::new();
            world.smell(&cells[i], &food, &[], &mut senses);
            !senses.is_empty()
        };
        assert!(smells(0, 25.0));
        assert!(!smells(0, 40.0), "three times the area, not the distance");
        assert!(!smells(1, 1.0) && !smells(2, 1.0));
        let plain = four(Tie::Bond);
        let mut senses = Vec::new();
        let food = [Item {
            at: (20.0, 45.0),
            here: true,
        }];
        plain.smell(&cells[0], &food, &[], &mut senses);
        assert!(senses.is_empty(), "too far for a generalist");
    }

    #[test]
    fn a_meal_feeds_those_who_share_and_its_news_teaches_the_nose() {
        let scent = Sense {
            place: 0,
            what: What::Scent(FOOD),
            intensity: 0.8,
        };
        // Who eats is the one that moves, and neither smells nor digests.
        let gained = |sharing, nerves| {
            let world = Bodies {
                sharing,
                ..trading(Trades { nerves, ..TRADES })
            };
            let mut cells = row(&world);
            cells[0].engine.step(&[scent]);
            let before: Vec<f32> = cells.iter().map(energy).collect();
            let mut senses = vec![Vec::new(); 4];
            senses[1].push(meal(1.0, 0.0, 0));
            world.digest(&mut cells, &mut senses);
            assert!(senses[1].is_empty(), "eaten once");
            let gains: Vec<f32> = cells
                .iter()
                .zip(before)
                .map(|(c, b)| energy(c) - b)
                .collect();
            let fed: Vec<f32> = cells.iter().map(|cell| cell.member.fed).collect();
            (gains, cells[0].engine.meaning(FOOD)[0], fed)
        };
        let food = sociable().food_gain;
        let (gains, meaning, fed) = gained(true, true);
        for (gain, share) in gains.iter().zip([0.0, 0.0, 0.75, 0.75]) {
            assert!((gain - share * food).abs() < 0.01, "{gains:?}");
        }
        assert_eq!(fed, [0.0, 0.0, 0.75 * food, 0.75 * food]);
        assert!(meaning > 1.0);
        let (gains, meaning, _) = gained(false, false);
        assert_eq!(gains, [0.0; 4], "nobody digests for the one that ate");
        assert_eq!(meaning, 0.0);
    }

    #[test]
    fn nerves_carry_pushes_through_a_body_and_no_further() {
        let world = trading(TRADES);
        let mut cells = row(&world);
        cells[0].engine.pushes[2] = 5.0;
        cells[1].engine.pushes[2] = 1.0;
        for bond in std::mem::take(&mut cells[3].bonds) {
            cells[bond].bonds.retain(|&i| i != 3);
        }
        let felt = |world: &Bodies| -> Vec<f32> {
            let pushes = world.nerves(&cells);
            pushes.iter().map(|pushes| pushes[2]).collect()
        };
        assert_eq!(felt(&world), [6.0, 6.0, 6.0, 0.0]);
        let numb = trading(Trades {
            nerves: false,
            ..TRADES
        });
        assert_eq!(felt(&numb), [5.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn a_meal_is_capped_and_the_dead_take_no_part() {
        let world = Bodies {
            tie: Tie::Herd(HERD),
            ..trading(TRADES)
        };
        let mut cells = row(&world);
        let full = sociable().max_energy;
        cells[2].engine.energy = [full; SIZE];
        cells[3].member.died = true;
        let before = energy(&cells[3]);
        let mut senses = vec![Vec::new(); 4];
        senses[1].push(meal(1.0, 0.0, 0));
        world.digest(&mut cells, &mut senses);
        assert_eq!(cells[2].engine.energy, [full; SIZE]);
        assert_eq!(energy(&cells[3]), before);
        assert_eq!(world.circles(&cells), [[0, 1, 2]]);
    }

    #[test]
    fn a_trade_given_up_can_be_taken_up_again() {
        let world = trading(Trades {
            calling: Some(CALLING),
            ..TRADES
        });
        let mut cells = row(&world);
        for cell in &mut cells {
            cell.shares = D;
            cell.engine.energy = [sociable().initial_energy; SIZE];
        }
        for _ in 0..500 {
            world.follow_callings(&mut cells);
        }
        assert!(cells.iter().any(|cell| cell.shares[DIGESTING] < 0.5));
    }

    #[test]
    fn what_an_amibe_devoted_itself_to_adds_up_over_its_life() {
        let (members, _) = trading(TRADES).live(1);
        for (member, shares) in members.iter().zip([S, M, D, D]) {
            assert!(member.age > 100);
            assert_eq!(
                member.devoted,
                shares.map(|share| share * member.age as f32)
            );
        }
    }

    #[test]
    fn a_body_goes_where_its_nose_pushes() {
        let world = trading(TRADES);
        let mut cells = row(&world);
        for cell in &mut cells {
            cell.heading = 0.0;
        }
        cells[0].engine.pushes[SIZE / 4] = 1_000.0;
        let before = cells[1].at;
        world.walk(&mut cells);
        let (x, y) = world.pasture.toward(before, cells[1].at);
        assert!(y > 0.7 && x.abs() < 0.1);
    }

    #[test]
    fn meals_count_only_for_what_is_digested_along_a_life() {
        let lived = |born| {
            let world = Bodies {
                size: 16,
                knowing: true,
                limit: 4_000,
                ..trading(Trades { born, ..TRADES })
            };
            let one = |seed| world.live(seed).0.iter().map(|m| m.age).sum::<u64>();
            (0..5).map(one).sum::<u64>()
        };
        // Without anybody to digest, a body eats for nothing.
        assert!(lived(&[S, M, D, D]) as f32 > 1.1 * lived(&[S, M, M, M]) as f32);
    }

    const CALLING: Calling = Calling {
        rate: 0.2,
        habit: 0.0,
        brake: 1.0,
        spreads: true,
        hunger: 0.5,
        leaning: 0.0,
    };

    #[test]
    fn a_calling_depends_on_the_others_and_on_hunger() {
        // The digestive share of the first after one step, with energy and shares given.
        let digests = |calling: Calling, energy: f32, others: [Shares; 3]| {
            let world = trading(Trades {
                calling: Some(calling),
                ..TRADES
            });
            let mut cells = row(&world);
            cells[0].shares = GENERALIST;
            cells[0].engine.energy = [energy; SIZE];
            for (cell, shares) in cells[1..].iter_mut().zip(others) {
                cell.shares = shares;
            }
            world.follow_callings(&mut cells);
            let sum: f32 = cells[0].shares.iter().sum();
            assert!((sum - 1.0).abs() < 1e-5);
            cells[0].shares[DIGESTING]
        };
        let born_with = sociable().initial_energy;
        let same = GENERALIST[DIGESTING];
        let even = [GENERALIST; 3];
        assert!((digests(CALLING, born_with, even) - same).abs() < 1e-5);
        assert!(digests(CALLING, 1.0, even) > same + 0.01);
        assert!(digests(CALLING, 2.0 * born_with, even) < same - 0.01);
        // The mean of the others brakes, however many they are.
        let braked = same * (1.0 - CALLING.rate * 2.0 / 3.0);
        assert!((digests(CALLING, born_with, [D; 3]) - braked).abs() < 1e-4);
        // The first only touches the second.
        let far = [GENERALIST, D, D];
        assert!(digests(CALLING, born_with, far) < same - 0.01);
        let near = Calling {
            spreads: false,
            ..CALLING
        };
        assert!((digests(near, born_with, far) - same).abs() < 1e-5);
        let leaning = Calling {
            leaning: 0.1,
            ..CALLING
        };
        assert!(digests(leaning, born_with, even) > same + 0.001);
        // Who does more of something does more still.
        let habit = Calling {
            habit: 1.0,
            brake: 0.0,
            hunger: 0.0,
            ..CALLING
        };
        let world = trading(Trades {
            calling: Some(habit),
            ..TRADES
        });
        let mut cells = row(&world);
        cells[0].shares = [0.4, 0.3, 0.3];
        world.follow_callings(&mut cells);
        assert!(cells[0].shares[SENSING] > 0.401);
    }

    #[test]
    fn alike_at_birth_a_body_ends_up_with_every_trade() {
        let covered = |calling: Calling| {
            let world = Bodies {
                size: 16,
                limit: 2_000,
                pasture: Pasture {
                    foods: 50,
                    preys: 0,
                    ..Pasture::default()
                },
                ..trading(Trades {
                    gain: 1.5,
                    born: &[],
                    calling: Some(calling),
                    nerves: true,
                })
            };
            let bodies: Vec<Vec<Member>> = (0..5).map(|seed| world.live(seed).0).collect();
            let all = bodies.iter().flat_map(|members| members.chunks(4));
            all.filter(|body| {
                let done = |trade: usize| body.iter().any(|member| member.shares[trade] > 0.5);
                (0..3).all(done)
            })
            .count()
        };
        let count = covered(CALLING);
        assert!(count >= 18, "{count} out of 20");
        let still = Calling {
            rate: 0.0,
            ..CALLING
        };
        assert_eq!(covered(still), 0);
    }

    #[test]
    fn watching_changes_nothing_and_shows_what_happens() {
        let world = Bodies {
            size: 16,
            limit: 1_500,
            ..trading(Trades {
                calling: Some(CALLING),
                ..TRADES
            })
        };
        let mut scenes = Vec::new();
        let (members, caught) = world.watch(3, |scene| scenes.push(scene));
        assert_eq!((members.clone(), caught), world.live(3));
        let last = scenes.last().unwrap();
        assert_eq!(scenes.len() as u64, last.step);
        assert!(scenes[0].plenty && !last.plenty);
        assert!(scenes[0].foods.len() == world.pasture.foods && last.foods.is_empty());
        for (member, look) in members.iter().zip(&last.amibes) {
            assert_eq!(member.died, look.is_none());
            if let Some(look) = look {
                assert_eq!((look.foods, look.meals), (member.foods, member.meals));
                assert_eq!(look.shares, member.shares);
            }
        }
        let looks = || {
            scenes
                .iter()
                .flat_map(|scene| scene.amibes.iter().flatten())
        };
        assert!(looks().any(|look| look.smells.iter().any(|&smell| smell > 0.3)));
        assert!(looks().any(|look| look.active.contains(&true)));
        assert!(looks().any(|look| look.pushes.iter().any(|&push| push != 0.0)));
        assert!(looks().any(|look| look.expects[FOOD] > 1.0));
        assert!(looks().any(|look| look.pushes == [0.0; SIZE] && look.follows != [0.0; SIZE]));
    }

    const GENES: Genes = Genes {
        stick: 1.0,
        give: 1.0,
        calling: 1.0,
        mix: [1.0; 3],
        keeps_well: false,
    };

    #[test]
    fn genes_at_one_change_nothing_and_at_zero_make_loners() {
        let world = Bodies {
            size: 16,
            limit: 1_500,
            ..trading(Trades {
                born: &[],
                calling: Some(CALLING),
                ..TRADES
            })
        };
        assert_eq!(world.live_with(3, Some(&[GENES; 16])), world.live(3));
        let part = |stick| {
            let (members, _) = world.live_with(3, Some(&[Genes { stick, ..GENES }; 16]));
            let sum = |f: fn(&Member) -> u64| members.iter().map(f).sum::<u64>() as f32;
            assert!(stick > 0.0 || members.iter().all(|m| m.received + m.fed == 0.0));
            sum(|m| m.bonded) / sum(|m| m.age)
        };
        assert_eq!(part(0.0), 0.0);
        let little = part(0.15);
        assert!(little > 0.0 && little < part(0.5), "{little}");
        // The calling is followed as much as the gene says.
        let still = Genes {
            calling: 0.0,
            mix: [1.0, 1.0, 2.0],
            ..GENES
        };
        let (members, _) = world.live_with(3, Some(&[still; 16]));
        let near =
            |m: &Member| (m.shares[DIGESTING] - 0.5).abs() < 0.03 && m.shares[SENSING] < 0.28;
        assert!(members.iter().all(near));
        assert!(members[0].shares != members[1].shares);
    }

    #[test]
    fn a_cheat_takes_and_lets_nothing_go_and_no_energy_is_made() {
        let world = trading(TRADES);
        let mut cells = row(&world);
        for (cell, give) in cells.iter_mut().zip([1.0, 0.5, 0.0, 1.0]) {
            cell.genes = Some(Genes { give, ..GENES });
        }
        for (cell, level) in cells.iter_mut().zip([90.0, 80.0, 70.0, 10.0]) {
            cell.engine.energy = [level; SIZE];
        }
        let all = |cells: &[Cell]| cells.iter().map(energy).sum::<f32>();
        let before = all(&cells);
        world.share(&mut cells);
        assert!((all(&cells) - before).abs() < 0.01);
        let given: Vec<f32> = cells.iter().map(|cell| cell.member.given).collect();
        // The mean is 62.5: the surpluses are 27.5, 17.5 and 7.5 per compound.
        let rate = 0.05 * SIZE as f32;
        for (given, gives) in given.iter().zip([27.5, 0.5 * 17.5, 0.0, 0.0]) {
            assert!((given - rate * gives).abs() < 0.01, "{given}");
        }
        let received = cells[3].member.received;
        assert!((received - given.iter().sum::<f32>()).abs() < 0.01);
        // The cheat takes when it has less.
        cells[2].engine.energy = [5.0; SIZE];
        world.share(&mut cells);
        assert!(cells[2].member.received > 0.0 && cells[2].member.given == 0.0);
    }

    #[test]
    fn a_meal_is_split_as_much_as_its_eater_gives() {
        let food = sociable().food_gain;
        for give in [0.0, 0.4, 1.0] {
            let world = trading(Trades {
                born: &[],
                ..TRADES
            });
            let mut cells = row(&world);
            for cell in &mut cells {
                cell.genes = Some(Genes { give, ..GENES });
                cell.engine.energy = [10.0; SIZE];
            }
            let mut senses = vec![Vec::new(); 4];
            senses[1].push(meal(1.0, 0.0, 0));
            world.digest(&mut cells, &mut senses);
            for (i, cell) in cells.iter().enumerate() {
                let own = if i == 1 { 1.0 - give } else { 0.0 };
                let expected = (own + give / 4.0) * food;
                let gain = energy(cell) - 10.0 * SIZE as f32;
                assert!((gain - expected).abs() < 0.01, "{give}: {gain} {expected}");
            }
            assert!((cells[1].member.treated - 0.75 * give * food).abs() < 0.01);
        }
    }

    #[test]
    fn a_mover_wastes_what_it_keeps_unless_it_keeps_well() {
        let gained = |keeps_well| {
            // The second one of the row only moves.
            let world = trading(TRADES);
            let mut cells = row(&world);
            for cell in &mut cells {
                cell.genes = Some(Genes {
                    give: 0.0,
                    keeps_well,
                    ..GENES
                });
                cell.engine.energy = [10.0; SIZE];
            }
            let mut senses = vec![Vec::new(); 4];
            senses[1].push(meal(1.0, 0.0, 0));
            world.digest(&mut cells, &mut senses);
            energy(&cells[1]) - 10.0 * SIZE as f32
        };
        assert!(gained(false).abs() < 0.01);
        assert!((gained(true) - sociable().food_gain).abs() < 0.01);
    }
}
