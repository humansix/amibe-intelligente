//! Experiment: in a world too rich for one life, does a larger colony do better?
//!
//!     cargo run --release --example colony_size -- [first seed] [worlds]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::lab::{Life, Trial, free_living, in_parallel, live};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::worlds::soup::{Circles, Colony, Soup};
use amibe_intelligente::worlds::world::Scents;

const PAIRS: u8 = 16;
/// The scents of the rarest half of the pairs.
const RARE: usize = PAIRS as usize;
/// Territories of each world, shared out among colonies of every size.
const TERRITORIES: usize = 64;
const SIZES: [usize; 7] = [1, 2, 4, 8, 16, 32, 64];
const LIMIT: u64 = 5_000;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |s| s.parse().expect("a number"))
    };
    let first = number(50_000);
    let worlds: Vec<u64> = (first..first + number(30)).collect();
    let physiology = Physiology {
        surprise: 1.0,
        ..free_living()
    };
    let base = Colony {
        size: 1,
        physiology,
        soup: Soup::WithScents,
        delay: 50,
        strength: 0.5,
        same_meanings: true,
        scents: Scents::Rich {
            pairs: PAIRS,
            code: 0,
        },
        circles: Circles::Everyone,
        trip: None,
        volume: None,
        rumination: 0,
        caution: None,
        scrambled: false,
        limit: LIMIT,
    };
    println!(
        "{} worlds of {TERRITORIES} territories, {} scents (seeds from {first})",
        worlds.len(),
        2 * PAIRS
    );
    println!(
        "{:<34}{:>7}{:>14}{:>11}{:>8}{:>8}{:>13}",
        "", "alive", "dead by 1000", "food 1-30", "31-100", "101 on", "rare scents"
    );
    let run = |name: &str, colony: Colony| {
        let jobs: Vec<(u64, u64)> = worlds
            .iter()
            .flat_map(|&world| {
                let firsts = (0..TERRITORIES).step_by(colony.size);
                firsts.map(move |first| (world, first as u64))
            })
            .collect();
        let lives = in_parallel(&jobs, |&(world, first)| colony.live_from(world, first));
        report(name, lives.into_iter().flatten().collect())
    };

    let sizes = SIZES.map(|size| {
        let name = match size {
            1 => "alone".to_string(),
            _ => format!("colony of {size}"),
        };
        run(&name, Colony { size, ..base })
    });
    let jobs: Vec<(u64, u64)> = worlds
        .iter()
        .flat_map(|&world| (0..TERRITORIES as u64).map(move |i| (world, i)))
        .collect();
    let oracle = in_parallel(&jobs, |&(world, i)| {
        let trial = Trial {
            scents: Scents::Rich {
                pairs: PAIRS,
                code: world,
            },
            physiology,
            innate_knowledge: true,
            limit: LIMIT,
            check_every: 1,
        };
        live(world * 1_000 + i, &trial)
    });
    report("oracle: born knowing", oracle);

    println!();
    let sized = |size, volume| Colony {
        size,
        volume: Some(volume),
        ..base
    };
    let few = run("64, hears as much as in 8", sized(64, 8));
    let repeated = run("8, hears as much as in 64", sized(8, 64));
    let ruminating = Colony {
        rumination: 63,
        ..base
    };
    let ruminating = run("alone, repeats its own 63x", ruminating);
    for rumination in [1, 7] {
        let name = format!("alone, repeats its own {rumination}x");
        run(&name, Colony { rumination, ..base });
    }
    for size in [8, 64] {
        let soup = Soup::WithoutScents;
        let vague = Colony { size, soup, ..base };
        run(&format!("{size}, lessons without scents"), vague);
    }
    for size in [8, 64] {
        let same_meanings = false;
        let trap = Colony {
            size,
            same_meanings,
            ..base
        };
        run(&format!("{size}, trap: own meanings"), trap);
    }

    println!("\nworlds where the first does better: survival, food on items 1-30, on rare scents");
    for i in 1..SIZES.len() {
        let name = format!("{} / {}", SIZES[i], SIZES[i - 1]);
        duel(&name, &sizes[i], &sizes[i - 1]);
    }
    duel("64 / 8 as loud as 64", &sizes[6], &repeated);
    duel("64 / alone repeating", &sizes[6], &ruminating);
    duel("alone repeating / alone", &ruminating, &sizes[0]);
    duel("64 as quiet as 8 / 8", &few, &sizes[3]);
}

/// Survival, food on items 1-30, food on rare scents: one value per world, the independent unit.
type PerWorld = Vec<[f64; 3]>;

fn report(name: &str, lives: Vec<Life>) -> PerWorld {
    println!(
        "{name:<34}{:>6.1}%{:>13.1}%{:>10.1}%{:>7.1}%{:>7.1}%{:>12.1}%",
        alive(&lives),
        percent(lives.iter().map(|l| l.died && l.age <= 1_000)),
        food(&lives, 0, 30),
        food(&lives, 30, 100),
        food(&lives, 100, usize::MAX),
        rare(&lives)
    );
    lives
        .chunks(TERRITORIES)
        .map(|world| [alive(world), food(world, 0, 30), rare(world)])
        .collect()
}

fn alive(lives: &[Life]) -> f64 {
    percent(lives.iter().map(|l| !l.died))
}

/// Share of food among the items absorbed from rank `from` to rank `to`.
fn food(lives: &[Life], from: usize, to: usize) -> f64 {
    percent(
        lives
            .iter()
            .flat_map(|l| l.eaten.iter().take(to).skip(from).copied()),
    )
}

/// Share of food among the items absorbed that have a rare scent.
fn rare(lives: &[Life]) -> f64 {
    percent(lives.iter().flat_map(|l| {
        let items = l.eaten.iter().zip(&l.eaten_scents);
        items.filter(|(_, scent)| **scent >= RARE).map(|(f, _)| *f)
    }))
}

fn percent(all: impl Iterator<Item = bool>) -> f64 {
    let (mut yes, mut total) = (0u64, 0u64);
    for value in all {
        yes += u64::from(value);
        total += 1;
    }
    100.0 * yes as f64 / total.max(1) as f64
}

fn duel(name: &str, a: &PerWorld, b: &PerWorld) {
    print!("  {name:<24}");
    for measure in 0..3 {
        let pairs = || a.iter().zip(b).map(|(a, b)| (a[measure], b[measure]));
        let wins = pairs().filter(|(a, b)| a > b).count();
        let losses = pairs().filter(|(a, b)| a < b).count();
        let mean = pairs().map(|(a, b)| a - b).sum::<f64>() / a.len() as f64;
        print!("{:>18}", format!("{wins}-{losses} ({mean:+.1})"));
    }
    println!();
}
