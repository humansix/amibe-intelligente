//! Experiment: when regions contradict each other, can an amibe learn whom to listen to?
//!
//!     cargo run --release --example trust -- [first seed] [worlds]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::lab::{Life, free_living, in_parallel};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::speech::trust::Caution;
use amibe_intelligente::worlds::soup::{Attention, Circles, Colony, PERIOD, Soup};
use amibe_intelligente::worlds::world::Scents;

const REGIONS: usize = 4;
/// Amibes born in each region. In the second part, one of them travels.
const NATIVES: usize = 8;
const SIZE: usize = REGIONS * NATIVES;
const PAIRS: u8 = 16;
const LIMIT: u64 = 5_000;
const TRIP: u64 = 3_000;
const LIMIT_WITH_TRIP: u64 = 6_000;
/// Chosen on practice seeds.
const CAUTION: Caution = Caution {
    start: 0.5,
    rate: 0.1,
    doubt: 0.3,
    memory: 2.0,
};

type Lived = Vec<Vec<(Life, Vec<Attention>)>>;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |s| s.parse().expect("a number"))
    };
    let first = number(80_000);
    let worlds: Vec<u64> = (first..first + number(40)).collect();
    let scents = Scents::Contrary {
        regions: REGIONS as u8,
        here: 0,
        pairs: PAIRS,
        code: 0,
    };
    let base = Colony {
        size: SIZE,
        physiology: Physiology {
            surprise: 1.0,
            ..free_living()
        },
        soup: Soup::WithScents,
        delay: 50,
        strength: 0.5,
        same_meanings: true,
        scents,
        circles: Circles::Everyone,
        trip: None,
        volume: None,
        rumination: 0,
        caution: None,
        scrambled: false,
        limit: LIMIT,
    };
    let run = |colony: Colony| in_parallel(&worlds, |&world| colony.attention(world));
    println!(
        "{} worlds of {REGIONS} regions of {NATIVES} amibes, {} scents (seeds from {first})",
        worlds.len(),
        2 * PAIRS
    );

    let silent = Colony {
        soup: Soup::Silent,
        ..base
    };
    let neighbours = Colony {
        circles: Circles::Neighbours(NATIVES),
        ..base
    };
    let trusting = Colony {
        caution: Some(CAUTION),
        ..base
    };
    println!(
        "\n{:<34}{:>8}{:>11}{:>9}{:>9}{:>18}",
        "regions contradict each other", "alive", "food 1-30", "31-100", "101 on", "heard from kin"
    );
    let home = |name: &str, colony: Colony| {
        let lived = run(colony);
        let lives = |world: &[(Life, Vec<Attention>)]| -> Vec<Life> {
            world.iter().map(|(life, _)| life.clone()).collect()
        };
        let all: Vec<Life> = lived.iter().flat_map(|world| lives(world)).collect();
        let last = LIMIT / PERIOD - 1;
        println!(
            "{name:<34}{:>7.1}%{:>10.1}%{:>8.1}%{:>8.1}%{:>17}",
            percent(all.iter().map(|l| !l.died)),
            food(&all, 0, 0, 30),
            food(&all, 0, 30, 100),
            food(&all, 0, 100, usize::MAX),
            match kin_share(&lived, last as usize) {
                share if share.is_nan() => "-".to_string(),
                share => format!("{share:.0}%"),
            }
        );
        let summary: PerWorld = lived
            .iter()
            .map(|world| {
                let lives = lives(world);
                [
                    percent(lives.iter().map(|l| !l.died)),
                    food(&lives, 0, 0, 30),
                    food(&lives, 0, 30, 100),
                ]
            })
            .collect();
        (summary, lived)
    };
    let (alone, _) = home("alone", silent);
    let (believed, _) = home("everyone, believed", base);
    let quiet = Colony {
        volume: Some(NATIVES),
        ..base
    };
    home("everyone, as quiet as 8", quiet);
    let (ideal, _) = home("neighbours (told who they are)", neighbours);
    let (trust, lived) = home("trust learned", trusting);
    let caution = Some(Caution {
        start: 1.0,
        ..CAUTION
    });
    home("  believing everyone at first", Colony { caution, ..base });
    let scrambled = Colony {
        scrambled: true,
        ..trusting
    };
    let (wrong, _) = home("  given to the wrong senders", scrambled);
    println!("{:<34}", "all regions agree");
    let scents = Scents::Rich {
        pairs: PAIRS,
        code: 0,
    };
    let (harmony, _) = home("everyone, believed", Colony { scents, ..base });
    let (wary, _) = home("trust learned", Colony { scents, ..trusting });

    println!("\nworlds where the first does better: survival, food on items 1-30, 31-100");
    duel("trust / believed", &trust, &believed);
    duel("trust / alone", &trust, &alone);
    duel("trust / wrong senders", &trust, &wrong);
    duel("trust / neighbours", &trust, &ideal);
    duel("all agree: trust / believed", &wary, &harmony);

    println!("\nweight given to a lesson, by period of {PERIOD} steps");
    print!("  {:<32}", "from kin");
    profile(&lived, |_, member, sender| {
        member / NATIVES == sender / NATIVES
    });
    print!("  {:<32}", "from other regions");
    profile(&lived, |_, member, sender| {
        member / NATIVES != sender / NATIVES
    });
    by_agreement(&worlds, &lived, base.scents);

    println!(
        "\n{:<34}{:>9}{:>11}{:>9}{:>9}{:>10}{:>12}",
        format!("travellers, from step {TRIP}"),
        "departed",
        "food 1-30",
        "31-100",
        "101 on",
        "survived",
        "from birth"
    );
    let away = |name: &str, colony: Colony| {
        let colony = Colony {
            trip: Some(TRIP),
            limit: LIMIT_WITH_TRIP,
            ..colony
        };
        let lived = run(colony);
        let travellers: Vec<Vec<Life>> = lived
            .iter()
            .map(|world| {
                let members = world.iter().enumerate();
                members
                    .filter(|(i, (life, _))| colony.travels(*i) && life.age >= TRIP)
                    .map(|(_, (life, _))| life.clone())
                    .collect()
            })
            .collect();
        let all = travellers.concat();
        println!(
            "{name:<34}{:>8.1}%{:>10.1}%{:>8.1}%{:>8.1}%{:>9.1}%{:>11.1}%",
            100.0 * all.len() as f64 / (worlds.len() * REGIONS) as f64,
            food(&all, TRIP, 0, 30),
            food(&all, TRIP, 30, 100),
            food(&all, TRIP, 100, usize::MAX),
            percent(all.iter().map(|l| !l.died)),
            100.0 * all.iter().filter(|l| !l.died).count() as f64 / (worlds.len() * REGIONS) as f64,
        );
        let summary: PerWorld = travellers
            .iter()
            .map(|lives| {
                [
                    percent(lives.iter().map(|l| !l.died)),
                    food(lives, TRIP, 0, 30),
                    food(lives, TRIP, 30, 100),
                ]
            })
            .collect();
        (summary, lived)
    };
    let (alone, _) = away("alone", silent);
    let (believed, credulous) = away("everyone, believed", base);
    let (stuck, _) = away("still its old neighbours", neighbours);
    let circles = Circles::SameRegion;
    let (ideal, _) = away("the locals (told who they are)", Colony { circles, ..base });
    let (trust, lived) = away("trust learned", trusting);
    println!("\nworlds where the first does better: survival, food on items 1-30, 31-100");
    duel("trust / alone", &trust, &alone);
    duel("trust / believed", &trust, &believed);
    duel("trust / old neighbours", &trust, &stuck);
    duel("trust / the locals", &trust, &ideal);
    let trip = Some(TRIP);
    let traveller = |member: usize| Colony { trip, ..base }.travels(member);

    println!(
        "\ntravellers that survived / alive at the trip, by how often home and destination agree"
    );
    for (name, lived) in [
        ("everyone, believed", &credulous),
        ("trust learned", &lived),
    ] {
        print!("  {name:<24}");
        let mut slots = [[0; 2]; STEPS];
        for (world, members) in worlds.iter().zip(lived) {
            for (i, (life, _)) in members.iter().enumerate() {
                if traveller(i) && life.age >= TRIP {
                    let code = base.scents.with_code(*world);
                    let there = (i / NATIVES + 1) % REGIONS;
                    let slot = &mut slots[agreement_slot(code, i / NATIVES, there)];
                    slot[0] += usize::from(!life.died);
                    slot[1] += 1;
                }
            }
        }
        for (slot, [survived, all]) in slots.iter().enumerate() {
            print!("{:>18}", format!("{}: {survived}/{all}", range(slot)));
        }
        println!();
    }
    println!("weight they give to a lesson, by period of {PERIOD} steps");
    for (fate, died) in [("survived", false), ("died after it", true)] {
        let group = |world: usize, member: usize| {
            let life = &lived[world][member].0;
            traveller(member) && life.age >= TRIP && life.died == died
        };
        print!("  {:<32}", format!("{fate}: old neighbours"));
        profile(&lived, |world, member, sender| {
            group(world, member) && !traveller(sender) && member / NATIVES == sender / NATIVES
        });
        print!("  {:<32}", format!("{fate}: locals"));
        profile(&lived, |world, member, sender| {
            let there = (member / NATIVES + 1) % REGIONS;
            group(world, member) && !traveller(sender) && there == sender / NATIVES
        });
    }
}

