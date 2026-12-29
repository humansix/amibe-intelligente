//! Can links keep what matters, let go of what no longer holds, and be born and die as a body learns?
//!
//!     cargo run --release --example synapses -- [first seed] [bodies] [substances]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::nerves::{ENGRAVED, Engraved, FADING, Memory};
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::phrase::{By, Phrase, Told, Upset, both};

const PERIODS: usize = 48;
const PERIOD: usize = 5_000;
const HALF: usize = PERIODS / 2;
/// Periods without food.
const LONG: usize = 4;

const UPSETS: [Upset; 4] = [
    Upset::Nothing,
    Upset::Turned,
    Upset::Swapped,
    Upset::Famine(LONG),
];

const NEVER: Memory = Memory {
    forgetting: 0.0,
    ..FADING
};
const PATIENT: Memory = Memory {
    engraves: 0.0,
    shaken: 0.0,
    ..ENGRAVED
};
const GROWN: Memory = Memory {
    born: 0.125,
    sprouts: 30.0,
    dies: 0.02,
    ..ENGRAVED
};

/// Mean and 95% margin.
fn mean(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    (mean, 1.96 * (spread / n).sqrt())
}

/// Reward from food per 1,000 steps, over these periods: 1 with the right grip, 0.3 otherwise.
fn fed(told: &Told, periods: std::ops::Range<usize>) -> f32 {
    let steps = (periods.len() * PERIOD) as f32;
    let sum = |counts: &[u32]| counts[periods.clone()].iter().sum::<u32>() as f32;
    1_000.0 * (0.3 * sum(&told.arrivals) + 0.7 * sum(&told.right)) / steps
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, bodies, substances) = (number(320_000), number(48), number(4) as usize);
    let seeds: Vec<u64> = (first..first + bodies).collect();
    println!(
        "{bodies} bodies from seed {first}, {substances} substances, {} steps. Reward from food per 1,000 steps.",
        PERIODS * PERIOD
    );
    println!(
        "Nothing changes: steps 20,000 to 40,000, second half, share of the 5,000 steps where"
    );
    println!("the body does both (20 foods, 65 right), links at the end.");
    println!("Then, for pushes turned, grips swapped, and a famine of 20,000 steps, at half-life:");
    println!("the 5,000 steps that follow, and the last 60,000.\n");
    let sated = |memory| Memory {
        tasted: false,
        ..memory
    };
    let rows = [
        ("Fades with hunger, as before", FADING),
        (
            "Fades ten times slower",
            Memory {
                forgetting: 0.0001,
                ..FADING
            },
        ),
        (
            "Fades thirty times slower",
            Memory {
                forgetting: 0.00003,
                ..FADING
            },
        ),
        ("Never fades", NEVER),
        ("Long hunger, any meal sates", sated(PATIENT)),
        ("Long hunger", PATIENT),
        (
            "Never fades, harms shake, any meal sates",
            Memory {
                shaken: 0.15,
                ..NEVER
            },
        ),
        (
            "Never fades, harms shake links",
            Memory {
                shaken: 0.2,
                tasted: true,
                ..NEVER
            },
        ),
        ("Engraved, any meal sates", sated(ENGRAVED)),
        ("Engraved", ENGRAVED),
        (
            "Engraved by surprise",
            Memory {
                engraved: Engraved::BySurprise,
                ..ENGRAVED
            },
        ),
        (
            "Engraved at every step",
            Memory {
                engraved: Engraved::Always,
                engraves: 0.03,
                ..ENGRAVED
            },
        ),
        (
            "Engraved ten times less",
            Memory {
                engraves: 0.1,
                ..ENGRAVED
            },
        ),
        (
            "Engraved ten times less, by surprise",
            Memory {
                engraves: 0.1,
                engraved: Engraved::BySurprise,
                ..ENGRAVED
            },
        ),
        ("Engraved, links born and die", GROWN),
        (
            "Engraved, links born, none dies",
            Memory { dies: 0.0, ..GROWN },
        ),
        (
            "Engraved, 3 links in 4 for life",
            Memory {
                born: 0.75,
                ..ENGRAVED
            },
        ),
        (
            "Engraved, 1 link in 8 for life",
            Memory {
                born: 0.125,
                ..ENGRAVED
            },
        ),
        (
            "Engraved, links only die",
            Memory {
                born: 1.0,
                sprouts: 0.0,
                ..GROWN
            },
        ),
    ];
    let pair = rows.map(|(name, memory)| {
        (
            name.to_string(),
            Phrase {
                memory,
                ..both(substances)
            },
        )
    });
    let one = [0, 3, 5, 8, 9].map(|row| {
        let (name, memory) = rows[row];
        let phrase = Phrase {
            pushes: By::Senses,
            grip: By::Senses,
            memory,
            ..both(substances)
        };
        (format!("One cell: {name}"), phrase)
    });
    let rows: Vec<(String, Phrase)> = pair.into_iter().chain(one).collect();
    let mut jobs = Vec::new();
    for (_, phrase) in &rows {
        for upset in UPSETS {
            jobs.extend(
                seeds
                    .iter()
                    .map(|&seed| (Phrase { upset, ..*phrase }, seed)),
            );
        }
    }
    let lives = in_parallel(&jobs, |(phrase, seed)| {
        phrase.live(&shore(), *seed, PERIODS, PERIOD)
    });
    let print = |lives: &[Told], periods: std::ops::Range<usize>| {
        let fed: Vec<f32> = lives.iter().map(|l| fed(l, periods.clone())).collect();
        let (mean, margin) = mean(&fed);
        print!("{mean:>6.1} ±{margin:<4.1}");
    };
    for ((name, _), lives) in rows.iter().zip(lives.chunks(UPSETS.len() * seeds.len())) {
        let mut upsets = lives.chunks(seeds.len());
        let calm = upsets.next().expect("a life where nothing changes");
        print!("{name:<40}");
        print(calm, 4..8);
        print(calm, HALF..PERIODS);
        let able = |l: &Told| {
            let both = |&t: &usize| l.arrivals[t] >= 100 && l.right[t] * 100 >= l.arrivals[t] * 65;
            (HALF..PERIODS).filter(both).count()
        };
        let able = calm.iter().map(able).sum::<usize>();
        print!("{:>4.0}%", 100.0 * able as f32 / (HALF * calm.len()) as f32);
        let links: Vec<f32> = calm.iter().map(|l| l.links as f32).collect();
        print!("{:>5.0} ", mean(&links).0);
        for (lives, over) in upsets.zip([HALF, HALF, HALF + LONG]) {
            print!(" |");
            print(lives, over..over + 1);
            print(lives, 36..PERIODS);
        }
        println!();
    }
}
