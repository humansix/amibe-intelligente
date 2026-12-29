//! The same comparison as `survival`, with real Ractor actors living in parallel, next to the
//! lab simulator on the same worlds, to check that they agree.
//!
//!     cargo run --release --example survival_actors

use std::sync::{Arc, Mutex};
use std::time::Duration;

use amibe_intelligente::lab::{SIZE, Trial, free_living, live_many};
use amibe_intelligente::life::amibe::{Amibe, is_alive};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::storage::persistence::{Error, Store};
use amibe_intelligente::worlds::environment::{EnvironmentArgs, live};
use amibe_intelligente::worlds::world::{Scents, World};

const WORLDS: u64 = 30;
/// State is sampled at this interval: ages are rounded up to the next sample.
const SEASON: u64 = 100;
const LIMIT: u64 = 3_000;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let learner = free_living();
    let naive = Physiology {
        association_rate: 0.0,
        ..learner
    };
    let store = Store::open(":memory:")?;
    for (name, p) in [("does not learn", naive), ("learns", learner)] {
        let lives: Vec<_> = (0..WORLDS)
            .map(|seed| tokio::spawn(life(name, seed, p, store.clone())))
            .collect();
        let mut with_actors = Vec::new();
        for life in lives {
            with_actors.push(life.await??);
        }
        report(name, "actors", with_actors);

        let trial = Trial {
            scents: Scents::Informative,
            physiology: p,
            innate_knowledge: false,
            limit: LIMIT,
            check_every: SEASON,
        };
        let in_lab = live_many(0..WORLDS, &trial);
        report(
            name,
            "lab",
            in_lab.into_iter().map(|l| (l.age, l.eaten)).collect(),
        );
    }
    Ok(())
}

fn report(name: &str, place: &str, mut lives: Vec<(u64, Vec<bool>)>) {
    lives.sort();
    let alive = lives.iter().filter(|(age, _)| *age >= LIMIT).count();
    let meals: Vec<_> = lives.iter().flat_map(|(_, eaten)| eaten).collect();
    let food = meals.iter().filter(|&&&food| food).count();
    println!(
        "{name:<14} {place:<8} median {:>4}, alive at {LIMIT} steps: {alive:>2}/{WORLDS}, food: {:.0}%",
        lives[lives.len() / 2].0,
        100.0 * food as f64 / meals.len() as f64
    );
}

async fn life(
    name: &str,
    seed: u64,
    p: Physiology,
    store: Store,
) -> Result<(u64, Vec<bool>), Error> {
    let amibe = Amibe::awaken(&format!("{name} {seed}"), SIZE, p, store).await?;
    let world = Arc::new(Mutex::new(World::new(seed, Scents::Informative)));
    let mut clock = 0;
    while clock < LIMIT {
        let world = world.clone();
        let args = EnvironmentArgs {
            targets: amibe.actors(),
            scenario: Box::new(move |_, pushes, _| world.lock().unwrap().step(pushes)),
            seed,
            clock,
            pace: Duration::from_millis(1),
        };
        live(args, SEASON).await?;
        clock += SEASON;
        if !is_alive(&amibe.inspect().await?) {
            break;
        }
    }
    amibe.sleep().await?;
    let eaten = world.lock().unwrap().eaten.clone();
    Ok((clock, eaten))
}
