//! Experiment: does learning only from surprises raise the share of food?
//!
//!     cargo run --release --example surprise -- [first seed]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::body::Physiology;
use amibe_intelligente::lab::{Life, Trial, free_living, live_many};
use amibe_intelligente::world::Scents;

const WORLDS: u64 = 200;

fn main() {
    let first: u64 = std::env::args()
        .nth(1)
        .map_or(7000, |s| s.parse().expect("invalid seed"));
    let current = Trial {
        scents: Scents::Informative,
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
    let surprise = with(Physiology {
        surprise: true,
        ..p
    });
    // Surprise can build stronger expectations: tells better learning from harder pushing.
    let harder = with(Physiology {
        drive: 2.0 * p.drive,
        ..p
    });
    let naive = with(Physiology {
        association_rate: 0.0,
        ..p
    });
    let oracle = Trial {
        innate_knowledge: true,
        ..naive
    };
    let blind = |trial| Trial {
        scents: Scents::Meaningless,
        ..trial
    };

    println!("{WORLDS} worlds per row (seeds from {first})");
    println!(
        "{:<34}{:>8}{:>14}{:>12}{:>12}",
        "", "alive", "food, 1st-5th", "6th-30th", "31st on"
    );
    let run = |name: &str, trial| {
        let lives = live_many(first..first + WORLDS, &trial);
        let alive = lives.iter().filter(|l| !l.died).count();
        let share = |from, to| food_share(&lives, from, to);
        println!(
            "{name:<34}{alive:>8}{:>13.0}%{:>11.0}%{:>11.0}%",
            share(0, 5),
            share(5, 30),
            share(30, usize::MAX)
        );
        lives
    };
    let current_lives = run("current rule", current);
    let surprise_lives = run("surprise", surprise);
    run("current rule, double drive", harder);
    run("knows from birth (oracle)", oracle);
    let naive_blind = run("meaningless, does not learn", blind(naive));
    let surprise_blind = run("meaningless, surprise", blind(surprise));

    duel("surprise / current rule", &surprise_lives, &current_lives);
    duel(
        "meaningless: surprise / no learning",
        &surprise_blind,
        &naive_blind,
    );
}

/// Share of food among the items absorbed from rank `from` to rank `to`, all lives together.
fn food_share(lives: &[Life], from: usize, to: usize) -> f64 {
    let items = || {
        lives
            .iter()
            .flat_map(|l| l.eaten.iter().take(to).skip(from))
    };
    100.0 * items().filter(|&&food| food).count() as f64 / items().count().max(1) as f64
}

fn duel(name: &str, a: &[Life], b: &[Life]) {
    let pairs = || a.iter().zip(b).map(|(a, b)| a.age.cmp(&b.age));
    let wins = pairs().filter(|o| o.is_gt()).count();
    let losses = pairs().filter(|o| o.is_lt()).count();
    println!("{name}: lives longer in {wins} worlds, shorter in {losses}");
}
