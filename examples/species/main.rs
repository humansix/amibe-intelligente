//! Do whole bodies get better from generation to generation, and fit their world? Writes target/species.html, which
//! follows the run.
//!
//!     cargo run --release --example species -- [first seed] [lineages] [generations]

use amibe_intelligente::base::dice::Dice;
use amibe_intelligente::genes::species::{
    COSTS, GENES, Genes, Life, STRUCTURE, Species, World, best, live, unable_to_learn,
};
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::Body;
use rand::SeedableRng;
use serde_json::{Value, json};

const STEPS: usize = 40_000;
const BODIES: usize = 32;
const PARENTS: usize = 8;
/// Lives of each body before it is judged, on the same lands as the others.
const LIVES: usize = 2;
const MUTATION: f32 = 0.04;
/// Lives of each of the parents at the end, on lands never seen.
const TRIALS: usize = 4;
const WORLDS: [World; 2] = [World::Calm, World::Restless];

type Bodies = Vec<Genes>;

/// Mean, and half the width of its 95% interval, over lineages (Student's t).
fn margin(values: &[f32]) -> [f32; 2] {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    if values.len() < 2 {
        return [mean, f32::NAN];
    }
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    const T: [f32; 15] = [
        12.71, 4.30, 3.18, 2.78, 2.57, 2.45, 2.36, 2.31, 2.26, 2.23, 2.20, 2.18, 2.16, 2.14, 2.13,
    ];
    let t = T.get(values.len() - 2).copied().unwrap_or(2.0);
    [mean, t * (spread / n).sqrt()]
}

fn mean(values: impl Iterator<Item = f32>) -> f32 {
    let (sum, n) = values.fold((0.0, 0), |(sum, n), v| (sum + v, n + 1));
    sum / n as f32
}

/// Each body lives `lives` lives, on lands that follow the first one of its group. All groups at once.
fn try_all(groups: &[(Vec<Body>, World, u64)], lives: usize) -> Vec<Vec<Vec<Life>>> {
    let mut jobs = Vec::new();
    for (bodies, world, first) in groups {
        for body in bodies {
            jobs.extend((0..lives as u64).map(|life| (*body, *world, first + life)));
        }
    }
    let land = shore();
    let lived = in_parallel(&jobs, |(body, world, seed)| {
        live(body, *world, &land, *seed, STEPS)
    });
    let mut lived = lived.chunks(lives).map(<[Life]>::to_vec);
    groups
        .iter()
        .map(|(bodies, ..)| lived.by_ref().take(bodies.len()).collect())
        .collect()
}

fn worths(groups: &[(Bodies, World, u64)], lives: usize) -> Vec<Vec<f32>> {
    let groups: Vec<_> = groups
        .iter()
        .map(|(all, world, first)| (all.iter().map(Genes::body).collect(), *world, *first))
        .collect();
    let of = |lives: &Vec<Life>| mean(lives.iter().map(|life| life.worth(COSTS)));
    try_all(&groups, lives)
        .iter()
        .map(|bodies| bodies.iter().map(of).collect())
        .collect()
}

/// Set by hand again, for a short life where cells cost: found by the review of this experiment, with one and a
/// half times the lives of a lineage.
fn adapted(world: World) -> Genes {
    let mut values = Genes::by_hand(false).values();
    match world {
        World::Calm => values[1] = 1.0,
        World::Restless => {
            for (gene, value) in [(5, 1.58), (6, 1.10), (7, 0.05), (8, 0.144)] {
                values[gene] = value;
            }
        }
    }
    Genes::of(values)
}

/// The best of bodies drawn at random, with as many lives as a lineage. In each round the best quarter is kept, and
/// lives more.
fn searched(seeds: &[u64], generations: usize) -> Vec<Vec<Bodies>> {
    let budget = generations * BODIES * LIVES;
    let mut left: Vec<(Bodies, World, u64)> = Vec::new();
    for world in WORLDS {
        for seed in seeds {
            let mut dice = Dice::seed_from_u64(seed ^ 0xbad);
            let drawn = (0..budget * 2 / 5)
                .map(|_| Genes::drawn(&mut dice))
                .collect();
            left.push((drawn, world, 1 << 41 | seed << 16));
        }
    }
    let mut spent = 0;
    for lives in [1, 2, 8, 32] {
        spent += lives * left[0].0.len();
        let worths = worths(&left, lives);
        for ((bodies, _, first), worths) in left.iter_mut().zip(worths) {
            *bodies = best(bodies, &worths, (bodies.len() / 4).max(PARENTS));
            *first += 1 << 12;
        }
    }
    assert!(spent == budget || generations != 25, "{spent} {budget}");
    let mut left = left.into_iter().map(|(bodies, ..)| bodies);
    WORLDS
        .iter()
        .map(|_| left.by_ref().take(seeds.len()).collect())
        .collect()
}

