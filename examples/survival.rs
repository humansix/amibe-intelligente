//! Experiment: does an amibe that learns outlive the same one that does not?
//!
//!     cargo run --release --example survival -- [first seed]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::lab::{Life, Trial, free_living, live_many};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::worlds::world::Scents;

const WORLDS: u64 = 200;
const LIMIT: u64 = 5_000;

fn main() {
    let first: u64 = std::env::args()
        .nth(1)
        .map_or(2000, |s| s.parse().expect("invalid seed"));
    let learner = Trial {
        scents: Scents::Informative,
        physiology: free_living(),
        innate_knowledge: false,
        limit: LIMIT,
        check_every: 1,
    };
    let with = |physiology| Trial {
        physiology,
        ..learner
    };
    let p = learner.physiology;
    let naive = with(Physiology {
        association_rate: 0.0,
        ..p
    });
    let oracle = Trial {
        innate_knowledge: true,
        ..naive
    };
    let no_links = with(Physiology {
        max_learned_links: 0,
        ..p
    });
    // Unreachable threshold: no signal from a neighbour is perceived.
    let isolated = with(Physiology {
        threshold: 2.0,
        ..p
    });
    let blind = |trial| Trial {
        scents: Scents::Meaningless,
        ..trial
    };

    println!("{WORLDS} worlds per row (seeds from {first}), lives capped at {LIMIT} steps\n");
    println!(
        "{:<34} {:>7} {:>9} {:>8} {:>8}",
        "", "median", "alive", "early", "later"
    );
    let run = |name: &str, trial: Trial| {
        let lives = live_many(first..first + WORLDS, &trial);
        report(name, &lives);
        lives
    };
    let naive_lives = run("does not learn", naive);
    let learner_lives = run("learns", learner);
    run("knows from birth (oracle)", oracle);
    let no_links_lives = run("learns, no Hebbian links", no_links);
    let isolated_lives = run("learns, isolated compounds", isolated);
    let naive_blind = run("meaningless scents, does not learn", blind(naive));
    let learner_blind = run("meaningless scents, learns", blind(learner));

    println!("\nIn the same world, who lives longer?");
    duel("learns / does not learn", &learner_lives, &naive_lives);
    duel(
        "with / without Hebbian links",
        &learner_lives,
        &no_links_lives,
    );
    duel("connected / isolated", &learner_lives, &isolated_lives);
    duel(
        "meaningless scents: learns / not",
        &learner_blind,
        &naive_blind,
    );
}

/// "early" and "later": share of food in the first 5 items absorbed, then in the rest.
fn report(name: &str, lives: &[Life]) {
    let mut ages: Vec<_> = lives.iter().map(|l| l.age).collect();
    ages.sort_unstable();
    let alive = lives.iter().filter(|l| !l.died).count();
    let food = |meals: Vec<&bool>| {
        100.0 * meals.iter().filter(|&&&food| food).count() as f64 / meals.len().max(1) as f64
    };
    println!(
        "{name:<34} {:>7} {:>8.0}% {:>7.0}% {:>7.0}%",
        ages[ages.len() / 2],
        100.0 * alive as f64 / lives.len() as f64,
        food(lives.iter().flat_map(|l| l.eaten.iter().take(5)).collect()),
        food(lives.iter().flat_map(|l| l.eaten.iter().skip(5)).collect()),
    );
}

fn duel(name: &str, a: &[Life], b: &[Life]) {
    let count =
        |f: fn(&u64, &u64) -> bool| a.iter().zip(b).filter(|(a, b)| f(&a.age, &b.age)).count();
    let (first, second) = (count(|a, b| a > b), count(|a, b| a < b));
    println!(
        "{name:<34} {first:>4} to {second:<4} (ties: {})",
        a.len() - first - second
    );
}
