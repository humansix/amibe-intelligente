//! Can a body with many senses learn which one to listen to, moment by moment?
//! Writes target/attention.html, to see two bodies live.
//!
//!     cargo run --release --example attention -- [first seed] [lives]

use std::fmt::Write;
use std::time::Instant;

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::attention::{
    Gate, HEED, Listens, Meadow, Opens, PUSHES, Scene, Told, meadow,
};
use amibe_intelligente::life::nerves::Plasticity;
use amibe_intelligente::speech::gestures::shore;

const PERIODS: usize = 10;
const PERIOD: usize = 6_000;
/// One step out of this many is shown.
const EVERY: usize = 3;

/// Half the width of a 95% interval on the mean.
fn margin(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    // Student's t, close enough from 16 lives.
    let t = 1.96 + 2.4 / (n - 1.0) + 3.0 / (n - 1.0).powi(2);
    (mean, t * (spread / n).sqrt())
}

/// Worth of the things reached per 1,000 steps, over these periods.
fn worth(told: &Told, meadow: &Meadow, periods: std::ops::Range<usize>) -> f32 {
    let long = (periods.len() * PERIOD) as f32 / 1_000.0;
    let sum = |counts: &[u32]| counts[periods.clone()].iter().sum::<u32>() as f32;
    (sum(&told.meals) + meadow.others * sum(&told.others)) / long
}

