//! Fait vivre une amibe persistante. Relancer la commande poursuit la même vie.
//!
//!     cargo run --release -- [base.db] [pas de temps]

use std::time::Duration;

use amibe_intelligente::amibe::Amibe;
use amibe_intelligente::body::Physiology;
use amibe_intelligente::environment::{EnvironmentArgs, live, wild};
use amibe_intelligente::persistence::{Error, Store};

const SIZE: usize = 12;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "amibe.db".into());
    let steps: u64 = args.next().map_or(Ok(1000), |s| s.parse())?;

    let amibe = Amibe::awaken("amibe-1", SIZE, Physiology::default(), Store::open(&path)?).await?;
    println!(
        "{} {} au pas {} ({path})",
        amibe.name,
        if amibe.resumed {
            "se réveille"
        } else {
            "naît"
        },
        amibe.clock
    );
    print_state("Avant", &amibe).await?;

    let targets = amibe.actors();
    let scenario = wild(targets.len());
    let pace = Duration::from_millis(1);
    live(
        EnvironmentArgs {
            targets,
            scenario,
            seed: 42,
            clock: amibe.clock,
            pace,
        },
        steps,
    )
    .await?;

    print_state("Après", &amibe).await?;
    amibe.sleep().await
}

async fn print_state(title: &str, amibe: &Amibe) -> Result<(), Error> {
    println!(
        "\n{title}\n  id  pas     énergie  reçus   food  danger  light  habituation  liens appris"
    );
    for b in amibe.inspect().await? {
        let count = |kind: &str| b.memory.get(kind).map_or(0, |t| t.count);
        let mut learned: Vec<_> = b.links.iter().filter(|(_, l)| !l.innate).collect();
        learned.sort_by(|a, b| b.1.weight.total_cmp(&a.1.weight));
        let learned: Vec<_> = learned
            .iter()
            .map(|(id, l)| format!("{}:{:.2}", id.0, l.weight))
            .collect();
        println!(
            "  {:<3} {:<7} {:>7.1}  {:>5}  {:>5}  {:>6}  {:>5}  {:>11.2}  {}",
            b.id.0,
            b.clock,
            b.energy,
            b.received,
            count("food"),
            count("danger"),
            count("light"),
            b.memory.get("light").map_or(0.0, |t| t.habituation),
            learned.join(" ")
        );
    }
    Ok(())
}
