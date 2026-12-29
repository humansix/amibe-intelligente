//! Can two cells say two things at once with too few substances for one each?
//!
//!     cargo run --release --example phrase -- [first seed] [bodies]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::speech::gestures::shore;
use amibe_intelligente::speech::phrase::{By, Phrase, Told, Voice, both, odds, says};

const PERIODS: usize = 12;
const PERIOD: usize = 20_000;
/// A substance says something if its odds stray this much from their mean.
const HEARD: f32 = 0.1;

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
    let (first, bodies) = (number(300_000), number(48));
    let seeds: Vec<u64> = (first..first + bodies).collect();
    println!("{bodies} bodies from seed {first}, {PERIODS} periods of {PERIOD} steps.");
    println!(
        "In the last period: foods reached per 1,000 steps, right grips in 100 foods, poisons per"
    );
    println!(
        "1,000 steps, bodies that do both (20 foods, 65 right). Then foods/right grips over life.\n"
    );
    let show = |name: &str, phrase: Phrase| {
        let lives = in_parallel(&seeds, |&s| phrase.live(&shore(), s, PERIODS, PERIOD));
        let per = 1_000.0 / PERIOD as f32;
        let last = PERIODS - 1;
        let foods: Vec<f32> = lives
            .iter()
            .map(|l| l.arrivals[last] as f32 * per)
            .collect();
        let grips = |t: usize| -> Vec<f32> {
            let share = |l: &Told| 100.0 * l.right[t] as f32 / l.arrivals[t].max(1) as f32;
            lives.iter().map(share).collect()
        };
        let poisons: Vec<f32> = lives.iter().map(|l| l.poisons[last] as f32 * per).collect();
        print!("{name:<34}");
        for values in [&foods, &grips(last), &poisons] {
            let (mean, margin) = mean(values);
            print!("{mean:>6.1} ±{margin:<4.1}");
        }
        let able = foods
            .iter()
            .zip(grips(last))
            .map(|(&f, g)| f >= 20.0 && g >= 65.0);
        let able: Vec<bool> = able.collect();
        print!("{:>5}   ", able.iter().filter(|&&able| able).count());
        for t in (0..PERIODS).step_by(2) {
            let foods: Vec<f32> = lives.iter().map(|l| l.arrivals[t] as f32 * per).collect();
            print!(" {:>2.0}/{:<2.0}", mean(&foods).0, mean(&grips(t)).0);
        }
        println!();
        (lives, able)
    };
    let mut talkers = Vec::new();
    for substances in [2, 3, 4, 6, 12] {
        let phrase = both(substances);
        let place = Phrase {
            grip: By::Nature,
            ..phrase
        };
        let food = Phrase {
            pushes: By::Senses,
            ..phrase
        };
        for (thing, phrase) in [("where", place), ("what", food), ("both", phrase)] {
            let name = format!("{substances} substances, {thing}");
            let lives = show(&name, phrase);
            talkers.push((name, substances, lives));
        }
    }
    println!();
    let four = both(4);
    let one = Phrase {
        voice: Voice::OneAtATime,
        ..four
    };
    show("4, both, one at a time", one);
    show(
        "4, where, one at a time",
        Phrase {
            grip: By::Nature,
            ..one
        },
    );
    show(
        "4, what, one at a time",
        Phrase {
            pushes: By::Senses,
            ..one
        },
    );
    show(
        "4, both, nothing lingers",
        Phrase {
            lingers: 0.0,
            ..four
        },
    );
    show(
        "4, both, mute",
        Phrase {
            voice: Voice::Mute,
            ..four
        },
    );
    show(
        "One cell",
        Phrase {
            pushes: By::Senses,
            grip: By::Senses,
            ..four
        },
    );

    println!(
        "\nWhat each substance says, in the bodies counted as able: number of substances per body"
    );
    println!("that say nothing, only where, only what, and both, before a food at 5 then at 12.\n");
    for (name, substances, (lives, able)) in &talkers {
        let bodies = able.iter().filter(|&&able| able).count();
        if bodies == 0 {
            continue;
        }
        print!("{name:<22}{bodies:>3} bodies");
        for far in [5.0, 12.0] {
            let mut kinds = [0; 4];
            for (life, _) in lives.iter().zip(able).filter(|(_, able)| **able) {
                for substance in 0..*substances {
                    let (place, food) = says(&odds(&life.nose, &shore(), far, substance, 400));
                    kinds[usize::from(place >= HEARD) + 2 * usize::from(food >= HEARD)] += 1;
                }
            }
            print!("   ");
            for kind in kinds {
                print!("{:>6.2}", kind as f32 / bodies as f32);
            }
        }
        println!();
    }
}
