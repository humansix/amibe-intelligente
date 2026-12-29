//! Measures how many organisms, each its own actor, a machine can run at once.
//!
//!     cargo run --release --example population

use std::time::Instant;

use amibe_intelligente::lab::free_living;
use amibe_intelligente::life::organism::{Birth, Organism, SAVE_EVERY, live};
use amibe_intelligente::storage::persistence::{Error, Store};
use amibe_intelligente::worlds::world::Scents;

#[tokio::main]
async fn main() -> Result<(), Error> {
    println!("organisms  million steps/s  saves while living");
    for (count, steps) in [
        (1, 200_000),
        (18, 200_000),
        (1_000, 20_000),
        (10_000, 2_000),
    ] {
        let path = std::env::temp_dir().join(format!("amibe-population-{}.db", std::process::id()));
        let store = Store::open(&path)?;
        let mut physiology = free_living();
        physiology.surprise = 1.0;
        // Fed by the experimenter: nobody dies during the measurement.
        physiology.basal_cost = 0.0;
        physiology.danger_loss = 0.0;
        let mut actors = Vec::new();
        for seed in 0..count {
            let birth = Birth {
                swapped: false,
                seed,
                scents: Scents::Informative,
                physiology,
            };
            let name = format!("amibe {seed}");
            actors.push(Organism::awaken(&name, store.clone(), birth).await?.0);
        }
        let start = Instant::now();
        let lives: Vec<_> = actors
            .iter()
            .cloned()
            .map(|actor| tokio::spawn(async move { live(&actor, steps).await }))
            .collect();
        let mut lived = 0;
        for life in lives {
            lived += life.await??.age;
        }
        let rate = lived as f64 / start.elapsed().as_secs_f64();
        println!(
            "{count:>9}  {:>15.2}  {:>18}",
            rate / 1e6,
            count * (steps / SAVE_EVERY)
        );
        for actor in actors {
            actor.stop_and_wait(None, None).await?;
        }
        store.flush().await?;
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }
    Ok(())
}
