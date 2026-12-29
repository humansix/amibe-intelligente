//! Can a body learn to predict a small physical world, and what its own acts do there? Writes target/physics.html.
//!
//!     cargo run --release --example physics -- [first seed] [lives]

mod rivals;

use amibe_intelligente::base::engine::SIZE;
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::worlds::physics::{
    Babble, FORESIGHT, Foresees, Foresight, ICE, LAWS, Laws, MUD, Now, Ring, TURNED, World,
};
use rivals::{OneRule, Recalls};

/// Steps between two points of the curves.
const PERIOD: usize = 10_000;
/// Periods in each part of life: it learns, then the laws change, then the first ones are back.
const PART: usize = 10;
/// Steps between two moments when it is asked what it foresees.
const ASKED: usize = 50;
/// How many steps ahead.
const AHEAD: [usize; 3] = [1, 5, 15];
/// Which row stops learning.
const STOPS: usize = 4;
/// Steps shown on the page, and how far ahead it foresees there.
const FILM: usize = 600;

#[derive(Clone, Copy, PartialEq)]
enum Mind {
    /// Expects what it smells to go on changing as it just did.
    GoesOn,
    /// One rule for all, that learns at this rate.
    OneRule(f32),
    /// Recalls that many of its last moments, alike by the weights of changes and of pushes.
    Recalls(usize, (f32, f32)),
    Learns(Foresight),
    /// Learns nothing any more once the first part of its life is over.
    Stops(Foresight),
    /// Is told all: where things are, how fast they go, and the laws. But that the ball is solid, if not.
    Told {
        solid: bool,
    },
}

#[derive(Clone)]
enum Body {
    /// Learns nothing: it only keeps what it smells, and what just changed.
    Feels(Now),
    OneRule(OneRule),
    Recalls(Recalls),
    Foresees(Foresees),
}

impl Body {
    fn now(&self) -> Now {
        match self {
            Body::Feels(now) => *now,
            Body::OneRule(one) => one.now,
            Body::Recalls(one) => one.now,
            Body::Foresees(one) => one.now,
        }
    }

    fn expects(&self, now: &Now, pushes: &Ring) -> Now {
        match self {
            Body::Feels(_) => now.imagines(pushes, &now.change, FORESIGHT.feels),
            Body::OneRule(one) => one.expects(now, pushes),
            Body::Recalls(one) => one.expects(now, pushes),
            Body::Foresees(one) => one.expects(now, pushes),
        }
    }

    fn lives(&mut self, pushes: &Ring, smell: Ring, learns: bool) {
        match self {
            Body::Feels(now) => *now = now.then(pushes, smell, FORESIGHT.feels),
            Body::OneRule(one) => one.learns(pushes, smell),
            Body::Recalls(one) => one.learns(pushes, smell),
            Body::Foresees(one) if learns => one.learns(pushes, smell),
            Body::Foresees(one) => one.feels(pushes, smell),
        }
    }
}

impl Mind {
    fn born(self, smell: Ring) -> Body {
        match self {
            Mind::GoesOn | Mind::Told { .. } => Body::Feels(Now::new(smell)),
            Mind::OneRule(rate) => Body::OneRule(OneRule::new(rate, smell)),
            Mind::Recalls(most, weights) => Body::Recalls(Recalls::new(most, weights, smell)),
            Mind::Learns(p) | Mind::Stops(p) => Body::Foresees(Foresees::new(p, smell)),
        }
    }
}

/// Squared error, and that of one who expects nothing to change.
type Errors = (f64, f64);

#[derive(Default, Clone, Copy)]
struct Tally {
    /// 1, 5 and 15 steps ahead; 5 ahead when a shock happens meanwhile; what a push changes 5 steps later.
    errors: [Errors; 5],
}

fn gap(a: &Ring, b: &Ring) -> f64 {
    a.iter().zip(b).map(|(a, b)| f64::from(a - b).powi(2)).sum()
}

