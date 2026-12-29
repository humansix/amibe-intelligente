//! Experiment: what makes a colony lose the code it invented?
//!
//!     cargo run --release --example culture -- [first seed] [colonies] [part: 1 or 2]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::speech::language::{WINDOW, alike, habit, same};
use amibe_intelligente::worlds::commons::{Commons, Land, Restraint, Speaker, Speech, sociable};

const SIGNALS: usize = 4;
/// Steps an amibe lives if nothing kills it.
const LIFESPAN: u64 = 4_000;
/// Until this age, an amibe is patient in the first part, mute in the second.
const YOUNG: u64 = 1_000;
/// The code is first read here: no founder is left.
const START: u64 = 5_000;
const ENDS: [u64; 4] = [START, 10_000, 15_000, 20_000];

type Colonies = Vec<Vec<Speaker>>;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |s| s.parse().expect("a number"))
    };
    let first = number(120_000);
    let seeds: Vec<u64> = (first..first + number(30)).collect();
    let part = number(1);
    println!(
        "{} colonies, {SIGNALS} signals, {} steps (seeds from {first})",
        seeds.len(),
        ENDS[3]
    );
    println!("\nfood: chance of the same signal, %");
    println!(
        "{:<34}{:^20}{:^28}{:^28}{:>10}{:>10}{:>11}{:>8}",
        "",
        "two amibes together",
        "colony now and at 5000",
        "now and another at 5000",
        "food/1k",
        "newborns",
        "same main",
        "silent"
    );
    let run = |name: &str, size: usize, memory: f32, restraint: Restraint| {
        let colony = Commons {
            size,
            physiology: Physiology {
                association_rate: memory,
                ..sociable()
            },
            speech: Speech::Invented,
            signals: SIGNALS,
            cost: 0.02,
            limit: ENDS[3],
            turnover: Some(LIFESPAN / size as u64),
            restraint,
            land: Land::default(),
        };
        let mut colonies = in_parallel(&seeds, |&seed| colony.live(seed));
        let silent = silent(&colonies);
        if part != 1 {
            // Codes are read from adults only: otherwise, silencing the young would also remove them from
            // what is measured.
            for speaker in colonies.iter_mut().flatten() {
                speaker.said.retain(|(age, ..)| *age > YOUNG);
            }
        }
        print!("{name:<34}");
        for end in [ENDS[0], ENDS[1], ENDS[3]] {
            let together = colonies.iter().filter_map(|c| alike(c, true, true, end));
            print!("{:>6.0}", mean(together));
        }
        print!("  ");
        for end in ENDS {
            print!(
                "{:>7.0}",
                mean(kept(&colonies, true, end).into_iter().flatten())
            );
        }
        for end in ENDS {
            print!(
                "{:>7.0}",
                mean(others(&colonies, true, end).into_iter().flatten())
            );
        }
        println!(
            "{:>10.1}{:>9.0}%{:>10.0}%{:>7.0}%",
            mean(feeding(&colonies).into_iter()),
            newborns(&colonies, &colony),
            100.0 * mean(faithful(&colonies).into_iter().flatten()),
            100.0 * silent
        );
        colonies
    };
    // As much silence as the mute young, whatever the age. Chosen on practice seeds.
    const QUIET: Restraint = Restraint::Quiet(0.33);
    let (never, patient, mute) = (
        Restraint::Never,
        Restraint::Patient(YOUNG),
        Restraint::Mute(YOUNG),
    );
    let plan = match part {
        1 => vec![
            ("as before (8, memory 0.3)", 8, 0.3, never),
            ("listens first", 8, 0.3, patient),
            ("slower memory (0.1)", 8, 0.1, never),
            ("slower memory, listens first", 8, 0.1, patient),
            ("16 amibes", 16, 0.3, never),
            ("16, slower memory", 16, 0.1, never),
            ("16, slower memory, listens first", 16, 0.1, patient),
        ],
        _ => vec![
            ("as before (8, memory 0.3)", 8, 0.3, never),
            ("mute young", 8, 0.3, mute),
            ("slower memory (0.1)", 8, 0.1, never),
            ("slower memory, mute young", 8, 0.1, mute),
            ("slower memory, all quieter", 8, 0.1, QUIET),
            ("16, slower memory", 16, 0.1, never),
            ("16, slower memory, mute young", 16, 0.1, mute),
        ],
    };
    // Pairs to compare, by rank in the plan.
    let pairs = match part {
        1 => vec![(1, 0), (2, 0), (3, 2), (4, 0), (5, 2), (6, 5)],
        _ => vec![(1, 0), (2, 0), (3, 2), (4, 2), (3, 4), (5, 2), (6, 5)],
    };
    let conditions: Vec<(&str, Colonies)> = plan
        .into_iter()
        .map(|(name, size, memory, restraint)| (name, run(name, size, memory, restraint)))
        .collect();

    println!(
        "\npoison: two together at 5000, 20000; colony now and at 5000; now and another; at 20000"
    );
    for (name, colonies) in &conditions {
        let together = |end| mean(colonies.iter().filter_map(|c| alike(c, false, false, end)));
        println!(
            "  {name:<30}{:>6.0}{:>6.0}{:>10.0}{:>6.0}",
            together(START),
            together(ENDS[3]),
            mean(kept(colonies, false, ENDS[3]).into_iter().flatten()),
            mean(others(colonies, false, ENDS[3]).into_iter().flatten())
        );
    }
    if part == 1 {
        println!(
            "\nfood signals that are the main one of the colony at that time, by age of the speaker"
        );
        println!(
            "  {:<30}{:>8}{:>10}{:>10}{:>8}",
            "", "1-300", "301-1000", "1001-2000", "2001 on"
        );
        for (name, colonies) in &conditions {
            print!("  {name:<30}");
            for (from, to) in [(1, 300), (301, 1_000), (1_001, 2_000), (2_001, LIFESPAN)] {
                print!("{:>7.0}% ", 100.0 * conform(colonies, from, to));
            }
            println!();
        }
    }
    println!("\ncolonies where the first does better, mean difference and its 95% margin:");
    println!(
        "  {:<34}{:>22}{:>22}{:>22}{:>22}",
        "", "together, 20000", "kept at 10000", "kept at 20000", "food/1k"
    );
    for (a, b) in pairs {
        let ((a_name, a), (b_name, b)) = (&conditions[a], &conditions[b]);
        println!("  {a_name} / {b_name}");
        duel(a, b);
    }
}

