//! Can a body learn to predict a small physical world, and what its own acts do there? Writes target/physics.html.
//!
//!     cargo run --release --example physics -- [first seed] [lives]

use amibe_intelligente::engine::SIZE;
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::physics::{
    Babble, FORESIGHT, Foresees, Foresight, ICE, LAWS, Laws, MUD, Now, Ring, TURNED, World,
};

/// Steps between two points of the curves.
const PERIOD: usize = 10_000;
/// Periods in each part of life: it learns, then the laws change, then the first ones are back.
const PART: usize = 10;
/// Steps between two moments when it is asked what it foresees.
const ASKED: usize = 50;
/// How many steps ahead.
const AHEAD: [usize; 3] = [1, 5, 15];
/// Steps shown on the page, and how far ahead it foresees there.
const FILM: usize = 600;

#[derive(Clone, Copy, PartialEq)]
enum Mind {
    /// Expects what it smells to stay as it is.
    Still,
    /// Expects it to go on changing as it just did.
    GoesOn,
    /// Is told all: where things are, how fast they go, and the laws.
    Told,
    Learns(Foresight),
    /// Learns nothing any more once the first part of its life is over.
    Stops(Foresight),
}

#[derive(Default, Clone, Copy)]
struct Tally {
    /// Squared error, and that of one who expects nothing to change.
    ahead: [(f64, f64); 3],
    push: (f64, f64),
}

struct Life {
    /// Share of the change foreseen, in %, by period: 1, 5 and 15 steps ahead, then what a push changes.
    shares: Vec<[f32; 4]>,
    memories: f32,
}

fn gap(a: &Ring, b: &Ring) -> f64 {
    a.iter().zip(b).map(|(a, b)| f64::from(a - b).powi(2)).sum()
}

fn share((error, still): (f64, f64)) -> f32 {
    (100.0 * (1.0 - error / still)) as f32
}

/// What really comes, and what it foresees, at each step, if it pushes so.
fn foresees(
    mind: Mind,
    (world, body): (&World, &Foresees),
    mut pushes: impl FnMut() -> Ring,
    steps: usize,
) -> Vec<(Ring, Ring)> {
    let (mut real, mut told, mut now) = (world.clone(), world.calm(), body.now);
    (0..steps)
        .map(|_| {
            let pushes = pushes();
            real.step(&pushes);
            now = match mind {
                Mind::Still => now,
                Mind::GoesOn => Now {
                    smell: std::array::from_fn(|i| (now.smell[i] + now.change[i]).clamp(0.0, 1.0)),
                    ..now
                },
                Mind::Told => {
                    told.step(&pushes);
                    Now {
                        smell: told.smells(),
                        ..now
                    }
                }
                Mind::Learns(_) | Mind::Stops(_) => body.expects(&now, &pushes),
            };
            (real.smells(), now.smell)
        })
        .collect()
}

fn asks(mind: Mind, at: (&World, &Foresees), babble: &Babble, place: usize, tally: &mut Tally) {
    let mut babble = babble.clone();
    let seen = foresees(mind, at, || babble.pushes(), AHEAD[2]);
    for (tally, ahead) in tally.ahead.iter_mut().zip(AHEAD) {
        let (real, foreseen) = &seen[ahead - 1];
        tally.0 += gap(real, foreseen);
        tally.1 += gap(real, &at.1.now.smell);
    }
    // The same moment lived twice, with opposite pushes: only what they change differs.
    let holds = |place: usize| {
        let pushes: Ring = std::array::from_fn(|i| f32::from(i == place % SIZE));
        foresees(mind, at, || pushes, AHEAD[1])[AHEAD[1] - 1]
    };
    let (one, other) = (holds(place), holds(place + SIZE / 2));
    let differs = |a: &Ring, b: &Ring| -> Ring { std::array::from_fn(|i| a[i] - b[i]) };
    let real = differs(&one.0, &other.0);
    tally.push.0 += gap(&real, &differs(&one.1, &other.1));
    tally.push.1 += gap(&real, &[0.0; SIZE]);
}

fn live(mind: Mind, others: Laws, seed: u64) -> Life {
    // The world and the pushes do not depend on the mind.
    let mut world = World::new(LAWS, seed);
    let mut babble = Babble::new(seed ^ 0xbab);
    let p = match mind {
        Mind::Learns(p) | Mind::Stops(p) => p,
        _ => FORESIGHT,
    };
    let mut body = Foresees::new(p, world.smells());
    let mut shares = Vec::new();
    for period in 0..3 * PART {
        world.laws = if period / PART == 1 { others } else { LAWS };
        let learns = match mind {
            Mind::Learns(_) => true,
            Mind::Stops(_) => period < PART,
            _ => false,
        };
        let mut tally = Tally::default();
        for step in 0..PERIOD {
            if step % ASKED == 0 {
                asks(mind, (&world, &body), &babble, step / ASKED, &mut tally);
            }
            let pushes = babble.pushes();
            world.step(&pushes);
            if learns {
                body.learns(&pushes, world.smells());
            } else {
                body.feels(&pushes, world.smells());
            }
        }
        let [one, five, fifteen] = tally.ahead.map(share);
        shares.push([one, five, fifteen, share(tally.push)]);
    }
    Life {
        shares,
        memories: body.memories() as f32,
    }
}

