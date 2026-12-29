//! Do lineages that live varied changes learn to face one that none of them met?
//! While it runs, open target/varied.html in a browser.
//!
//!     cargo run --release --example varied -- [first seed] [lineages] [generations] [row, all by default]

#[path = "../lineages/live.rs"]
mod live;

use amibe_intelligente::genes::lineage::{self, Genes, Lineage, SETTINGS, Way, World};
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::nerves::ENGRAVED;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::phrase::{By, Phrase, Told, both};

use live::{Live, mean};

const STEPS: usize = 12_000;
const PART: usize = 2_000;
const LONG: usize = 36_000;
/// Lives of one body in two of the last generation: one in each of the four worlds it may meet.
const TRIALS: u64 = 4;

const GENES: Way = Way {
    sketch: true,
    learns: false,
};
const LEARNING: Way = Way {
    sketch: false,
    learns: true,
};
const BOTH: Way = Way {
    sketch: true,
    learns: true,
};
const CHANGES: [&str; 3] = ["grips", "scents", "pushes"];

/// The two others vary. This one never does, but is reversed in all lives if `new`.
fn without(missing: usize, new: bool) -> World {
    World::Varied {
        varies: std::array::from_fn(|i| i != missing),
        reversed: std::array::from_fn(|i| new && i == missing),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lineages, generations) = (number(350_000), number(8), number(80) as usize);
    let only = number(u64::MAX) as usize;
    let base = Lineage {
        phrase: Phrase {
            pushes: By::Senses,
            grip: By::Senses,
            memory: ENGRAVED,
            ..both(4)
        },
        way: BOTH,
        world: World::Stable,
        bodies: 48,
        parents: 12,
        lives: 4,
        steps: STEPS,
        mutates: 0.03,
        mutation: 2.0,
        shift: 0.03,
        settings: lineage::STRENGTH,
        selected: true,
    };
    let attentive = Lineage {
        settings: lineage::ATTENTION,
        ..base
    };
    let mut rows: Vec<(&str, Option<usize>, Lineage)> = vec![("both", None, base)];
    for missing in 0..3 {
        let world = without(missing, false);
        rows.push(("both", Some(missing), Lineage { world, ..base }));
        rows.push((
            "both, attention",
            Some(missing),
            Lineage { world, ..attentive },
        ));
    }
    let world = without(2, false);
    rows.push((
        "learning",
        Some(2),
        Lineage {
            world,
            way: LEARNING,
            ..base
        },
    ));
    rows.push((
        "genes",
        Some(2),
        Lineage {
            world,
            way: GENES,
            ..base
        },
    ));
    rows.push((
        "attention, random parents",
        Some(2),
        Lineage {
            world,
            selected: false,
            ..attentive
        },
    ));

    // Doubt evolves too, after alertness and focus.
    rows.push((
        "attention and doubt",
        Some(2),
        Lineage {
            world,
            settings: lineage::DOUBT + 1,
            ..base
        },
    ));

    if only < rows.len() {
        rows = vec![rows[only]];
    }
    let jobs: Vec<(usize, u64)> = (0..lineages)
        .flat_map(|l| (0..rows.len()).map(move |r| (r, l)))
        .collect();
    let live = Live {
        file: "target/varied",
        words: include_str!("words.js"),
        rows: rows
            .iter()
            .map(|(name, missing, lineage)| {
                let way = if *name == "both, attention" {
                    "attention"
                } else {
                    name
                };
                let (key, new) = match missing {
                    Some(missing) => (CHANGES[*missing], without(*missing, true)),
                    None => ("any", World::Turned),
                };
                (way, key, *lineage, new)
            })
            .collect(),
        shown: STEPS,
    };
    let bodies = live.run(&jobs, first, generations);
    let of = |r: usize| -> Vec<Vec<Genes>> {
        let all = jobs.iter().zip(&bodies).filter(|((row, _), _)| *row == r);
        all.map(|(_, genes)| genes.clone()).collect()
    };
    println!(
        "{lineages} lineages from seed {first}, {generations} generations of 48 bodies, lives of {STEPS} steps."
    );
    let judge = |name: &str, all: &[Vec<Genes>], lineage: &Lineage, steps: usize| {
        let jobs: Vec<(usize, usize, u64)> = (0..all.len())
            .flat_map(|l| {
                (0..all[l].len())
                    .step_by(2)
                    .flat_map(move |b| (0..TRIALS).map(move |t| (l, b, t)))
            })
            .collect();
        let parts = steps / PART;
        let lives = in_parallel(&jobs, |&(l, b, t)| {
            let seed = (first << 24) + ((l as u64) << 16) + b as u64 * TRIALS + t;
            all[l][b].live(lineage, &shore(), seed, (parts, PART), |_| {})
        });
        let part = |lives: &[Told], parts: std::ops::Range<usize>| {
            let sum = |counts: &[u32]| counts[parts.clone()].iter().sum::<u32>() as f32;
            let worth = |l: &Told| 0.3 * sum(&l.arrivals) + 0.7 * sum(&l.right) - sum(&l.poisons);
            lives.iter().map(worth).sum::<f32>() * 1_000.0
                / (lives.len() * parts.len() * PART) as f32
        };
        let each: Vec<f32> = lives
            .chunks(lives.len() / all.len())
            .map(|lives| part(lives, 0..parts))
            .collect();
        let (worthy, margin) = mean(&each);
        // Too few meals and harms to learn from.
        let idle = |l: &&Told| l.arrivals.iter().chain(&l.poisons).sum::<u32>() < 10;
        let idle = lives.iter().filter(idle).count() * 100 / lives.len();
        print!("   {name:<28}{worthy:>6.1} ±{margin:<4.1}{idle:>4}% ");
        let shown = if parts > 6 { parts / 6 } else { 1 };
        for p in 0..parts / shown {
            print!("{:>6.1}", part(&lives, p * shown..(p + 1) * shown));
        }
        println!("  {each:.1?}");
    };
    let famine = |all: &[Vec<Genes>], lineage: &Lineage| {
        // The usual world otherwise, after 6,000 steps without food.
        let world = World::Famine(3);
        judge(
            "born in a famine",
            all,
            &Lineage { world, ..*lineage },
            STEPS,
        );
    };
    for (r, (name, missing, lineage)) in rows.iter().enumerate() {
        let mine = of(r);
        println!(
            "\n{name}, never met: {}",
            missing.map_or("any", |m| CHANGES[m])
        );
        judge("what its ancestors met", &mine, lineage, STEPS);
        let at = |world| Lineage { world, ..*lineage };
        // One thing reversed, and nothing varies.
        let alone = |new: usize| World::Varied {
            varies: [false; 3],
            reversed: std::array::from_fn(|i| i == new),
        };
        let with = |setting: usize, value: f32| {
            let mut mine = mine.clone();
            let all = mine.iter_mut().flatten();
            all.for_each(|genes| genes.settings[setting] = value);
            mine
        };
        for new in (0..3).filter(|&m| missing.is_none_or(|missing| missing == m)) {
            let world = match missing {
                Some(_) => without(new, true),
                None => alone(new),
            };
            judge(
                &format!("never met: {}", CHANGES[new]),
                &mine,
                &at(world),
                STEPS,
            );
            judge("   longer", &mine, &at(world), LONG);
            if missing.is_none() {
                // As the varied lineages meet it.
                let world = without(new, true);
                judge("   and the others vary", &mine, &at(world), STEPS);
                judge("   and the others vary, longer", &mine, &at(world), LONG);
            } else {
                // As specialists meet it.
                let world = alone(new);
                judge("   and nothing varies", &mine, &at(world), STEPS);
                judge("   and nothing varies, longer", &mine, &at(world), LONG);
            }
        }
        judge("pushes scrambled", &mine, &at(World::Scrambled), STEPS);
        famine(&mine, lineage);
        let learned = lineage.way == BOTH && lineage.selected;
        let last = missing.map_or(alone(2), |m| without(m, true));
        if learned {
            println!("   Without the sketch they inherited:");
            let mine = with(lineage::STRENGTH - 1, 0.0);
            judge("what its ancestors met", &mine, lineage, STEPS);
            judge("the last one never met, longer", &mine, &at(last), LONG);
            judge("pushes scrambled", &mine, &at(World::Scrambled), STEPS);
        }
        let doubts: &[f32] = match lineage.settings {
            _ if !learned => &[],
            settings if settings > lineage::DOUBT => &[0.0],
            _ => &[0.3, 1.0],
        };
        for &doubt in doubts {
            let mine = with(lineage::DOUBT, doubt);
            println!("   With a doubt of {doubt}, set by hand:");
            judge("what its ancestors met", &mine, lineage, STEPS);
            judge("the last one never met, longer", &mine, &at(last), LONG);
            famine(&mine, lineage);
        }
        print!("  ");
        for (i, (name, ..)) in SETTINGS.iter().enumerate().take(lineage.settings) {
            let each = mine
                .iter()
                .map(|b| b.iter().map(|g| g.settings[i]).sum::<f32>() / b.len() as f32);
            let (mean, margin) = mean(&each.collect::<Vec<_>>());
            print!(" {name} {mean:.3}±{margin:.3}");
        }
        println!();
    }
}
