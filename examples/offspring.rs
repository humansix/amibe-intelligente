//! When a whole body reproduces through a single cell, do its cells give more?
//!
//!     cargo run --release --example offspring -- [first seed] [lineages] [generations]

use amibe_intelligente::genes::offspring::{Body, CELLS, Judged, Offspring, Origin};
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::bodies::{Bodies, Calling, Genes, Member, Pasture, Tie, Trades};
use amibe_intelligente::worlds::commons::sociable;

const POPULATION: usize = 32;

struct Land {
    name: &'static str,
    bodies: Bodies,
    calling: f32,
    keeps_well: bool,
}

struct Way {
    name: &'static str,
    judged: Judged,
    origin: Origin,
    energy_counts: bool,
}

const fn way(name: &'static str, judged: Judged, origin: Origin, energy_counts: bool) -> Way {
    Way {
        name,
        judged,
        origin,
        energy_counts,
    }
}

const CELL: usize = 0;
const BODY: usize = 1;
const BEST: usize = 2;
const CUTTING: usize = 3;
const MIXTURE: usize = 4;
const CELL_LENGTH: usize = 5;
const BODY_LENGTH: usize = 6;

const WAYS: [Way; 7] = [
    way("cell judged, egg", Judged::Cell, Origin::Egg, true),
    way("body judged, egg", Judged::Body, Origin::Egg, true),
    way(
        "body judged, best cell",
        Judged::Body,
        Origin::BestCell,
        true,
    ),
    way("body judged, cutting", Judged::Body, Origin::Cutting, true),
    way("body judged, mixture", Judged::Body, Origin::Mixture, true),
    // Only where most live to the end, so that the energy left picks the parents.
    way("cell, length only", Judged::Cell, Origin::Egg, false),
    way("body, length only", Judged::Body, Origin::Egg, false),
];

/// Giving, how much it differs within a body, and part alive, for each generation.
type Course = Vec<[f32; 3]>;

fn main() {
    let number = |rank: usize, default: u64| {
        let given = std::env::args().nth(rank);
        given.map_or(default, |n| n.parse().expect("a number"))
    };
    let (first, lineages) = (number(1, 200_000), number(2, 16));
    let generations = number(3, 80) as usize;
    println!("{lineages} lineages of {POPULATION} bodies (seeds from {first}), ± for 95%");
    chance(first, generations);
    evolve(first, lineages, generations);
}

/// The lands of experiment 15 where giving did not evolve by itself.
fn lands() -> [Land; 3] {
    let calling = Calling {
        rate: 0.2,
        habit: 0.0,
        brake: 1.0,
        spreads: true,
        hunger: 0.5,
        leaning: 0.0,
    };
    let bodies = |foods, preys, famine| Bodies {
        size: 16,
        group: CELLS,
        tie: Tie::Bond,
        sharing: true,
        in_step: false,
        knowing: false,
        physiology: sociable(),
        limit: 6_000,
        pasture: Pasture {
            foods,
            preys,
            famine,
            ..Pasture::default()
        },
        trades: Some(Trades {
            gain: 1.5,
            born: &[],
            calling: Some(calling),
            nerves: true,
        }),
    };
    let land = |name, bodies, calling, keeps_well| Land {
        name,
        bodies,
        calling,
        keeps_well,
    };
    [
        land("long famines", bodies(10, 8, 1_800), 0.0, false),
        land("few prey", bodies(0, 4, 1_000), 0.0, false),
        land("trades, keep well", bodies(0, 4, 1_000), 1.0, true),
    ]
}

/// Cells that are stuck from birth and give nothing.
fn ancestors(land: &Land) -> Vec<Body> {
    let cell = Genes {
        stick: 1.0,
        give: 0.0,
        calling: land.calling,
        mix: [1.0; 3],
        keeps_well: land.keeps_well,
    };
    vec![[cell; CELLS]; POPULATION]
}

fn look(bodies: &[Body], lived: &[[Member; CELLS]]) -> [f32; 3] {
    let mean = |body: &Body| body.iter().map(|cell| cell.give).sum::<f32>() / CELLS as f32;
    let differ = |body: &Body| {
        let mean = mean(body);
        body.iter()
            .map(|cell| (cell.give - mean).powi(2))
            .sum::<f32>()
            / CELLS as f32
    };
    let count = bodies.len() as f32;
    let alive = lived.iter().flatten().filter(|cell| !cell.died).count() as f32;
    [
        bodies.iter().map(mean).sum::<f32>() / count,
        (bodies.iter().map(differ).sum::<f32>() / count).sqrt(),
        alive / (count * CELLS as f32),
    ]
}