/// Steps of a life after the first part: where the ball is, what is smelled, and what was foreseen 5 steps before.
fn film(seed: u64) -> Vec<serde_json::Value> {
    let mut world = World::new(LAWS, seed);
    let mut babble = Babble::new(seed ^ 0xbab);
    let mut body = Foresees::new(FORESIGHT, world.smells());
    let mut foreseen = std::collections::VecDeque::new();
    let mut film = Vec::new();
    for step in 0..PART * PERIOD + FILM {
        if step >= PART * PERIOD {
            let mut next = babble.clone();
            let mind = Mind::Learns(FORESIGHT);
            let seen = foresees(mind, (&world, &body), || next.pushes(), AHEAD[1]);
            foreseen.push_back(seen[AHEAD[1] - 1].1);
        }
        let pushes = babble.pushes();
        world.step(&pushes);
        body.learns(&pushes, world.smells());
        if foreseen.len() == AHEAD[1] {
            let short = |ring: Ring| ring.map(|one| (f64::from(one) * 1e3).round() / 1e3);
            let foreseen = foreseen.pop_front().expect("five");
            film.push(serde_json::json!([
                [world.apart.0, world.apart.1],
                pushes.iter().position(|&push| push > 0.0),
                short(world.smells()),
                short(foreseen),
            ]));
        }
    }
    film
}

/// Mean, and half the width of its 95% interval.
fn margin(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    // Student's t, close enough from 16 lives.
    let t = 1.96 + 2.4 / (n - 1.0) + 3.0 / (n - 1.0).powi(2);
    (mean, t * (spread / n).sqrt())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, lives) = (number(460_000), number(32));
    let rows = [
        ("nothing changes", Mind::Still),
        ("goes on as lately", Mind::GoesOn),
        (
            "one rule for all",
            Mind::Learns(Foresight {
                most: 1,
                asks: 1,
                rate: 0.0003,
                ..FORESIGHT
            }),
        ),
        (
            "ignores its acts",
            Mind::Learns(Foresight {
                knows_acts: false,
                rate: 0.1,
                ..FORESIGHT
            }),
        ),
        ("stops learning", Mind::Stops(FORESIGHT)),
        ("goes on learning", Mind::Learns(FORESIGHT)),
        ("told the laws", Mind::Told),
    ];
    println!(
        "{lives} lives from seed {first}. Share, in %, of the change in what is smelled that is foreseen."
    );
    println!(
        "Steps 80,001 to 100,000: 1, 5 and 15 steps ahead, and what a push changes 5 steps later. Then 5 steps ahead:"
    );
    println!(
        "in the 10,000 steps after the laws change, the last 20,000 with these laws, the 10,000 steps after the"
    );
    println!("first ones are back, and the last 20,000 of life. Then memories.");
    let seeds: Vec<u64> = (first..first + lives).collect();
    let mut worlds = Vec::new();
    for (world, others) in [("Mud", MUD), ("Ice", ICE), ("Pushes turned", TURNED)] {
        println!("\n{world}");
        let mut data = Vec::new();
        for (name, mind) in &rows {
            let lived = in_parallel(&seeds, |&seed| live(*mind, others, seed));
            let of = |from: usize, to: usize, what: usize| -> Vec<f32> {
                let mean = |life: &Life| {
                    let shares = life.shares[from..to].iter().map(|share| share[what]);
                    shares.sum::<f32>() / (to - from) as f32
                };
                lived.iter().map(mean).collect()
            };
            let mut columns: Vec<Vec<f32>> = (0..4).map(|what| of(PART - 2, PART, what)).collect();
            for part in [1, 2] {
                columns.push(of(part * PART, part * PART + 1, 1));
                columns.push(of((part + 1) * PART - 2, (part + 1) * PART, 1));
            }
            columns.push(lived.iter().map(|life| life.memories).collect());
            print!("{name:<18}");
            let mut numbers = Vec::new();
            for values in &columns {
                let (mean, margin) = margin(values);
                print!("{mean:>7.1} ±{margin:<4.1}");
                numbers.push([mean, margin]);
            }
            println!();
            let curve: Vec<f32> = (0..3 * PART).map(|p| margin(&of(p, p + 1, 1)).0).collect();
            data.push(serde_json::json!({ "name": name, "numbers": numbers, "curve": curve }));
        }
        worlds.push(data);
    }
    let data = serde_json::json!({ "worlds": worlds, "film": film(first) });
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace("/* data */ null", &data.to_string());
    std::fs::write("target/physics.html", page).expect("page");
}
