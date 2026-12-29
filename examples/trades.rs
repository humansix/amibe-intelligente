//! Can cells that start alike divide labour within a body?
//!
//!     cargo run --release --example trades -- [first seed] [worlds]

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::life::bodies::{
    Bodies, Calling, DIGESTING, Herd, MOVING, Member, Pasture, SENSING, Shares, Tie, Trades,
};
use amibe_intelligente::worlds::commons::sociable;

type Worlds = Vec<Vec<Member>>;

const SENSES: Shares = [1.0, 0.0, 0.0];
const MOVES: Shares = [0.0, 1.0, 0.0];
const DIGESTS: Shares = [0.0, 0.0, 1.0];
/// The best of the divisions tried on practice seeds.
const FIXED: &[Shares] = &[SENSES, MOVES, DIGESTS, DIGESTS];

/// The best mixes found by the review, for a loner and for the cells of a body that all do the same.
const LONER: &[Shares] = &[[0.15, 0.25, 0.6]];
const UNDIVIDED: &[Shares] = &[[0.1, 0.35, 0.55]];

const RULE: Calling = Calling {
    rate: 0.2,
    habit: 0.0,
    brake: 1.0,
    spreads: true,
    hunger: 0.5,
    leaning: 0.0,
};

fn main() {
    let number = |rank: usize, default: u64| {
        let given = std::env::args().nth(rank);
        given.map_or(default, |n| n.parse().expect("a number"))
    };
    let first = number(1, 170_000);
    let seeds: Vec<u64> = (first..first + number(2, 200)).collect();
    println!(
        "{} worlds of 16 amibes, in groups of 4 (seeds from {first})",
        seeds.len()
    );
    let body = |foods, trades| Bodies {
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
            preys: 0,
            ..Pasture::default()
        },
        trades: Some(trades),
    };
    let alike = |gain| Trades {
        gain,
        born: &[],
        calling: None,
        nerves: true,
    };
    let fixed = |gain| Trades {
        born: FIXED,
        ..alike(gain)
    };
    let called = |gain, calling| Trades {
        calling: Some(calling),
        ..alike(gain)
    };
    let numb = |trades| Trades {
        nerves: false,
        ..trades
    };
    let herd = Tie::Herd(Herd {
        pull: 1.0,
        near: 8.0,
        follow: 1.0,
        sight: 30.0,
    });
    let mixed = |gain, born| Trades {
        born,
        ..alike(gain)
    };
    let alone = |foods, trades| Bodies {
        tie: Tie::Nothing,
        sharing: false,
        ..body(foods, numb(trades))
    };
    let run = |name: &str, bodies: Bodies| {
        let worlds = in_parallel(&seeds, |&seed| bodies.live(seed).0);
        show(name, &worlds);
        worlds
    };

    for (title, foods) in [
        ("lean land (25 places for food)", 25),
        ("rich land (80)", 80),
    ] {
        header(&format!("{title}, gain 1.5"));
        let lean = |trades| body(foods, trades);
        let all_do = lean(alike(1.5));
        let given = lean(fixed(1.5));
        let rule = |calling| lean(called(1.5, calling));
        let conditions = [
            ("each on its own", alone(foods, alike(1.5))),
            ("body of generalists", all_do),
            ("trades given", given),
            ("trades given, no nerves", lean(numb(fixed(1.5)))),
            (
                "trades given, no sharing",
                Bodies {
                    sharing: false,
                    ..given
                },
            ),
            ("trades given, herd", Bodies { tie: herd, ..given }),
            ("rule: brake and hunger", rule(RULE)),
            (
                "brake by touch only",
                rule(Calling {
                    spreads: false,
                    ..RULE
                }),
            ),
            (
                "no hunger",
                rule(Calling {
                    hunger: 0.0,
                    ..RULE
                }),
            ),
            ("no brake", rule(Calling { brake: 0.0, ..RULE })),
            (
                "habit alone",
                rule(Calling {
                    habit: 1.0,
                    brake: 0.0,
                    hunger: 0.0,
                    ..RULE
                }),
            ),
            (
                "leaning instead of hunger",
                rule(Calling {
                    hunger: 0.0,
                    leaning: 0.1,
                    ..RULE
                }),
            ),
            (
                "rule, herd",
                Bodies {
                    tie: herd,
                    ..rule(RULE)
                },
            ),
            ("each on its own, best mix", alone(foods, mixed(1.5, LONER))),
            ("body, best single mix", lean(mixed(1.5, UNDIVIDED))),
            (
                "rule, from trades given",
                lean(Trades {
                    calling: Some(RULE),
                    ..fixed(1.5)
                }),
            ),
        ];
        let all = conditions.map(|(name, bodies)| (name, run(name, bodies)));
        println!("\n  first against second: alive, points; steps lived (95% margins)");
        for (a, b) in [
            (1, 0),
            (2, 0),
            (2, 1),
            (3, 2),
            (4, 2),
            (5, 2),
            (6, 1),
            (6, 2),
            (7, 6),
            (8, 6),
            (9, 6),
            (10, 6),
            (11, 6),
            (12, 6),
            (2, 13),
            (6, 13),
            (2, 14),
            (6, 14),
            (15, 6),
            (15, 2),
        ] {
            duel(&all[a], &all[b]);
        }
    }

    for gain in [1.0, 1.25, 1.5, 2.0] {
        header(&format!("middle land (50), gain {gain}"));
        let conditions = [
            ("each on its own", alone(50, alike(gain))),
            ("each on its own, best mix", alone(50, mixed(gain, LONER))),
            ("body of generalists", body(50, alike(gain))),
            ("body, best single mix", body(50, mixed(gain, UNDIVIDED))),
            ("trades given", body(50, fixed(gain))),
            ("rule: brake and hunger", body(50, called(gain, RULE))),
        ];
        let all = conditions.map(|(name, bodies)| (name, run(name, bodies)));
        for (a, b) in [(4, 1), (4, 2), (4, 3), (5, 1), (5, 2), (5, 3)] {
            duel(&all[a], &all[b]);
        }
    }
}

