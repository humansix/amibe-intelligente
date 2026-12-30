//! Do peers that read still find which of them should read when their messages take time to arrive, while the
//! reading peer goes on reading? Writes target/distant.html (or target/distant-practice.html).
//!
//!     python3 examples/reading/texts.py
//!     cargo run --release --example distant -- [texts folder] [practice | official]
//!
//! The texts are those listed in `examples/reading/texts.py`, which downloads and cleans them.

use std::collections::HashMap;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Instant;

use amibe_intelligente::base::link::read_note;
use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::texts::peers::{ASKING, Asking, Peers};
use amibe_intelligente::texts::reading::{
    Counts, Course, READING, Reader, Reads, SORTING, Sorting, Sorts, Way, course, letters,
};
use amibe_intelligente::texts::wire::{Message, TRYING, Tcp};
use serde_json::{Value, json};

/// As in experiment 33.
const FIRST: usize = 160_000;
const SECOND: usize = 160_000;
const BACK: usize = 40_000;
const HELD: usize = 20_000;
const BLOCK: usize = 10_000;
const PART: usize = 40_000;
/// Letters read while a message travels.
const DELAYS: [u64; 5] = [0, 30, 300, 3_000, 10_000];

#[derive(Clone, Copy)]
enum Kind {
    Body,
    Counts,
    Sorts(Sorting, bool),
    Peers(Asking, bool, bool),
}

impl Kind {
    fn make(self) -> Box<dyn Reader + Send> {
        let inner = |body: bool| -> Box<dyn Reader + Send> {
            if body {
                Box::new(Reads::new(READING))
            } else {
                Box::new(Counts::new(5, 0.8, None, None))
            }
        };
        match self {
            Kind::Body => inner(true),
            Kind::Counts => inner(false),
            Kind::Sorts(p, body) => Box::new(Sorts::new(p, inner(body))),
            Kind::Peers(p, body, false) => Box::new(Peers::new(p, inner(body))),
            Kind::Peers(p, body, true) => Box::new(Peers::on(
                p,
                inner(body),
                Box::new(Tcp::new().expect("a connection on this machine")),
            )),
        }
    }
}

struct Row {
    name: String,
    kind: Kind,
    way: Way,
    /// The rows it is compared with: its reader newborn and told.
    base: &'static str,
    delay: Option<u64>,
    tcp: bool,
}

fn rows() -> Vec<Row> {
    let row = |name: &str, kind, way, base, delay, tcp| Row {
        name: name.to_string(),
        kind,
        way,
        base,
        delay,
        tcp,
    };
    let mut rows = vec![
        row(
            "body, newborn",
            Kind::Body,
            Way::Newborn,
            "body",
            None,
            false,
        ),
        row("body, told", Kind::Body, Way::Told, "body", None, false),
        row(
            "counts, newborn",
            Kind::Counts,
            Way::Newborn,
            "counts",
            None,
            false,
        ),
        row(
            "counts, told",
            Kind::Counts,
            Way::Told,
            "counts",
            None,
            false,
        ),
        row(
            "body that sorts",
            Kind::Sorts(SORTING, true),
            Way::GoesOn,
            "body",
            None,
            false,
        ),
        row(
            "counts that sort, from newborn",
            Kind::Sorts(
                Sorting {
                    copies: false,
                    ..SORTING
                },
                false,
            ),
            Way::GoesOn,
            "counts",
            None,
            false,
        ),
    ];
    for delay in DELAYS {
        let body = Asking { delay, ..ASKING };
        let counts = Asking {
            delay,
            copies: false,
            ..ASKING
        };
        let all = Asking {
            delay,
            everyone: true,
            ..ASKING
        };
        rows.push(row(
            &format!("body peers, delay {delay}"),
            Kind::Peers(body, true, false),
            Way::GoesOn,
            "body",
            Some(delay),
            false,
        ));
        rows.push(row(
            &format!("counts peers, from newborn, delay {delay}"),
            Kind::Peers(counts, false, false),
            Way::GoesOn,
            "counts",
            Some(delay),
            false,
        ));
        rows.push(row(
            &format!("body peers, all taste, delay {delay}"),
            Kind::Peers(all, true, false),
            Way::GoesOn,
            "body",
            Some(delay),
            false,
        ));
        let pausing = |a: Asking| Asking { pauses: true, ..a };
        let recent = |a: Asking| Asking { recent: true, ..a };
        let mut variants = vec![
            ("body peers, recent", recent(body), true),
            ("counts peers, from newborn, recent", recent(counts), false),
        ];
        if delay > 0 {
            variants.push(("body peers, pausing", pausing(body), true));
            variants.push((
                "counts peers, from newborn, pausing",
                pausing(counts),
                false,
            ));
        }
        for (name, asked, is_body) in variants {
            rows.push(row(
                &format!("{name}, delay {delay}"),
                Kind::Peers(asked, is_body, false),
                Way::GoesOn,
                if is_body { "body" } else { "counts" },
                Some(delay),
                false,
            ));
        }
        if delay > 0 {
            rows.push(row(
                &format!("body peers, delay {delay}, TCP"),
                Kind::Peers(body, true, true),
                Way::GoesOn,
                "body",
                Some(delay),
                true,
            ));
            rows.push(row(
                &format!("counts peers, from newborn, delay {delay}, TCP"),
                Kind::Peers(counts, false, true),
                Way::GoesOn,
                "counts",
                Some(delay),
                true,
            ));
        }
    }
    rows
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len() as f32
}