/// Mean of the last 10 generations before `end`.
fn last(course: &Course, end: usize, what: usize) -> f32 {
    let some = &course[end.saturating_sub(10)..end];
    some.iter().map(|now| now[what]).sum::<f32>() / some.len() as f32
}

/// Mean and half of the 95% interval (Student for 16, a little wide for more).
fn mean(values: &[f32]) -> String {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / (n - 1.0);
    format!("{mean:5.2} ±{:4.2}", 2.13 * (spread / n).sqrt())
}

/// Nobody is judged: lives do not matter, a step is enough.
fn chance(first: u64, generations: usize) {
    println!("\nGiving left to chance, 500 lineages");
    let land = &lands()[0];
    for (name, origin) in [
        ("egg", Origin::Egg),
        ("cutting", Origin::Cutting),
        ("mixture", Origin::Mixture),
    ] {
        let seeds: Vec<u64> = (first..first + 500).collect();
        let courses = in_parallel(&seeds, |&seed| {
            let offspring = Offspring {
                bodies: Bodies {
                    limit: 1,
                    ..land.bodies
                },
                judged: Judged::Nobody,
                origin,
                energy_counts: false,
                population: POPULATION,
                generations: 4 * generations,
            };
            let mut course = Course::new();
            offspring.run(seed, ancestors(land), |_, bodies, lived| {
                course.push(look(bodies, lived));
            });
            course
        });
        let after = [1, 2, 4].map(|times| {
            let end = times * generations;
            let ends: Vec<f32> = courses.iter().map(|course| last(course, end, 0)).collect();
            format!("after {end}: {}", mean(&ends))
        });
        println!("  {name:<10}{}", after.join("   "));
    }
}

fn evolve(first: u64, lineages: u64, generations: usize) {
    let lands = lands();
    let mut kinds: Vec<(usize, usize)> = (0..lands.len())
        .flat_map(|land| (CELL..=MIXTURE).map(move |way| (land, way)))
        .collect();
    kinds.extend([(0, CELL_LENGTH), (0, BODY_LENGTH)]);
    let jobs: Vec<(usize, u64)> = (0..kinds.len())
        .flat_map(|kind| (first..first + lineages).map(move |seed| (kind, seed)))
        .collect();
    let courses = in_parallel(&jobs, |&(kind, seed)| {
        let (land, way) = (&lands[kinds[kind].0], &WAYS[kinds[kind].1]);
        let offspring = Offspring {
            bodies: land.bodies,
            judged: way.judged,
            origin: way.origin,
            energy_counts: way.energy_counts,
            population: POPULATION,
            generations,
        };
        let mut course = Course::new();
        offspring.run(seed, ancestors(land), |_, bodies, lived| {
            course.push(look(bodies, lived));
        });
        course
    });
    let of = |land: usize, way: usize| {
        let kind = kinds
            .iter()
            .position(|kind| *kind == (land, way))
            .expect("a kind that was run");
        &courses[kind * lineages as usize..][..lineages as usize]
    };
    println!("\nMean of the last 10 of {generations} generations");
    println!("  {:<26}give         apart in a body  alive", "");
    for (at, land) in lands.iter().enumerate() {
        println!("  {}", land.name);
        for (_, way) in kinds.iter().filter(|kind| kind.0 == at) {
            let mine = of(at, *way);
            let end = |what: usize| {
                mean(
                    &mine
                        .iter()
                        .map(|course| last(course, generations, what))
                        .collect::<Vec<_>>(),
                )
            };
            println!(
                "    {:<24}{}  {}      {}",
                WAYS[*way].name,
                end(0),
                end(1),
                end(2)
            );
            let step = (generations / 8).max(1);
            let course = (0..generations).step_by(step).map(|generation| {
                let all = mine.iter().map(|course| course[generation][0]);
                format!("{:.2}", all.sum::<f32>() / lineages as f32)
            });
            println!(
                "      give every {step}: {}",
                course.collect::<Vec<_>>().join(" ")
            );
        }
    }
    println!("\nDifferences, lineage by lineage (same seed): giving | part alive");
    for (at, land) in lands.iter().enumerate() {
        println!("  {}", land.name);
        let minus = |a: usize, b: usize| {
            let by = |what: usize| {
                let pairs = of(at, a).iter().zip(of(at, b));
                let far =
                    pairs.map(|(a, b)| last(a, generations, what) - last(b, generations, what));
                mean(&far.collect::<Vec<_>>())
            };
            println!(
                "    {:<24}- {:<24}{} | {}",
                WAYS[a].name,
                WAYS[b].name,
                by(0),
                by(2)
            );
        };
        minus(BODY, CELL);
        minus(BODY, BEST);
        minus(BODY, CUTTING);
        minus(CUTTING, MIXTURE);
        if at == 0 {
            minus(BODY_LENGTH, CELL_LENGTH);
        }
    }
}