/// Chance that a signal of the colony at step `end` is one of its own at the start.
fn kept(colonies: &Colonies, food: bool, end: u64) -> Vec<Option<f64>> {
    let kept = |c: &Vec<Speaker>| Some(same(&habit(c, food, START)?, &habit(c, food, end)?));
    colonies.iter().map(kept).collect()
}

/// The same with the start of the next colony: what chance gives.
fn others(colonies: &Colonies, food: bool, end: u64) -> Vec<Option<f64>> {
    let next = colonies.iter().cycle().skip(1);
    let pairs = colonies.iter().zip(next);
    pairs
        .map(|(c, other)| Some(same(&habit(other, food, START)?, &habit(c, food, end)?)))
        .collect()
}

/// The signal a colony leaves most for food.
fn main_signal(colony: &[Speaker], end: u64) -> Option<usize> {
    let habit = habit(colony, true, end)?;
    (0..SIGNALS).max_by(|&a, &b| habit[a].total_cmp(&habit[b]))
}

/// Colonies whose main signal for food is the same at the end as at the start: 1 or 0.
fn faithful(colonies: &Colonies) -> Vec<Option<f64>> {
    let same = |c: &Vec<Speaker>| {
        let same = main_signal(c, START)? == main_signal(c, ENDS[3])?;
        Some(f64::from(u8::from(same)))
    };
    colonies.iter().map(same).collect()
}

/// Share of touches after which nothing was left.
fn silent(colonies: &Colonies) -> f64 {
    let all = || colonies.iter().flatten();
    let said: usize = all().map(|s| s.said.len()).sum();
    let touched: usize = all().map(|s| s.life.eaten.len()).sum();
    1.0 - said as f64 / touched as f64
}

/// Food touched per 1,000 steps by each colony, all lives together.
fn feeding(colonies: &Colonies) -> Vec<f64> {
    let each = colonies.iter().map(|colony| {
        let food = |s: &Speaker| s.life.eaten.iter().filter(|food| **food).count();
        let steps: u64 = colony.iter().map(|s| s.life.age).sum();
        1_000.0 * colony.iter().map(food).sum::<usize>() as f64 / steps as f64
    });
    each.collect()
}

/// Share of the newborns that come in turn after the start that live 1,000 steps.
fn newborns(colonies: &Colonies, colony: &Commons) -> f64 {
    let every = LIFESPAN / colony.size as u64;
    let born = colonies.iter().flatten().filter(|s| {
        (START..=ENDS[3] - 2 * WINDOW).contains(&s.born) && (s.born + 1).is_multiple_of(every)
    });
    100.0 * mean(born.map(|s| f64::from(u8::from(s.life.age >= WINDOW))))
}

/// Among what amibes of this age leave for food from the start on, share of the main signal of the window.
fn conform(colonies: &Colonies, from: u64, to: u64) -> f64 {
    let mut each = Vec::new();
    for end in ENDS {
        for colony in colonies {
            let main = main_signal(colony, end);
            for speaker in colony {
                let window = (end - WINDOW + 1).saturating_sub(speaker.born)
                    ..=end.saturating_sub(speaker.born);
                let said = speaker.said.iter().filter(|(at, food, _)| {
                    *food && window.contains(at) && (from..=to).contains(at)
                });
                each.extend(said.map(|(_, _, s)| f64::from(u8::from(Some(*s) == main))));
            }
        }
    }
    mean(each.into_iter())
}

/// Not a number when there is nothing to count.
fn mean(all: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = all.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / count
}

fn duel(a: &Colonies, b: &Colonies) {
    print!("  {:<34}", "");
    let together = |all: &Colonies| -> Vec<Option<f64>> {
        all.iter().map(|c| alike(c, true, true, ENDS[3])).collect()
    };
    let fed = |all: &Colonies| feeding(all).into_iter().map(Some).collect();
    for (a, b) in [
        (together(a), together(b)),
        (kept(a, true, ENDS[1]), kept(b, true, ENDS[1])),
        (kept(a, true, ENDS[3]), kept(b, true, ENDS[3])),
        (fed(a), fed(b)),
    ] {
        // A colony where one side left no signal says nothing.
        let gaps: Vec<f64> = a
            .iter()
            .zip(&b)
            .filter_map(|(a, b)| Some((*a)? - (*b)?))
            .collect();
        let wins = gaps.iter().filter(|gap| **gap > 0.0).count();
        let losses = gaps.iter().filter(|gap| **gap < 0.0).count();
        let average = mean(gaps.iter().copied());
        let spread = mean(gaps.iter().map(|gap| (gap - average).powi(2)));
        let margin = 1.96 * (spread / (gaps.len() as f64 - 1.0)).sqrt();
        print!(
            "{:>22}",
            format!("{wins}-{losses} ({average:+.1} ±{margin:.1})")
        );
    }
    println!();
}
