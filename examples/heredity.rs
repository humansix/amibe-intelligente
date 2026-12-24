//! Do cells evolve into bodies, and do bodies resist those that take without giving?
//!
//!     cargo run --release --example heredity -- [first seed] [lineages] [generations]

use amibe_intelligente::bodies::{Bodies, Calling, Genes, Member, Pasture, Shares, Tie, Trades};
use amibe_intelligente::commons::sociable;
use amibe_intelligente::heredity::{Choice, Heredity, Mates};
use amibe_intelligente::lab::in_parallel;

const POPULATION: usize = 64;
const EVEN: Shares = [1.0 / 3.0; 3];
/// Worlds no lineage has seen, the same for all.
const UNSEEN: u64 = 10_000_000_000;

struct Land {
    name: &'static str,
    bodies: Bodies,
    /// Do cells follow the calling of experiment 14?
    calling: f32,
}

fn main() {
    let number = |rank: usize, default: u64| {
        let given = std::env::args().nth(rank);
        given.map_or(default, |n| n.parse().expect("a number"))
    };
    let (first, lineages) = (number(1, 180_000), number(2, 12));
    let generations = number(3, 80) as usize;
    let lands = lands();
    println!("{lineages} lineages of {POPULATION} cells (seeds from {first}), ± for 95%");
    dilemma(&lands, first);
    evolve(&lands, first, lineages, generations);
    invade(&lands, first, lineages);
}

fn lands() -> [Land; 3] {
    let calling = Calling {
        rate: 0.2,
        habit: 0.0,
        brake: 1.0,
        spreads: true,
        hunger: 0.5,
        leaning: 0.0,
    };
    let bodies = |foods, preys, famine| Bodies {
        size: 16,
        group: 4,
        tie: Tie::Bond,
        sharing: true,
        in_step: false,
        knowing: false,
        physiology: sociable(),
        limit: 6_000,
        pasture: Pasture {
            foods,
            preys,
            famine,
            ..Pasture::default()
        },
        trades: Some(Trades {
            gain: 1.5,
            born: &[],
            calling: Some(calling),
            nerves: true,
        }),
    };
    let land = |name, bodies, calling| Land {
        name,
        bodies,
        calling,
    };
    [
        land("long famines", bodies(10, 8, 1_800), 0.0),
        land("few prey", bodies(0, 4, 1_000), 0.0),
        land("few prey, trades", bodies(0, 4, 1_000), 1.0),
    ]
}

fn genes(stick: f32, give: f32, calling: f32) -> Genes {
    Genes {
        stick,
        give,
        calling,
        mix: EVEN,
    }
}

/// Mean and half of the 95% interval (Student for a dozen, a little wide for more).
fn mean(values: &[f32]) -> String {
    let n = values.len() as f32;
    let mean = values.iter().sum::<f32>() / n;
    let spread = values.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / (n - 1.0);
    format!("{mean:5.2} ±{:4.2}", 2.2 * (spread / n).sqrt())
}

fn alive<'a>(members: impl Iterator<Item = &'a Member>) -> f32 {
    let all: Vec<f32> = members.map(|m| f32::from(u8::from(!m.died))).collect();
    all.iter().sum::<f32>() / all.len() as f32
}

/// Is it better for oneself to take without giving, and worse for the body?
fn dilemma(lands: &[Land], first: u64) {
    println!("\nPart alive at the end: one cell | its three mates");
    let worlds: Vec<u64> = (0..300).map(|i| UNSEEN + first * 1_000 + i).collect();
    for land in lands {
        println!("  {}", land.name);
        let (giver, cheat) = (genes(1.0, 1.0, land.calling), genes(1.0, 0.0, land.calling));
        let loner = genes(0.0, 0.0, land.calling);
        for (name, one, mates) in [
            ("loners", loner, loner),
            ("four givers", giver, giver),
            ("four cheats", cheat, cheat),
            ("cheat among givers", cheat, giver),
            ("giver among cheats", giver, cheat),
        ] {
            let parts = in_parallel(&worlds, |&world| {
                // The odd one takes each place in turn: places are not equal.
                let is_odd = |i: usize| i as u64 % 4 == world % 4;
                let cells: Vec<Genes> = (0..land.bodies.size)
                    .map(|i| if is_odd(i) { one } else { mates })
                    .collect();
                let (members, _) = land.bodies.live_with(world, Some(&cells));
                [true, false].map(|odd| {
                    let some = members.iter().enumerate();
                    alive(some.filter(|(i, _)| is_odd(*i) == odd).map(|(_, m)| m))
                })
            });
            let side = |k: usize| mean(&parts.iter().map(|p| p[k]).collect::<Vec<_>>());
            println!("    {name:<20}{} | {}", side(0), side(1));
        }
    }
}