/// Share of the change foreseen over these periods, in %.
fn share(tallies: &[Tally], what: usize) -> f32 {
    let errors = tallies.iter().map(|tally| tally.errors[what]);
    let (error, still) = errors.fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    (100.0 * (1.0 - error / still)) as f32
}

/// The world that comes, and what is foreseen, at each step, if it pushes so.
fn foresees(
    mind: Mind,
    (world, body): (&World, &Body),
    mut pushes: impl FnMut() -> Ring,
    steps: usize,
) -> Vec<(World, Ring)> {
    let (mut real, mut told, mut now) = (world.clone(), world.calm(), body.now());
    if let Mind::Told { solid } = mind {
        told.laws.solid = solid;
    }
    (0..steps)
        .map(|_| {
            let pushes = pushes();
            real.step(&pushes);
            let foreseen = if let Mind::Told { .. } = mind {
                told.step(&pushes);
                told.smells()
            } else {
                now = body.expects(&now, &pushes);
                now.smell
            };
            (real.clone(), foreseen)
        })
        .collect()
}

fn asks(mind: Mind, at: (&World, &Body), babble: &Babble, place: usize, tally: &mut Tally) {
    let mut add = |what: usize, error: f64, still: f64| {
        let errors = &mut tally.errors[what];
        *errors = (errors.0 + error, errors.1 + still);
    };
    let mut babble = babble.clone();
    let smell = at.0.smells();
    let seen = foresees(mind, at, || babble.pushes(), AHEAD[2]);
    for (what, ahead) in AHEAD.into_iter().enumerate() {
        let (world, foreseen) = &seen[ahead - 1];
        let real = world.smells();
        add(what, gap(&real, foreseen), gap(&real, &smell));
        if what == 1 && world.shocks > at.0.shocks {
            add(3, gap(&real, foreseen), gap(&real, &smell));
        }
    }
    // The same moment lived twice, with opposite pushes: only what they change differs.
    let holds = |place: usize| {
        let pushes: Ring = std::array::from_fn(|i| f32::from(i == place % SIZE));
        let (world, foreseen) = foresees(mind, at, || pushes, AHEAD[1])
            .pop()
            .expect("steps");
        (world.smells(), foreseen)
    };
    let (one, other) = (holds(place), holds(place + SIZE / 2));
    let differs = |a: &Ring, b: &Ring| -> Ring { std::array::from_fn(|i| a[i] - b[i]) };
    let real = differs(&one.0, &other.0);
    let foreseen = differs(&one.1, &other.1);
    add(4, gap(&real, &foreseen), gap(&real, &[0.0; SIZE]));
}

/// What it foresees, by period.
fn live(mind: Mind, others: Laws, seed: u64) -> Vec<Tally> {
    // The world and the pushes do not depend on the mind.
    let mut world = World::new(LAWS, seed);
    let mut babble = Babble::new(seed ^ 0xbab);
    let mut body = mind.born(world.smells());
    (0..3 * PART)
        .map(|period| {
            world.laws = if period / PART == 1 { others } else { LAWS };
            let learns = period < PART || !matches!(mind, Mind::Stops(_));
            let mut tally = Tally::default();
            for step in 0..PERIOD {
                if step % ASKED == 0 {
                    asks(mind, (&world, &body), &babble, step / ASKED, &mut tally);
                }
                let pushes = babble.pushes();
                world.step(&pushes);
                body.lives(&pushes, world.smells(), learns);
            }
            tally
        })
        .collect()
}

