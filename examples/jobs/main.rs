//! Can cells with different jobs each learn whom to listen to?
//! Writes target/jobs.html, to see two bodies live. The results appear there as they come.
//!
//!     cargo run --release --example jobs -- [first seed] [lives]

use std::fmt::Write;
use std::ops::Range;

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::nerves::{Memory, Plasticity};
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::jobs::{
    Body, Event, HEEDS, Hears, Heed, LEGS, MOUTHS, NOSES, Scene, Told, body,
};

const PERIODS: usize = 10;
const PERIOD: usize = 16_000;
/// One step out of this many is shown.
const EVERY: usize = 3;

/// Mean, and half the width of its 95% interval.
fn margin(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    // Student's t, close enough from 16 lives.
    let t = 1.96 + 2.4 / (n - 1.0) + 3.0 / (n - 1.0).powi(2);
    (mean, t * (spread / n).sqrt())
}

/// Per 1,000 steps, over these periods.
fn rate(counts: &[u32], periods: Range<usize>) -> f32 {
    let long = (periods.len() * PERIOD) as f32 / 1_000.0;
    counts[periods].iter().sum::<u32>() as f32 / long
}

/// A life as text for the page: where the body is, what its cells listen to, and the things that move.
fn film(body: Body, seed: u64) -> String {
    let (mut frames, mut moves, mut start) = (String::new(), String::new(), String::new());
    let mut last: Vec<(f32, f32)> = Vec::new();
    let (mut step, mut reached, mut held, mut shown) = (0, 0, 0, 0);
    let half = PERIODS * PERIOD / 2;
    // Birth, what it has learned, the change at half-life, then what has been learned again.
    let end = PERIODS * PERIOD;
    let windows = [0..3_000, half - 3_000..half + 3_000, end - 3_000..end];
    let watch = |scene: Scene| {
        reached += scene.reached;
        held += scene.held;
        if step % EVERY == 0 && windows.iter().any(|window| window.contains(&step)) {
            let places: Vec<(f32, f32)> = scene.things.iter().flatten().map(|t| t.at).collect();
            for (i, at) in places.iter().enumerate() {
                if last.is_empty() {
                    write!(start, "[{:.1},{:.1}],", at.0, at.1).unwrap();
                } else if last[i] != *at {
                    write!(moves, "[{shown},{i},{:.1},{:.1}],", at.0, at.1).unwrap();
                }
            }
            last = places;
            let (x, y) = scene.at;
            let (feeds, tells) = (scene.feeds, NOSES + scene.tells);
            write!(
                frames,
                "[{step},{x:.1},{y:.1},{feeds},{tells},{reached},{held}"
            )
            .unwrap();
            for cell in 0..scene.open.len() {
                let job = match (scene.alive[cell], scene.mouths[cell]) {
                    (false, _) => 2,
                    (true, mouth) => u32::from(mouth),
                };
                write!(frames, ",{job}").unwrap();
                for open in &scene.open[cell] {
                    write!(frames, ",{}", (open * 100.0).round()).unwrap();
                }
            }
            frames.push_str("],");
            shown += 1;
        }
        step += 1;
    };
    body.live(&shore(), seed, (PERIODS, PERIOD), watch);
    format!("{{\"start\":[{start}],\"moves\":[{moves}],\"frames\":[{frames}]}}")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(380_000), number(32));
    let four = body();
    let hears = |body: Body, hears: Hears| Body { hears, ..body };
    let of = |cells: usize| Body {
        legs: cells,
        mouths: cells,
        ..four
    };
    // Rivals have settings of their own, the best of those tried for them on practice seeds.
    let shared = |body: Body| {
        let loud = if body.legs == 1 { 1.0 } else { HEEDS.loud };
        let p = Heed {
            loud,
            swayed: 0.05,
            ..HEEDS
        };
        hears(body, Hears::Shared(p))
    };
    let told = |body: Body| hears(body, Hears::Told(0.1));
    let heeds = |p: Heed| hears(four, Hears::Own(p));
    let learns = |p: Plasticity, rate: f32, forgetting: f32| Plasticity {
        rate,
        memory: Memory {
            forgetting,
            ..p.memory
        },
        ..p
    };
    let rote = |forgetting: f32| Body {
        acts: [
            learns(LEGS, 2.0, forgetting),
            learns(MOUTHS, 12.0, forgetting),
        ],
        ..hears(four, Hears::ByRote)
    };
    let alike = Plasticity { rate: 1.5, ..LEGS };
    let happens = |body: Body, event: Event| Body { event, ..body };
    let groups: Vec<(&str, Vec<(&str, Body)>)> = vec![
        (
            "4 legs and 4 mouths",
            vec![
                ("each its own choice", four),
                ("told, each its own", told(four)),
                ("one choice for all", shared(four)),
                ("told, the same for all", hears(four, Hears::ToldAll(0.05))),
                ("hear all", hears(four, Hears::All)),
            ],
        ),
        (
            "What counts",
            vec![
                (
                    "loudness only",
                    heeds(Heed {
                        swayed: 0.0,
                        ..HEEDS
                    }),
                ),
                ("influence only", heeds(Heed { loud: 0.0, ..HEEDS })),
                (
                    "influence by rewards",
                    heeds(Heed {
                        rewards: true,
                        ..HEEDS
                    }),
                ),
                (
                    "jobs learn alike",
                    Body {
                        acts: [alike; 2],
                        ..four
                    },
                ),
            ],
        ),
        (
            "Sizes",
            vec![
                ("1 + 1, its own", of(1)),
                ("1 + 1, told", told(of(1))),
                ("1 + 1, one choice", shared(of(1))),
                ("2 + 2, its own", of(2)),
                ("2 + 2, told", told(of(2))),
                ("2 + 2, one choice", shared(of(2))),
                ("8 + 8, its own", of(8)),
                ("8 + 8, told", told(of(8))),
                ("8 + 8, one choice", shared(of(8))),
            ],
        ),
        (
            "The mouths die, half the legs become mouths",
            vec![
                ("with what they learned", happens(four, Event::Retrained)),
                ("newborns instead", happens(four, Event::Newborns)),
                ("told", happens(told(four), Event::Retrained)),
                ("8 + 8, what they learned", happens(of(8), Event::Retrained)),
                ("8 + 8, newborns", happens(of(8), Event::Newborns)),
            ],
        ),
        (
            "Foods and tongues change",
            vec![
                ("each its own choice", happens(four, Event::Change)),
                ("told, each its own", happens(told(four), Event::Change)),
                ("one choice for all", happens(shared(four), Event::Change)),
                ("by rote", happens(rote(0.00001), Event::Change)),
                (
                    "by rote, forgets more",
                    happens(rote(0.0001), Event::Change),
                ),
            ],
        ),
        ("By rote", vec![("nothing happens", rote(0.00001))]),
        // No prediction for these.
        (
            "Added after a review",
            vec![
                (
                    "by rewards, slower",
                    heeds(Heed {
                        rewards: true,
                        swayed: 0.2,
                        ..HEEDS
                    }),
                ),
                ("new acts, old choice", happens(four, Event::NewActs)),
                ("new choice, old acts", happens(four, Event::NewChoice)),
                ("told, newborns", happens(told(four), Event::Newborns)),
            ],
        ),
    ];
    std::fs::create_dir_all("target").expect("target");
    let films = [four, shared(four)].map(|body| film(happens(body, Event::Retrained), first));
    let films = format!("[{}]", films.join(",")).replace(",]", "]");
    let page = include_str!("page.html").replace("/* films */ null", &films);
    std::fs::write("target/jobs.html", page).expect("page");
    let all: usize = groups.iter().map(|(_, rows)| rows.len()).sum();
    let mut results = String::new();
    let mut publish = |row: &str| {
        results.push_str(row);
        let text = format!("results({{\"all\":{all},\"rows\":[{results}]}});");
        std::fs::write("target/jobs.js", text).expect("results");
    };
    publish("");

    println!("{lives} lives from seed {first}, of {PERIODS} periods of {PERIOD} steps.");
    println!(
        "Meals per 1,000 steps: whole life, before half-life (periods 4 and 5), just after (6), at the end (9 and 10)."
    );
    println!(
        "Then, at the end: foods held well among those reached, what each job listens to (nose, tongue),"
    );
    println!("and the cells that listen to their own sense more than to that of the other job.");
    for (group, rows) in &groups {
        println!("\n{group}");
        for (name, body) in rows {
            let seeds: Vec<u64> = (first..first + lives).collect();
            let start = std::time::Instant::now();
            let live = |&seed: &u64| body.live(&shore(), seed, (PERIODS, PERIOD), |_| {});
            let told: Vec<Told> = in_parallel(&seeds, live);
            let took = start.elapsed().as_secs_f32();
            print!("   {name:<24}");
            let mut numbers = Vec::new();
            for periods in [0..PERIODS, 3..5, 5..6, 8..10] {
                let each: Vec<f32> = told
                    .iter()
                    .map(|t| rate(&t.held, periods.clone()))
                    .collect();
                let (mean, margin) = margin(&each);
                print!("{mean:>6.1} ±{margin:<4.1}");
                numbers.push(format!("[{mean:.1},{margin:.1}]"));
            }
            let sum = |counts: fn(&Told) -> &Vec<u32>| {
                told.iter()
                    .map(|t| rate(counts(t), 8..PERIODS))
                    .sum::<f32>()
            };
            print!(
                "  held {:>3.0}%",
                100.0 * sum(|t| &t.held) / sum(|t| &t.reached)
            );
            let changes = !matches!(body.event, Event::Nothing | Event::Change);
            let legs = if changes { body.legs / 2 } else { body.legs };
            let cells = if changes {
                body.legs
            } else {
                body.legs + body.mouths
            };
            for (job, cells) in [("legs", 0..legs), ("mouths", legs..cells)] {
                let last = told
                    .iter()
                    .flat_map(|t| &t.heeded[PERIODS - 1][cells.clone()]);
                let last: Vec<[f32; 2]> = last.copied().collect();
                let [nose, tongue] = [0, 1].map(|sense| {
                    100.0 * last.iter().map(|one| one[sense]).sum::<f32>() / last.len() as f32
                });
                let own = |one: &&[f32; 2]| match job {
                    "legs" => one[0] > one[1],
                    _ => one[1] > one[0],
                };
                let own = last.iter().filter(own).count();
                print!("  {job} {nose:>2.0}% {tongue:>2.0}% ({own}/{})", last.len());
            }
            println!("  links {}  {took:.0} s", told[0].links);
            let curve: Vec<String> = (0..PERIODS)
                .map(|p| {
                    let sum: f32 = told.iter().map(|t| rate(&t.held, p..p + 1)).sum();
                    format!("{:.2}", sum / lives as f32)
                })
                .collect();
            publish(&format!(
                "[\"{group}\",\"{name}\",[{}],[{}],{}],",
                numbers.join(","),
                curve.join(","),
                told[0].links
            ));
        }
    }
    println!("\nAdded after a review: lives twice as long, events after period 10.");
    println!("Periods 9 and 10, then two by two.");
    let long: [(&str, Body); 4] = [
        ("foods change, own choice", happens(four, Event::Change)),
        (
            "foods change, by rote",
            happens(rote(0.0001), Event::Change),
        ),
        ("mouths with old links", happens(four, Event::Retrained)),
        ("newborn mouths", happens(four, Event::Newborns)),
    ];
    for (name, body) in long {
        let seeds: Vec<u64> = (first..first + lives).collect();
        let live = |&seed: &u64| body.live(&shore(), seed, (2 * PERIODS, PERIOD), |_| {});
        let told: Vec<Told> = in_parallel(&seeds, live);
        print!("   {name:<24}");
        let halves = (PERIODS..2 * PERIODS).step_by(2).map(|p| p..p + 2);
        for periods in std::iter::once(8..10).chain(halves) {
            let each: Vec<f32> = told
                .iter()
                .map(|t| rate(&t.held, periods.clone()))
                .collect();
            let (mean, margin) = margin(&each);
            print!("{mean:>6.1} ±{margin:<4.1}");
        }
        println!();
    }
}
