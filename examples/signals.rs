//! Experiment: can a colony agree on the meaning of signals that nobody defined?
//!
//!     cargo run --release --example signals -- [first seed] [colonies]
//!
//! Protocol and results: `docs/experiments.md`.

use amibe_intelligente::commons::{Commons, Land, Speaker, Speech, sociable};
use amibe_intelligente::lab::in_parallel;

const SIGNALS: usize = 4;
const LIMIT: u64 = 5_000;
const TURNOVER: u64 = 500;
const LIMIT_WITH_TURNOVER: u64 = 20_000;
/// Codes are read over this many steps.
const WINDOW: u64 = 1_000;

/// An amibe that touched nothing for this long arrives somewhere when it touches something.
const AWAY: u64 = 100;

type Colony = Vec<Speaker>;
/// How often each signal is left.
type Habit = [f64; SIGNALS];

fn main() {
    let mut args = std::env::args().skip(1);
    let mut number = |default: u64| {
        args.next()
            .map_or(default, |s| s.parse().expect("a number"))
    };
    let first = number(100_000);
    let seeds: Vec<u64> = (first..first + number(100)).collect();
    let base = Commons {
        size: 8,
        physiology: sociable(),
        speech: Speech::Silent,
        signals: SIGNALS,
        cost: 0.02,
        limit: LIMIT,
        turnover: None,
        land: Land::default(),
    };
    let run = |colony: Commons| in_parallel(&seeds, |&seed| colony.live(seed));
    println!(
        "{} colonies of {} amibes, {SIGNALS} signals (seeds from {first})",
        seeds.len(),
        base.size
    );

    println!("\none generation, {LIMIT} steps; codes read over the last {WINDOW}");
    println!(
        "{:<26}{:>7}{:>7}{:>9}{:>8}{:>12}{:>9}{:>9}{:>13}{:>9}",
        "",
        "alive",
        "food",
        "food/1k",
        "bad/1k",
        "same: food",
        "poison",
        "mixed",
        "understood",
        "poison"
    );
    let speeches = [
        ("silent", Speech::Silent),
        ("random signals", Speech::Random),
        ("a private code each", Speech::Private),
        ("signals invented", Speech::Invented),
        ("same code given to all", Speech::Given),
    ];
    let mut all = Vec::new();
    for (name, speech) in speeches {
        let colonies = run(Commons { speech, ..base });
        let lives: Vec<&Speaker> = colonies.iter().flatten().collect();
        let steps: u64 = lives.iter().map(|s| s.life.age).sum();
        let eaten = |food: bool| -> f64 {
            let count = |s: &&Speaker| s.life.eaten.iter().filter(|e| **e == food).count();
            lives.iter().map(count).sum::<usize>() as f64
        };
        let per_thousand = |food| 1_000.0 * eaten(food) / steps as f64;
        let code = |a, b| mean(colonies.iter().filter_map(|c| alike(c, a, b, LIMIT)));
        println!(
            "{name:<26}{:>6.1}%{:>6.1}%{:>9.1}{:>8.1}{:>12}{:>9}{:>9}{:>13}{:>9}",
            mean(colonies.iter().map(alive)),
            100.0 * eaten(true) / (eaten(true) + eaten(false)),
            per_thousand(true),
            per_thousand(false),
            show(code(true, true)),
            show(code(false, false)),
            show(code(true, false)),
            show(mean(colonies.iter().filter_map(|c| understood(c, true)))),
            show(mean(colonies.iter().filter_map(|c| understood(c, false)))),
        );
        all.push(colonies);
    }
    println!("\nshare of food: first touch after {AWAY} steps without any, then the others");
    for ((name, _), colonies) in speeches.iter().zip(&all) {
        println!(
            "  {name:<24}{:>7.1}%{:>7.1}%",
            on_arrival(colonies, true),
            on_arrival(colonies, false)
        );
    }
    println!("\ncolonies where the first does better: survival, share of food");
    let [silent, random, private, invented, given] = &all[..] else {
        unreachable!()
    };
    duel("invented / silent", invented, silent);
    duel("invented / random", invented, random);
    duel("invented / private", invented, private);
    duel("invented / given", invented, given);
    println!(
        "\ncolonies by the signal they use most, invented (0 to {})",
        SIGNALS - 1
    );
    for (name, food) in [("for food", true), ("for poison", false)] {
        println!("  {name:<12}{:?}", favourites(invented, food, LIMIT));
    }
    println!(
        "signals invented: chance that two amibes leave the same one for food, by {WINDOW} steps"
    );
    print!("  ");
    for end in (WINDOW..=LIMIT).step_by(WINDOW as usize) {
        print!(
            "{:>8}",
            show(mean(
                invented.iter().filter_map(|c| alike(c, true, true, end))
            ))
        );
    }
    println!();

    println!(
        "\ngenerations: one amibe replaced every {TURNOVER} steps, and the dead at once, {LIMIT_WITH_TURNOVER} steps"
    );
    println!(
        "{:<26}{:>22}{:>22}{:>16}{:>16}",
        "", "founders: reach 1000", "born after step 5000", "food, founders", "born later"
    );
    let mut lasting = Vec::new();
    for (name, speech) in speeches {
        let colonies = run(Commons {
            speech,
            limit: LIMIT_WITH_TURNOVER,
            turnover: Some(TURNOVER),
            ..base
        });
        // Only those due to live 1,000 steps or more: not the first founders replaced, nor the newborns that
        // replace the dead, who come at worse times.
        let due = |s: &&Speaker| match s.born {
            0 => (s.rank as u64 + 1) * TURNOVER > WINDOW,
            born => (born + 1).is_multiple_of(TURNOVER),
        };
        let born = |from: u64, to: u64| -> Vec<&Speaker> {
            let everyone = colonies.iter().flatten().filter(due);
            everyone.filter(|s| (from..=to).contains(&s.born)).collect()
        };
        let founders = born(0, 0);
        let later = born(LIMIT, LIMIT_WITH_TURNOVER - 2 * WINDOW);
        let reach = |group: &[&Speaker]| percent(group.iter().map(|s| s.life.age >= WINDOW));
        let early = |group: &[&Speaker]| {
            percent(group.iter().flat_map(|s| {
                let items = s.life.eaten.iter().zip(&s.life.eaten_at);
                items
                    .filter(|(_, at)| **at <= WINDOW)
                    .map(|(food, _)| *food)
            }))
        };
        println!(
            "{name:<26}{:>21.1}%{:>21.1}%{:>15.1}%{:>15.1}%",
            reach(&founders),
            reach(&later),
            early(&founders),
            early(&later)
        );
        lasting.push(colonies);
    }
    let invented = &lasting[3];
    println!("\nsignals invented: does the code outlive those who made it?");
    println!("  (no founder is left after step {})", 8 * TURNOVER);
    let ends = [LIMIT, 10_000, 15_000, LIMIT_WITH_TURNOVER];
    print!("  {:<44}", "same signal for food, two amibes together");
    for end in ends {
        print!(
            "{:>8}",
            show(mean(
                invented.iter().filter_map(|c| alike(c, true, true, end))
            ))
        );
    }
    for (name, food) in [("food", true), ("poison", false)] {
        let then: Vec<_> = invented.iter().map(|c| habit(c, food, LIMIT)).collect();
        print!("\n  {:<44}", format!("same as at step {LIMIT}, {name}"));
        for end in ends {
            let kept = invented.iter().zip(&then);
            let kept = kept.filter_map(|(c, then)| Some(same(&(*then)?, &habit(c, food, end)?)));
            print!("{:>8}", show(mean(kept)));
        }
        print!("\n  {:<44}", format!("same as another colony then, {name}"));
        for end in ends {
            let others = (0..invented.len()).filter_map(|i| {
                let other = then[(i + 1) % then.len()]?;
                Some(same(&other, &habit(&invented[i], food, end)?))
            });
            print!("{:>8}", show(mean(others)));
        }
    }
    println!();
}

