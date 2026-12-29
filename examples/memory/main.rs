//! Can a body that reads keep the links of its memories on disk, with only a part of them in RAM, and read as fast,
//! with exactly the same results? Writes target/memory.html.
//!
//!     python3 examples/reading/texts.py
//!     cargo run --release --example memory -- [texts folder] [practice | official]
//!
//! Practice, the default, takes about 2.5 minutes; official, about 10.
//!
//! Each store reads each pair of books in a process of its own, one at a time, so that its memory and time are its
//! own.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use amibe_intelligente::storage::links::{Cached, DiskUse, Links, Mapped, Plain, Ram, Sqlite};
use amibe_intelligente::texts::reading::{
    INPUTS, LETTERS, Odds, READING, Reader, Reads, bits, letters,
};
use amibe_intelligente::texts::stored::{Head, Stored};
use rusqlite::{Connection, params};
use serde_json::{Value, json};

/// Letters of the first book, of the second, then of the first again from its start; then, after sleeping and
/// waking, more of the first book.
const FIRST: usize = 160_000;
const SECOND: usize = 160_000;
const BACK: usize = 40_000;
const AFTER: usize = 20_000;

/// Records the body may hold at most: 64 memories for each of 43 letters.
const ROOM: usize = READING.most * LETTERS;
const SIZE: usize = LETTERS * INPUTS;

