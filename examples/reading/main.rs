//! Can a body that reads learn a second language and theme as fast as a newborn, keep the first, and not slow down?
//! Writes target/reading.html.
//!
//!     cargo run --release --example reading -- [texts folder] [practice]
//!
//! The texts are those of `examples/reading/texts.md`, cleaned by `examples/reading/clean.py`.

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::reading::{
    Counts, Network, READING, Reader, Reading, Reads, SORTING, bits, letters,
};
use serde_json::json;
use std::time::Instant;

/// Letters of the first text, of the second, then of the first again.
const FIRST: usize = 160_000;
const SECOND: usize = 160_000;
const BACK: usize = 40_000;
/// Kept apart at the end of each text, to ask what it knows of it without learning.
const HELD: usize = 20_000;
/// Letters in a point of the curves, and in the first and last part of each text that are compared.
const BLOCK: usize = 10_000;
const PART: usize = 40_000;

#[derive(Clone, Copy)]
enum Kind {
    Body(Reading),
    Counts(usize, f32, Option<u32>),
    Network(usize, usize, f32),
}

impl Kind {
    fn make(self) -> Box<dyn Reader + Send> {
        match self {
            Kind::Body(p) => Box::new(Reads::new(p)),
            Kind::Counts(order, discount, most) => {
                Box::new(Counts::new(order, discount, None, most))
            }
            Kind::Network(sees, units, rate) => Box::new(Network::new(sees, units, rate, 1)),
        }
    }
}

/// What happens to the reader when the second text comes.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    GoesOn,
    /// Starts afresh, as a newborn would.
    Newborn,
    /// Stops learning.
    Stops,
    /// Is told: another one of the same kind reads the second text, and the first one comes back with the first text.
    Told,
}

struct Read {
    /// Bits per letter, by block, all along.
    curve: Vec<f32>,
    /// Bits per letter on the held part of the first text, asked without learning: at the end of the first text, and
    /// at the end of the second.
    kept: [f32; 2],
    holds: [usize; 2],
    /// Products per letter, on average, while reading each text.
    work: [f32; 3],
    seconds: f32,
    /// Kinds of text found by the end.
    sorted: usize,
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len() as f32
}

fn asked(reader: &dyn Reader, text: &[u8]) -> f32 {
    let mut copy = reader.copy();
    mean(
        &text
            .iter()
            .map(|&letter| {
                let b = bits(&copy.expects(), letter);
                copy.reads(letter);
                b
            })
            .collect::<Vec<_>>(),
    )
}

fn read(kind: Kind, way: Way, first: &[u8], second: &[u8]) -> Read {
    let start = Instant::now();
    let held = &first[first.len() - HELD..];
    let mut reader = kind.make();
    let mut other: Option<Box<dyn Reader + Send>> = None;
    let mut curve = Vec::new();
    let mut work = [0.0; 3];
    let mut kept = [0.0; 2];
    let mut holds = [0; 2];
    let parts = [
        &first[..FIRST],
        &second[..SECOND],
        &first[FIRST..FIRST + BACK],
    ];
    for (part, text) in parts.iter().enumerate() {
        match (part, way) {
            (1, Way::Newborn) => reader = kind.make(),
            (1, Way::Told) => other = Some(std::mem::replace(&mut reader, kind.make())),
            (2, Way::Told) => reader = other.take().expect("the first one"),
            _ => {}
        }
        let learns = !(way == Way::Stops && part > 0);
        let mut sum = 0.0;
        for (i, &letter) in text.iter().enumerate() {
            work[part] += reader.work() as f32;
            sum += bits(&reader.expects(), letter);
            if learns {
                reader.learns(letter);
            } else {
                reader.reads(letter);
            }
            if (i + 1) % BLOCK == 0 {
                curve.push(sum / BLOCK as f32);
                sum = 0.0;
            }
        }
        work[part] /= text.len() as f32;
        if part < 2 {
            let first_one = match (&other, part) {
                (Some(first_one), 1) => first_one.as_ref(),
                _ => reader.as_ref(),
            };
            kept[part] = asked(first_one, held);
            holds[part] = reader.holds() + other.as_ref().map_or(0, |o| o.holds());
        }
    }
    let sorted = reader.sorted();
    Read {
        curve,
        kept,
        holds,
        work,
        seconds: start.elapsed().as_secs_f32(),
        sorted,
    }
}

