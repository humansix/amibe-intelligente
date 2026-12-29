//! Experiment: does an amibe learn faster when it receives what happens to others?
//!
//!     cargo run --release --example soup -- [first seed]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::lab::{Life, free_living, in_parallel};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::worlds::soup::{Circles, Colony, Soup};
use amibe_intelligente::worlds::world::Scents;

const COLONIES: u64 = 100;

fn main() {
    let first: u64 = std::env::args()
        .nth(1)
        .map_or(30_000, |s| s.parse().expect("invalid seed"));
    let silent = Colony {
        size: 8,
        physiology: Physiology {
            surprise: 1.0,
            ..free_living()
        },
        soup: Soup::Silent,
        delay: 50,
        strength: 0.5,
        same_meanings: true,
        scents: Scents::Informative,
        circles: Circles::Everyone,
        trip: None,
        volume: None,
        rumination: 0,
        caution: None,
        scrambled: false,
        limit: 5_000,
    };
    let full = Colony {
        soup: Soup::WithScents,
        ..silent
    };
    let vague = Colony {
        soup: Soup::WithoutScents,
        ..silent
    };
    let trap = |colony| Colony {
        same_meanings: false,
        ..colony
    };

    println!(
        "{COLONIES} colonies of {} per row (seeds from {first})",
        silent.size
    );
    println!(
        "{:<36}{:>9}{:>14}{:>10}{:>10}{:>10}",
        "", "alive", "dead by 1000", "food 1-5", "6-30", "31 on"
    );
    let run = |name: &str, colony: Colony| {
        let seeds: Vec<u64> = (first..first + COLONIES).collect();
        let lives: Vec<Life> = in_parallel(&seeds, |&seed| colony.live(seed))
            .into_iter()
            .flatten()
            .collect();
        report(name, &lives);
        lives
    };
    let silent_lives = run("silent", silent);
    let full_lives = run("soup, delay 50", full);
    for delay in [1, 500, 2_000] {
        run(&format!("soup, delay {delay}"), Colony { delay, ..full });
    }
    let vague_lives = run("soup without scents", vague);
    let trap_silent = run("trap: silent", trap(silent));
    let trap_full = run("trap: soup, delay 50", trap(full));

    println!();
    duel("soup / silent", &full_lives, &silent_lives);
    duel("soup without scents / silent", &vague_lives, &silent_lives);
    duel("trap: soup / silent", &trap_full, &trap_silent);
}

fn report(name: &str, lives: &[Life]) {
    let percent = |n: usize| format!("{:.1}%", 100.0 * n as f64 / lives.len() as f64);
    let alive = lives.iter().filter(|l| !l.died).count();
    let early = lives.iter().filter(|l| l.died && l.age <= 1_000).count();
    // Share of food among the items absorbed from rank `from` to rank `to`.
    let food = |from: usize, to: usize| {
        let items = || {
            lives
                .iter()
                .flat_map(|l| l.eaten.iter().take(to).skip(from))
        };
        let good = items().filter(|&&food| food).count();
        format!(
            "{:.0}%",
            100.0 * good as f64 / items().count().max(1) as f64
        )
    };
    println!(
        "{name:<36}{:>9}{:>14}{:>10}{:>10}{:>10}",
        percent(alive),
        percent(early),
        food(0, 5),
        food(5, 30),
        food(30, usize::MAX)
    );
}

fn duel(name: &str, a: &[Life], b: &[Life]) {
    let pairs = || a.iter().zip(b).map(|(a, b)| a.age.cmp(&b.age));
    let wins = pairs().filter(|o| o.is_gt()).count();
    let losses = pairs().filter(|o| o.is_lt()).count();
    println!("{name}: {wins} amibes live longer, {losses} shorter");
}
