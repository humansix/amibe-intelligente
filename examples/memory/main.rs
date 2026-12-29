//! Can a body that reads keep the links of its memories on disk, with only a part of them in RAM, and read as fast,
//! with exactly the same results? Writes target/memory.html.
//!
//!     python3 examples/reading/texts.py
//!     cargo run --release --example memory -- [texts folder] [practice | official] [34 | 35]
//!
//! The stores of experiment 34 by default; with 35, those of experiment 35 (the journal), writing
//! target/memory-35.html.
//!
//! Practice, the default, takes about 2.5 minutes, official about 10; with 35, about 7 and 30.
//!
//! Each store reads each pair of books in a process of its own, one at a time, so that its memory and time are its
//! own.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use amibe_intelligente::storage::links::{
    Cached, DiskUse, Links, Logged, Mapped, Plain, Ram, Sqlite,
};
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
/// Records the journal writes together: 32 of them, 715 KB.
const BATCH: usize = 32;

/// The stores of experiment 35: the journal, against the plain file of experiment 34.
const STORES_35: [(&str, &str); 6] = [
    (
        "today",
        "The body as it is: all in RAM, saved as text in SQLite",
    ),
    ("ram", "Links in RAM, through the store"),
    (
        "plain 25%",
        "Links in a plain file, read past the system's cache, a quarter of them in RAM (experiment 34)",
    ),
    (
        "journal 25%",
        "Links in a journal read past the system's cache, written in batches, a quarter of them in RAM",
    ),
    (
        "plain 10%",
        "The plain file of experiment 34, a tenth of them in RAM",
    ),
    ("journal 10%", "The same journal, a tenth of them in RAM"),
];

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
    if args.first().map(String::as_str) == Some("--bound") {
        let _ = bound(&args[1], &args[2], &args[3]);
        return;
    }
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
    let which = args.get(2).cloned().unwrap_or_else(|| "34".into());
    let stores: Vec<(&str, &str)> = match which.as_str() {
        "34" => STORES.to_vec(),
        "35" => STORES_35.to_vec(),
        _ => panic!("34 or 35"),
    };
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
    let mut bounds: Vec<Value> = Vec::new();
    let suffix = if which == "35" { "-35" } else { "" };
    let page_file = if set == "official" {
        format!("target/memory{suffix}.html")
    } else {
        format!("target/memory{suffix}-{set}.html")
    };
    write_page(&page_file, &set, &stores, &runs, &bounds, false);
    for &(first, second) in &pairs {
        if which == "35" {
            bounds.extend(bound(&folder, first, second));
        }
        for &(store, _) in &stores {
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
                "{first} then {second}  {store:<10} {:>6} s {:>7} letters/s  bits {}  same as today: {}  memories {}  peak RAM {:>6} MB, with sleep {:>6}  disk reads {:>7} in {:>5} s, writes {:>7} in {:>5} s  segments freed {:>6} in {:>5} s, file {:>6} MB  sleep {:>6} ms  wake {:>6} ms  then {:>6} letters/s, same: {}",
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
                f("cleanings", 1.0, 0),
                f("cleaning", 1.0, 1),
                f("file", 1e-6, 1),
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
            write_page(&page_file, &set, &stores, &runs, &bounds, false);
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    write_page(&page_file, &set, &stores, &runs, &bounds, true);
    println!("\nSee {page_file}");
}

/// Writes the page; while runs are left, it reloads itself every 15 seconds.
fn write_page(
    file: &str,
    set: &str,
    stores: &[(&str, &str)],
    runs: &[Value],
    bounds: &[Value],
    done: bool,
) {
    let mut page = include_str!("page.html").replace(
        "/* data */ null",
        &json!({ "set": set, "stores": stores.iter().map(|(k, d)| json!({"key": k, "name": d})).collect::<Vec<_>>(), "runs": runs, "bounds": bounds }).to_string(),
    );
    if !done {
        page = page.replacen(
            "<head>",
            "<head><meta http-equiv=\"refresh\" content=\"15\">",
            1,
        );
    }
    std::fs::write(file, page).expect("the page");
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
        journal if journal.starts_with("journal ") => Box::new(OnStore {
            body: Stored::new(
                READING,
                Logged::create(&file("journal"), SIZE, share(journal), BATCH).expect("the journal"),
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
        "cleanings": disk.map(|d| d.cleanings), "cleaning": disk.map(|d| d.cleaning.as_secs_f64()),
        "file": store.starts_with("journal ").then(|| std::fs::metadata(file("journal")).map(|m| m.len()).ok()).flatten(),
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

/// Records asked for, in order.
struct Traced {
    ram: Ram,
    asked: Vec<u32>,
}

impl Links for Traced {
    fn size(&self) -> usize {
        self.ram.size()
    }
    fn add(&mut self, from: Option<usize>) -> usize {
        if let Some(from) = from {
            self.asked.push(from as u32);
        }
        let id = self.ram.add(from);
        self.asked.push(id as u32);
        id
    }
    fn get(&mut self, id: usize) -> &[f32] {
        self.asked.push(id as u32);
        self.ram.get(id)
    }
    fn get_mut(&mut self, id: usize) -> &mut [f32] {
        self.asked.push(id as u32);
        self.ram.get_mut(id)
    }
    fn flush(&mut self) {}
}

/// The rank of a record asked for at a step: the cache pushes out the lowest.
type Rank<'a> = dyn Fn(usize, u32, &mut std::collections::HashMap<u32, usize>) -> usize + 'a;

/// Records read from disk per letter, from the records the body asks for, by five caches of the same room:
/// - one that pushes out the record used longest ago, as the stores of experiments 34 and 35;
/// - one that keeps the records asked for most often since the start, never forgotten;
/// - one that keeps in RAM all the records of the letters asked for most often over the whole course, given in
///   advance, up to three quarters of the room, the others used longest ago out ("keep the frequent letters");
/// - one that keeps the records of a letter side by side and reads and pushes them out together;
/// - one that knows the future and pushes out the record that will be asked for last: no cache of that room
///   that reads one record at a time can read fewer.
fn bound(folder: &str, first: &str, second: &str) -> Vec<Value> {
    let mut out = Vec::new();
    use std::collections::{BTreeSet, HashMap};
    let book = |id: &str| {
        letters(&std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
    };
    let (a, b) = (book(first), book(second));
    let mut text: Vec<u8> = Vec::new();
    text.extend(&a[..FIRST]);
    text.extend(&b[..SECOND]);
    text.extend(&a[..BACK]);
    let mut body = Stored::new(
        READING,
        Traced {
            ram: Ram::new(SIZE),
            asked: Vec::new(),
        },
    );
    for &letter in &text {
        body.expects();
        body.learns(letter);
    }
    let letter_of = body.sleep().letters();
    let asked: Vec<u32> = body.links().asked.clone();
    let made = body.memories();
    let mut next = vec![usize::MAX; asked.len()];
    let mut seen: HashMap<u32, usize> = HashMap::new();
    for k in (0..asked.len()).rev() {
        next[k] = seen.insert(asked[k], k).unwrap_or(usize::MAX);
    }
    // A cache keyed by `rank`: on a miss, it pushes out the record with the lowest rank.
    let misses = |room: usize, rank: &Rank| {
        let mut held: HashMap<u32, usize> = HashMap::new();
        let mut order: BTreeSet<(usize, u32)> = BTreeSet::new();
        let mut state: HashMap<u32, usize> = HashMap::new();
        let mut missed = 0usize;
        for (k, &id) in asked.iter().enumerate() {
            match held.get(&id) {
                Some(&old) => {
                    order.remove(&(old, id));
                }
                None => {
                    missed += 1;
                    if held.len() >= room {
                        let lowest = order.pop_first().expect("one");
                        held.remove(&lowest.1);
                    }
                }
            }
            let new = rank(k, id, &mut state);
            held.insert(id, new);
            order.insert((new, id));
        }
        missed
    };
    for percent in [25, 10] {
        let room = ROOM * percent / 100;
        let lru = misses(room, &|k, _, _| k);
        let frequent = misses(room, &|_, id, count| {
            let c = count.entry(id).or_insert(0);
            *c += 1;
            *c
        });
        let best = misses(room, &|k, _, _| usize::MAX - next[k]);
        // Frequent letters kept: the letters asked for most often over the whole course, given in advance, keep all
        // their records in RAM, up to three quarters of the room; the others share the rest, used longest ago out.
        let mut asks = vec![0usize; LETTERS];
        let mut final_size = vec![0usize; LETTERS];
        for &id in &asked {
            asks[letter_of[id as usize]] += 1;
        }
        for &letter in &letter_of {
            final_size[letter] += 1;
        }
        let mut by_asks: Vec<usize> = (0..LETTERS).collect();
        by_asks.sort_by_key(|&letter| std::cmp::Reverse(asks[letter]));
        let (mut kept, mut kept_records) = (vec![false; LETTERS], 0usize);
        for letter in by_asks {
            if kept_records + final_size[letter] <= room * 3 / 4 {
                kept[letter] = true;
                kept_records += final_size[letter];
            }
        }
        let pinned = misses(room, &|k, id, _| {
            if kept[letter_of[id as usize]] {
                usize::MAX
            } else {
                k
            }
        });
        // Side by side: a miss reads all the records of the letter, and the letters used longest ago are pushed out.
        // A record made is not read: it is made in RAM, in its letter.
        let mut size = vec![0usize; LETTERS];
        let mut held: HashMap<usize, usize> = HashMap::new();
        let mut order: BTreeSet<(usize, usize)> = BTreeSet::new();
        let (mut in_ram, mut grouped, mut groups, mut known) = (0usize, 0usize, 0usize, 0usize);
        for (k, &id) in asked.iter().enumerate() {
            let letter = letter_of[id as usize];
            let new = id as usize == known;
            if new {
                known += 1;
                size[letter] += 1;
            }
            match held.get(&letter) {
                Some(&old) => {
                    order.remove(&(old, letter));
                    in_ram += usize::from(new);
                }
                None => {
                    grouped += size[letter] - usize::from(new);
                    groups += 1;
                    in_ram += size[letter];
                }
            }
            while in_ram > room {
                let Some((_, oldest)) = order.pop_first() else {
                    break;
                };
                held.remove(&oldest);
                in_ram -= size[oldest];
            }
            held.insert(letter, k);
            order.insert((k, letter));
        }
        let per = |n: usize| n.saturating_sub(made) as f64 / text.len() as f64;
        let letters = text.len() as f64;
        println!(
            "{first} then {second}, room {percent}%: records read per letter, used longest ago {:.3}, most asked never forgotten {:.3}, frequent letters kept {:.3} ({} records), side by side {:.3} ({:.3} letters read, {:.2} MB per letter), knowing the future {:.3}",
            per(lru),
            per(frequent),
            per(pinned),
            kept_records,
            grouped as f64 / letters,
            groups as f64 / letters,
            (grouped * SIZE * 4) as f64 / letters / 1e6,
            per(best)
        );
        out.push(json!({
            "first": first, "second": second, "percent": percent,
            "used longest ago": per(lru), "most asked": per(frequent), "frequent letters": per(pinned),
            "frequent letters records": kept_records, "side by side": grouped as f64 / letters,
            "side by side letters": groups as f64 / letters, "knowing the future": per(best),
        }));
    }
    out
}