/// What an amibe left for food, or for poison, in the window that ends at step `end` of the colony.
fn left(speaker: &Speaker, food: bool, end: u64) -> impl Iterator<Item = usize> {
    let window = end - WINDOW + 1..=end;
    let said = speaker.said.iter();
    said.filter(move |(at, touched, _)| *touched == food && window.contains(&(speaker.born + at)))
        .map(|(_, _, signal)| *signal)
}

fn frequencies(signals: impl Iterator<Item = usize>) -> Option<Habit> {
    let mut count = [0.0; SIGNALS];
    signals.for_each(|signal| count[signal] += 1.0);
    let total: f64 = count.iter().sum();
    (total > 0.0).then(|| count.map(|n| n / total))
}

/// What a colony leaves, each amibe counting as much as it speaks.
fn habit(colony: &Colony, food: bool, end: u64) -> Option<Habit> {
    frequencies(colony.iter().flat_map(|s| left(s, food, end)))
}

/// Chance that two habits give the same signal.
fn same(a: &Habit, b: &Habit) -> f64 {
    100.0 * a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>()
}

/// Chance that two different amibes of a colony leave the same signal, one for `a` and the other for `b`.
fn alike(colony: &Colony, a: bool, b: bool, end: u64) -> Option<f64> {
    let habits = |food| -> Vec<Option<Habit>> {
        let each = colony.iter().map(|s| frequencies(left(s, food, end)));
        each.collect()
    };
    let (first, second) = (habits(a), habits(b));
    let mut pairs = Vec::new();
    for (i, one) in first.iter().enumerate() {
        for (j, other) in second.iter().enumerate() {
            if let (Some(one), Some(other)) = (one, other)
                && i != j
            {
                pairs.push(same(one, other));
            }
        }
    }
    (!pairs.is_empty()).then(|| mean(pairs.into_iter()))
}