fn sum(members: &[Member], f: impl Fn(&Member) -> f64) -> f64 {
    members.iter().map(f).sum()
}

fn alive(members: &[Member]) -> f64 {
    100.0 * sum(members, |m| f64::from(u8::from(!m.died))) / members.len() as f64
}

fn lived(members: &[Member]) -> f64 {
    sum(members, |m| m.age as f64) / members.len() as f64
}

/// Has the group, at the end, someone that devotes more than half of itself to each trade?
fn covers(group: &[Member]) -> bool {
    let done = |trade: usize| group.iter().any(|member| member.shares[trade] > 0.5);
    [SENSING, MOVING, DIGESTING].into_iter().all(done)
}

fn header(title: &str) {
    println!(
        "\n{title}\n  {:<28}{:>8}{:>8}{:>8}{:>9}{:>9}{:>10}{:>8}{:>10}",
        "", "alive", "lived", "food", "crossed", "3 trades", "sensing", "moving", "digesting"
    );
}

fn show(name: &str, worlds: &Worlds) {
    let all: Vec<Member> = worlds.iter().flatten().cloned().collect();
    let count = all.len() as f64;
    // Over their whole lives: the rule changes shares with the seasons.
    let steps = sum(&all, |m| m.age as f64);
    let share = |trade: usize| 100.0 * sum(&all, |m| f64::from(m.devoted[trade])) / steps;
    let covered = all.chunks(4).filter(|group| covers(group)).count() as f64;
    println!(
        "  {name:<28}{:>7.1}%{:>8.0}{:>8.1}{:>9.2}{:>8.0}%{:>9.0}%{:>7.0}%{:>9.0}%",
        alive(&all),
        lived(&all),
        sum(&all, |m| f64::from(m.foods)) / count,
        sum(&all, |m| f64::from(m.crossed)) / sum(&all, |m| m.age as f64),
        400.0 * covered / count,
        share(SENSING),
        share(MOVING),
        share(DIGESTING),
    );
}

fn duel((a_name, a): &(&str, Worlds), (b_name, b): &(&str, Worlds)) {
    let gap = |f: fn(&[Member]) -> f64| {
        let gaps: Vec<f64> = a.iter().zip(b).map(|(a, b)| f(a) - f(b)).collect();
        let count = gaps.len() as f64;
        let mean = gaps.iter().sum::<f64>() / count;
        let spread = gaps.iter().map(|gap| (gap - mean).powi(2)).sum::<f64>() / (count - 1.0);
        (mean, 1.96 * (spread / count).sqrt())
    };
    let ((alive, about), (lived, around)) = (gap(alive), gap(lived));
    println!(
        "  {:<54}{:>14}{:>14}",
        format!("{a_name} / {b_name}"),
        format!("{alive:+.1} ±{about:.1}"),
        format!("{lived:+.0} ±{around:.0}")
    );
}