/// A life as text for the page: where the body is, what it lets through, and things that move.
fn film(listens: Listens, rate: f32, seed: u64) -> String {
    let (mut frames, mut moves, mut start) = (String::new(), String::new(), String::new());
    let mut last: Vec<Vec<(f32, f32)>> = Vec::new();
    let (mut step, mut meals, mut shown) = (0, 0, 0);
    // Birth, then what it has learned, then the change at half-life.
    let windows = [0..4_500, 25_500..34_500, 40_000..43_000];
    let watch = |scene: Scene| {
        meals += scene.fed;
        if step % EVERY == 0 && windows.iter().any(|window| window.contains(&step)) {
            for (kind, things) in scene.things.iter().enumerate() {
                for (i, at) in things.iter().enumerate() {
                    if last.is_empty() {
                        write!(start, "[{:.1},{:.1}],", at.0, at.1).unwrap();
                    } else if last[kind][i] != *at {
                        let thing = kind * things.len() + i;
                        write!(moves, "[{shown},{thing},{:.1},{:.1}],", at.0, at.1).unwrap();
                    }
                }
            }
            last = scene.things.to_vec();
            let (x, y) = scene.at;
            write!(frames, "[{step},{x:.1},{y:.1},{},{meals}", scene.feeds).unwrap();
            for open in scene.open {
                write!(frames, ",{}", (open * 100.0).round()).unwrap();
            }
            frames.push_str("],");
            shown += 1;
        }
        step += 1;
    };
    let pushes = Plasticity { rate, ..PUSHES };
    meadow().live(&shore(), seed, listens, pushes, (PERIODS, PERIOD), watch);
    format!("{{\"start\":[{start}],\"moves\":[{moves}],\"frames\":[{frames}]}}")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(360_000), number(64));
    let usual = meadow();
    let trial = Gate {
        opens: Opens::Some,
        rate: 3.0,
        trace: 0.95,
        stays: 40,
        ..HEED
    };
    let one = Gate {
        opens: Opens::One,
        trace: 0.99,
        ..trial
    };
    let long = Gate {
        trace: 0.95,
        ..HEED
    };
    // The rates of the bodies without a gate are the best for each meadow, on practice seeds: all at once, each
    // through its own links, by rote, and the right sense given. Then, for the rows added after a review: all at
    // once in a body that forgets less, and in layers (0 where it was not tuned).
    let meadows = [
        ("8 senses", usual, [3.0, 6.0, 12.0, 6.0], [3.0, 3.0]),
        (
            "16 senses",
            Meadow {
                senses: 16,
                ..usual
            },
            [3.0, 6.0, 6.0, 12.0],
            [1.5, 1.5],
        ),
        (
            "32 senses",
            Meadow {
                senses: 32,
                ..usual
            },
            [3.0, 6.0, 6.0, 6.0],
            [0.4, 0.0],
        ),
        (
            "16 senses, 16 moments",
            Meadow {
                senses: 16,
                moments: 16,
                ..usual
            },
            [3.0, 12.0, 12.0, 12.0],
            [1.5, 1.5],
        ),
        (
            "uneven senses",
            Meadow {
                uneven: 4.0,
                ..usual
            },
            [3.0, 3.0, 3.0, 12.0],
            [1.5, 1.5],
        ),
        (
            "others harm",
            Meadow {
                others: -0.3,
                ..usual
            },
            [12.0, 24.0, 6.0, 12.0],
            [3.0, 12.0],
        ),
        (
            "late rewards",
            Meadow { late: 10, ..usual },
            [3.0, 12.0, 12.0, 12.0],
            [1.5, 3.0],
        ),
        // Never tried on practice seeds: the rates are those of the first meadow.
        (
            "short moments",
            Meadow {
                lasts: 100,
                ..usual
            },
            [3.0, 6.0, 12.0, 6.0],
            [3.0, 3.0],
        ),
    ];
    println!("{lives} lives from seed {first}, of {PERIODS} periods of {PERIOD} steps.");
    println!(
        "Worth per 1,000 steps: whole life, before the change (periods 4 and 5), just after (6), at the end (9 and 10)."
    );
    let mut curves = String::new();
    for (m, (name, meadow, rates, later)) in meadows.into_iter().enumerate() {
        let mut rows = vec![
            ("attention", Listens::Gate(HEED), 6.0),
            ("all, mixed", Listens::Mixed, rates[0]),
            ("all, own links", Listens::Each, rates[1]),
            ("by rote", Listens::ByRote, rates[2]),
            ("told what to smell", Listens::Right(0.0), rates[3]),
        ];
        if m == 0 {
            let blind = Gate {
                knows: false,
                ..HEED
            };
            let misled = Gate { late: 200, ..HEED };
            rows.push(("attention, no moment", Listens::Gate(blind), 6.0));
            rows.push(("attention, misled", Listens::Gate(misled), 6.0));
            rows.push(("some, by trial", Listens::Gate(trial), 6.0));
            rows.push(("one, by trial", Listens::Gate(one), 6.0));
        }
        if m == 0 || meadow.late > 0 {
            rows.push(("attention, long memory", Listens::Gate(long), 6.0));
        }
        // Added after a review, with no prediction.
        let ajar = Gate { least: 0.1, ..HEED };
        let patient = Gate {
            rate: 0.3,
            trace: 0.95,
            ..HEED
        };
        let added = rows.len();
        rows.push(("told, others at 0.1", Listens::Right(0.1), 6.0));
        rows.push(("attention, least 0.1", Listens::Gate(ajar), 6.0));
        rows.push(("attention, patient", Listens::Gate(patient), 6.0));
        rows.push(("attention, own links", Listens::GateEach(HEED), 12.0));
        rows.push(("mixed, forgets less", Listens::Mixed, later[0]));
        if later[1] > 0.0 {
            rows.push(("layers, no gate", Listens::Layers, later[1]));
        }
        let jobs: Vec<(usize, u64)> = (0..rows.len())
            .flat_map(|r| (0..lives).map(move |life| (r, life)))
            .collect();
        let live = |r: usize, life: u64| {
            let mut pushes = Plasticity {
                rate: rows[r].2,
                ..PUSHES
            };
            if rows[r].0 == "mixed, forgets less" {
                pushes.memory.forgetting = 0.0003;
            }
            meadow.live(
                &shore(),
                first + life,
                rows[r].1,
                pushes,
                (PERIODS, PERIOD),
                |_| {},
            )
        };
        let told = in_parallel(&jobs, |&(r, life)| live(r, life));
        println!("\n{name}");
        let whole = |told: &[Told]| -> Vec<f32> {
            told.iter().map(|t| worth(t, &meadow, 0..PERIODS)).collect()
        };
        let heeds = whole(&told[..lives as usize]);
        for (r, told) in told.chunks(lives as usize).enumerate() {
            let mean = |periods: std::ops::Range<usize>| {
                let each: Vec<f32> = told
                    .iter()
                    .map(|t| worth(t, &meadow, periods.clone()))
                    .collect();
                margin(&each)
            };
            if r == added {
                println!("   Added after a review:");
            }
            print!("   {:<24}", rows[r].0);
            for periods in [0..PERIODS, 3..5, 5..6, 8..10] {
                let (mean, margin) = mean(periods);
                print!("{mean:>6.1} ±{margin:<4.1}");
            }
            let apart: Vec<f32> = heeds.iter().zip(whole(told)).map(|(a, b)| a - b).collect();
            let (apart, margin) = margin(&apart);
            let heeded = |period: usize| {
                told.iter().map(|t| t.heeded[period]).sum::<f32>() * 100.0
                    / (lives as usize * PERIOD) as f32
            };
            print!(
                "  attention {apart:>+5.1} ±{margin:<4.1} right sense {:>3.0}% {:>3.0}%",
                heeded(4),
                heeded(9)
            );
            print!("  links {} used {}", told[0].links, told[0].used);
            if [0, 2].contains(&m) && r < 5 {
                let start = Instant::now();
                live(r, 0);
                let speed = (PERIODS * PERIOD) as f64 / start.elapsed().as_secs_f64();
                print!("  {:.0},000 steps per second", speed / 1_000.0);
            }
            println!();
            if m == 0 && [0, 1, 3, 4].contains(&r) {
                let each: Vec<String> = (0..PERIODS)
                    .map(|p| format!("{:.2}", mean(p..p + 1).0))
                    .collect();
                write!(curves, "[{}],", each.join(",")).unwrap();
            }
        }
    }
    let films = [(Listens::Gate(HEED), 6.0), (Listens::Mixed, 3.0)]
        .map(|(listens, rate)| film(listens, rate, first));
    let data = format!(
        "{{\"every\":{EVERY},\"half\":{},\"curves\":[{curves}],\"films\":[{}]}}",
        PERIODS * PERIOD / 2,
        films.join(",")
    );
    let data = data.replace(",]", "]");
    let page = include_str!("page.html").replace("/* data */ null", &data);
    std::fs::create_dir_all("target").expect("target");
    std::fs::write("target/attention.html", page).expect("page");
}
