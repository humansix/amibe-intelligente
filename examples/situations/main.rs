//! Can a body find by itself which situation it is in? Writes target/situations.html.
//!
//!     cargo run --release --example situations -- [first seed] [lives]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::{
    Body, Event, HEEDS, Hears, Heed, MOMENTS, MORE_MOMENTS, body,
};
use amibe_intelligente::worlds::situations::{FINDS, Finds};

const PERIOD: usize = 10_000;
/// Periods with four kinds of moments, then with two more.
const FEW: usize = 12;
const MORE: usize = 8;
/// More than any body has.
const MEMORIES: usize = 24;

type Seen = [[u32; MEMORIES]; MORE_MOMENTS];

struct Life {
    /// Foods held well per 1,000 steps, by period.
    held: Vec<f32>,
    /// The same in the four first kinds of moments, in the four last periods.
    old: f32,
    /// Share of steps, in percent, where the memory called up is the one of this kind of moment and of no other.
    /// In the four last periods with few kinds of moments, then with more.
    knows: [f32; 2],
    memories: [f32; 2],
    /// Steps by kind of moment and memory in the four last periods.
    seen: Seen,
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

/// Each kind of moment has the memory it calls up most, if that memory is called up most by it.
fn known(seen: &Seen) -> f32 {
    let mut good = 0;
    for (moment, by_memory) in seen.iter().enumerate() {
        let memory = (0..MEMORIES)
            .max_by_key(|&m| by_memory[m])
            .expect("memories");
        let most = (0..MORE_MOMENTS).max_by_key(|&other| seen[other][memory]);
        if most == Some(moment) {
            good += by_memory[memory];
        }
    }
    good as f32 * 100.0 / seen.iter().flatten().sum::<u32>() as f32
}

fn live(body: Body, seed: u64) -> Life {
    let mut living = body.born(&shore(), seed);
    let mut held = Vec::new();
    let (mut knows, mut memories) = ([0.0; 2], [0.0; 2]);
    let (mut old, mut long, mut last) = (0, 0, [[0; MEMORIES]; MORE_MOMENTS]);
    for (half, periods) in [FEW, MORE].into_iter().enumerate() {
        if half == 1 {
            living.happens(Event::Arrivals);
        }
        held.extend(living.live((periods - 4, PERIOD), None, |_| {}).held);
        let mut seen: Seen = [[0; MEMORIES]; MORE_MOMENTS];
        (old, long) = (0, 0);
        let told = living.live((4, PERIOD), None, |scene| {
            seen[scene.moment][scene.taken] += 1;
            if scene.moment < MOMENTS {
                old += scene.held;
                long += 1;
            }
        });
        held.extend(told.held);
        knows[half] = known(&seen);
        // Those called up at least 1% of the time.
        let used = |&m: &usize| seen.iter().map(|by| by[m]).sum::<u32>() >= 4 * PERIOD as u32 / 100;
        memories[half] = (0..MEMORIES).filter(used).count() as f32;
        last = seen;
    }
    Life {
        held: held
            .iter()
            .map(|&held| held as f32 * 1_000.0 / PERIOD as f32)
            .collect(),
        old: old as f32 * 1_000.0 / long as f32,
        knows,
        memories,
        seen: last,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(430_000), number(32));
    let finds = |p: Finds| Body {
        finds: Some(p),
        ..body()
    };
    // With one memory for all, better learn and forget faster.
    let fast = Hears::Own(Heed {
        loud: 0.6,
        swayed: 1.6,
        forgetting: [0.01, 0.01],
        ..HEEDS
    });
    let rows = [
        ("told", body()),
        ("finds", finds(FINDS)),
        ("finds, 3 memories", finds(Finds { most: 3, ..FINDS })),
        (
            "24 memories, drawn",
            finds(Finds {
                most: 24,
                drawn: true,
                ..FINDS
            }),
        ),
        (
            "judges step by step",
            finds(Finds {
                hasty: true,
                ..FINDS
            }),
        ),
        (
            "makes them so too",
            finds(Finds {
                lately: 1.0,
                near: 0.66,
                patience: 6,
                ..FINDS
            }),
        ),
        (
            "one memory for all",
            Body {
                hears: fast,
                ..finds(Finds { most: 1, ..FINDS })
            },
        ),
        (
            "finds, no blur",
            finds(Finds {
                noise: 0.0,
                ..FINDS
            }),
        ),
        (
            "finds, blur x2",
            finds(Finds {
                noise: 2.0,
                ..FINDS
            }),
        ),
    ];
    println!(
        "{lives} lives from seed {first}: {FEW} periods of {PERIOD} steps with {MOMENTS} kinds of moments, then {MORE} with {MORE_MOMENTS}."
    );
    println!(
        "Foods held well per 1,000 steps: periods 1 to 4, 9 to 12, 13 to 16, 17 to 20, then less than told over"
    );
    println!(
        "the whole life. In periods 17 to 20, foods in the 4 first kinds of moments. Then % of steps where the"
    );
    println!(
        "moment is known for what it is, and memories in use, in periods 9 to 12 and 17 to 20.\n"
    );
    let seeds: Vec<u64> = (first..first + lives).collect();
    let mut data = Vec::new();
    let mut told: Vec<f32> = Vec::new();
    for (name, body) in rows {
        let all = in_parallel(&seeds, |&seed| live(body, seed));
        let mean = |held: &[f32]| held.iter().sum::<f32>() / held.len() as f32;
        let of = |from: usize, to: usize| -> Vec<f32> {
            all.iter().map(|life| mean(&life.held[from..to])).collect()
        };
        let whole = of(0, FEW + MORE);
        if told.is_empty() {
            told.clone_from(&whole);
        }
        let less: Vec<f32> = whole.iter().zip(&told).map(|(a, b)| a - b).collect();
        let columns = [
            of(0, 4),
            of(8, 12),
            of(12, 16),
            of(16, 20),
            less,
            all.iter().map(|life| life.old).collect(),
            all.iter().map(|life| life.knows[0]).collect(),
            all.iter().map(|life| life.knows[1]).collect(),
            all.iter().map(|life| life.memories[0]).collect(),
            all.iter().map(|life| life.memories[1]).collect(),
        ];
        print!("{name:<22}");
        let mut numbers = Vec::new();
        for values in &columns {
            let (mean, margin) = margin(values);
            print!("{mean:>6.1} ±{margin:<4.1}");
            numbers.push([mean, margin]);
        }
        println!();
        let curve: Vec<f32> = (0..FEW + MORE)
            .map(|p| all.iter().map(|life| life.held[p]).sum::<f32>() / lives as f32)
            .collect();
        data.push(serde_json::json!({ "name": name, "numbers": numbers, "curve": curve, "seen": all[0].seen }));
    }
    let data = serde_json::to_string(&data).expect("numbers");
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace("/* data */ null", &data);
    std::fs::write("target/situations.html", page).expect("page");
}