/// Share of the signals left by the others, for food or for poison, that a survivor reads with the right sign.
fn understood(colony: &Colony, food: bool) -> Option<f64> {
    let mut each = Vec::new();
    for (i, listener) in colony.iter().enumerate().filter(|(_, s)| !s.life.died) {
        let others = colony.iter().enumerate().filter(|(j, _)| *j != i);
        let heard: Vec<usize> = others.flat_map(|(_, s)| left(s, food, LIMIT)).collect();
        if !heard.is_empty() {
            each.push(percent(heard.iter().map(|&signal| {
                let meaning = listener.meanings[signal];
                if food { meaning > 0.0 } else { meaning < 0.0 }
            })));
        }
    }
    (!each.is_empty()).then(|| mean(each.into_iter()))
}

/// Share of food among the touches that follow a long time without any, or among the others.
fn on_arrival(colonies: &[Colony], arriving: bool) -> f64 {
    percent(colonies.iter().flatten().flat_map(|speaker| {
        let life = &speaker.life;
        let mut last = 0;
        life.eaten
            .iter()
            .zip(&life.eaten_at)
            .filter_map(move |(food, at)| {
                let arrives = at - std::mem::replace(&mut last, *at) > AWAY;
                (arrives == arriving).then_some(*food)
            })
    }))
}

/// Number of colonies that use each signal most.
fn favourites(colonies: &[Colony], food: bool, end: u64) -> [u32; SIGNALS] {
    let mut count = [0; SIGNALS];
    for habit in colonies.iter().filter_map(|c| habit(c, food, end)) {
        let most = (0..SIGNALS).max_by(|&a, &b| habit[a].total_cmp(&habit[b]));
        count[most.expect("there are signals")] += 1;
    }
    count
}

fn alive(colony: &Colony) -> f64 {
    percent(colony.iter().map(|s| !s.life.died))
}

fn percent(all: impl Iterator<Item = bool>) -> f64 {
    100.0 * mean(all.map(|yes| if yes { 1.0 } else { 0.0 }))
}

/// Not a number when there is nothing to count.
fn mean(all: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = all.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / count
}

fn show(percent: f64) -> String {
    match percent.is_nan() {
        true => "-".to_string(),
        false => format!("{percent:.0}%"),
    }
}

fn duel(name: &str, a: &[Colony], b: &[Colony]) {
    print!("  {name:<24}");
    let food = |colony: &Colony| {
        let eaten = colony.iter().flat_map(|s| s.life.eaten.iter().copied());
        percent(eaten)
    };
    for measure in [&alive as &dyn Fn(&Colony) -> f64, &food] {
        let pairs = || a.iter().zip(b).map(|(a, b)| measure(a) - measure(b));
        let wins = pairs().filter(|d| *d > 0.0).count();
        let losses = pairs().filter(|d| *d < 0.0).count();
        print!("{:>18}", format!("{wins}-{losses} ({:+.1})", mean(pairs())));
    }
    println!();
}
