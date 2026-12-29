//! Can the cells of a body learn what to say, and whom to listen to?
//! Writes target/listening.html, to see two bodies live.
//!
//!     cargo run --release --example listening -- [first seed] [lives]

use std::fmt::Write;
use std::time::Instant;

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::attention::{Gate, HEED, Listens, PUSHES, meadow};
use amibe_intelligente::life::listening::{
    Body, EARS, Event, Hears, Says, Scene, Stops, Told, VOICES, body,
};
use amibe_intelligente::life::nerves::{Memory, Plasticity};
use amibe_intelligente::speech::gestures::shore;

const PERIODS: usize = 10;
const PERIOD: usize = 12_000;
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

/// Meals per 1,000 steps, over these periods.
fn rate(meals: &[u32], periods: std::ops::Range<usize>) -> f32 {
    let long = (periods.len() * PERIOD) as f32 / 1_000.0;
    meals[periods].iter().sum::<u32>() as f32 / long
}

/// A life as text for the page: where the body is, whom its cells listen to, what they say, and things that move.
fn film(body: Body, seed: u64) -> String {
    let (mut frames, mut moves, mut start) = (String::new(), String::new(), String::new());
    let mut last: Vec<Vec<(f32, f32)>> = Vec::new();
    let (mut step, mut meals, mut shown) = (0, 0, 0);
    // Birth, then what it has learned, then the change at half-life.
    let windows = [0..4_500, 55_500..64_500, 100_000..103_000];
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
            // All cells listen alike.
            for open in &scene.open[0] {
                write!(frames, ",{}", (open * 100.0).round()).unwrap();
            }
            for said in scene.said {
                let loud = said.iter().fold(0.0f32, |a, b| a.max(*b));
                let released = |(i, one): (usize, &f32)| u32::from(*one > 0.0) << i;
                let packets: u32 = said.iter().enumerate().map(released).sum();
                write!(frames, ",{packets},{}", (loud * 100.0).round()).unwrap();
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
    let (first, lives) = (number(370_000), number(32));
    let with = |p: Plasticity, rate: f32| Plasticity { rate, ..p };
    // The rates of each body are the best of those tried for it on practice seeds.
    let all = |cells: usize| Body {
        hears: Hears::All,
        says: Says::Learned(with(VOICES, 6.0)),
        pushes: with(EARS, 0.3),
        ..body(cells)
    };
    let told = |cells: usize| Body {
        hears: Hears::Told(0.1),
        ..body(cells)
    };
    let (eight, sixteen) = (body(8), body(16));
    let apart = Body {
        apart: true,
        ..eight
    };
    let born = Plasticity {
        rate: 0.0,
        newborn: 4.0,
        memory: Memory {
            forgetting: 0.0,
            ..VOICES.memory
        },
        ..VOICES
    };
    let given = Plasticity {
        rate: 6.0,
        newborn: 0.3,
        memory: Memory {
            forgetting: 0.0003,
            ..EARS.memory
        },
        ..EARS
    };
    let happens = |body: Body, event: Event| Body { event, ..body };
    let stops = |body: Body, stops: Stops| Body { stops, ..body };
    let change = happens(eight, Event::Change);
    let groups: Vec<(&str, Vec<(&str, Body)>)> = vec![
        (
            "Sizes",
            vec![
                ("4 cells, learned", body(4)),
                ("4 cells, hear all", all(4)),
                ("4 cells, told", told(4)),
                ("8 cells, learned", eight),
                ("8 cells, hear all", all(8)),
                ("8 cells, told", told(8)),
                ("16 cells, learned", sixteen),
                ("16 cells, hear all", all(16)),
                ("16 cells, told", told(16)),
            ],
        ),
        (
            "8 cells, what counts",
            vec![
                (
                    "each hears itself",
                    Body {
                        hears: Hears::Itself,
                        ..eight
                    },
                ),
                (
                    "voices as born",
                    Body {
                        says: Says::Learned(born),
                        ..eight
                    },
                ),
                (
                    "no echo",
                    Body {
                        echo: false,
                        ..eight
                    },
                ),
                (
                    "smells passed on",
                    Body {
                        says: Says::Smells,
                        pushes: given,
                        ..eight
                    },
                ),
                (
                    "ears apart, hear all",
                    Body {
                        hears: Hears::All,
                        pushes: with(EARS, 0.3),
                        ..apart
                    },
                ),
            ],
        ),
        (
            "8 cells, foods change",
            vec![
                ("learned", change),
                ("hear all", happens(all(8), Event::Change)),
                ("told", happens(told(8), Event::Change)),
                ("listening stops", stops(change, Stops::Listening)),
            ],
        ),
        (
            "8 cells, voices change, nothing more is learned",
            vec![
                ("nothing happens", stops(eight, Stops::Everything)),
                (
                    "exchanged",
                    stops(happens(eight, Event::Swap), Stops::Everything),
                ),
                (
                    "strangers",
                    stops(happens(eight, Event::Strangers), Stops::Everything),
                ),
                ("16 cells, nothing", stops(sixteen, Stops::Everything)),
                (
                    "16 cells, exchanged",
                    stops(happens(sixteen, Event::Swap), Stops::Everything),
                ),
                ("ears apart, nothing", stops(apart, Stops::Everything)),
                (
                    "ears apart, exchanged",
                    stops(happens(apart, Event::Swap), Stops::Everything),
                ),
                ("ears apart, learns", happens(apart, Event::Swap)),
                ("strangers, learns", happens(eight, Event::Strangers)),
            ],
        ),
        (
            "16 cells, half of them die",
            vec![
                ("learned", happens(sixteen, Event::Death)),
                ("hear all", happens(all(16), Event::Death)),
                (
                    "listening stops",
                    stops(happens(sixteen, Event::Death), Stops::Listening),
                ),
                (
                    "all learning stops",
                    stops(happens(sixteen, Event::Death), Stops::Everything),
                ),
            ],
        ),
        (
            "16 cells, half of them fall sick",
            vec![
                ("learned", happens(sixteen, Event::Sickness)),
                ("hear all", happens(all(16), Event::Sickness)),
                (
                    "listening stops",
                    stops(happens(sixteen, Event::Sickness), Stops::Listening),
                ),
                (
                    "all learning stops",
                    stops(happens(sixteen, Event::Sickness), Stops::Everything),
                ),
            ],
        ),
    ];
    // Added after a review, with no prediction. Settings from its practice seeds.
    let rote = |rate: f32| {
        let lasting = |p: Plasticity| Plasticity {
            memory: Memory {
                forgetting: 0.00003,
                ..p.memory
            },
            ..p
        };
        Body {
            rote: true,
            hears: Hears::All,
            says: Says::Learned(lasting(with(VOICES, rate))),
            pushes: lasting(with(EARS, 0.6)),
            ..apart
        }
    };
    let passed = |pushers: usize| Body {
        pushers,
        says: Says::Smells,
        pushes: given,
        ..eight
    };
    let mut groups = groups;
    groups.push((
        "Added after a review",
        vec![
            ("by rote, voices 9", rote(9.0)),
            ("by rote, voices 6", rote(6.0)),
            ("smells passed, 1 pushes", passed(1)),
            ("smells passed, 2 push", passed(2)),
            ("smells passed, 4 push", passed(4)),
            (
                "16 cells, all exchanged",
                stops(happens(sixteen, Event::SwapAll), Stops::Everything),
            ),
            (
                "strangers and ears",
                stops(happens(eight, Event::Migrants), Stops::Everything),
            ),
        ],
    ));
    println!("{lives} lives from seed {first}, of {PERIODS} periods of {PERIOD} steps.");
    println!(
        "Meals per 1,000 steps: whole life, before half-life (periods 4 and 5), just after (6), at the end (9 and 10)."
    );
    let show = |name: &str, told: &[Vec<u32>]| {
        print!("   {name:<24}");
        for periods in [0..PERIODS, 3..5, 5..6, 8..10] {
            let each: Vec<f32> = told.iter().map(|m| rate(m, periods.clone())).collect();
            let (mean, margin) = margin(&each);
            print!("{mean:>6.1} ±{margin:<4.1}");
        }
    };
    let mut curves = String::new();
    for (g, (name, rows)) in groups.iter().enumerate() {
        println!("\n{name}");
        let jobs: Vec<(usize, u64)> = (0..rows.len())
            .flat_map(|r| (0..lives).map(move |life| (r, life)))
            .collect();
        let live = |r: usize, life: u64| {
            rows[r]
                .1
                .live(&shore(), first + life, (PERIODS, PERIOD), |_| {})
        };
        let told: Vec<Told> = in_parallel(&jobs, |&(r, life)| live(r, life));
        for (r, told) in told.chunks(lives as usize).enumerate() {
            let meals: Vec<Vec<u32>> = told.iter().map(|t| t.meals.clone()).collect();
            show(rows[r].0, &meals);
            let heeded = told.iter().map(|t| t.heeded[4]).sum::<f32>() * 100.0
                / (lives as usize * PERIOD) as f32;
            let likes: Vec<f32> = told.iter().map(|t| t.alike).collect();
            let (likes, margin) = margin(&likes);
            let understood = told.iter().map(|t| t.understood).sum::<f32>() / lives as f32;
            print!(
                "  right cells {heeded:>3.0}%  alike {likes:>5.2} ±{margin:.2}  understood {understood:>5.2}  links {}",
                told[0].links
            );
            if g == 0 {
                let start = Instant::now();
                live(r, 0);
                let speed = (PERIODS * PERIOD) as f64 / start.elapsed().as_secs_f64();
                print!("  {:.0},000 steps per second", speed / 1_000.0);
            }
            println!();
            if g == 2 {
                let each: Vec<String> = (0..PERIODS)
                    .map(|p| {
                        let sum: f32 = meals.iter().map(|m| rate(m, p..p + 1)).sum();
                        format!("{:.2}", sum / lives as f32)
                    })
                    .collect();
                write!(curves, "[{}],", each.join(",")).unwrap();
            }
        }
    }
    println!("\nOne cell with all the senses, and attention (experiment 23), foods change");
    let gate = Gate {
        rate: 0.4,
        least: 0.1,
        ..HEED
    };
    let pushes = Plasticity {
        memory: VOICES.memory,
        ..PUSHES
    };
    let seeds: Vec<u64> = (first..first + lives).collect();
    let live = |seed: u64| {
        let life = (PERIODS, PERIOD);
        meadow().live(&shore(), seed, Listens::Gate(gate), pushes, life, |_| {})
    };
    let told = in_parallel(&seeds, |&seed| live(seed));
    let meals: Vec<Vec<u32>> = told.iter().map(|t| t.meals.clone()).collect();
    show("one cell", &meals);
    let start = Instant::now();
    live(first);
    let speed = (PERIODS * PERIOD) as f64 / start.elapsed().as_secs_f64();
    println!(
        "  links {}  {:.0},000 steps per second",
        told[0].links,
        speed / 1_000.0
    );

    println!("\nAdded after a review: one cell with all the senses, nothing happens");
    let best = Plasticity {
        rate: 3.0,
        memory: Memory {
            forgetting: 0.00003,
            ..pushes.memory
        },
        ..pushes
    };
    for (name, pushes) in [("one cell", pushes), ("one cell, best settings", best)] {
        // Its foods change at half-life: only the first half of a life twice as long is kept.
        let life = (2 * PERIODS, PERIOD);
        let told = in_parallel(&seeds, |&seed| {
            meadow().live(&shore(), seed, Listens::Gate(gate), pushes, life, |_| {})
        });
        let meals: Vec<Vec<u32>> = told.iter().map(|t| t.meals[..PERIODS].to_vec()).collect();
        show(name, &meals);
        println!();
    }

    let films = [change, happens(all(8), Event::Change)].map(|body| film(body, first));
    let data = format!(
        "{{\"half\":{},\"curves\":[{curves}],\"films\":[{}]}}",
        PERIODS * PERIOD / 2,
        films.join(",")
    );
    let data = data.replace(",]", "]");
    let page = include_str!("page.html").replace("/* data */ null", &data);
    std::fs::create_dir_all("target").expect("target");
    std::fs::write("target/listening.html", page).expect("page");
}
