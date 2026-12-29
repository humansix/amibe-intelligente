//! Can a body learn a new meaning without losing the old one? Writes target/meanings.html.
//!
//!     cargo run --release --example meanings -- [first seed] [lives]

use amibe_intelligente::base::dice::Dice;
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::{Body, DOUBTS, Doubt, HEEDS, Hears, Heed, body};
use amibe_intelligente::worlds::situations::FINDS;
use amibe_intelligente::worlds::versions::{TURNS, Turns};
use rand::SeedableRng;
use std::collections::HashSet;

/// Steps between two points of the curves.
const PERIOD: usize = 10_000;
/// Periods before the first turn, between two, and how many turns: to the new meaning, back, and again.
const LEARNS: usize = 10;
const LASTS: usize = 4;
const TURNINGS: usize = 4;
const PERIODS: usize = LEARNS + TURNINGS * LASTS;

struct Life {
    /// Foods held well per 1,000 steps, by period.
    held: Vec<f32>,
    /// The same in the moments whose meaning never turns, in the first period after each turn.
    steady: f32,
    /// Sets of choices used at least once.
    places: f32,
}

/// Mean, and half the width of its 95% interval.
fn margin(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    // Student's t, close enough from 16 lives.
    let t = 1.96 + 2.4 / (n - 1.0) + 3.0 / (n - 1.0).powi(2);
    (mean, t * (spread / n).sqrt())
}

fn live(body: Body, moments: usize, seed: u64) -> Life {
    let mut living = body.born(&shore(), seed);
    // Drawn apart, so that the same moments turn in the same way for all bodies born from this seed.
    let mut dice = Dice::seed_from_u64(seed ^ 0xd0b7);
    let mut used = HashSet::new();
    let mut held = living
        .live((LEARNS, PERIOD), None, |scene| {
            used.insert(scene.taken);
        })
        .held;
    let mut other = living.meanings();
    let which = living.upset(moments, &mut dice);
    let (mut steady, mut long) = (0, 0);
    for turn in 0..TURNINGS {
        if turn > 0 {
            living.turns(&which, &mut other);
        }
        let told = living.live((1, PERIOD), None, |scene| {
            used.insert(scene.taken);
            if !which.contains(&scene.moment) {
                steady += scene.held;
                long += 1;
            }
        });
        held.extend(told.held);
        let told = living.live((LASTS - 1, PERIOD), None, |scene| {
            used.insert(scene.taken);
        });
        held.extend(told.held);
    }
    Life {
        held: held
            .iter()
            .map(|&held| held as f32 * 1_000.0 / PERIOD as f32)
            .collect(),
        steady: steady as f32 * 1_000.0 / long.max(1) as f32,
        places: used.len() as f32,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(450_000), number(32));
    let finds = Body {
        finds: Some(FINDS),
        ..body()
    };
    // On these bodies, better doubt faster than in experiment 27.
    let doubt = Doubt {
        forgets: 0.03,
        ..DOUBTS
    };
    let rows = [
        ("never doubts", finds),
        (
            "wipes out",
            Body {
                hears: Hears::Own(Heed { doubt, ..HEEDS }),
                ..finds
            },
        ),
        (
            "always afresh",
            Body {
                turns: Some(Turns {
                    reuses: false,
                    most: usize::MAX,
                    ..TURNS
                }),
                ..finds
            },
        ),
        (
            "lets them fade",
            Body {
                turns: Some(TURNS),
                ..finds
            },
        ),
        (
            "keeps versions",
            Body {
                turns: Some(TURNS),
                shelves: true,
                ..finds
            },
        ),
        (
            "told all",
            Body {
                warned: true,
                shelves: true,
                ..body()
            },
        ),
    ];
    println!(
        "{lives} lives from seed {first}. Foods held well per 1,000 steps: in the first 40,000 steps of life; in the"
    );
    println!(
        "40,000 steps after meanings turn, turn back, turn again and turn back again; in the 10,000 steps"
    );
    println!(
        "after the last three turns; in all steps after them, more than one that wipes out; in moments that never"
    );
    println!(
        "turn, 10,000 steps after each turn. Then sets of choices, and later, more than versions that fade."
    );
    let mut data = Vec::new();
    for (world, moments) in [
        ("Nothing turns", 0),
        ("Two moments of four turn", 2),
        ("All moments turn", 4),
    ] {
        println!("\n{world}");
        let seeds: Vec<u64> = (first..first + lives).collect();
        let all: Vec<Vec<Life>> = rows
            .iter()
            .map(|(_, body)| in_parallel(&seeds, |&seed| live(*body, moments, seed)))
            .collect();
        let mean = |held: &[f32]| held.iter().sum::<f32>() / held.len() as f32;
        let later = |life: &Life| mean(&life.held[LEARNS + LASTS..]);
        let mut worlds = Vec::new();
        for ((name, _), lived) in rows.iter().zip(&all) {
            let of = |from: usize, to: usize| -> Vec<f32> {
                lived
                    .iter()
                    .map(|life| mean(&life.held[from..to]))
                    .collect()
            };
            let mut columns = vec![of(0, 4)];
            for turn in 0..TURNINGS {
                let from = LEARNS + turn * LASTS;
                columns.push(of(from, from + LASTS));
            }
            let soon = |life: &Life| {
                let turns = life.held[LEARNS + LASTS..].iter().step_by(LASTS);
                turns.sum::<f32>() / (TURNINGS - 1) as f32
            };
            columns.push(lived.iter().map(soon).collect());
            let gains = lived.iter().zip(&all[1]);
            columns.push(
                gains
                    .map(|(one, wipes)| later(one) - later(wipes))
                    .collect(),
            );
            columns.push(lived.iter().map(|life| life.steady).collect());
            columns.push(lived.iter().map(|life| life.places).collect());
            let gains = lived.iter().zip(&all[3]);
            columns.push(
                gains
                    .map(|(one, fades)| later(one) - later(fades))
                    .collect(),
            );
            print!("   {name:<16}");
            let mut numbers = Vec::new();
            for values in &columns {
                let (mean, margin) = margin(values);
                print!("{mean:>6.1} ±{margin:<4.1}");
                numbers.push([mean, margin]);
            }
            println!();
            let curve: Vec<f32> = (0..PERIODS)
                .map(|p| lived.iter().map(|life| life.held[p]).sum::<f32>() / lives as f32)
                .collect();
            worlds.push(serde_json::json!({ "name": name, "numbers": numbers, "curve": curve }));
        }
        data.push(worlds);
    }
    let data = serde_json::to_string(&data).expect("numbers");
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace("/* data */ null", &data);
    std::fs::write("target/meanings.html", page).expect("page");
}
