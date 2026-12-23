//! Mesure le débit : `cargo run --release --example throughput`
//!
//! Compte les signaux réellement traités par les composés, biologie comprise. Chaque stimulus a
//! son propre pas de temps : aucune connexion n'est apprise, le réseau reste un anneau.

use std::time::{Duration, Instant};

use amibe_intelligente::amibe::Amibe;
use amibe_intelligente::body::Physiology;
use amibe_intelligente::compound::CompoundMsg;
use amibe_intelligente::persistence::{Error, Store};
use amibe_intelligente::signals::Signal;

#[tokio::main]
async fn main() -> Result<(), Error> {
    println!("composés  signaux/s");
    for size in [12, 100, 1_000, 10_000] {
        // Sans coût énergétique, personne ne s'endort pendant la mesure.
        let physiology = Physiology {
            basal_cost: 0.0,
            fire_cost: 0.0,
            ..Physiology::default()
        };
        let amibe = Amibe::awaken("banc", size, physiology, Store::open(":memory:")?).await?;
        let actors = amibe.actors();
        let start = Instant::now();
        let mut step = 0u64;
        while start.elapsed() < Duration::from_secs(3) {
            // Une vague de stimuli, puis `inspect` attend que les boîtes aux lettres se vident.
            for _ in 0..(20_000 / size).max(1) {
                for actor in &actors {
                    step += 1;
                    let kind = "food".into();
                    actor.send_message(CompoundMsg::Signal(Signal::External {
                        kind,
                        step,
                        intensity: 1.0,
                    }))?;
                }
            }
            amibe.inspect().await?;
        }
        let elapsed = start.elapsed().as_secs_f64();
        let received: u64 = amibe.inspect().await?.iter().map(|b| b.received).sum();
        println!("{size:>8}  {:.2} M", received as f64 / elapsed / 1e6);
        amibe.sleep().await?;
    }
    Ok(())
}
