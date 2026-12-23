//! Expérience : une amibe qui apprend survit-elle plus longtemps que la même qui n'apprend pas ?
//!
//!     cargo run --release --example survie -- [première graine]
//!
//! Protocole et résultats : `docs/experiences.md`.

use amibe_intelligente::body::Physiology;
use amibe_intelligente::lab::{Life, Trial, free_living, live_many};
use amibe_intelligente::world::Scents;

const WORLDS: u64 = 200;
const LIMIT: u64 = 5_000;

fn main() {
    let first: u64 = std::env::args()
        .nth(1)
        .map_or(2000, |s| s.parse().expect("graine invalide"));
    let learner = Trial {
        scents: Scents::Informative,
        physiology: free_living(),
        innate_knowledge: false,
        limit: LIMIT,
        check_every: 1,
    };
    let with = |physiology| Trial {
        physiology,
        ..learner
    };
    let p = learner.physiology;
    let naive = with(Physiology {
        association_rate: 0.0,
        ..p
    });
    let oracle = Trial {
        innate_knowledge: true,
        ..naive
    };
    let no_links = with(Physiology {
        max_learned_links: 0,
        ..p
    });
    // Seuil impossible à atteindre : aucun signal de voisin n'est perçu.
    let isolated = with(Physiology {
        threshold: 2.0,
        ..p
    });
    let blind = |trial| Trial {
        scents: Scents::Meaningless,
        ..trial
    };

    println!(
        "{WORLDS} mondes par ligne (graines {first} et suivantes), vie limitée à {LIMIT} pas\n"
    );
    println!(
        "{:<34} {:>7} {:>9} {:>8} {:>8}",
        "", "médiane", "survivent", "début", "ensuite"
    );
    let run = |name: &str, trial: Trial| {
        let lives = live_many(first..first + WORLDS, &trial);
        report(name, &lives);
        lives
    };
    let naive_lives = run("n'apprend pas", naive);
    let learner_lives = run("apprend", learner);
    run("sait de naissance (oracle)", oracle);
    let no_links_lives = run("apprend, sans liens hebbiens", no_links);
    let isolated_lives = run("apprend, composés isolés", isolated);
    let naive_blind = run("odeurs sans sens, n'apprend pas", blind(naive));
    let learner_blind = run("odeurs sans sens, apprend", blind(learner));

    println!("\nÀ monde égal, qui vit le plus longtemps ?");
    duel("apprend / n'apprend pas", &learner_lives, &naive_lives);
    duel(
        "avec / sans liens hebbiens",
        &learner_lives,
        &no_links_lives,
    );
    duel("reliés / isolés", &learner_lives, &isolated_lives);
    duel(
        "odeurs sans sens : apprend / non",
        &learner_blind,
        &naive_blind,
    );
}

/// « début » et « ensuite » : part de nourriture dans les 5 premières absorptions, puis les autres.
fn report(name: &str, lives: &[Life]) {
    let mut ages: Vec<_> = lives.iter().map(|l| l.age).collect();
    ages.sort_unstable();
    let alive = lives.iter().filter(|l| !l.died).count();
    let food = |meals: Vec<&bool>| {
        100.0 * meals.iter().filter(|&&&food| food).count() as f64 / meals.len().max(1) as f64
    };
    println!(
        "{name:<34} {:>7} {:>8.0}% {:>7.0}% {:>7.0}%",
        ages[ages.len() / 2],
        100.0 * alive as f64 / lives.len() as f64,
        food(lives.iter().flat_map(|l| l.eaten.iter().take(5)).collect()),
        food(lives.iter().flat_map(|l| l.eaten.iter().skip(5)).collect()),
    );
}

fn duel(name: &str, a: &[Life], b: &[Life]) {
    let count =
        |f: fn(&u64, &u64) -> bool| a.iter().zip(b).filter(|(a, b)| f(&a.age, &b.age)).count();
    let (first, second) = (count(|a, b| a > b), count(|a, b| a < b));
    println!(
        "{name:<34} {first:>4} contre {second:<4} (égalité : {})",
        a.len() - first - second
    );
}
