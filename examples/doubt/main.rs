//! Can a body notice by itself that its world has changed, and forget the right part?
//! Writes target/doubt.html.
//!
//!     cargo run --release --example doubt -- [first seed] [lives]

use amibe_intelligente::base::dice::Dice;
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::{
    Body, DOUBTS, DOUBTS_ALL, Doubt, HEEDS, Hears, Heed, Living, SURE, body,
};
use rand::SeedableRng;

/// Steps between two points of the curves.
const PERIOD: usize = 10_000;
/// Periods before the first change, between two, and how many changes.
const LEARNS: usize = 10;
const LASTS: usize = 4;
const CHANGES: usize = 4;
const PERIODS: usize = LEARNS + CHANGES * LASTS;

/// What is forgotten by hand when the world changes.
#[derive(Clone, Copy)]
enum Forgets {
    Nothing,
    /// Whom to listen to, in the moments that changed.
    Changed,
    /// Whom to listen to, always.
    Choices,
    /// What cells can do as well.
    All,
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

/// Foods held well per 1,000 steps, period by period.
fn live(body: Body, forgets: Forgets, moments: usize, seed: u64) -> Vec<f32> {
    let mut living: Living = body.born(&shore(), seed);
    // Drawn apart, so that the same moments change in the same way for all bodies born from this seed.
    let mut dice = Dice::seed_from_u64(seed ^ 0xd0b7);
    let mut held = living.live((LEARNS, PERIOD), None, |_| {}).held;
    for _ in 0..CHANGES {
        let changed = living.upset(moments, &mut dice);
        if moments > 0 {
            match forgets {
                Forgets::Nothing => {}
                Forgets::Changed => living.forget(&changed),
                Forgets::Choices => living.forget(&[0, 1, 2, 3]),
                Forgets::All => living.starts_over(),
            }
        }
        held.extend(living.live((LASTS, PERIOD), None, |_| {}).held);
    }
    held.iter()
        .map(|&held| held as f32 * 1_000.0 / PERIOD as f32)
        .collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(420_000), number(32));
    let doubts = |doubt: Doubt| Body {
        hears: Hears::Own(Heed { doubt, ..HEEDS }),
        ..body()
    };
    let sure = doubts(SURE);
    let rows = [
        ("never doubts", sure, Forgets::Nothing),
        ("doubts the moment", doubts(DOUBTS), Forgets::Nothing),
        ("doubts all moments", doubts(DOUBTS_ALL), Forgets::Nothing),
        ("by hand, what changed", sure, Forgets::Changed),
        ("by hand, all choices", sure, Forgets::Choices),
        ("by hand, acts as well", sure, Forgets::All),
    ];
    println!(
        "{lives} lives from seed {first}: {} steps to learn, then {CHANGES} changes,",
        LEARNS * PERIOD
    );
    println!(
        "each followed by {} steps. Foods held well per 1,000 steps:",
        LASTS * PERIOD
    );
    println!(
        "while learning, in the 10,000 steps after a change, in all steps after the first one,"
    );
    println!("and there, how much more than a body that never doubts in the same world.");
    let mut data = Vec::new();
    for (world, moments) in [
        ("Nothing changes", 0),
        ("One moment of four changes", 1),
        ("Two moments of four change", 2),
        ("All moments change", 4),
    ] {
        println!("\n{world}");
        let mut worlds = Vec::new();
        let mut usual: Vec<f32> = Vec::new();
        for (name, body, forgets) in rows {
            // By hand, nothing is forgotten when nothing changes.
            if moments == 0 && !matches!(forgets, Forgets::Nothing) {
                continue;
            }
            let seeds: Vec<u64> = (first..first + lives).collect();
            let held = in_parallel(&seeds, |&seed| live(body, forgets, moments, seed));
            let mean = |held: &[f32]| held.iter().sum::<f32>() / held.len() as f32;
            let learning: Vec<f32> = held.iter().map(|held| mean(&held[..LEARNS])).collect();
            let soon: Vec<f32> = held
                .iter()
                .map(|held| held[LEARNS..].iter().step_by(LASTS).sum::<f32>() / CHANGES as f32)
                .collect();
            let after: Vec<f32> = held.iter().map(|held| mean(&held[LEARNS..])).collect();
            if usual.is_empty() {
                usual.clone_from(&after);
            }
            let gains: Vec<f32> = after.iter().zip(&usual).map(|(a, b)| a - b).collect();
            print!("   {name:<24}");
            let mut numbers = Vec::new();
            for values in [&learning, &soon, &after, &gains] {
                let (mean, margin) = margin(values);
                print!("{mean:>6.1} ±{margin:<4.1}");
                numbers.push([mean, margin]);
            }
            println!();
            let curve: Vec<f32> = (0..PERIODS)
                .map(|p| held.iter().map(|held| held[p]).sum::<f32>() / lives as f32)
                .collect();
            worlds.push(serde_json::json!({ "name": name, "numbers": numbers, "curve": curve }));
        }
        data.push(worlds);
    }
    let data = serde_json::to_string(&data).expect("numbers");
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace("/* data */ null", &data);
    std::fs::write("target/doubt.html", page).expect("page");
}