/// Slots of agreement between two regions.
const STEPS: usize = 5;

fn agreement_slot(world: Scents, a: usize, b: usize) -> usize {
    let agreement = world.in_region(a as u8).agreement(world.in_region(b as u8));
    ((agreement * STEPS as f32) as usize).min(STEPS - 1)
}

fn range(slot: usize) -> String {
    format!("{}-{}%", 100 * slot / STEPS, 100 * (slot + 1) / STEPS)
}

/// Survival, then food on early items: one value per world, the independent unit.
type PerWorld = Vec<[f64; 3]>;

/// Share of all that is listened to during a period that comes from the listener's own region.
fn kin_share(lived: &Lived, period: usize) -> f64 {
    let (mut kin, mut total) = (0.0, 0.0);
    each_ear(lived, period, |_, member, sender, _, weight| {
        total += weight;
        if member / NATIVES == sender / NATIVES {
            kin += weight;
        }
    });
    100.0 * kin / total
}

/// Calls `f(world, member, sender, lessons, weight)` for each pair in a period.
fn each_ear(lived: &Lived, period: usize, mut f: impl FnMut(usize, usize, usize, f64, f64)) {
    for (world, members) in lived.iter().enumerate() {
        for (member, (_, attention)) in members.iter().enumerate() {
            let Some(heard) = attention.get(period) else {
                continue;
            };
            for (sender, (n, w)) in heard.lessons.iter().zip(&heard.weight).enumerate() {
                f(world, member, sender, f64::from(*n), f64::from(*w));
            }
        }
    }
}

