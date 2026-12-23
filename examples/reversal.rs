//! Experiment: can the amibe unlearn when the scents swap meanings during its life?
//!
//!     cargo run --release --example reversal -- [first seed]
//!
//! Protocol and results: `docs/experiments.md`.

use std::ops::Range;

use amibe_intelligente::body::Physiology;
use amibe_intelligente::lab::{Life, Trial, free_living, live_many};
use amibe_intelligente::world::Scents;

const WORLDS: u64 = 200;
const EVERY: u64 = 1_000;

fn main() {
    let first: u64 = std::env::args()
        .nth(1)
        .map_or(10_000, |s| s.parse().expect("invalid seed"));
    let current = Trial {
        scents: Scents::Reversing { every: EVERY },
        physiology: free_living(),
        innate_knowledge: false,
        limit: 5_000,
        check_every: 1,
    };
    let p = current.physiology;
    let with = |physiology| Trial {
        physiology,
        ..current
    };
    let naive = with(Physiology {
        association_rate: 0.0,
        ..p
    });
    let surprise = with(Physiology {
        surprise: true,
        ..p
    });
    // Born knowing the first answer, and unable to change it.
    let fixed = Trial {
        innate_knowledge: true,
        ..naive
    };
    let stable = Trial {
        scents: Scents::Informative,
        ..surprise
    };

    println!("{WORLDS} worlds per row (seeds from {first}), scents swap every {EVERY} steps");
    println!(
        "food: before the first swap (last 250 steps), then after swaps, by steps since the swap\n"
    );
    println!(
        "{:<26}{:>8}{:>8}{:>10}{:>10}{:>10}{:>10}{:>10}",
        "", "median", "alive", "before", "0-249", "250-499", "500-749", "750-999"
    );
    let run = |name: &str, trial| {
        let lives = live_many(first..first + WORLDS, &trial);
        let mut ages: Vec<_> = lives.iter().map(|l| l.age).collect();
        ages.sort_unstable();
        let alive = lives.iter().filter(|l| !l.died).count();
        print!("{name:<26}{:>8}{alive:>8}", ages[ages.len() / 2]);
        print!("{:>10}", food_share(&lives, 0..1, 750..1000));
        for quarter in 0..4 {
            let phase = quarter * 250..(quarter + 1) * 250;
            print!("{:>10}", food_share(&lives, 1..u64::MAX, phase));
        }
        println!();
        lives
    };
    let naive_lives = run("does not learn", naive);
    let current_lives = run("current rule", current);
    let surprise_lives = run("surprise", surprise);
    let fixed_lives = run("knows the first answer", fixed);
    run("surprise, stable world", stable);

    println!();
    duel("surprise / does not learn", &surprise_lives, &naive_lives);
    duel("surprise / current rule", &surprise_lives, &current_lives);
    duel(
        "surprise / knows the first answer",
        &surprise_lives,
        &fixed_lives,
    );
}

/// Share of food among the items absorbed in these periods, at this time since the last swap.
fn food_share(lives: &[Life], periods: Range<u64>, phase: Range<u64>) -> String {
    let (mut food, mut total) = (0, 0);
    for life in lives {
        for (&is_food, step) in life.eaten.iter().zip(&life.eaten_at) {
            if periods.contains(&(step / EVERY)) && phase.contains(&(step % EVERY)) {
                total += 1;
                food += usize::from(is_food);
            }
        }
    }
    if total == 0 {
        return "-".into();
    }
    format!("{:.0}%", 100.0 * food as f64 / total as f64)
}

fn duel(name: &str, a: &[Life], b: &[Life]) {
    let pairs = || a.iter().zip(b).map(|(a, b)| a.age.cmp(&b.age));
    let wins = pairs().filter(|o| o.is_gt()).count();
    let losses = pairs().filter(|o| o.is_lt()).count();
    println!("{name}: lives longer in {wins} worlds, shorter in {losses}");
}
