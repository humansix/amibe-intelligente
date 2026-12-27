//! Lineages that pass on links at birth, the way links learn, or both, in a world that changes or not.
//! While it runs, open target/lineages.html in a browser: it follows the run, and needs no network.
//!
//!     cargo run --release --example lineages -- [first seed] [lineages] [generations] [cells]

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use amibe_intelligente::gestures::shore;
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::lineage::{Genes, Lineage, SETTINGS, Way, World, worth};
use amibe_intelligente::nerves::ENGRAVED;
use amibe_intelligente::phrase::{By, Phrase, both};
use serde_json::{Value, json};

const STEPS: usize = 6_000;
/// Parts of a life, to see it change.
const PARTS: usize = 6;
/// Lives of each body of the last generation, on new lands: half with each grip.
const TRIALS: u64 = 4;
/// Steps between two images, generations between two bodies shown.
const EVERY: usize = 4;
const SHOWN: usize = 5;

const GENES: Way = Way {
    sketch: true,
    learns: false,
};
const LEARNING: Way = Way {
    sketch: false,
    learns: true,
};
const BOTH: Way = Way {
    sketch: true,
    learns: true,
};

/// Student's, for 95%, by number of values from 2.
const STUDENT: [f32; 9] = [12.71, 4.30, 3.18, 2.78, 2.57, 2.45, 2.36, 2.31, 2.26];

/// Mean and 95% margin.
fn mean(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0).max(1.0);
    let wide = STUDENT.get(values.len().wrapping_sub(2)).unwrap_or(&2.2);
    (mean, wide * (spread / n).sqrt())
}

/// Half a life of one body, to watch.
fn scene(genes: &Genes, lineage: &Lineage, generation: usize, seed: u64) -> Value {
    let land = shore();
    let mut path = Vec::new();
    let (mut items, mut moved): (Vec<[f32; 2]>, Vec<Value>) = (Vec::new(), Vec::new());
    let (mut kinds, mut step, mut open) = (Vec::new(), 0, None);
    let swapped = lineage.world == World::Drawn && seed.is_multiple_of(2);
    let long = (1, STEPS / 2);
    genes.live(lineage, &land, seed, long, |seen| {
        let foods = seen
            .foods
            .iter()
            .map(|i| (i.at, usize::from(i.food == swapped)));
        let all: Vec<_> = foods
            .chain(seen.poisons.iter().map(|i| (i.at, 2)))
            .collect();
        if items.is_empty() {
            items = all.iter().map(|&((x, y), _)| [x, y]).collect();
            kinds = all
                .iter()
                .map(|&((x, y), kind)| json!([x, y, kind]))
                .collect();
        }
        for (index, (&((x, y), kind), old)) in all.iter().zip(&mut items).enumerate() {
            if *old != [x, y] {
                *old = [x, y];
                let how = if kind == 2 {
                    2
                } else {
                    usize::from(open != Some(kind == 0))
                };
                moved.push(json!([step / EVERY, index, x, y, how]));
            }
        }
        if step % EVERY == 0 {
            path.push(json!([seen.at.0, seen.at.1, seen.open == Some(true)]));
        }
        // An item reached now is seen gone at the next step.
        open = seen.open;
        step += 1;
    });
    json!({"side": land.side, "generation": generation, "swapped": swapped, "items": kinds, "moved": moved, "path": path})
}

struct Row {
    name: &'static str,
    lineage: Lineage,
}

