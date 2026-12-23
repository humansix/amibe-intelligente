//! La même comparaison que `survie`, avec de vrais acteurs Ractor vivant en parallèle, et le
//! simulateur du laboratoire à côté, sur les mêmes mondes, pour vérifier qu'ils s'accordent.
//!
//!     cargo run --release --example survie_acteurs

use std::sync::{Arc, Mutex};
use std::time::Duration;

use amibe_intelligente::amibe::{Amibe, is_alive};
use amibe_intelligente::body::Physiology;
use amibe_intelligente::environment::{EnvironmentArgs, live};
use amibe_intelligente::lab::{SIZE, Trial, free_living, live_many};
use amibe_intelligente::persistence::{Error, Store};
use amibe_intelligente::world::{Scents, World};

const WORLDS: u64 = 30;
/// L'état est relevé à cet intervalle : les âges sont arrondis au relevé suivant.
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
    for (name, p) in [("n'apprend pas", naive), ("apprend", learner)] {
        let lives: Vec<_> = (0..WORLDS)
            .map(|seed| tokio::spawn(life(name, seed, p, store.clone())))
            .collect();
        let mut with_actors = Vec::new();
        for life in lives {
            with_actors.push(life.await??);
        }
        report(name, "acteurs", with_actors);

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
            "labo",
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
        "{name:<14} {place:<8} médiane {:>4}, vivantes à {LIMIT} pas : {alive:>2}/{WORLDS}, nourriture : {:.0}%",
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
