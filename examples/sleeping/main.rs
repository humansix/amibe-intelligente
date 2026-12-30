//! Can peers that read sleep in files, holding nothing in RAM while they do not read, and read exactly as peers in
//! RAM? Writes target/sleeping.html (or target/sleeping-practice.html), updated as runs end.
//!
//!     python3 examples/reading/texts.py
//!     cargo run --release --example sleeping -- [texts folder] [practice | official]
//!
//! The texts are those listed in `examples/reading/texts.py`, which downloads and cleans them. About 6 minutes for
//! the official books, 4 for practice. Files go to target/sleeping-files and are removed as each run ends.
//!
//! One course alone, as the runs above start it:
//!
//!     cargo run --release --example sleeping -- --one [ram | files | awake] [copy | newborn] folder first second
//!
//! Many sleeping peers, made from one body that read a book, then each woken in turn:
//!
//!     cargo run --release --example sleeping -- --many folder book peers

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use amibe_intelligente::lab::in_parallel;
use amibe_intelligente::storage::links::{Links, Mapped};
use amibe_intelligente::texts::peers::{ASKING, Asking, Peers};
use amibe_intelligente::texts::reading::{
    Course, INPUTS, LETTERS, READING, Reader, Reads, Way, bits, course, letters,
};
use amibe_intelligente::texts::sleeping::{SLEEPING, SLEEPS, Sleeps, WAKES, WAKING};
use serde_json::{Value, json};

/// As in experiment 33: letters of the first text, of the second, then of the first again; kept apart at the end of
/// the first; letters in a point of the curves.
const FIRST: usize = 160_000;
const SECOND: usize = 160_000;
const BACK: usize = 40_000;
const HELD: usize = 20_000;
const BLOCK: usize = 10_000;
/// Letters each sleeping peer is woken to taste, in `--many`.
const TASTE: usize = 500;
/// Runs alone at a time, for RAM and time.
const AT_ONCE: usize = 6;
/// Peers on bodies in RAM, on bodies that sleep in files, and on bodies in files that never sleep: the control.
const STORES: [&str; 3] = ["ram", "files", "awake"];

const FROM_NEWBORN: Asking = Asking {
    copies: false,
    ..ASKING
};

fn files_folder() -> PathBuf {
    PathBuf::from("target/sleeping-files")
}

fn reader(store: &str, row: &str, folder: &Path) -> Box<dyn Reader + Send> {
    let p = match row {
        "copy" => ASKING,
        "newborn" => FROM_NEWBORN,
        _ => panic!("copy or newborn"),
    };
    let inner: Box<dyn Reader + Send> = match store {
        "ram" => Box::new(Reads::new(READING)),
        "files" => Box::new(Sleeps::new(READING, folder).expect("a folder for files")),
        "awake" => Box::new(
            Sleeps::new(READING, folder)
                .expect("a folder for files")
                .never_sleeping(),
        ),
        _ => panic!("ram, files or awake"),
    };
    Box::new(Peers::new(p, inner))
}