fn write(data: &Value, done: bool) {
    let page = include_str!("page.html")
        .replace("/* data */ null", &data.to_string())
        .replace(
            "<!-- refresh -->",
            if done {
                ""
            } else {
                "<meta http-equiv=\"refresh\" content=\"15\">"
            },
        );
    std::fs::create_dir_all("target").expect("target");
    std::fs::write("target/species.part", page)
        .and_then(|()| std::fs::rename("target/species.part", "target/species.html"))
        .expect("target/ can be written");
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lineages, generations) = (number(470_000), number(8), number(25) as usize);
    let seeds: Vec<u64> = (first..first + lineages).collect();
    let count = seeds.len();

    // Lineages of the same rank start from the same bodies in both worlds.
    let mut species: Vec<(World, Species)> = WORLDS
        .iter()
        .flat_map(|&world| {
            seeds
                .iter()
                .map(move |&seed| (world, Species::founded(BODIES, PARENTS, MUTATION, seed)))
        })
        .collect();
    let drawn: Vec<Bodies> = species[..count]
        .iter()
        .map(|(_, species)| species.bodies.clone())
        .collect();
    // They reproduce as the others, but whatever their lives were worth.
    let drifted: Vec<Bodies> = seeds
        .iter()
        .map(|&seed| {
            let mut species = Species::founded(BODIES, PARENTS, MUTATION, seed);
            let mut parents = Vec::new();
            for _ in 0..generations {
                species.next_lives();
                // Bodies come in no particular order.
                parents = species.reproduce(&[0.0; BODIES]);
            }
            parents
        })
        .collect();
    let mut curves = vec![vec![Vec::new(); count]; 2];
    let mut parents: Vec<Bodies> = vec![Vec::new(); 2 * count];
    for _ in 0..generations {
        let groups: Vec<_> = species
            .iter_mut()
            .map(|(world, species)| (species.bodies.clone(), *world, species.next_lives()))
            .collect();
        for (i, worths) in worths(&groups, LIVES).iter().enumerate() {
            curves[i / count][i % count].push(mean(worths.iter().copied()));
            parents[i] = species[i].1.reproduce(worths);
        }
        write(
            &json!({ "generations": generations, "curves": curves }),
            false,
        );
    }
    let restless = parents.split_off(count);
    let evolved = [parents, restless];
    let found = searched(&seeds, generations);

    let by_hand = |versions| vec![vec![Genes::by_hand(versions)]; count];
    let mix = |world: usize, structure: bool| -> Vec<Bodies> {
        let hand = Genes::by_hand(world == 1);
        let mix = |genes: &Genes| match structure {
            true => genes.learning_as(&hand),
            false => hand.learning_as(genes),
        };
        evolved[world]
            .iter()
            .map(|all| all.iter().map(mix).collect())
            .collect()
    };
    let both = [true, true];
    let (calm, restless) = ([true, false], [false, true]);
    // The first of them did best in its last trial.
    let first_of = |all: &[Bodies]| -> Vec<Bodies> { all.iter().map(|one| vec![one[0]]).collect() };
    let set = |genes: Genes| vec![vec![genes]; count];
    let rows = [
        ("genes drawn at random", drawn, true, both),
        ("parents at random", drifted, true, both),
        ("set by hand", by_hand(false), true, both),
        ("by hand, with versions", by_hand(true), true, both),
        ("by hand, for calm", set(adapted(World::Calm)), true, both),
        (
            "by hand, for restless",
            set(adapted(World::Restless)),
            true,
            both,
        ),
        ("searched in calm", found[0].clone(), true, both),
        ("searched in restless", found[1].clone(), true, both),
        ("evolved in calm", evolved[0].clone(), true, both),
        ("evolved in restless", evolved[1].clone(), true, both),
        ("first searched", first_of(&found[0]), true, calm),
        ("first searched", first_of(&found[1]), true, restless),
        ("first evolved", first_of(&evolved[0]), true, calm),
        ("first evolved", first_of(&evolved[1]), true, restless),
        ("- unable to learn", evolved[0].clone(), false, calm),
        ("- unable to learn", evolved[1].clone(), false, restless),
        ("- only its structure", mix(0, true), true, calm),
        ("- only its structure", mix(1, true), true, restless),
        ("- only its learning", mix(0, false), true, calm),
        ("- only its learning", mix(1, false), true, restless),
    ];
    let mut groups = Vec::new();
    let mut whose = Vec::new();
    for (row, (_, lineages, learns, worlds)) in rows.iter().enumerate() {
        for (w, &world) in WORLDS.iter().enumerate().filter(|(w, _)| worlds[*w]) {
            for (lineage, genes) in lineages.iter().enumerate() {
                // The same lands for all rows, and as many lives whatever the number of bodies.
                let all = PARENTS * TRIALS;
                for life in 0..all {
                    let body = genes[life % genes.len()].body();
                    let body = if *learns { body } else { unable_to_learn(body) };
                    groups.push((
                        vec![body],
                        world,
                        1 << 42 | seeds[lineage] << 16 | life as u64,
                    ));
                }
                whose.push((row, w));
            }
        }
    }
    let lived: Vec<Life> = try_all(&groups, 1)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    // `[row][world][lineage]`: worth, foods, last quarter, cells, memories.
    let mut told: Vec<[Vec<[f32; 5]>; 2]> = vec![[Vec::new(), Vec::new()]; rows.len()];
    for ((row, world), lives) in whose.iter().zip(lived.chunks(PARENTS * TRIALS)) {
        let of = |what: &dyn Fn(&Life) -> f32| mean(lives.iter().map(what));
        told[*row][*world].push([
            of(&|life| life.worth(COSTS)),
            of(&|life| mean(life.held.iter().copied())),
            of(&|life| life.held[life.held.len() - 1]),
            of(&|life| life.cells as f32),
            of(&|life| life.memories as f32),
        ]);
    }

    println!(
        "{count} lineages per row from seed {first}, {generations} generations. Per 1,000 steps: foods less what the"
    );
    println!(
        "body burns; foods; foods in the last quarter of life. Then cells, and memories used."
    );
    let mut tables = Vec::new();
    for (w, world) in WORLDS.iter().enumerate() {
        println!("\n{world:?}");
        let mut table = Vec::new();
        for ((name, ..), told) in rows.iter().zip(&told) {
            if told[w].is_empty() {
                continue;
            }
            let numbers: Vec<[f32; 2]> = (0..5)
                .map(|i| margin(&told[w].iter().map(|one| one[i]).collect::<Vec<_>>()))
                .collect();
            print!("   {name:<24}");
            for [mean, margin] in &numbers {
                print!("{mean:>6.2} ±{margin:<5.2}");
            }
            println!();
            table.push(json!({ "name": name, "numbers": numbers }));
        }
        tables.push(table);
        let less = |a: usize, b: usize| {
            let pairs = told[a][w].iter().zip(&told[b][w]);
            margin(&pairs.map(|(a, b)| a[0] - b[0]).collect::<Vec<_>>())
        };
        for (name, one, other) in [
            ("genes at random", 8 + w, 0),
            ("parents at random", 8 + w, 1),
            ("set by hand", 8 + w, 2),
            ("by hand, with versions", 8 + w, 3),
            ("by hand, for this world", 8 + w, 4 + w),
            ("searched here", 8 + w, 6 + w),
            ("evolved in the other", 8 + w, 9 - w),
            ("first alone, searched", 12 + w, 10 + w),
        ] {
            let [mean, margin] = less(one, other);
            println!("   evolved here, more than {name:<24}{mean:>6.2} ±{margin:<5.2}");
        }
    }
    println!(
        "\nGenes of the last parents, by lineage: calm, restless, and how far apart from 0 to 1"
    );
    let mut genes = Vec::new();
    for (i, (name, least, most, ratio)) in GENES.into_iter().enumerate() {
        let of = |w: usize| -> Vec<f32> {
            let lineage = |all: &Bodies| mean(all.iter().map(|genes| genes.0[i]));
            evolved[w].iter().map(lineage).collect()
        };
        let (calm, restless) = (of(0), of(1));
        let shown = |values: &[f32]| {
            let [mean, margin] = margin(values);
            let say = |gene: f32| match ratio {
                true => least * (most / least).powf(gene.clamp(0.0, 1.0)),
                false => (least - 0.5 + gene * (most - least + 1.0)).clamp(least, most),
            };
            format!(
                "{:>9.5} ({:.5} to {:.5})",
                say(mean),
                say(mean - margin),
                say(mean + margin)
            )
        };
        let apart: Vec<f32> = calm.iter().zip(&restless).map(|(a, b)| b - a).collect();
        let [far, about] = margin(&apart);
        println!(
            "   {name:<12}{:<38}{:<38}{far:>6.2} ±{about:.2}",
            shown(&calm),
            shown(&restless)
        );
        genes.push(json!({ "name": name, "structure": i < STRUCTURE, "least": least, "most": most, "ratio": ratio, "calm": calm, "restless": restless }));
    }
    write(
        &json!({ "generations": generations, "curves": curves, "tables": tables, "genes": genes }),
        true,
    );
}