/// From cells that neither stick nor give.
fn evolve(lands: &[Land], first: u64, lineages: u64, generations: usize) {
    let kin = ("kin", Mates::Kin, Choice::OwnLife);
    let mixed = ("mixed", Mates::Mixed, Choice::OwnLife);
    // Chance ignores lives: its genes drift the same way on every land.
    let chance = ("chance", Mates::Kin, Choice::Random);
    let mut ways = vec![(&lands[0], chance)];
    ways.extend(lands.iter().flat_map(|land| [(land, kin), (land, mixed)]));
    let jobs: Vec<(usize, u64)> = (0..ways.len())
        .flat_map(|way| (first..first + lineages).map(move |seed| (way, seed)))
        .collect();
    let runs = in_parallel(&jobs, |&(way, seed)| {
        let (land, (_, mates, choice)) = ways[way];
        let heredity = Heredity {
            bodies: land.bodies,
            mates,
            choice,
            population: POPULATION,
            lives: 2,
            generations,
            mutates: true,
        };
        let mut history = Vec::new();
        let ancestors = vec![genes(0.0, 0.0, land.calling); POPULATION];
        let last = heredity.run(seed, ancestors, |_, cells, members| {
            let of =
                |gene: fn(&Genes) -> f32| cells.iter().map(gene).sum::<f32>() / cells.len() as f32;
            let sum = |count: fn(&Member) -> u64| members.iter().map(count).sum::<u64>() as f32;
            history.push([
                of(|cell| cell.stick),
                of(|cell| cell.give),
                sum(|m| m.bonded) / sum(|m| m.age),
            ]);
        });
        let trial = |land: &Land| judge(&land.bodies, &last, land.calling);
        let trials = match choice {
            Choice::Random => lands.iter().map(trial).collect(),
            Choice::OwnLife => vec![trial(land)],
        };
        (history, trials)
    });
    println!(
        "\nGenes and part of life spent stuck, mean of the last 10 of {generations} generations"
    );
    println!(
        "  {:<18}{:<8}stick        give         stuck",
        "land", "mates"
    );
    let of = |way: usize| runs.iter().zip(&jobs).filter(move |(_, job)| job.0 == way);
    for (way, (land, (name, ..))) in ways.iter().enumerate() {
        let end = |k: usize| {
            let end = of(way).map(|((history, _), _)| {
                let end = &history[generations.saturating_sub(10)..];
                end.iter().map(|now| now[k]).sum::<f32>() / end.len() as f32
            });
            mean(&end.collect::<Vec<_>>())
        };
        let land = if *name == "chance" { "any" } else { land.name };
        println!("  {land:<18}{name:<8}{}  {}  {}", end(0), end(1), end(2));
        let step = (generations / 8).max(1);
        let course = (0..generations).step_by(step).map(|generation| {
            let all = of(way).map(|((history, _), _)| history[generation][1]);
            format!("{:.2}", all.sum::<f32>() / lineages as f32)
        });
        println!(
            "    give every {step}: {}",
            course.collect::<Vec<_>>().join(" ")
        );
    }
    println!("\nDifferences in giving at the end, lineage by lineage (same seed)");
    let giving = |way: usize| -> Vec<f32> {
        let end = of(way).map(|((history, _), _)| {
            let end = &history[generations.saturating_sub(10)..];
            end.iter().map(|now| now[1]).sum::<f32>() / end.len() as f32
        });
        end.collect()
    };
    let minus = |a: usize, b: usize| {
        let pairs = giving(a).into_iter().zip(giving(b));
        mean(&pairs.map(|(a, b)| a - b).collect::<Vec<_>>())
    };
    for (at, land) in lands.iter().enumerate() {
        let (kin, mixed) = (1 + 2 * at, 2 + 2 * at);
        println!(
            "  {:<18}kin - mixed {}   kin - chance {}   mixed - chance {}",
            land.name,
            minus(kin, mixed),
            minus(kin, 0),
            minus(mixed, 0)
        );
    }
    println!("  mixed, few prey: trades - no trades {}", minus(6, 4));
    println!("\nPart alive in 12 unseen worlds");
    for (at, land) in lands.iter().enumerate() {
        println!("  {}", land.name);
        for (way, (theirs, (name, ..))) in ways.iter().enumerate() {
            let chance = *name == "chance";
            if chance || theirs.name == land.name {
                let rank = if chance { at } else { 0 };
                let all: Vec<f32> = of(way).map(|((_, trials), _)| trials[rank]).collect();
                println!("    {:<30}{}", format!("evolved, {name}"), mean(&all));
            }
        }
        let made = |stick, give| {
            let cells = vec![genes(stick, give, land.calling); POPULATION];
            judge(&land.bodies, &cells, land.calling)
        };
        println!("    {:<30}{:5.2}", "ancestors", made(0.0, 0.0));
        println!(
            "    {:<30}{:5.2}",
            "made by hand, all givers",
            made(1.0, 1.0)
        );
        println!("    {:<30}{:5.2}", "made by hand, no giver", made(1.0, 0.0));
        let mixes: Vec<Shares> = (1..8)
            .flat_map(|s| (1..9 - s).map(move |m| [s, m, 9 - s - m]))
            .map(|mix| mix.map(|part| part as f32 / 9.0))
            .collect();
        let loners = in_parallel(&mixes, |&mix| {
            let cells = [Genes {
                mix,
                ..genes(0.0, 0.0, 0.0)
            }; POPULATION];
            judge(&land.bodies, &cells, 0.0)
        });
        let best = loners.iter().copied().fold(0.0, f32::max);
        println!("    {:<30}{best:5.2}", "best loners of 28 mixes");
    }
}