/// Mean weight of a lesson in each period, for the chosen pairs of listener and sender.
fn profile(lived: &Lived, chosen: impl Fn(usize, usize, usize) -> bool) {
    for period in 0..(LIMIT_WITH_TRIP / PERIOD) as usize {
        let (mut lessons, mut weight) = (0.0, 0.0);
        each_ear(lived, period, |world, member, sender, n, w| {
            if chosen(world, member, sender) {
                lessons += n;
                weight += w;
            }
        });
        if lessons > 0.0 {
            print!("{:>6.2}", weight / lessons);
        }
    }
    println!();
}

/// Is trust in another region what its code deserves?
fn by_agreement(worlds: &[u64], lived: &Lived, scents: Scents) {
    let mut sums = [[0.0; 2]; STEPS + 1];
    each_ear(
        lived,
        (LIMIT / PERIOD) as usize - 1,
        |w, member, sender, n, weight| {
            let (mine, theirs) = (member / NATIVES, sender / NATIVES);
            let slot = match mine == theirs {
                true => STEPS,
                false => agreement_slot(scents.with_code(worlds[w]), mine, theirs),
            };
            sums[slot][0] += n;
            sums[slot][1] += weight;
        },
    );
    println!("  last period, by how often the two regions really agree");
    for (slot, [lessons, weight]) in sums.iter().enumerate() {
        let name = match slot {
            STEPS => "same region".to_string(),
            _ => range(slot),
        };
        println!("    {name:<30}{:>6.2}", weight / lessons);
    }
}

/// Share of food among the items absorbed from step `since`, from rank `from` to rank `to`.
fn food(lives: &[Life], since: u64, from: usize, to: usize) -> f64 {
    percent(lives.iter().flat_map(|l| {
        let items = l.eaten.iter().zip(&l.eaten_at);
        let late = items.filter(move |(_, at)| **at >= since);
        late.map(|(food, _)| *food).take(to).skip(from)
    }))
}

fn percent(all: impl Iterator<Item = bool>) -> f64 {
    let (mut yes, mut total) = (0u64, 0u64);
    for value in all {
        yes += u64::from(value);
        total += 1;
    }
    // Not a number when there is nothing to count.
    100.0 * yes as f64 / total as f64
}

fn duel(name: &str, a: &PerWorld, b: &PerWorld) {
    print!("  {name:<30}");
    for measure in 0..3 {
        // A world where one side has nothing to count says nothing.
        let pairs = || {
            let worlds = a.iter().zip(b).map(|(a, b)| (a[measure], b[measure]));
            worlds.filter(|(a, b)| !a.is_nan() && !b.is_nan())
        };
        let wins = pairs().filter(|(a, b)| a > b).count();
        let losses = pairs().filter(|(a, b)| a < b).count();
        let mean = pairs().map(|(a, b)| a - b).sum::<f64>() / pairs().count() as f64;
        print!("{:>18}", format!("{wins}-{losses} ({mean:+.1})"));
    }
    println!();
}
