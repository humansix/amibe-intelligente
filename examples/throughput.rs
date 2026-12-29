//! Measures throughput: `cargo run --release --example throughput`
//!
//! Counts the signals actually handled by the compounds, biology included. Each stimulus has
//! its own time step: no connection is learned and the network stays a ring.

use std::time::{Duration, Instant};

use amibe_intelligente::base::compound::CompoundMsg;
use amibe_intelligente::life::amibe::Amibe;
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::speech::signals::Signal;
use amibe_intelligente::storage::persistence::{Error, Store};

#[tokio::main]
async fn main() -> Result<(), Error> {
    println!("compounds  signals/s");
    for size in [12, 100, 1_000, 10_000] {
        // With no energy cost, nobody falls silent during the measurement.
        let physiology = Physiology {
            basal_cost: 0.0,
            fire_cost: 0.0,
            ..Physiology::default()
        };
        let amibe = Amibe::awaken("bench", size, physiology, Store::open(":memory:")?).await?;
        let actors = amibe.actors();
        let start = Instant::now();
        let mut step = 0u64;
        while start.elapsed() < Duration::from_secs(3) {
            // One wave of stimuli, then `inspect` waits for the mailboxes to empty.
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
        println!("{size:>9}  {:.2} M", received as f64 / elapsed / 1e6);
        amibe.sleep().await?;
    }
    Ok(())
}
