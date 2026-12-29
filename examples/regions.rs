//! Experiment: does a colony spread over several regions protect a traveller better than its neighbours do?
//!
//!     cargo run --release --example regions -- [first seed] [worlds] [regions] [pairs]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::lab::{Life, Trial, free_living, in_parallel, live};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::worlds::soup::{Circles, Colony, Soup};
use amibe_intelligente::worlds::world::Scents;

/// Amibes born in each region. One of them travels.
const NATIVES: usize = 8;
const TRIP: u64 = 3_000;
const LIMIT: u64 = 5_000;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |s| s.parse().expect("a number"))
    };
    let first = number(60_000);
    let worlds: Vec<u64> = (first..first + number(60)).collect();
    let (regions, pairs) = (number(4) as usize, number(4) as u8);
    let size = NATIVES * regions;
    let scents = Scents::Regions {
        regions: regions as u8,
        here: 0,
        pairs,
        code: 0,
    };
    let physiology = Physiology {
        surprise: 1.0,
        ..free_living()
    };
    let base = Colony {
        size,
        physiology,
        soup: Soup::WithScents,
        delay: 50,
        strength: 0.5,
        same_meanings: true,
        scents,
        circles: Circles::Everyone,
        trip: Some(TRIP),
        volume: None,
        rumination: 0,
        caution: None,
        scrambled: false,
        limit: LIMIT,
    };
    println!(
        "{} worlds of {regions} regions, {NATIVES} natives and {} scents each (seeds from {first})",
        worlds.len(),
        2 * pairs
    );
    println!("one native of each region leaves for the next one at step {TRIP}");
    println!(
        "{:<36}{:>10}{:>10}{:>11}{:>11}{:>11}{:>14}",
        "travellers", "departed", "food 1-10", "11-30", "31 on", "survived", "others' food"
    );
    let run = |name: &str, colony: Colony| {
        let colonies = in_parallel(&worlds, |&world| colony.live(world));
        let group = |travellers: bool| -> Vec<Vec<Life>> {
            let chosen = |lives: &Vec<Life>| {
                let members = lives.iter().enumerate();
                members
                    .filter(|(i, l)| colony.travels(*i) == travellers && l.age >= TRIP)
                    .map(|(_, l)| l.clone())
                    .collect()
            };
            colonies.iter().map(chosen).collect()
        };
        let (travellers, others) = (group(true), group(false));
        let all = travellers.concat();
        println!(
            "{name:<36}{:>9.1}%{:>9.1}%{:>10.1}%{:>10.1}%{:>10.1}%{:>13.1}%",
            100.0 * all.len() as f64 / (worlds.len() * regions) as f64,
            food(&all, 0, 10),
            food(&all, 10, 30),
            food(&all, 30, usize::MAX),
            percent(all.iter().map(|l| !l.died)),
            food(&others.concat(), 0, usize::MAX),
        );
        travellers
            .iter()
            .map(|lives| [food(lives, 0, 10), food(lives, 10, 30)])
            .collect::<PerWorld>()
    };

    let silent = Soup::Silent;
    run(
        "alone",
        Colony {
            soup: silent,
            ..base
        },
    );
    let circles = Circles::Neighbours(NATIVES);
    let local = run("neighbours of 8", Colony { circles, ..base });
    let volume = Some(size);
    let loud = run(
        &format!("neighbours of 8, as loud as {size}"),
        Colony {
            circles,
            volume,
            ..base
        },
    );
    let circles = Circles::SameRegion;
    let joining = run("those of the same region", Colony { circles, ..base });
    let one = run(&format!("scattered {regions}, one per region"), {
        let circles = Circles::Scattered(regions);
        Colony { circles, ..base }
    });
    let circles = Circles::Scattered(NATIVES);
    let scattered = run("scattered 8", Colony { circles, ..base });
    let scattered_loud = run(
        &format!("scattered 8, as loud as {size}"),
        Colony {
            circles,
            volume,
            ..base
        },
    );
    let volume = Some(NATIVES);
    run(
        &format!("everyone ({size}), as quiet as 8"),
        Colony { volume, ..base },
    );
    let everyone = run(&format!("everyone ({size})"), base);
    for delay in [500, 2_000] {
        run(
            &format!("everyone, delay {delay}"),
            Colony { delay, ..base },
        );
    }
    let late = Colony {
        circles: Circles::Scattered(regions),
        delay: 2_000,
        ..base
    };
    run("one per region, delay 2000", late);
    let jobs: Vec<(u64, u8)> = worlds
        .iter()
        .flat_map(|&world| (0..regions as u8).map(move |here| (world, here)))
        .collect();
    let oracle = in_parallel(&jobs, |&(world, here)| {
        let trial = Trial {
            scents: Scents::Regions {
                regions: regions as u8,
                here,
                pairs,
                code: world,
            },
            physiology,
            innate_knowledge: true,
            limit: LIMIT,
            check_every: 1,
        };
        live(world * 1_000 + u64::from(here), &trial)
    });
    println!(
        "{:<36}{:>10}{:>10}{:>11}{:>11}{:>11}{:>13.1}%",
        "oracle: born knowing, stays",
        "",
        "",
        "",
        "",
        "",
        food(&oracle, 0, usize::MAX)
    );

    println!("\nworlds where the travellers of the first choose better: items 1-10, items 11-30");
    duel("everyone / neighbours as loud", &everyone, &loud);
    duel("neighbours as loud / neighbours", &loud, &local);
    duel("same region / neighbours", &joining, &local);
    duel("everyone / same region", &everyone, &joining);
    duel("everyone / one per region", &everyone, &one);
    duel("everyone / scattered 8", &everyone, &scattered);
    duel("everyone / scattered as loud", &everyone, &scattered_loud);
}

/// Food on the first items after the trip: one value per world, the independent unit.
type PerWorld = Vec<[f64; 2]>;

/// Share of food among the items absorbed since the trip, from rank `from` to rank `to`.
fn food(lives: &[Life], from: usize, to: usize) -> f64 {
    percent(lives.iter().flat_map(|l| {
        let items = l.eaten.iter().zip(&l.eaten_at);
        let since = items.filter(|(_, at)| **at >= TRIP).map(|(food, _)| *food);
        since.take(to).skip(from)
    }))
}

fn percent(all: impl Iterator<Item = bool>) -> f64 {
    let (mut yes, mut total) = (0u64, 0u64);
    for value in all {
        yes += u64::from(value);
        total += 1;
    }
    // Not a number when there is nothing to count.
    100.0 * yes as f64 / total as f64
}

fn duel(name: &str, a: &PerWorld, b: &PerWorld) {
    print!("  {name:<34}");
    for measure in 0..2 {
        // A world where no traveller of one side departed says nothing.
        let both = |(a, b): &(&[f64; 2], &[f64; 2])| !a[0].is_nan() && !b[0].is_nan();
        let pairs = || {
            let worlds = a.iter().zip(b).filter(both);
            worlds.map(|(a, b)| (a[measure], b[measure]))
        };
        let wins = pairs().filter(|(a, b)| a > b).count();
        let losses = pairs().filter(|(a, b)| a < b).count();
        let mean = pairs().map(|(a, b)| a - b).sum::<f64>() / pairs().count() as f64;
        print!("{:>18}", format!("{wins}-{losses} ({mean:+.1})"));
    }
    println!();
}