/// Steps of a life after the first part: where the ball is, what is smelled, and what was foreseen 5 steps before.
fn film(seed: u64) -> Vec<serde_json::Value> {
    let mut world = World::new(LAWS, seed);
    let mut babble = Babble::new(seed ^ 0xbab);
    let mind = Mind::Learns(FORESIGHT);
    let mut body = mind.born(world.smells());
    let mut foreseen = std::collections::VecDeque::new();
    let mut film = Vec::new();
    for step in 0..PART * PERIOD + FILM {
        if step >= PART * PERIOD {
            let mut next = babble.clone();
            let seen = foresees(mind, (&world, &body), || next.pushes(), AHEAD[1]);
            foreseen.push_back(seen[AHEAD[1] - 1].1);
        }
        let pushes = babble.pushes();
        world.step(&pushes);
        body.lives(&pushes, world.smells(), true);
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
    let blind = Foresight {
        knows_acts: false,
        rate: 0.3,
        ..FORESIGHT
    };
    let rows = [
        ("goes on as lately", Mind::GoesOn),
        ("one rule for all", Mind::OneRule(0.1)),
        ("recalls moments", Mind::Recalls(5_000, (3.0, 0.3))),
        ("ignores its acts", Mind::Learns(blind)),
        ("stops learning", Mind::Stops(FORESIGHT)),
        ("goes on learning", Mind::Learns(FORESIGHT)),
        ("told all but shocks", Mind::Told { solid: false }),
        ("told all", Mind::Told { solid: true }),
    ];
    let seeds: Vec<u64> = (first..first + lives).collect();
    let print = |name: &str, columns: Vec<Vec<f32>>| -> Vec<[f32; 2]> {
        print!("   {name:<20}");
        let numbers: Vec<[f32; 2]> = columns.iter().map(|one| margin(one).into()).collect();
        for [mean, margin] in &numbers {
            print!("{mean:>7.1} ±{margin:<4.1}");
        }
        println!();
        numbers
    };
    println!(
        "{lives} lives from seed {first}. Share, in %, of the change in what is smelled that is foreseen."
    );
    println!(
        "At first (steps 80,001 to 100,000): 1, 5 and 15 steps ahead; 5 steps ahead when a shock happens"
    );
    println!("meanwhile; what a push changes 5 steps later.\n");
    let laws = [("Mud", MUD), ("Ice", ICE), ("Pushes turned", TURNED)];
    let lived = laws.map(|(_, others)| {
        rows.map(|(_, mind)| in_parallel(&seeds, |&seed| live(mind, others, seed)))
    });
    let of = |lives: &[Vec<Tally>], from: usize, to: usize, what: usize| -> Vec<f32> {
        let shares = lives.iter().map(|life| share(&life[from..to], what));
        shares.collect()
    };
    // The same in the three worlds: nothing has changed yet.
    let early: Vec<_> = rows
        .iter()
        .zip(&lived[0])
        .map(|((name, _), lives)| {
            let columns = (0..5).map(|what| of(lives, PART - 2, PART, what));
            print(name, columns.collect())
        })
        .collect();
    println!(
        "\n5 steps ahead: in the 10,000 steps after the laws change; in the last 20,000 with these laws; in the"
    );
    println!(
        "10,000 steps after the first ones are back; in the last 20,000 of life. Then the last three, more than"
    );
    println!("one that stops learning.");
    let mut worlds = Vec::new();
    for ((name, _), lived) in laws.iter().zip(&lived) {
        println!("\n{name}");
        let mut data = Vec::new();
        for ((name, _), lives) in rows.iter().zip(lived) {
            let spans = [
                (PART, PART + 1),
                (2 * PART - 2, 2 * PART),
                (2 * PART, 2 * PART + 1),
                (3 * PART - 2, 3 * PART),
            ];
            let mut columns: Vec<Vec<f32>> = spans
                .iter()
                .map(|&(from, to)| of(lives, from, to, 1))
                .collect();
            for (span, &(from, to)) in spans.iter().enumerate().skip(1) {
                let stops = of(&lived[STOPS], from, to, 1);
                let more = columns[span].iter().zip(stops).map(|(a, b)| a - b);
                columns.push(more.collect());
            }
            let numbers = print(name, columns);
            let curve = (0..3 * PART).map(|p| margin(&of(lives, p, p + 1, 1)).0);
            let curve: Vec<f32> = curve.collect();
            data.push(serde_json::json!({ "numbers": numbers, "curve": curve }));
        }
        worlds.push(data);
    }
    let data = serde_json::json!({ "early": early, "worlds": worlds, "film": film(first) });
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace("/* data */ null", &data.to_string());
    std::fs::write("target/physics.html", page).expect("page");
}