/// Microseconds for a note to go to another program's end of a connection on this machine and back, the median of
/// many.
fn round_trip() -> f64 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let mut out =
        TcpStream::connect(listener.local_addr().expect("an address")).expect("a connection");
    out.set_nodelay(true).expect("no delay");
    let (inbound, _) = listener.accept().expect("a connection");
    inbound.set_nodelay(true).expect("no delay");
    let mut echo = inbound.try_clone().expect("a stream");
    std::thread::spawn(move || {
        let mut from = BufReader::new(inbound);
        while let Ok((tag, numbers)) = read_note(&mut from) {
            let (_, message) = Message::read(tag, &numbers).expect("a note as sent");
            if echo.write_all(&message.bytes(numbers[0])).is_err() {
                break;
            }
        }
    });
    let mut back = BufReader::new(out.try_clone().expect("a stream"));
    let message = Message::Letter {
        to: TRYING,
        letter: 3,
        learns: true,
    };
    let mut times: Vec<f64> = (0..20_000)
        .map(|i| {
            let start = Instant::now();
            out.write_all(&message.bytes(i)).expect("sent");
            read_note(&mut back).expect("back");
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let folder = a.first().map_or("target/texts", String::as_str);
    let set = a.get(1).map_or("official", String::as_str);
    // French adventure, French children, English adventure, English children.
    let books: [Vec<&str>; 4] = match set {
        "practice" => [vec!["4791"], vec!["12993"], vec!["2852"], vec!["1874"]],
        // The official books of experiment 33.
        "official" => [
            vec!["5097", "14287"],
            vec!["13456", "12979"],
            vec!["244", "108"],
            vec!["770", "836"],
        ],
        _ => panic!("practice or official"),
    };
    let switches = [
        ("French adventure, then English children", 0, 3),
        ("French adventure, then French children", 0, 1),
        ("French adventure, then English adventure", 0, 2),
        ("English children, then French adventure", 3, 0),
    ];
    let text = |id: &str| {
        letters(&std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
    };
    let texts: HashMap<&str, Vec<u8>> = books.iter().flatten().map(|id| (*id, text(id))).collect();
    let rows = rows();
    let mut jobs = Vec::new();
    for (s, &(_, a, b)) in switches.iter().enumerate() {
        for first in &books[a] {
            for second in &books[b] {
                for r in 0..rows.len() {
                    jobs.push((s, *first, *second, r));
                }
            }
        }
    }
    let started = Instant::now();
    let run = |first: &[u8], second: &[u8], kind: Kind, way: Way| -> Course {
        assert!(first.len() >= FIRST + BACK + HELD && second.len() >= SECOND);
        let held = &first[first.len() - HELD..];
        let parts = [
            &first[..FIRST],
            &second[..SECOND],
            &first[FIRST..FIRST + BACK],
        ];
        course(&|| kind.make(), way, parts, held, BLOCK)
    };
    let done: Vec<Course> = in_parallel(&jobs, |&(_, first, second, r)| {
        run(&texts[first], &texts[second], rows[r].kind, rows[r].way)
    });
    let seconds = started.elapsed().as_secs_f64();
    // How fast body peers read, alone: to turn letters into time.
    let (first, second) = (books[0][0], books[3][0]);
    let start = Instant::now();
    run(
        &texts[first],
        &texts[second],
        Kind::Peers(ASKING, true, false),
        Way::GoesOn,
    );
    let read_letters = (FIRST + SECOND + BACK + 2 * HELD) as f64;
    let per_second = read_letters / start.elapsed().as_secs_f64();
    let trip = round_trip();
    println!(
        "{} courses in {seconds:.0} s. Body peers alone read {per_second:.0} letters per second; a note's round trip on this machine takes {trip:.1} µs.",
        jobs.len()
    );

    let b = FIRST / BLOCK;
    let (s0, s1) = (b, b + SECOND / BLOCK);
    let p = PART / BLOCK;
    let at = |c: &Course, from: usize, to: usize| mean(&c.curve[from..to]);
    let find = |name: String| rows.iter().position(|r| r.name == name);
    let mut data = Vec::new();
    for (s, (name, ..)) in switches.iter().enumerate() {
        println!("\n{name}");
        println!(
            "   {:<50} {:>7} {:>7} {:>7} {:>7} {:>6} {:>13} {:>6} {:>7} {:>7} {:>7}  same as queue",
            "",
            "lost",
            "forgot",
            "start",
            "back",
            "book1",
            "turns",
            "peers",
            "msg/l",
            "notes/l",
            "bytes/l"
        );
        let of = |r: usize| -> Vec<&Course> {
            jobs.iter()
                .zip(&done)
                .filter(|((js, _, _, jr), _)| *js == s && *jr == r)
                .map(|(_, c)| c)
                .collect()
        };
        let mut table = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            let mine = of(r);
            let newborn = of(find(format!("{}, newborn", row.base)).expect("newborn"));
            let told = of(find(format!("{}, told", row.base)).expect("told"));
            let pairs: Vec<Value> = mine
                .iter()
                .enumerate()
                .map(|(k, c)| {
                    json!({
                        "lost": c.kept[1] - c.kept[0],
                        // What the first peer, alone, lost: what it forgot, not how long peers took to find it.
                        "forgot": match c.first {
                            [Some(a), Some(b)] => Some(b - a),
                            _ => None,
                        },
                        "first turn": c.turns[0],
                        "start": at(c, s0, s0 + p) - at(newborn[k], s0, s0 + p),
                        "back": at(c, s1, s1 + 1) - at(told[k], s1, s1 + 1),
                        "turns": [c.turns[1], c.turns[2]],
                        "changes": c.changes,
                        "ends": c.ends,
                        "peers": c.sorted,
                        "messages": c.messages[1],
                        "notes": c.traffic[1][0] as f64 / SECOND as f64,
                        "bytes": c.traffic[1][1] as f64 / SECOND as f64,
                        "moved": c.traffic.iter().map(|t| t[2]).sum::<u64>(),
                    })
                })
                .collect();
            // Through TCP, the same numbers as through the queue, bit for bit?
            let same = row.tcp.then(|| {
                let queue = of(find(row.name.replace(", TCP", "")).expect("the queue"));
                mine.iter()
                    .zip(&queue)
                    .all(|(a, b)| format!("{a:?}") == format!("{b:?}"))
            });
            let avg = |key: &str| {
                mean(
                    &pairs
                        .iter()
                        .map(|x| x[key].as_f64().unwrap_or(f64::NAN) as f32)
                        .collect::<Vec<_>>(),
                )
            };
            let turns = |k: usize| {
                pairs
                    .iter()
                    .map(|x| x["turns"][k].as_u64().map_or("–".into(), |t| t.to_string()))
                    .collect::<Vec<String>>()
                    .join(",")
            };
            println!(
                "   {:<50} {:>+7.3} {:>+7.3} {:>+7.3} {:>+7.3} {:>6} {:>13} {:>6.1} {:>7.3} {:>7.3} {:>7.1}  {}",
                row.name,
                avg("lost"),
                avg("forgot"),
                avg("start"),
                avg("back"),
                pairs.iter().filter(|x| !x["first turn"].is_null()).count(),
                format!("{}|{}", turns(0), turns(1)),
                avg("peers"),
                avg("messages"),
                avg("notes"),
                avg("bytes"),
                same.map_or("", |s| if s { "yes" } else { "NO" })
            );
            table.push(json!({
                "name": row.name, "delay": row.delay, "tcp": row.tcp, "same": same, "pairs": pairs,
            }));
        }
        data.push(json!({ "name": name, "rows": table }));
    }
    let page = include_str!("page.html").replace(
        "/* data */ null",
        &serde_json::to_string(&json!({
            "set": set, "switches": data, "per_second": per_second, "trip": trip, "seconds": seconds,
        }))
        .expect("json"),
    );
    let name = match set {
        "official" => "target/distant.html".to_string(),
        other => format!("target/distant-{other}.html"),
    };
    std::fs::write(&name, page).expect("page");
    println!("\nWritten to {name}");
}
