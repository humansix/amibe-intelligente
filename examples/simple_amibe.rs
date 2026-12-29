//! Experiment: does the amibe tell what happens together from what happens separately?
//!
//! Compounds 2 and 7 get their food at the same time step.
//! Compounds 0 and 5 (controls) get it just as often, but never at the same step.
//! Same distance in the ring: only simultaneity differs.

use std::time::Duration;

use amibe_intelligente::life::amibe::Amibe;
use amibe_intelligente::life::body::{Body, Physiology};
use amibe_intelligente::storage::persistence::{Error, Store};
use amibe_intelligente::worlds::environment::{EnvironmentArgs, Scenario, Stimulus, live};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let amibe = Amibe::awaken("lab", 12, Physiology::default(), Store::open(":memory:")?).await?;
    let food = |target| Stimulus::touch(target, "food");
    let scenario: Scenario = Box::new(move |step, _, _| match step % 6 {
        0 => vec![food(2), food(7)],
        2 => vec![food(0)],
        4 => vec![food(5)],
        _ => vec![],
    });
    let pace = Duration::from_millis(2);
    live(
        EnvironmentArgs {
            targets: amibe.actors(),
            scenario,
            seed: 0,
            clock: 0,
            pace,
        },
        600,
    )
    .await?;

    let bodies = amibe.inspect().await?;
    let weight = |a: usize, b: usize| {
        let link = |from: &Body, to: &Body| from.links.get(&to.id).map_or(0.0, |l| l.weight);
        (link(&bodies[a], &bodies[b]), link(&bodies[b], &bodies[a]))
    };
    println!("together   2→7, 7→2: {:.2?}", weight(2, 7));
    println!("separately 0→5, 5→0: {:.2?}", weight(0, 5));
    amibe.sleep().await
}