const STORES: [(&str, &str); 6] = [
    (
        "today",
        "The body as it is: all in RAM, saved as text in SQLite",
    ),
    ("ram", "Links in RAM, through the store"),
    ("mapped", "Links in a file mapped in memory"),
    (
        "plain 50%",
        "Links in a plain file, read past the system's cache, half of them in RAM",
    ),
    (
        "plain 25%",
        "Links in a plain file, read past the system's cache, a quarter of them in RAM",
    ),
    (
        "sqlite 25%",
        "Links in SQLite, a quarter of them in RAM (SQLite reads through the system's cache)",
    ),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--one") {
        let value = one(&args[1], &args[2], &args[3], &args[4], Path::new(&args[5]));
        println!("{value}");
        return;
    }
    let folder = args
        .first()
        .cloned()
        .unwrap_or_else(|| "target/texts".into());
    let set = args.get(1).cloned().unwrap_or_else(|| "practice".into());
    // French adventure, then English children.
    let pairs: Vec<(&str, &str)> = match set.as_str() {
        "practice" => vec![("4791", "1874")],
        "official" => vec![
            ("5097", "770"),
            ("5097", "836"),
            ("14287", "770"),
            ("14287", "836"),
        ],
        _ => panic!("practice or official"),
    };
    let scratch = PathBuf::from("target/memory-files");
    std::fs::create_dir_all(&scratch).expect("a folder for the files");
    let me = std::env::current_exe().expect("this program");
    let mut runs: Vec<Value> = Vec::new();
    for &(first, second) in &pairs {
        for &(store, _) in &STORES {
            let out = Command::new(&me)
                .args(["--one", store, &folder, first, second])
                .arg(&scratch)
                .output()
                .expect("a run");
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let value: Value = serde_json::from_slice(&out.stdout).expect("its numbers");
            let today = runs
                .iter()
                .find(|r| r["store"] == "today" && r["first"] == first && r["second"] == second)
                .unwrap_or(&value);
            let f = |key: &str, scale: f64, digits: usize| {
                value[key]
                    .as_f64()
                    .map_or("–".to_string(), |x| format!("{:.*}", digits, x * scale))
            };
            println!(
                "{first} then {second}  {store:<10} {:>6} s {:>7} letters/s  bits {}  same as today: {}  memories {}  peak RAM {:>6} MB, with sleep {:>6}  disk reads {:>7} in {:>5} s, writes {:>7} in {:>5} s  sleep {:>6} ms  wake {:>6} ms  then {:>6} letters/s, same: {}",
                f("seconds", 1.0, 1),
                f("speed", 1.0, 0),
                f("bits", 1.0, 6),
                value["hash"] == today["hash"],
                value["memories"],
                f("peak", 1e-6, 1),
                f("peak after", 1e-6, 1),
                f("reads", 1.0, 0),
                f("reading", 1.0, 1),
                f("writes", 1.0, 0),
                f("writing", 1.0, 1),
                f("sleep", 1e3, 1),
                f("wake", 1e3, 1),
                f("after", 1.0, 0),
                if value["hash after"].is_null() {
                    "–".to_string()
                } else {
                    (value["hash after"] == today["hash after"]).to_string()
                },
            );
            runs.push(value);
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    let page = include_str!("page.html")
        .replace("/* data */ null", &json!({ "set": set, "stores": STORES.map(|(k, d)| json!({"key": k, "name": d})), "runs": runs }).to_string());
    let file = if set == "official" {
        "target/memory.html".to_string()
    } else {
        format!("target/memory-{set}.html")
    };
    std::fs::write(&file, page).expect("the page");
    println!("\nSee {file}");
}

/// What a reader does that the runner asks of it.
trait Body {
    fn expects(&mut self) -> Odds;
    fn learns(&mut self, letter: u8);
    /// Saves it, and returns how to wake it.
    fn sleep(&mut self) -> Box<dyn FnOnce() -> Box<dyn Body>>;
    fn disk(&self) -> Option<DiskUse>;
    fn memories(&self) -> usize;
}

impl Body for Reads {
    fn expects(&mut self) -> Odds {
        Reader::expects(self)
    }
    fn learns(&mut self, letter: u8) {
        Reader::learns(self, letter)
    }
    fn sleep(&mut self) -> Box<dyn FnOnce() -> Box<dyn Body>> {
        // Nearly as the project saves bodies today: as text, in a row of SQLite, with the same pragmas, but without
        // reading the row back to check it. A file left from before is removed first; it is removed again after the timing ends.
        let path = std::env::temp_dir().join(format!("memory-today-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let conn = Connection::open(&path).expect("a database");
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; CREATE TABLE kept (name TEXT PRIMARY KEY, state TEXT NOT NULL);")
            .expect("a table");
        let state = serde_json::to_string(self).expect("as text");
        conn.execute("INSERT INTO kept VALUES ('body', ?1)", params![state])
            .expect("saved");
        drop(conn);
        Box::new(move || {
            let conn = Connection::open(&path).expect("the database");
            let state: String = conn
                .query_row("SELECT state FROM kept WHERE name = 'body'", [], |row| {
                    row.get(0)
                })
                .expect("the row");
            let body: Reads = serde_json::from_str(&state).expect("the body");
            drop(conn);
            Box::new(body)
        })
    }
    fn disk(&self) -> Option<DiskUse> {
        None
    }
    fn memories(&self) -> usize {
        Reads::memories(self)
    }
}

/// A reader on a store, and how to open its store again when it wakes.
struct OnStore<L: Links> {
    body: Stored<L>,
    reopen: Option<Box<dyn FnOnce(usize) -> L>>,
    path: PathBuf,
}

impl<L: Links + 'static> Body for OnStore<L> {
    fn expects(&mut self) -> Odds {
        self.body.expects()
    }
    fn learns(&mut self, letter: u8) {
        self.body.learns(letter)
    }
    fn sleep(&mut self) -> Box<dyn FnOnce() -> Box<dyn Body>> {
        let head = serde_json::to_string(self.body.sleep()).expect("as text");
        let path = self.path.clone();
        std::fs::write(&path, head).expect("the head written");
        let reopen = self.reopen.take().expect("asleep once");
        Box::new(move || {
            let head: Head =
                serde_json::from_str(&std::fs::read_to_string(&path).expect("the head"))
                    .expect("read");
            let count = head.count();
            Box::new(OnStore {
                body: Stored::wake(head, reopen(count)),
                reopen: None,
                path,
            })
        })
    }
    fn disk(&self) -> Option<DiskUse> {
        self.body.links().disk()
    }
    fn memories(&self) -> usize {
        self.body.memories()
    }
}

fn one(store: &str, folder: &str, first: &str, second: &str, scratch: &Path) -> Value {
    let book = |id: &str| {
        letters(&std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
    };
    let (a, b) = (book(first), book(second));
    let mut text: Vec<u8> = Vec::new();
    text.extend(&a[..FIRST]);
    text.extend(&b[..SECOND]);
    text.extend(&a[..BACK]);
    let after = &a[BACK..BACK + AFTER];
    let file = |name: &str| scratch.join(format!("{name}-{}", std::process::id()));
    let mut body: Box<dyn Body> = match store {
        "today" => Box::new(Reads::new(READING)),
        "ram" => Box::new(OnStore {
            body: Stored::new(READING, Ram::new(SIZE)),
            reopen: None,
            path: file("head"),
        }),
        "mapped" => {
            let path = file("mapped");
            let links = Mapped::open(&path, SIZE, ROOM, 0).expect("the file");
            Box::new(OnStore {
                body: Stored::new(READING, links),
                reopen: Some(Box::new(move |count| {
                    Mapped::open(&path, SIZE, ROOM, count).expect("the file")
                })),
                path: file("head"),
            })
        }
        plain if plain.starts_with("plain ") => {
            let room = share(plain);
            Box::new(OnStore {
                body: Stored::new(
                    READING,
                    Cached::new(Plain::create(&file("plain")).expect("the file"), SIZE, room),
                ),
                reopen: None,
                path: file("head"),
            })
        }
        sqlite if sqlite.starts_with("sqlite ") => Box::new(OnStore {
            body: Stored::new(
                READING,
                Cached::new(
                    Sqlite::create(&file("db")).expect("the base"),
                    SIZE,
                    share(sqlite),
                ),
            ),
            reopen: None,
            path: file("head"),
        }),
        _ => panic!("no such store"),
    };
    let (mut total, mut hash) = (0.0f64, 0xcbf2_9ce4_8422_2325u64);
    let start = Instant::now();
    for &letter in &text {
        let odds = body.expects();
        total += bits(&odds, letter) as f64;
        for odd in odds {
            hash = (hash ^ odd.to_bits() as u64).wrapping_mul(0x0100_0000_01b3);
        }
        body.learns(letter);
    }
    let seconds = start.elapsed().as_secs_f64();
    let disk = body.disk();
    let memories = body.memories();
    let peak_reading = peak();
    // Only the stores that can wake from where they are kept are put to sleep: RAM through the store and the cached
    // files are left out, as their head and records were not written to be found again.
    let mut after_hash = 0xcbf2_9ce4_8422_2325u64;
    let mut after_bits = 0.0f64;
    let (sleep, wake, after_speed) = if matches!(store, "today" | "mapped") {
        let at = Instant::now();
        let waking = body.sleep();
        let sleep = at.elapsed().as_secs_f64();
        drop(body);
        let at = Instant::now();
        let mut woken = waking();
        let wake = at.elapsed().as_secs_f64();
        let at = Instant::now();
        for &letter in after {
            let odds = woken.expects();
            after_bits += bits(&odds, letter) as f64;
            for odd in odds {
                after_hash = (after_hash ^ odd.to_bits() as u64).wrapping_mul(0x0100_0000_01b3);
            }
            woken.learns(letter);
        }
        let speed = AFTER as f64 / at.elapsed().as_secs_f64();
        let _ = std::fs::remove_file(
            std::env::temp_dir().join(format!("memory-today-{}.db", std::process::id())),
        );
        (sleep, wake, speed)
    } else {
        (f64::NAN, f64::NAN, f64::NAN)
    };
    json!({
        "store": store, "first": first, "second": second,
        "letters": text.len(), "seconds": seconds, "speed": text.len() as f64 / seconds,
        "bits": total / text.len() as f64,
        "hash": format!("{hash:016x}"),
        "bits after": if sleep.is_nan() { Value::Null } else { json!(after_bits / AFTER as f64) },
        "hash after": if sleep.is_nan() { Value::Null } else { json!(format!("{after_hash:016x}")) },
        "memories": memories,
        "peak": peak_reading, "peak after": if sleep.is_nan() { Value::Null } else { json!(peak()) },
        "reads": disk.map(|d| d.reads), "writes": disk.map(|d| d.writes),
        "reading": disk.map(|d| d.reading.as_secs_f64()), "writing": disk.map(|d| d.writing.as_secs_f64()),
        "sleep": nan_null(sleep), "wake": nan_null(wake), "after": nan_null(after_speed),
    })
}

fn nan_null(x: f64) -> Value {
    if x.is_nan() { Value::Null } else { json!(x) }
}

/// Records it may keep in RAM, for a store named with a share such as "plain 25%".
fn share(store: &str) -> usize {
    let percent: usize = store
        .rsplit(' ')
        .next()
        .and_then(|p| p.strip_suffix('%'))
        .and_then(|p| p.parse().ok())
        .expect("a share");
    ROOM * percent / 100
}

/// The most RAM this process held at once, in bytes.
fn peak() -> f64 {
    // Safety: getrusage only writes into the struct given.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    // Bytes on macOS, kilobytes on Linux.
    if cfg!(target_os = "macos") {
        usage.ru_maxrss as f64
    } else {
        usage.ru_maxrss as f64 * 1024.0
    }
}
