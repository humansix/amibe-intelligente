//! Runs a persistent amibe in its world. Running the command again continues the same life.
//!
//!     cargo run --release -- [database.db] [time steps]

use amibe_intelligente::lab::free_living;
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::life::organism::{Birth, Life, Organism, OrganismMsg, live};
use amibe_intelligente::storage::persistence::{Error, Store};
use amibe_intelligente::worlds::world::Scents;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "amibe.db".into());
    let steps: u64 = args.next().map_or(Ok(1000), |s| s.parse())?;

    let store = Store::open(&path)?;
    let birth = Birth {
        swapped: false,
        seed: 42,
        scents: Scents::Informative,
        physiology: Physiology {
            surprise: 1.0,
            ..free_living()
        },
    };
    let (amibe, resumed) = Organism::awaken("amibe-1", store.clone(), birth).await?;
    let before = ractor::call!(amibe, OrganismMsg::Inspect)?;
    let verb = if resumed { "wakes up" } else { "is born" };
    println!("amibe-1 {verb} at step {} ({path})", before.age);
    show("before", &before);
    show("after", &live(&amibe, steps).await?);

    amibe.stop_and_wait(None, None).await?;
    store.flush().await
}

fn show(title: &str, life: &Life) {
    let mean = |values: &[f32]| values.iter().sum::<f32>() / values.len() as f32;
    let [food, poison] = life.world.answer_index();
    println!(
        "  {title:<7} step {:<9} {:<6} energy {:>5.1}   ate {} food, {} poison   \
         expects {:+.1} from the scent of food, {:+.1} from that of poison",
        life.age,
        if life.died { "dead" } else { "alive" },
        mean(&life.engine.energy),
        life.food,
        life.poison,
        mean(life.engine.meaning(food)),
        mean(life.engine.meaning(poison)),
    );
}
