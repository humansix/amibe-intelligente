//! Expérience : la sélection peut-elle inventer l'apprentissage et son usage ?
//!
//!     cargo run --release --example evolution -- [selection|hasard|sans-sens] [lignées] [graine]
//!
//! Protocole et résultats : `docs/experiences.md`.

use amibe_intelligente::evolution::{Evolution, Genome, RANGES, Selection};
use amibe_intelligente::lab::{Life, Trial, free_living, live_many};
use amibe_intelligente::world::Scents;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map_or("selection", String::as_str);
    let (scents, selection) = match mode {
        "selection" => (Scents::Informative, Selection::Survival),
        "hasard" => (Scents::Informative, Selection::Random),
        "sans-sens" => (Scents::Meaningless, Selection::Survival),
        other => panic!("mode inconnu : {other}"),
    };
    let number = |i: usize, default| args.get(i).map_or(default, |s: &String| s.parse().unwrap());
    let (lineages, first) = (number(1, 3), number(2, 1));
    let evolution = Evolution {
        population: 40,
        generations: 40,
        worlds: 4,
        limit: 2_000,
        scents,
        selection,
    };

    // Jugement : 200 mondes que l'évolution n'a pas vus, où les odeurs ont toujours un sens.
    let judge = |genome: Genome| {
        let trial = Trial {
            scents: Scents::Informative,
            physiology: genome.physiology(),
            innate_knowledge: false,
            limit: 5_000,
            check_every: 1,
        };
        live_many(6_000..6_200, &trial)
    };
    let hand = Genome::from_physiology(&free_living());
    let by_hand = judge(hand);
    print!("{:<12}", "");
    for (name, ..) in RANGES {
        print!("{name:>16}");
    }
    println!(
        "{:>10}{:>12}   contre réglages manuels",
        "vivantes", "nourriture"
    );
    show(
        "ancêtre",
        Genome::ancestor(),
        &judge(Genome::ancestor()),
        &by_hand,
    );
    show("à la main", hand, &by_hand, &by_hand);
    for seed in first..first + lineages {
        let mut ages = Vec::new();
        let last = evolution.run(seed, |generation, age, _| {
            if generation % 5 == 0 || generation + 1 == evolution.generations {
                ages.push(format!("{age:.0}"));
            }
        });
        let genome = Genome::mean(&last);
        show(&format!("lignée {seed}"), genome, &judge(genome), &by_hand);
        println!(
            "{:<12}  âge moyen toutes les 5 générations : {}",
            "",
            ages.join(" ")
        );
    }
}

fn show(name: &str, genome: Genome, lives: &[Life], by_hand: &[Life]) {
    print!("{name:<12}");
    for gene in genome.0 {
        print!("{gene:>16.2}");
    }
    let alive = lives.iter().filter(|l| !l.died).count();
    let meals: Vec<_> = lives.iter().flat_map(|l| &l.eaten).collect();
    let food = meals.iter().filter(|&&&food| food).count();
    let wins = lives
        .iter()
        .zip(by_hand)
        .filter(|(a, b)| a.age > b.age)
        .count();
    let losses = lives
        .iter()
        .zip(by_hand)
        .filter(|(a, b)| a.age < b.age)
        .count();
    println!(
        "{alive:>6}/{}{:>11.0}%   {wins} contre {losses}",
        lives.len(),
        100.0 * food as f64 / meals.len().max(1) as f64
    );
}