/// Mean, and half the width of its 95% interval (Student's).
fn margin(values: &[f32]) -> [f32; 2] {
    let n = values.len();
    let m = mean(values);
    if n < 2 {
        return [m, f32::NAN];
    }
    let spread = values.iter().map(|v| (v - m).powi(2)).sum::<f32>() / (n - 1) as f32;
    let t = [12.71, 4.30, 3.18, 2.78, 2.57, 2.45, 2.36, 2.31][(n - 2).min(7)];
    [m, t * (spread / n as f32).sqrt()]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().unwrap_or_else(|| "target/texts".into());
    let practice = args.next().is_some_and(|a| a == "practice");
    let text = |ids: &str| -> Vec<u8> {
        let all: String = ids
            .split('+')
            .map(|id| std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
            .collect::<Vec<_>>()
            .join(" ");
        letters(&all)
    };
    // French adventure, French children, English adventure, English children.
    let books: [Vec<&str>; 4] = match practice {
        true => [vec!["4791"], vec!["12993"], vec!["2852"], vec!["1874"]],
        false => [
            vec!["800", "4548"],
            vec!["15058", "15057"],
            vec!["139", "903"],
            vec!["113", "146"],
        ],
    };
    let switches = [
        ("French adventure, then English children", 0, 3),
        ("French adventure, then French children", 0, 1),
        ("French adventure, then English adventure", 0, 2),
        ("English children, then French adventure", 3, 0),
    ];
    let rows: Vec<(&str, Kind, Way)> = vec![
        ("body", Kind::Body(READING), Way::GoesOn),
        ("body, newborn", Kind::Body(READING), Way::Newborn),
        ("body, stops", Kind::Body(READING), Way::Stops),
        ("body, told", Kind::Body(READING), Way::Told),
        ("body that sorts", Kind::Body(SORTING), Way::GoesOn),
        (
            "body that sorts, newborn",
            Kind::Body(SORTING),
            Way::Newborn,
        ),
        ("body that sorts, stops", Kind::Body(SORTING), Way::Stops),
        ("counts", Kind::Counts(5, 0.8, None), Way::GoesOn),
        ("counts, newborn", Kind::Counts(5, 0.8, None), Way::Newborn),
        (
            "counts that fade",
            Kind::Counts(5, 0.8, Some(64)),
            Way::GoesOn,
        ),
        (
            "counts that fade, newborn",
            Kind::Counts(5, 0.8, Some(64)),
            Way::Newborn,
        ),
        ("network", Kind::Network(5, 128, 0.01), Way::GoesOn),
        (
            "network, newborn",
            Kind::Network(5, 128, 0.01),
            Way::Newborn,
        ),
    ];
    let mut jobs = Vec::new();
    for (s, &(_, a, b)) in switches.iter().enumerate() {
        for first in &books[a] {
            for second in &books[b] {
                for (r, &(_, kind, way)) in rows.iter().enumerate() {
                    jobs.push((s, r, *first, *second, kind, way));
                }
            }
        }
    }
    let texts: std::collections::HashMap<&str, Vec<u8>> =
        books.iter().flatten().map(|id| (*id, text(id))).collect();
    let done = in_parallel(&jobs, |&(_, _, first, second, kind, way)| {
        read(kind, way, &texts[first], &texts[second])
    });

    let b = FIRST / BLOCK;
    let (s0, s1) = (b, b + SECOND / BLOCK);
    let p = PART / BLOCK;
    println!(
        "Bits per letter{}. First text: its last {}k letters. Second text: its first {}k, more than the same reader newborn,",
        if practice { " (practice texts)" } else { "" },
        PART / 1000,
        PART / 1000
    );
    println!(
        "its last {}k. Held part of the first text, asked without learning: at the end of the first text, then more after the second.",
        PART / 1000
    );
    println!(
        "First text again: its first 10k, more than at the end of the first text. Then numbers held, products per letter, seconds."
    );
    let mut data = Vec::new();
    for (s, (name, ..)) in switches.iter().enumerate() {
        println!("\n{name}");
        let of = |r: usize| -> Vec<&Read> {
            jobs.iter()
                .zip(&done)
                .filter(|((js, jr, ..), _)| *js == s && *jr == r)
                .map(|(_, d)| d)
                .collect()
        };
        let mut table = Vec::new();
        for (r, (row, _, way)) in rows.iter().enumerate() {
            let mine = of(r);
            let newborn = match way {
                Way::GoesOn => rows
                    .iter()
                    .position(|(n, ..)| *n == format!("{row}, newborn")),
                _ => None,
            };
            let at = |read: &Read, from: usize, to: usize| mean(&read.curve[from..to]);
            let mut columns: Vec<Vec<f32>> = vec![
                mine.iter().map(|d| at(d, s0 - p, s0)).collect(),
                mine.iter().map(|d| at(d, s0, s0 + p)).collect(),
                match newborn {
                    Some(n) => mine
                        .iter()
                        .zip(of(n))
                        .map(|(d, nb)| at(d, s0, s0 + p) - at(nb, s0, s0 + p))
                        .collect(),
                    None => vec![f32::NAN; mine.len()],
                },
                mine.iter().map(|d| at(d, s1 - p, s1)).collect(),
                mine.iter().map(|d| d.kept[0]).collect(),
                mine.iter().map(|d| d.kept[1] - d.kept[0]).collect(),
                mine.iter().map(|d| at(d, s1, s1 + 1)).collect(),
                mine.iter()
                    .map(|d| at(d, s1, s1 + 1) - at(d, s0 - p, s0))
                    .collect(),
            ];
            columns.push(mine.iter().map(|d| d.holds[1] as f32).collect());
            columns.push(mine.iter().map(|d| d.work[1]).collect());
            columns.push(mine.iter().map(|d| d.seconds).collect());
            columns.push(mine.iter().map(|d| d.sorted as f32).collect());
            print!("   {row:<26}");
            let numbers: Vec<[f32; 2]> = columns.iter().map(|c| margin(c)).collect();
            for (i, [m, e]) in numbers.iter().enumerate() {
                match i {
                    8 => print!("{:>10.0}", m),
                    9 => print!("{:>9.0}", m),
                    10 => print!("{:>6.1}", m),
                    11 => print!("{:>5.1}", m),
                    _ if m.is_nan() => print!("{:>13}", "–"),
                    _ => print!("{:>7.2} ±{:<4.2}", m, e),
                }
            }
            println!();
            let curve: Vec<f32> = (0..mine[0].curve.len())
                .map(|i| mean(&mine.iter().map(|d| d.curve[i]).collect::<Vec<_>>()))
                .collect();
            table.push(json!({ "name": row, "numbers": numbers, "curve": curve }));
        }
        data.push(json!({ "name": name, "rows": table }));
    }
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace(
        "/* data */ null",
        &serde_json::to_string(&data).expect("json"),
    );
    std::fs::write(
        if practice {
            "target/reading-practice.html"
        } else {
            "target/reading.html"
        },
        page,
    )
    .expect("page");
}
