//! Compares the numeric engine with the message-by-message reference, on the same lives.
//!
//!     cargo run --release --example engine_speed

use std::time::Instant;

use amibe_intelligente::base::engine::{Engine, SIZE};
use amibe_intelligente::lab::{Life, Trial, free_living, live, live_many, live_reference};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::worlds::world::{Scents, World};

fn main() {
    let trial = Trial {
        scents: Scents::Informative,
        physiology: Physiology {
            surprise: 1.0,
            ..free_living()
        },
        innate_knowledge: false,
        limit: 5_000,
        check_every: 1,
    };
    let steps = |lives: &[Life]| lives.iter().map(|l| l.age).sum::<u64>() as f64;

    let start = Instant::now();
    let slow: Vec<_> = (0..10).map(|seed| live_reference(seed, &trial)).collect();
    let reference = start.elapsed().as_secs_f64() / steps(&slow);
    let start = Instant::now();
    let fast: Vec<_> = (0..100).map(|seed| live(seed, &trial)).collect();
    let engine = start.elapsed().as_secs_f64() / steps(&fast);
    assert_eq!(slow[..], fast[..10], "the lives must be identical");
    println!("one core, time per step of one amibe and its world");
    println!("  reference  {:>8.2} µs", reference * 1e6);
    println!(
        "  engine     {:>8.2} µs   ({:.0} times faster)",
        engine * 1e6,
        reference / engine
    );

    // How much of the engine's time is the world itself?
    let mut world = World::new(0, trial.scents);
    let mut senses = Vec::new();
    let start = Instant::now();
    for _ in 0..200_000 {
        world.sense(&[0.0; SIZE], &mut senses);
    }
    let world = start.elapsed().as_secs_f64() / 200_000.0;
    println!("  of which the world: {:.2} µs", world * 1e6);

    let start = Instant::now();
    let lives = live_many(0..3_000, &trial);
    let rate = steps(&lives) / start.elapsed().as_secs_f64();
    println!(
        "all cores: {:.2} million amibe steps per second",
        rate / 1e6
    );
    println!(
        "memory of one amibe: {} bytes",
        // For each scent and compound: three `f32` and two `u64`.
        std::mem::size_of::<Engine>() + 2 * SIZE * (3 * 4 + 2 * 8)
    );
}
