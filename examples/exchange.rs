//! Experiment: do lineages adapt to their own world? Evolve them apart, then exchange their worlds.
//!
//!     cargo run --release --example exchange -- [stable|reversing|random] [lineages] [seed]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::genes::evolution::{Evolution, GENES, Genome, RANGES, Selection};
use amibe_intelligente::lab::{Trial, free_living, live_many};
use amibe_intelligente::worlds::world::Scents;

const REVERSING: Scents = Scents::Reversing { every: 1_000 };

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let home = args.first().map_or("stable", String::as_str);
    let (scents, selection) = match home {
        "stable" => (Scents::Informative, Selection::SurvivalThenFood),
        "reversing" => (REVERSING, Selection::SurvivalThenFood),
        "random" => (Scents::Informative, Selection::Random),
        other => panic!("unknown home: {other}"),
    };
    let number = |i: usize, default| args.get(i).map_or(default, |s: &String| s.parse().unwrap());
    let (lineages, first) = (number(1, 1), number(2, 1));

    let mut ancestor = Genome::from_physiology(&free_living());
    ancestor.0[GENES - 1] = 0.5;
    let evolution = Evolution {
        ancestor,
        genes: GENES,
        population: 40,
        generations: 25,
        worlds: 4,
        limit: 4_000,
        scents,
        selection,
    };

    print!("{:<14}", "");
    for (name, ..) in RANGES {
        print!("{name:>15}");
    }
    println!("{:>20}{:>20}", "stable: alive, food", "reversing");
    show("ancestor", ancestor);
    for seed in first..first + lineages {
        let last = evolution.run(seed, |_, _, _| ());
        show(&format!("{home} {seed}"), Genome::mean(&last));
    }
}

/// The genome, then how it fares in 200 new worlds of each kind.
fn show(name: &str, genome: Genome) {
    print!("{name:<14}");
    for gene in genome.0 {
        print!("{gene:>15.2}");
    }
    for scents in [Scents::Informative, REVERSING] {
        let trial = Trial {
            scents,
            physiology: genome.physiology(),
            innate_knowledge: false,
            limit: 5_000,
            check_every: 1,
        };
        let lives = live_many(20_000..20_200, &trial);
        let alive = lives.iter().filter(|l| !l.died).count();
        let items = || lives.iter().flat_map(|l| &l.eaten);
        let food = items().filter(|&&food| food).count() as f64 / items().count() as f64;
        print!("{:>20}", format!("{alive}/200, {:.0}%", 100.0 * food));
    }
    println!();
}