/// What a page shows of a row: its curves so far, and one body.
struct Shown {
    curves: Vec<Vec<f32>>,
    scene: Value,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lineages, generations, cells) =
        (number(330_000), number(8), number(200) as usize, number(2));
    assert!((1..=2).contains(&cells), "one cell or two");
    let by = if cells == 1 {
        By::Senses
    } else {
        By::Substances
    };
    let base = Lineage {
        phrase: Phrase {
            pushes: by,
            grip: by,
            memory: ENGRAVED,
            ..both(4)
        },
        way: BOTH,
        world: World::Drawn,
        bodies: 48,
        parents: 12,
        lives: 2,
        steps: STEPS,
        mutates: 0.02,
        mutation: 3.0,
        shift: 0.03,
        selected: true,
    };
    let row = |name, world, way, selected| Row {
        name,
        lineage: Lineage {
            world,
            way,
            selected,
            ..base
        },
    };
    use World::{Drawn, Stable, Turned};
    let rows = [
        row("genes", Drawn, GENES, true),
        row("learning", Drawn, LEARNING, true),
        row("both", Drawn, BOTH, true),
        row("genes", Stable, GENES, true),
        row("learning", Stable, LEARNING, true),
        row("both", Stable, BOTH, true),
        row("both, parents at random", Drawn, BOTH, false),
        Row {
            name: "both, learning set by hand",
            lineage: Lineage { shift: 0.0, ..base },
        },
    ];
    let empty = || Shown {
        curves: vec![Vec::new(); lineages as usize],
        scene: Value::Null,
    };
    let shown: Vec<Mutex<Shown>> = rows.iter().map(|_| Mutex::new(empty())).collect();
    let write = || {
        let rows: Vec<Value> = rows
            .iter()
            .zip(&shown)
            .map(|(row, shown)| {
                let shown = shown.lock().expect("a page");
                let world = if row.lineage.world == Drawn { "drawn" } else { "stable" };
                json!({"way": row.name, "world": world, "curves": shown.curves, "scene": shown.scene})
            })
            .collect();
        let data = json!({"generations": generations, "rows": rows});
        // Whole at once: the page may be reading.
        std::fs::write("target/lineages.tmp", format!("lineages({data})"))
            .and_then(|()| std::fs::rename("target/lineages.tmp", "target/lineages.js"))
            .expect("target/ can be written");
    };
    std::fs::write("target/lineages.html", include_str!("page.html"))
        .expect("target/ can be written");
    write();

    // The slowest first, one lineage at a time on each core.
    let jobs: Vec<(usize, u64)> = (0..lineages)
        .flat_map(|l| [2, 5, 7, 1, 4, 6, 0, 3].map(|r| (r, l)))
        .collect();
    let done = AtomicBool::new(false);
    let bodies = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                write();
                std::thread::park_timeout(Duration::from_secs(2));
            }
        });
        let bodies = in_parallel(&jobs, |&(r, l)| {
            let lineage = &rows[r].lineage;
            let mut generation = 0;
            lineage.run(&shore(), first + l, generations, |bodies, worth| {
                let last = generation + 1 == generations;
                let scene = (l == 0 && (generation % SHOWN == 0 || last)).then(|| {
                    scene(
                        &bodies[0],
                        lineage,
                        generation,
                        generation as u64 / SHOWN as u64,
                    )
                });
                let mut shown = shown[r].lock().expect("a page");
                shown.curves[l as usize].push(worth * 1_000.0 / STEPS as f32);
                if let Some(scene) = scene {
                    shown.scene = scene;
                }
                generation += 1;
            })
        });
        done.store(true, Ordering::Relaxed);
        bodies
    });
    write();

    println!("{lineages} lineages from seed {first}, {generations} generations, {cells} cells.");
    println!(
        "The last generation on new lands. Per 1,000 steps: worth (margin over lineages), foods reached;"
    );
    println!("right grips in 100; worth in each sixth of life.\n");
    let of = |r: usize| -> Vec<&Vec<Genes>> {
        let all = jobs.iter().zip(&bodies);
        all.filter(|((row, _), _)| *row == r)
            .map(|(_, b)| b)
            .collect()
    };
    let judge = |name: &str, all: &[Vec<Genes>], way: Way, world: World| {
        let jobs: Vec<(usize, usize, u64)> = (0..all.len())
            .flat_map(|l| (0..all[l].len()).flat_map(move |b| (0..TRIALS).map(move |t| (l, b, t))))
            .collect();
        let lives = in_parallel(&jobs, |&(l, b, t)| {
            let seed = (first << 24) + ((l as u64) << 16) + b as u64 * TRIALS + t;
            let long = (PARTS, STEPS / PARTS);
            all[l][b].live(
                &Lineage { way, world, ..base },
                &shore(),
                seed,
                long,
                |_| {},
            )
        });
        let per = |lives: usize| 1_000.0 / (lives * STEPS) as f32;
        let each: Vec<f32> = lives
            .chunks(lives.len() / all.len())
            .map(|lives| lives.iter().map(worth).sum::<f32>() * per(lives.len()))
            .collect();
        let (worthy, margin) = mean(&each);
        let sum = |counts: fn(&amibe_intelligente::phrase::Told) -> &Vec<u32>, part: usize| {
            lives.iter().map(|l| counts(l)[part]).sum::<u32>() as f32
        };
        let whole = |counts| (0..PARTS).map(|part| sum(counts, part)).sum::<f32>();
        let (reached, right) = (whole(|l| &l.arrivals), whole(|l| &l.right));
        print!(
            "{name:<42}{worthy:>6.1} ±{margin:<4.1}{:>6.1}{:>5.0}  ",
            reached * per(lives.len()),
            100.0 * right / reached
        );
        for part in 0..PARTS {
            let worth = 0.3 * sum(|l| &l.arrivals, part) + 0.7 * sum(|l| &l.right, part)
                - sum(|l| &l.poisons, part);
            print!("{:>6.1}", worth * per(lives.len()) * PARTS as f32);
        }
        println!();
        println!("{:>42}{each:>6.1?}", "each lineage ");
    };
    for (r, row) in rows.iter().enumerate() {
        let world = if row.lineage.world == Drawn {
            "drawn"
        } else {
            "stable"
        };
        let mine: Vec<Vec<Genes>> = of(r).into_iter().cloned().collect();
        judge(
            &format!("{world}: {}", row.name),
            &mine,
            row.lineage.way,
            row.lineage.world,
        );
        if row.name == "both" {
            let world = row.lineage.world;
            let other = if world == Drawn { Stable } else { Drawn };
            judge("   the same, unable to learn", &mine, GENES, world);
            // What learns: the setting of the rate is erased.
            for (name, setting) in [("grip", 2), ("nose and pushes", 0)] {
                let mut fixed = mine.clone();
                for genes in fixed.iter_mut().flatten() {
                    genes.settings[setting] = 0.0;
                }
                let name = format!("   the same, {name} unable to learn");
                judge(&name, &fixed, BOTH, world);
            }
            judge("   the same, without their sketch", &mine, LEARNING, world);
            judge("   the same, in the other world", &mine, BOTH, other);
            judge("   the same, pushes turned", &mine, BOTH, Turned);
        }
    }
    println!("\nSettings of the last generation, mean and margin over lineages:");
    for (r, row) in rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row.lineage.way.learns)
    {
        print!(
            "{:<7}{:<26}",
            if row.lineage.world == Drawn {
                "drawn"
            } else {
                "stable"
            },
            row.name
        );
        for (i, (name, ..)) in SETTINGS.iter().enumerate() {
            let each: Vec<f32> = of(r)
                .iter()
                .map(|b| b.iter().map(|g| g.settings[i]).sum::<f32>() / b.len() as f32)
                .collect();
            let (mean, margin) = mean(&each);
            print!(" {name} {mean:.3}±{margin:.3}");
        }
        println!();
        for (name, i) in [("rate", 0), ("grip rate", 2)] {
            let each = of(r)
                .into_iter()
                .map(|b| b.iter().map(|g| g.settings[i]).sum::<f32>() / b.len() as f32);
            println!(
                "{:>33} {:>6.2?}",
                format!("{name}, each lineage"),
                each.collect::<Vec<_>>()
            );
        }
    }
}
