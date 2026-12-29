//! What is a learned body worth once woken up on another land? Writes target/wake.html.
//!
//!     cargo run --release --example wake -- [first seed] [lives]
//!
//! Or one body whose life goes on at each run, kept in target/wake.db:
//!
//!     cargo run --release --example wake -- live [name]

use std::path::Path;
use std::time::Instant;

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::{Keeps, Living, Told, body};
use amibe_intelligente::storage::persistence::{Error, Keep, Store};

/// Steps learned before being saved.
const LEARNS: usize = 160_000;
const PERIODS: usize = 20;
const PERIOD: usize = 4_000;

/// Mean, and half the width of its 95% interval.
fn margin(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    // Student's t, close enough from 16 lives.
    let t = 1.96 + 2.4 / (n - 1.0) + 3.0 / (n - 1.0).powi(2);
    (mean, t * (spread / n).sqrt())
}

fn remove(path: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

/// Wakes a body up, lives 50,000 steps and saves it. It is born at the first run.
async fn go_on(name: &str) -> Result<(), Error> {
    std::fs::create_dir_all("target")?;
    let store = Store::open("target/wake.db")?;
    let mut living = match store.wake::<Living>(name).await? {
        Some(living) => {
            println!("{name} wakes up after {} steps.", living.age());
            living
        }
        None => {
            println!("{name} is born.");
            body().born(&shore(), rand::random())
        }
    };
    for _ in 0..5 {
        let told = living.live((1, 10_000), None, |_| {});
        store.keep(name, &living)?;
        let (held, reached) = (told.held[0] as f32 / 10.0, told.reached[0] as f32 / 10.0);
        println!(
            "   step {:>8}: {held:>5.1} foods held well per 1,000 steps, of {reached:.1} reached",
            living.age()
        );
    }
    store.flush().await?;
    println!("Saved in target/wake.db. Run it again to go on.");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "live") {
        return go_on(args.get(1).map_or("one", String::as_str)).await;
    }
    let number = |i: usize, default: u64| {
        args.get(i)
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(0, 395_000), number(1, 32));
    let seeds: Vec<u64> = (first..first + lives).collect();
    println!("{lives} bodies from seed {first}, saved after {LEARNS} steps.");

    let learned: Vec<Living> = in_parallel(&seeds, |&seed| {
        let mut living = body().born(&shore(), seed);
        living.live((1, LEARNS), None, |_| {});
        living
    });
    let path = std::env::temp_dir().join(format!("amibe-wake-{}.db", std::process::id()));
    remove(&path);
    let store = Store::open(&path)?;
    let start = Instant::now();
    for (seed, living) in seeds.iter().zip(&learned) {
        store.keep(&seed.to_string(), living)?;
    }
    store.flush().await?;
    let saving = start.elapsed().as_secs_f64() * 1_000.0 / lives as f64;
    drop(store);
    let store = Store::open(&path)?;
    let start = Instant::now();
    let mut woken: Vec<Living> = Vec::new();
    for seed in &seeds {
        woken.push(store.wake(&seed.to_string()).await?.expect("saved"));
    }
    let waking = start.elapsed().as_secs_f64() * 1_000.0 / lives as f64;
    let long: usize = learned
        .iter()
        .map(|living| serde_json::to_string(living).expect("text").len())
        .sum();
    println!(
        "Saved in {saving:.2} ms and woken up in {waking:.2} ms per body, {} bytes each.",
        long as u64 / lives
    );
    let pairs: Vec<(Living, Living)> = learned.into_iter().zip(woken.iter().cloned()).collect();
    let same = in_parallel(&pairs, |(never, woken)| {
        let (mut never, mut woken) = (never.clone(), woken.clone());
        never.live((1, 20_000), None, |_| {});
        woken.live((1, 20_000), None, |_| {});
        never == woken
    });
    let same = same.into_iter().filter(|same| *same).count();
    println!("{same} of {lives} live the next 20,000 steps exactly as if they had never stopped.");
    drop(store);
    remove(&path);

    println!(
        "\nFoods held well per 1,000 steps on a land never seen: steps 1 to 4,000, 1 to 20,000,"
    );
    println!("20,001 to 40,000, 60,001 to 80,000, and all.");
    let keeps = |acts, choices, meanings| {
        Some(Keeps {
            acts,
            choices,
            meanings,
        })
    };
    let rows = [
        ("newborn", None),
        ("same meanings, woken", keeps(true, true, true)),
        ("others, woken", keeps(true, true, false)),
        ("others, keeps its acts", keeps(true, false, false)),
        ("others, keeps its choices", keeps(false, true, false)),
    ];
    let mut all: Vec<Vec<f32>> = Vec::new();
    let mut data = Vec::new();
    for (name, keeps) in rows {
        let jobs: Vec<usize> = (0..lives as usize).collect();
        let told: Vec<Told> = in_parallel(&jobs, |&i| {
            // Seeds of lands where none of them learned.
            let seed = first + 1_000 + i as u64;
            let mut living = match keeps {
                None => body().born(&shore(), seed),
                Some(keeps) => woken[i].clone().settles(&shore(), seed, keeps),
            };
            living.live((PERIODS, PERIOD), None, |_| {})
        });
        print!("   {name:<26}");
        let mut numbers = Vec::new();
        for periods in [0..1, 0..5, 5..10, 15..20, 0..PERIODS] {
            let long = (periods.len() * PERIOD) as f32 / 1_000.0;
            let each: Vec<f32> = told
                .iter()
                .map(|t| t.held[periods.clone()].iter().sum::<u32>() as f32 / long)
                .collect();
            let (mean, margin) = margin(&each);
            print!("{mean:>6.1} ±{margin:<4.1}");
            numbers.push([mean, margin]);
        }
        println!();
        let curve: Vec<f32> = (0..PERIODS)
            .map(|p| {
                told.iter().map(|t| t.held[p]).sum::<u32>() as f32 * 1_000.0
                    / (lives as usize * PERIOD) as f32
            })
            .collect();
        data.push(serde_json::json!({ "numbers": numbers, "curve": curve }));
        let whole =
            |t: &Told| t.held.iter().sum::<u32>() as f32 * 1_000.0 / (PERIODS * PERIOD) as f32;
        all.push(told.iter().map(whole).collect());
    }
    println!("\nMore than a newborn on the same land, over all steps:");
    for (row, (name, _)) in rows.iter().enumerate().skip(1) {
        let gains: Vec<f32> = all[row].iter().zip(&all[0]).map(|(a, b)| a - b).collect();
        let (mean, margin) = margin(&gains);
        println!("   {name:<26}{mean:>+6.1} ±{margin:<4.1}");
    }
    let gains: Vec<f32> = all[3].iter().zip(&all[2]).map(|(a, b)| a - b).collect();
    let (mean, margin) = margin(&gains);
    println!("Keeping its acts only, more than keeping all: {mean:+.1} ±{margin:.1}");
    let data = serde_json::to_string(&data)?;
    std::fs::create_dir_all("target")?;
    let page = include_str!("page.html").replace("/* data */ null", &data);
    std::fs::write("target/wake.html", page)?;
    Ok(())
}
