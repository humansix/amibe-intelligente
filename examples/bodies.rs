//! Does forming a body bring more than living in a group?
//!
//!     cargo run --release --example bodies -- [first seed] [worlds]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::bodies::{Bodies, Herd, Member, Pasture, Tie};
use amibe_intelligente::worlds::commons::sociable;

type Worlds = Vec<(Vec<Member>, u32)>;

fn main() {
    let number = |rank: usize, default: u64| {
        let given = std::env::args().nth(rank);
        given.map_or(default, |n| n.parse().expect("a number"))
    };
    let first = number(1, 150_000);
    let seeds: Vec<u64> = (first..first + number(2, 200)).collect();
    // The best found on practice seeds, for one that knows where the others go and one that does not.
    let follows = Herd {
        pull: 1.0,
        near: 8.0,
        follow: 1.0,
        sight: 30.0,
    };
    let gathers = Herd {
        near: 12.0,
        follow: 0.0,
        ..follows
    };
    let short = Herd {
        sight: 10.0,
        ..follows
    };
    let prey = Pasture::default();
    let grass = Pasture {
        foods: 80,
        preys: 0,
        ..prey
    };
    println!(
        "{} worlds of 16 amibes, in groups of 4 (seeds from {first})",
        seeds.len()
    );
    for (title, pasture) in [
        ("prey that three must catch", prey),
        ("small food only", grass),
    ] {
        let alone = Bodies {
            size: 16,
            group: 4,
            tie: Tie::Nothing,
            sharing: false,
            in_step: false,
            knowing: false,
            physiology: sociable(),
            limit: 6_000,
            pasture,
            trades: None,
        };
        let tied = |tie, sharing| Bodies {
            tie,
            sharing,
            ..alone
        };
        let knowing = |tie| Bodies {
            knowing: true,
            ..tied(tie, false)
        };
        let in_step = |sharing| Bodies {
            in_step: true,
            ..tied(Tie::Bond, sharing)
        };
        let conditions = [
            ("each on its own", alone),
            ("herd that gathers", tied(Tie::Herd(gathers), false)),
            ("herd that follows", tied(Tie::Herd(follows), false)),
            ("same, short-sighted", tied(Tie::Herd(short), false)),
            ("body", tied(Tie::Bond, false)),
            ("on its own, sharing", tied(Tie::Nothing, true)),
            ("herd that follows, sharing", tied(Tie::Herd(follows), true)),
            ("body, sharing", tied(Tie::Bond, true)),
            ("body, sharing, in step", in_step(true)),
            ("herd that follows, knowing", knowing(Tie::Herd(follows))),
            ("body, knowing", knowing(Tie::Bond)),
            ("body, in step", in_step(false)),
        ];
        println!(
            "\n{title}\n  {:<28}{:>8}{:>8}{:>8}{:>8}{:>9}{:>8}{:>8}{:>9}",
            "", "alive", "food", "of prey", "caught", "crossed", "stuck", "apart", "received"
        );
        let all: Vec<Worlds> = conditions
            .iter()
            .map(|(name, bodies)| {
                let worlds = in_parallel(&seeds, |&seed| bodies.live(seed));
                show(name, &worlds);
                worlds
            })
            .collect();
        println!("\n  first against second: alive, points; food per amibe (95% margins)");
        for (a, b) in [
            (4, 0),
            (4, 1),
            (4, 2),
            (4, 3),
            (6, 2),
            (7, 4),
            (7, 5),
            (7, 6),
            (8, 7),
            (11, 4),
            (10, 9),
        ] {
            let gap = |f: fn(&[Member]) -> f64| {
                let gaps = all[a].iter().zip(&all[b]).map(|(a, b)| f(&a.0) - f(&b.0));
                interval(&gaps.collect::<Vec<_>>())
            };
            let name = format!("{} / {}", conditions[a].0, conditions[b].0);
            println!("  {name:<56}{:>14}{:>14}", gap(alive), gap(fed));
        }
    }
}

fn sum(members: &[Member], f: impl Fn(&Member) -> f64) -> f64 {
    members.iter().map(f).sum()
}

fn alive(members: &[Member]) -> f64 {
    100.0 * sum(members, |m| f64::from(u8::from(!m.died))) / members.len() as f64
}

/// Small food and meals from prey, per amibe over its life.
fn fed(members: &[Member]) -> f64 {
    sum(members, |m| f64::from(m.foods + m.meals)) / members.len() as f64
}

fn show(name: &str, worlds: &Worlds) {
    let count = worlds.len() as f64;
    let all: Vec<Member> = worlds
        .iter()
        .flat_map(|(members, _)| members.clone())
        .collect();
    let age = sum(&all, |m| m.age as f64);
    println!(
        "  {name:<28}{:>7.1}%{:>8.1}{:>8.1}{:>8.0}{:>9.2}{:>7.0}%{:>8.1}{:>9.2}",
        alive(&all),
        fed(&all),
        sum(&all, |m| f64::from(m.meals)) / all.len() as f64,
        worlds
            .iter()
            .map(|(_, caught)| f64::from(*caught))
            .sum::<f64>()
            / count,
        sum(&all, |m| f64::from(m.crossed)) / age,
        100.0 * sum(&all, |m| m.bonded as f64) / age,
        sum(&all, |m| f64::from(m.apart)) / sum(&all, |m| m.accompanied as f64),
        sum(&all, |m| f64::from(m.received)) / age,
    );
}

fn interval(gaps: &[f64]) -> String {
    let count = gaps.len() as f64;
    let mean = gaps.iter().sum::<f64>() / count;
    let spread = gaps.iter().map(|gap| (gap - mean).powi(2)).sum::<f64>() / (count - 1.0);
    format!("{mean:+.1} ±{:.1}", 1.96 * (spread / count).sqrt())
}