fn text(folder: &str, id: &str) -> Vec<u8> {
    letters(&std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
}

fn run(store: &str, row: &str, first: &[u8], second: &[u8], folder: &Path) -> Course {
    assert!(first.len() >= FIRST + BACK + HELD && second.len() >= SECOND);
    let held = &first[first.len() - HELD..];
    let parts = [
        &first[..FIRST],
        &second[..SECOND],
        &first[FIRST..FIRST + BACK],
    ];
    course(
        &|| reader(store, row, folder),
        Way::GoesOn,
        parts,
        held,
        BLOCK,
    )
}

/// Bytes the program holds now: all its resident pages, and its footprint, which leaves out the pages of mapped files,
/// written or not.
fn memory() -> (u64, u64) {
    let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
    // Safety: the call only writes into the struct given, of the flavour asked.
    let done = unsafe {
        libc::proc_pid_rusage(
            std::process::id() as i32,
            libc::RUSAGE_INFO_V4,
            (&mut info as *mut libc::rusage_info_v4).cast(),
        )
    };
    assert_eq!(done, 0, "memory read");
    (info.ri_resident_size, info.ri_phys_footprint)
}

/// The most memory held while `work` runs, read every 5 ms.
fn watched<R>(work: impl FnOnce() -> R) -> (R, [u64; 2]) {
    let most = Arc::new(Mutex::new([0u64; 2]));
    let done = Arc::new(AtomicBool::new(false));
    let watcher = {
        let (most, done) = (most.clone(), done.clone());
        std::thread::spawn(move || {
            while !done.load(Ordering::Relaxed) {
                let (resident, footprint) = memory();
                let mut most = most.lock().expect("most");
                most[0] = most[0].max(resident);
                most[1] = most[1].max(footprint);
                drop(most);
                std::thread::sleep(Duration::from_millis(5));
            }
        })
    };
    let result = work();
    let (resident, footprint) = memory();
    done.store(true, Ordering::Relaxed);
    watcher.join().expect("watcher");
    let mut most = *most.lock().expect("most");
    most[0] = most[0].max(resident);
    most[1] = most[1].max(footprint);
    (result, most)
}

fn naps() -> Value {
    json!({
        "wakes": WAKES.load(Ordering::Relaxed),
        "waking": WAKING.load(Ordering::Relaxed) as f64 / 1e9,
        "sleeps": SLEEPS.load(Ordering::Relaxed),
        "sleeping": SLEEPING.load(Ordering::Relaxed) as f64 / 1e9,
    })
}

fn one(store: &str, row: &str, folder: &str, first: &str, second: &str) {
    let (first, second) = (text(folder, first), text(folder, second));
    let files = files_folder().join(format!("one-{}", std::process::id()));
    std::fs::create_dir_all(&files).expect("folder");
    let start = Instant::now();
    let (done, most) = watched(|| run(store, row, &first, &second, &files));
    let seconds = start.elapsed().as_secs_f64();
    let left = std::fs::read_dir(&files).expect("folder").count();
    std::fs::remove_dir_all(&files).ok();
    let out = json!({
        "seconds": seconds,
        "resident": most[0],
        "footprint": most[1],
        "course": format!("{done:?}"),
        "peers": done.sorted,
        "naps": naps(),
        "left": left,
    });
    println!("{out}");
}

/// Free bytes on the disk that holds this folder.
fn free(folder: &Path) -> u64 {
    let path = std::ffi::CString::new(folder.to_str().expect("a path")).expect("a path");
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // Safety: the call only writes into the struct given.
    assert_eq!(unsafe { libc::statvfs(path.as_ptr(), &mut stat) }, 0);
    stat.f_bavail as u64 * stat.f_frsize as u64
}

fn many(folder: &str, book: &str, count: usize) {
    let book = text(folder, book);
    let files = files_folder().join(format!("many-{}", std::process::id()));
    std::fs::create_dir_all(&files).expect("folder");
    let mut body = Sleeps::new(READING, &files).expect("a folder");
    for &letter in &book[..FIRST] {
        body.expects();
        body.learns(letter);
    }
    body.sleep();
    let tasted = &book[FIRST..FIRST + TASTE];
    let at_start = memory();
    let disk = free(&files);
    let made = Instant::now();
    let mut steps = Vec::new();
    let mut peers: Vec<Box<dyn Reader + Send>> = Vec::with_capacity(count);
    for n in 1..=count {
        peers.push(body.copy());
        if [1, 10, 100, 1_000, 10_000].contains(&n) || n == count {
            let (resident, footprint) = memory();
            steps.push(json!({ "peers": n, "resident": resident, "footprint": footprint }));
        }
    }
    let making = made.elapsed().as_secs_f64();
    let disk_made = disk as i64 - free(&files) as i64;
    // Each peer in turn wakes, tastes the next letters of the book, and sleeps again: twice. The first time, a copy's
    // pages are read from the disk, as the system's cache holds them only for the body's own file; the second time,
    // they may still be in that cache.
    let mut rounds = Vec::new();
    let mut sums = Vec::new();
    for _ in 0..2 {
        let before = (
            WAKING.load(Ordering::Relaxed),
            SLEEPING.load(Ordering::Relaxed),
        );
        let start = Instant::now();
        let (round, most) = watched(|| {
            let mut sums = Vec::with_capacity(count);
            for peer in &mut peers {
                let mut sum = 0.0;
                for &letter in tasted {
                    sum += bits(&peer.expects(), letter);
                    peer.reads(letter);
                }
                peer.sleeps();
                sums.push(sum / TASTE as f32);
            }
            sums
        });
        rounds.push(json!({
            "seconds": start.elapsed().as_secs_f64(),
            "waking": (WAKING.load(Ordering::Relaxed) - before.0) as f64 / 1e9,
            "sleeping": (SLEEPING.load(Ordering::Relaxed) - before.1) as f64 / 1e9,
            "most": most,
        }));
        sums.push(round);
    }
    let disk_tasted = disk as i64 - free(&files) as i64;
    let at_end = memory();
    // The body itself, woken, tastes the same letters twice: each copy must say the same, each time.
    let mut alike = true;
    for round in &sums {
        let mut sum = 0.0;
        for &letter in tasted {
            sum += bits(&body.expects(), letter);
            body.reads(letter);
        }
        body.sleep();
        let sum = (sum / TASTE as f32).to_bits();
        alike &= round.iter().all(|s| s.to_bits() == sum);
    }
    let records = body.holds() / ((LETTERS + 1) * INPUTS);
    drop(peers);
    drop(body);
    let left = std::fs::read_dir(&files).expect("folder").count();
    std::fs::remove_dir_all(&files).ok();
    let out = json!({
        "count": count,
        "records": records,
        "start": [at_start.0, at_start.1],
        "steps": steps,
        "making": making,
        "disk_made": disk_made,
        "disk_tasted": disk_tasted,
        "rounds": rounds,
        "end": [at_end.0, at_end.1],
        "alike": alike,
        "left": left,
    });
    println!("{out}");
}

/// A known amount of RAM and of mapped file, to check that the readings above see them.
fn control() {
    let files = files_folder().join(format!("control-{}", std::process::id()));
    std::fs::create_dir_all(&files).expect("folder");
    let size = LETTERS * INPUTS;
    let records = 2_000;
    let base = memory();
    let ram = std::hint::black_box(vec![1.0f32; records * size]);
    let with_ram = memory();
    drop(ram);
    let after_ram = memory();
    let mut map = Mapped::open(&files.join("control"), size, records, 0).expect("a file");
    for _ in 0..records {
        let id = map.add(None);
        map.get_mut(id).fill(1.0);
    }
    let written = memory();
    map.flush();
    let flushed = memory();
    drop(map);
    let unmapped = memory();
    let mut map = Mapped::open(&files.join("control"), size, records, records).expect("a file");
    let mut sum = 0.0;
    for id in 0..records {
        sum += map.get(id).iter().sum::<f32>();
    }
    std::hint::black_box(sum);
    let read = memory();
    drop(map);
    let closed = memory();
    std::fs::remove_dir_all(&files).ok();
    let both = |m: (u64, u64)| [m.0, m.1];
    println!(
        "{}",
        json!({
            "bytes": records * size * 4,
            "base": both(base),
            "ram": both(with_ram),
            "after_ram": both(after_ram),
            "written": both(written),
            "flushed": both(flushed),
            "unmapped": both(unmapped),
            "read": both(read),
            "closed": both(closed),
        })
    );
}

/// Runs this program again, alone, with these arguments, and reads its last line.
fn child(args: &[&str]) -> Value {
    let me = std::env::current_exe().expect("this program");
    let out = Command::new(me).args(args).output().expect("a run");
    assert!(
        out.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).expect("text");
    serde_json::from_str(text.lines().last().expect("a line")).expect("json")
}

fn write_page(name: &str, data: &Value, done: bool) {
    let mut page = include_str!("page.html").replace(
        "/* data */ null",
        &serde_json::to_string(data).expect("json"),
    );
    if !done {
        page = page.replace(
            "<head>",
            "<head><meta http-equiv=\"refresh\" content=\"15\">",
        );
    }
    std::fs::write(name, page).expect("page");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.first() {
        Some(&"--one") => return one(a[1], a[2], a[3], a[4], a[5]),
        Some(&"--many") => return many(a[1], a[2], a[3].parse().expect("a number")),
        Some(&"--control") => return control(),
        _ => {}
    }
    let folder = a.first().copied().unwrap_or("target/texts");
    let set = a.get(1).copied().unwrap_or("official");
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
    let mut pairs = Vec::new();
    for (s, &(_, a, b)) in switches.iter().enumerate() {
        for (first, second) in books[a]
            .iter()
            .flat_map(|f| books[b].iter().map(move |s| (*f, *s)))
        {
            pairs.push((s, first, second));
        }
    }
    let page = match set {
        "official" => "target/sleeping.html".to_string(),
        other => format!("target/sleeping-{other}.html"),
    };
    std::fs::create_dir_all(files_folder()).expect("target");
    let names: Vec<&str> = switches.iter().map(|s| s.0).collect();
    let data = Arc::new(Mutex::new(json!({
        "set": set, "switches": names, "same": null, "runs": [], "control": null, "many": null,
    })));
    let save = |done: bool| write_page(&page, &data.lock().expect("data"), done);
    save(false);

    // First, the control: known RAM and a known file, seen by the readings.
    let control = child(&["--control"]);
    println!("Control: {control}");
    data.lock().expect("data")["control"] = control;
    save(false);

    // Every course, in RAM and in files, side by side: the same numbers, bit for bit?
    let started = Instant::now();
    let mut jobs = Vec::new();
    for &(s, first, second) in &pairs {
        for row in ["copy", "newborn"] {
            for store in STORES {
                jobs.push((s, first, second, row, store));
            }
        }
    }
    let texts: std::collections::HashMap<&str, Vec<u8>> = books
        .iter()
        .flatten()
        .map(|id| (*id, text(folder, id)))
        .collect();
    let done: Vec<(String, f32, usize)> = in_parallel(&jobs, |&(_, first, second, row, store)| {
        let files = files_folder().join(format!("same-{first}-{second}-{row}-{store}"));
        std::fs::create_dir_all(&files).expect("folder");
        let course = run(store, row, &texts[first], &texts[second], &files);
        let left = std::fs::read_dir(&files).expect("folder").count();
        std::fs::remove_dir_all(&files).ok();
        (format!("{course:?}"), course.kept[1] - course.kept[0], left)
    });
    let mut same = Vec::new();
    for (k, job) in jobs.iter().enumerate().step_by(STORES.len()) {
        let (s, first, second, row, _) = *job;
        let equal = (1..STORES.len()).all(|i| done[k].0 == done[k + i].0);
        let left: usize = (0..STORES.len()).map(|i| done[k + i].2).sum();
        // Bits of the part of book 1 kept apart lost while reading book 2, as in experiment 33.
        let lost = done[k].1;
        println!(
            "{} {first}/{second} {row}: {}, lost {lost:+.3}, files left {left}",
            names[s],
            if equal { "same" } else { "DIFFERENT" }
        );
        same.push(json!({ "switch": s, "first": first, "second": second, "row": row, "same": equal, "lost": lost, "left": left }));
    }
    println!("Same numbers: {:.0} s", started.elapsed().as_secs_f64());
    data.lock().expect("data")["same"] = json!(same);
    save(false);

    // Then each course alone in a program of its own, a few at a time, for RAM and time; RAM and files of a pair
    // side by side, so that they share the same load.
    let queue = Mutex::new(jobs.clone().into_iter().enumerate().collect::<Vec<_>>());
    let folder_s = folder.to_string();
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                loop {
                    let next = {
                        let mut queue = queue.lock().expect("queue");
                        if queue.is_empty() {
                            break;
                        }
                        queue.remove(0)
                    };
                    let (k, (s, first, second, row, store)) = next;
                    let out = child(&["--one", store, row, &folder_s, first, second]);
                    let equal = out["course"].as_str() == Some(done[k].0.as_str());
                    println!(
                        "{} {first}/{second} {row} {store}: {:.2} s, resident {:.0} MB, footprint {:.0} MB, wakes {}, sleeps {}, as above {}, files left {}",
                        names[s],
                        out["seconds"].as_f64().unwrap_or(0.0),
                        out["resident"].as_f64().unwrap_or(0.0) / 1e6,
                        out["footprint"].as_f64().unwrap_or(0.0) / 1e6,
                        out["naps"]["wakes"],
                        out["naps"]["sleeps"],
                        equal,
                        out["left"]
                    );
                    std::io::stdout().flush().ok();
                    let mut d = data.lock().expect("data");
                    d["runs"].as_array_mut().expect("runs").push(json!({
                        "switch": s, "first": first, "second": second, "row": row, "store": store,
                        "seconds": out["seconds"], "resident": out["resident"], "footprint": out["footprint"],
                        "naps": out["naps"], "peers": out["peers"], "as_above": equal, "left": out["left"],
                    }));
                    drop(d);
                    save(false);
                }
            });
        }
    });

    // Last, many sleeping peers made from one body.
    let book = books[0][0];
    // 1,000, then 100, which the system's cache can still hold the second time.
    let many: Vec<Value> = ["1000", "100"]
        .iter()
        .map(|count| {
            let many = child(&["--many", folder, book, count]);
            println!("Many: {many}");
            many
        })
        .collect();
    data.lock().expect("data")["many"] = json!(many);
    save(true);
    println!("Written to {page}");
}
