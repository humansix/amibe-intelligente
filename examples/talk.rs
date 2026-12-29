//! Can two cells that know nothing of each other invent how to talk?
//!
//!     cargo run --release --example talk -- [first seed] [bodies]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::talk::{Event, Pair, Talk};

const PERIODS: usize = 120;
const PERIOD: usize = 1_000;

/// Mean and 95% margin.
fn mean(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0);
    (mean, 1.96 * (spread / n).sqrt())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |a| a.parse().expect("a number"))
    };
    let (first, bodies) = (number(270_000), number(48));
    let seeds: Vec<u64> = (first..first + bodies).collect();
    println!(
        "{bodies} bodies from seed {first}. Meals per 1,000 steps: in the 10,000 before half-life, the 1,000"
    );
    println!(
        "after, the 10,000 after and the last 10,000; poisons in the last 10,000; meals every 10,000.\n"
    );
    let show = |pair: Pair, event: Event| {
        let lives = in_parallel(&seeds, |&s| pair.live(&shore(), s, event, PERIODS, PERIOD));
        let of = |value: &dyn Fn(&Talk) -> &[u32]| {
            let each = lives.iter().map(|talk| {
                let counts = value(talk);
                counts.iter().sum::<u32>() as f32 / counts.len() as f32
            });
            mean(&each.collect::<Vec<_>>())
        };
        print!("{:<24}", format!("{pair:?}, {event:?}"));
        for (from, length) in [(50, 10), (60, 1), (60, 10), (110, 10)] {
            let (mean, margin) = of(&|talk| &talk.meals[from..][..length]);
            print!("{mean:>6.1} ±{margin:<4.1}");
        }
        let (mean, margin) = of(&|talk| &talk.poisons[110..]);
        print!("{mean:>6.1} ±{margin:<4.1}  ");
        for from in (0..PERIODS).step_by(10) {
            print!("{:>4.0}", of(&|talk| &talk.meals[from..][..10]).0);
        }
        println!();
    };
    for pair in [
        Pair::BothLearn,
        Pair::MoverLearns(0.3),
        Pair::NoseLearns(0.3),
        Pair::Silent,
        Pair::Noise,
        Pair::OneCell,
    ] {
        show(pair, Event::Nothing);
    }
    println!();
    for event in [Event::Rewired, Event::Stranger, Event::Child] {
        show(Pair::BothLearn, event);
    }
    show(Pair::OneCell, Event::Stranger);
    println!("\nAdded after the review: links of the cell that does not learn\n");
    for strength in [2.0, 4.0, 8.0] {
        show(Pair::MoverLearns(strength), Event::Nothing);
        show(Pair::NoseLearns(strength), Event::Nothing);
    }
}
