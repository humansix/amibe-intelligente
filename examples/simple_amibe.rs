//! Expérience : l'amibe distingue-t-elle ce qui arrive ensemble de ce qui arrive séparément ?
//!
//! Les composés 2 et 7 reçoivent leur nourriture au même pas de temps.
//! Les composés 0 et 5 (témoins) en reçoivent aussi souvent, mais jamais au même pas.
//! Même distance dans l'anneau : seule la simultanéité change.

use std::time::Duration;

use amibe_intelligente::amibe::Amibe;
use amibe_intelligente::body::{Body, Physiology};
use amibe_intelligente::environment::{EnvironmentArgs, Scenario, Stimulus, live};
use amibe_intelligente::persistence::{Error, Store};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let amibe = Amibe::awaken("labo", 12, Physiology::default(), Store::open(":memory:")?).await?;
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
    println!("ensemble   2→7, 7→2 : {:.2?}", weight(2, 7));
    println!("séparément 0→5, 5→0 : {:.2?}", weight(0, 5));
    amibe.sleep().await
}