fn judge(bodies: &Bodies, cells: &[Genes], calling: f32) -> f32 {
    let cells: Vec<Genes> = cells
        .iter()
        .map(|cell| Genes { calling, ..*cell })
        .collect();
    let worlds = 12;
    let parts = cells
        .chunks(bodies.size)
        .enumerate()
        .flat_map(|(rank, world)| {
            (0..worlds).map(move |i| {
                let seed = UNSEEN + rank as u64 * worlds + i;
                alive(bodies.live_with(seed, Some(world)).0.iter())
            })
        });
    parts.sum::<f32>() / (cells.len() / bodies.size * worlds as usize) as f32
}

/// No mutation: givers and cheats are all there is, and all stick.
fn invade(lands: &[Land], first: u64, lineages: u64) {
    const GENERATIONS: usize = 15;
    println!("\nPart of givers after {GENERATIONS} generations without mutation, all stuck");
    println!("  {:<18}{:<8}from 90%     from 10%", "land", "mates");
    let mut ways = Vec::new();
    for land in lands {
        ways.extend([(land, "kin", Mates::Kin), (land, "mixed", Mates::Mixed)]);
    }
    let jobs: Vec<(usize, bool, u64)> = (0..ways.len())
        .flat_map(|way| [true, false].map(|most| (way, most)))
        .flat_map(|(way, most)| (first..first + lineages).map(move |seed| (way, most, seed)))
        .collect();
    let ends = in_parallel(&jobs, |&(way, most, seed)| {
        let (land, _, mates) = ways[way];
        let heredity = Heredity {
            bodies: land.bodies,
            mates,
            choice: Choice::OwnLife,
            population: POPULATION,
            lives: 2,
            generations: GENERATIONS,
            mutates: false,
        };
        // Six in 64 are few, each in a body of its own.
        let cells = (0..POPULATION).map(|i| {
            let few = i % 10 == 5;
            genes(1.0, f32::from(u8::from(few != most)), land.calling)
        });
        let last = heredity.run(seed, cells.collect(), |_, _, _| ());
        last.iter().map(|cell| cell.give).sum::<f32>() / POPULATION as f32
    });
    for (way, (land, name, _)) in ways.iter().enumerate() {
        let of = |most: bool| {
            let mine = jobs
                .iter()
                .zip(&ends)
                .filter(|(job, _)| job.0 == way && job.1 == most);
            mean(&mine.map(|(_, end)| *end).collect::<Vec<_>>())
        };
        println!("  {:<18}{name:<8}{}  {}", land.name, of(true), of(false));
    }
}
