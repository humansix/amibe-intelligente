//! Can peers that read find by their own surprise which of them should read a text, as well as a reader given how to
//! sort texts, and with few messages? Writes target/peers.html.
//!
//!     python3 examples/reading/texts.py
//!     cargo run --release --example peers -- [texts folder] [practice | rehearsal | official]
//!
//! The texts are those listed in `examples/reading/texts.py`, which downloads and cleans them.

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::texts::peers::{ASKING, Asking, Peers};
use amibe_intelligente::texts::reading::{
    Counts, Course, READING, Reader, Reading, Reads, SORTING, Sorting, Sorts, Way, course, letters,
};
use serde_json::json;

/// Letters of the first text, of the second, then of the first again.
const FIRST: usize = 160_000;
const SECOND: usize = 160_000;
const BACK: usize = 40_000;
/// Kept apart at the end of the first text, to ask what it knows of it without learning.
const HELD: usize = 20_000;
/// Letters in a point of the curves, and in the first and last part of each text that are compared.
const BLOCK: usize = 10_000;
const PART: usize = 40_000;

#[derive(Clone, Copy)]
enum Kind {
    Body(Reading),
    Counts(usize, f32, Option<u32>),
    Sorts(Sorting, &'static Kind),
    Peers(Asking, &'static Kind),
}

impl Kind {
    fn make(self) -> Box<dyn Reader + Send> {
        match self {
            Kind::Body(p) => Box::new(Reads::new(p)),
            Kind::Counts(order, discount, most) => {
                Box::new(Counts::new(order, discount, None, most))
            }
            Kind::Sorts(p, inner) => Box::new(Sorts::new(p, inner.make())),
            Kind::Peers(p, inner) => Box::new(Peers::new(p, inner.make())),
        }
    }
}

const BODY: Kind = Kind::Body(READING);
const COUNTS: Kind = Kind::Counts(5, 0.8, None);
const COPIES: Sorting = SORTING;
const EMPTY: Sorting = Sorting {
    copies: false,
    ..SORTING
};
/// Sorting that follows letter frequencies over about 500 letters instead of 1,000, and so lets them stray farther
/// from a kind: proposed in review.
const FASTER: Sorting = Sorting {
    lately: 0.002,
    apart: 0.28,
    ..SORTING
};
const FASTER_EMPTY: Sorting = Sorting {
    copies: false,
    ..FASTER
};
const ASKED: Asking = ASKING;
const ASKED_EMPTY: Asking = Asking {
    copies: false,
    ..ASKING
};
const ALL: Asking = Asking {
    everyone: true,
    ..ASKING
};
const ALL_EMPTY: Asking = Asking {
    everyone: true,
    copies: false,
    ..ASKING
};

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len() as f32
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
    let set = args.next().unwrap_or_else(|| "official".into());
    let text = |ids: &str| -> Vec<u8> {
        let all: String = ids
            .split('+')
            .map(|id| std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
            .collect::<Vec<_>>()
            .join(" ");
        letters(&all)
    };
    // French adventure, French children, English adventure, English children.
    let books: [Vec<&str>; 4] = match set.as_str() {
        "practice" => [vec!["4791"], vec!["12993"], vec!["2852"], vec!["1874"]],
        "rehearsal" => [
            vec!["799", "5126"],
            vec!["15059", "12783"],
            vec!["2097", "3289"],
            vec!["479", "778"],
        ],
        // The official books of experiment 32, read once more.
        "again" => [
            vec!["800", "4548"],
            vec!["15058", "15057"],
            vec!["139", "903"],
            vec!["113", "146"],
        ],
        "official" => [
            vec!["5097", "14287"],
            vec!["13456", "12979"],
            vec!["244", "108"],
            vec!["770", "836"],
        ],
        _ => panic!("practice, rehearsal, again or official"),
    };
    let switches = [
        ("French adventure, then English children", 0, 3),
        ("French adventure, then French children", 0, 1),
        ("French adventure, then English adventure", 0, 2),
        ("English children, then French adventure", 3, 0),
    ];
    static S_BODY: Kind = BODY;
    static S_COUNTS: Kind = COUNTS;
    let rows: Vec<(&str, Kind, Way)> = vec![
        ("body", BODY, Way::GoesOn),
        ("body, newborn", BODY, Way::Newborn),
        ("body, told", BODY, Way::Told),
        ("body that sorts", Kind::Sorts(COPIES, &S_BODY), Way::GoesOn),
        (
            "body that sorts faster",
            Kind::Sorts(FASTER, &S_BODY),
            Way::GoesOn,
        ),
        ("body peers", Kind::Peers(ASKED, &S_BODY), Way::GoesOn),
        (
            "body peers, from newborn",
            Kind::Peers(ASKED_EMPTY, &S_BODY),
            Way::GoesOn,
        ),
        (
            "body peers, all taste",
            Kind::Peers(ALL, &S_BODY),
            Way::GoesOn,
        ),
        ("counts", COUNTS, Way::GoesOn),
        ("counts, newborn", COUNTS, Way::Newborn),
        ("counts, told", COUNTS, Way::Told),
        (
            "counts that sort, from newborn",
            Kind::Sorts(EMPTY, &S_COUNTS),
            Way::GoesOn,
        ),
        (
            "counts that sort faster, from newborn",
            Kind::Sorts(FASTER_EMPTY, &S_COUNTS),
            Way::GoesOn,
        ),
        (
            "counts peers, from a copy",
            Kind::Peers(ASKED, &S_COUNTS),
            Way::GoesOn,
        ),
        (
            "counts peers, from newborn",
            Kind::Peers(ASKED_EMPTY, &S_COUNTS),
            Way::GoesOn,
        ),
        (
            "counts peers, all taste, from newborn",
            Kind::Peers(ALL_EMPTY, &S_COUNTS),
            Way::GoesOn,
        ),
    ];
    let mut jobs = Vec::new();
    for (s, &(_, a, b)) in switches.iter().enumerate() {
        for (pair, (first, second)) in books[a]
            .iter()
            .flat_map(|f| books[b].iter().map(move |s| (*f, *s)))
            .enumerate()
        {
            for (r, &(_, kind, way)) in rows.iter().enumerate() {
                jobs.push((s, r, first, second, kind, way, pair));
            }
        }
    }
    let texts: std::collections::HashMap<&str, Vec<u8>> =
        books.iter().flatten().map(|id| (*id, text(id))).collect();
    let done: Vec<Course> = in_parallel(&jobs, |&(_, _, first, second, kind, way, _)| {
        let (first, second) = (&texts[first], &texts[second]);
        // No letter of the first text is both learned and kept apart.
        assert!(first.len() >= FIRST + BACK + HELD && second.len() >= SECOND);
        let held = &first[first.len() - HELD..];
        let parts = [
            &first[..FIRST],
            &second[..SECOND],
            &first[FIRST..FIRST + BACK],
        ];
        course(&|| kind.make(), way, parts, held, BLOCK)
    });

    let b = FIRST / BLOCK;
    let (s0, s1) = (b, b + SECOND / BLOCK);
    let p = PART / BLOCK;
    println!(
        "Bits per letter ({set} texts). First text: its last {}k letters. Second text: its first {}k, more than the same reader newborn,",
        PART / 1000,
        PART / 1000
    );
    println!(
        "its last {}k. Held part of the first text, asked without learning: at the end of the first text, then more after the second.",
        PART / 1000
    );
    println!(
        "First text again: its first 10k, more than at the end of the first text. Then numbers held, products per letter in the first and second text, peers or kinds at the end, messages per letter in the second text (– if not peers), and letters into the second text, then into the first again, before another peer or kind reads (– if none). Below: each pair of books."
    );
    // The same reader, newborn or told: for counts that fade, their own; for the others, the plain one.
    let find = |row: &str, way: &str| -> Option<usize> {
        let base = row.split([' ', ',']).next().expect("a name");
        rows.iter()
            .position(|(n, ..)| *n == format!("{base}, {way}"))
    };
    let mut data = Vec::new();
    for (s, (name, ..)) in switches.iter().enumerate() {
        println!("\n{name}");
        let of = |r: usize| -> Vec<&Course> {
            jobs.iter()
                .zip(&done)
                .filter(|((js, jr, ..), _)| *js == s && *jr == r)
                .map(|(_, d)| d)
                .collect()
        };
        let mut table = Vec::new();
        let mut pairs: Vec<(String, Vec<Vec<f32>>)> = Vec::new();
        for (r, (row, _, way)) in rows.iter().enumerate() {
            let mine = of(r);
            let newborn = match way {
                Way::GoesOn => find(row, "newborn"),
                _ => None,
            };
            let at = |read: &Course, from: usize, to: usize| mean(&read.curve[from..to]);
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
            columns.push(mine.iter().map(|d| d.work[0] as f32).collect());
            columns.push(mine.iter().map(|d| d.work[1] as f32).collect());
            columns.push(mine.iter().map(|d| d.sorted as f32).collect());
            let peers = row.contains("peers");
            columns.push(
                mine.iter()
                    .map(|d| {
                        if peers {
                            d.messages[1] as f32
                        } else {
                            f32::NAN
                        }
                    })
                    .collect(),
            );
            let turn = |d: &Course, part: usize| d.turns[part].map_or(f32::NAN, |t| t as f32);
            columns.push(mine.iter().map(|d| turn(d, 1)).collect());
            columns.push(mine.iter().map(|d| turn(d, 2)).collect());
            for part in 0..3 {
                columns.push(mine.iter().map(|d| d.changes[part] as f32).collect());
            }
            for part in 1..3 {
                columns.push(mine.iter().map(|d| d.ends[part] as f32).collect());
            }
            print!("   {row:<38}");
            let numbers: Vec<[f32; 2]> = columns.iter().map(|c| margin(c)).collect();
            for (i, [m, e]) in numbers.iter().enumerate() {
                match i {
                    8 => print!("{:>10.0}", m),
                    9 | 10 => print!("{:>8.0}", m),
                    11 => print!("{:>5.1}", m),
                    12 if m.is_nan() => print!("{:>7}", "–"),
                    12 => print!("{:>7.3}", m),
                    13 | 14 if m.is_nan() => print!("{:>8}", "–"),
                    13 | 14 => print!("{:>8.0}", m),
                    15.. => {}
                    _ if m.is_nan() => print!("{:>13}", "–"),
                    _ => print!("{:>7.2} ±{:<4.2}", m, e),
                }
            }
            println!();
            let curve: Vec<f32> = (0..mine[0].curve.len())
                .map(|i| mean(&mine.iter().map(|d| d.curve[i]).collect::<Vec<_>>()))
                .collect();
            pairs.push((row.to_string(), columns.clone()));
            table
                .push(json!({ "name": row, "numbers": numbers, "pairs": columns, "curve": curve }));
        }
        println!(
            "   Each pair: start of the second text than newborn | lost on the first | first again than told | peers or kinds | letters before another reads, in the second text, then the first again | changes of reader in each part, then which one reads at the end of the second text and of the first again"
        );
        for (row, columns) in &pairs {
            let told = find(row, "told");
            let back: Vec<String> = match told {
                Some(t) => columns[6]
                    .iter()
                    .zip(&pairs[t].1[6])
                    .map(|(a, b)| format!("{:+.3}", a - b))
                    .collect(),
                None => vec!["–".into(); columns[6].len()],
            };
            let show = |c: &Vec<f32>| {
                c.iter()
                    .map(|v| {
                        if v.is_nan() {
                            "–".into()
                        } else {
                            format!("{v:+.3}")
                        }
                    })
                    .collect::<Vec<String>>()
                    .join(" ")
            };
            let turns = |c: &Vec<f32>| {
                c.iter()
                    .map(|v| {
                        if v.is_nan() {
                            "–".into()
                        } else {
                            format!("{v:.0}")
                        }
                    })
                    .collect::<Vec<String>>()
                    .join(" ")
            };
            let changes: Vec<String> = (0..columns[15].len())
                .map(|k| {
                    format!(
                        "{}/{}/{}>{},{}",
                        columns[15][k],
                        columns[16][k],
                        columns[17][k],
                        columns[18][k],
                        columns[19][k]
                    )
                })
                .collect();
            println!(
                "   {row:<38} {} | {} | {} | {} | {} | {} | {}",
                show(&columns[2]),
                show(&columns[5]),
                back.join(" "),
                columns[11]
                    .iter()
                    .map(|v| format!("{v:.0}"))
                    .collect::<Vec<_>>()
                    .join(" "),
                turns(&columns[13]),
                turns(&columns[14]),
                changes.join(" ")
            );
        }
        data.push(json!({ "name": name, "rows": table }));
    }
    std::fs::create_dir_all("target").expect("target");
    let page = include_str!("page.html").replace(
        "/* data */ null",
        &serde_json::to_string(&data).expect("json"),
    );
    std::fs::write(
        match set.as_str() {
            "official" => "target/peers.html".to_string(),
            other => format!("target/peers-{other}.html"),
        },
        page,
    )
    .expect("page");
}
