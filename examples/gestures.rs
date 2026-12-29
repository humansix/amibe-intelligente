//! Can an amibe learn what its own pushes do, and learn it again when they change?
//!
//!     cargo run --release --example gestures -- [first seed] [amibes]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::nerves::{FADING, Memory, PLASTICITY, Plasticity};
use amibe_intelligente::speech::gestures::{Change, Days, LEARNED, Mind, Shore, WRITTEN, shore};

const PERIODS: usize = 12;
const PERIOD: usize = 5_000;
const NEVER_FORGETS: Mind = Mind::Learned(Plasticity {
    memory: Memory {
        forgetting: 0.0,
        ..FADING
    },
    ..PLASTICITY
});
const MINDS: [(&str, Mind); 5] = [
    ("written rule", WRITTEN),
    ("learned", LEARNED),
    ("learned, never forgets", NEVER_FORGETS),
    ("newborn for life", Mind::Newborn),
    ("rewarded at random", Mind::Misled),
];

const WRITTEN_FORGETS: Mind = Mind::Written {
    steering: 0.1,
    wander: 0.3,
    forgets: true,
};

/// Mean and 95% margin.
fn mean(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    (mean, 1.96 * (spread / n).sqrt())
}

fn show(name: &str, land: &Shore, mind: Mind, change: Change, seeds: &[u64]) {
    let lives = in_parallel(seeds, |&seed| {
        land.live(seed, mind, change, PERIODS, PERIOD)
    });
    let per_thousand = |count: u32| count as f32 * 1_000.0 / PERIOD as f32;
    let of = |value: &dyn Fn(&Days) -> f32| mean(&lives.iter().map(value).collect::<Vec<_>>());
    let last = PERIODS / 2 - 1;
    print!("{name:<26}");
    for period in [last, PERIODS - 1] {
        let meals = of(&|days| per_thousand(days.meals[period]));
        let poisons = of(&|days| per_thousand(days.poisons[period]));
        print!(
            "{:>6.1} ±{:<4.1}/{:>5.1} ±{:<4.1}",
            meals.0, meals.1, poisons.0, poisons.1
        );
    }
    let alive = lives
        .iter()
        .filter(|days| days.age == PERIODS * PERIOD)
        .count();
    print!("{alive:>5}  ");
    for period in 0..PERIODS {
        print!("{:>4.0}", of(&|days| per_thousand(days.meals[period])).0);
    }
    println!();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, amibes) = (number(240_000), number(48));
    let seeds: Vec<u64> = (first..first + amibes).collect();
    println!(
        "{amibes} amibes from seed {first}. Meals/poisons per 1,000 steps just before the change and at the end,"
    );
    println!("amibes alive at the end, then meals in each period of {PERIOD} steps.");
    let land = shore();
    for change in [
        Change::Nothing,
        Change::Reversed,
        Change::Scrambled,
        Change::Crippled,
        Change::Swapped,
    ] {
        println!("\n{change:?}");
        let minds = if change == Change::Nothing { 5 } else { 3 };
        for (name, mind) in &MINDS[..minds] {
            show(name, &land, *mind, change, &seeds);
        }
    }
    let mut mortal = shore();
    mortal.mortal = true;
    mortal.physiology.basal_cost = 0.01;
    println!("\nHunger kills, nothing changes");
    for (name, mind) in &MINDS[..4] {
        show(name, &mortal, *mind, Change::Nothing, &seeds);
    }

    println!("\nAdded after the review\n\nNothing");
    show("blind walker", &land, Mind::Blind, Change::Nothing, &seeds);
    for change in [
        Change::Reversed,
        Change::Scrambled,
        Change::Crippled,
        Change::Swapped,
    ] {
        println!("\n{change:?}");
        show("written, forgets", &land, WRITTEN_FORGETS, change, &seeds);
        show(
            "written, forgets, mortal",
            &mortal,
            WRITTEN_FORGETS,
            change,
            &seeds,
        );
        show("learned, mortal", &mortal, LEARNED, change, &seeds);
    }
}
