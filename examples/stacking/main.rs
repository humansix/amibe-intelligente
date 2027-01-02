//! Experiment 45: does a stage of words over SPIN's peers, in texts with spaces as in the chat, foresee letters
//! better, and make what SPIN says closer to words?
//!
//!     cargo run --release --example stacking -- [texts folder] [practice | rehearsal | official] [45 | 46 | 47]
//!
//! Each course is two books, as in the chat: a French one then an English one, or the other way round, 150,000
//! letters each. SPIN's peers read them as in the chat. In each peer, or over all of them, a second stage cuts what
//! they read into chunks and counts what follows each, after the chunk before, as in experiment 38: cut after the
//! signs after which the surprise is usually higher (learned as it reads), or after the space, or after spaces and
//! signs (told), or at random; or counts slide over the last letters, with no chunks. Then SPIN speaks: it draws
//! letters from a copy at warmth 1, and what it says is compared with the words of the two books. `USUAL`,
//! `CHANCE`, `SLIDING`, `BORN`, `LONGEST`, `DISCOUNT` and `ONLY` change the settings or the rows (practice),
//! `THREADS` how many runs go at once (12).
//!
//! Experiment 46 (`46` as fourth argument) counts, in each peer, what follows after the two or three words before,
//! within phrases that end where the word before usually helps least to foresee the next word (learned), after a
//! full stop (told), or at random; and what SPIN says is also compared with the runs of three words of the books.
//! `FURTHER`, `TRUSTED`, `DEEPER`, `PHRASES` and `PHRASE_CHANCE` change these settings (practice).
//!
//! Experiment 47 (`47`) looks for where sentences end: phrases end after the words whose last sign alone usually tells
//! most of the next word (learned by last sign), or by word as in experiment 46, after a full stop (told), or at
//! random; with or without the start of a phrase known as a context. `SIGNS` changes its setting. Writes `target/stacking.html` (or `target/stacking-practice.html`...).

use std::collections::HashSet;
use std::ops::Range;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ludri::texts::peers::{ASKING, Asking, Peers};
use ludri::texts::reading::{
    ALPHABET, LETTERS, Odds, READING, Reader, Reads, bits, floored, letters,
};
use ludri::texts::words::{Chunking, Phrasing, STACKING, TELLS, USUALLY, Wording, Words, scored};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

/// Letters read of each book, as the chat reads, and the first ones of each, not scored.
const MOST: usize = 150_000;
const WARM: usize = 75_000;
/// Letters SPIN says after each course.
const SAYS: usize = 3_000;
/// The space and the signs: a word is a run of the other letters, the apostrophe kept inside.
const SPACE: u8 = 39;
const FULL_STOP: u8 = 40;
const APOSTROPHE: u8 = 42;

fn env<T: std::str::FromStr>(name: &str, or: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

/// SPIN's peers as the chat makes them: asking all, learning twice the letters that surprised them by 5 bits; each
/// born with this reader, and born new or as a copy of the reading peer.
fn peers(reader: Box<dyn Reader + Send>, new: bool) -> Peers {
    Peers::new(
        Asking {
            relearns: 5.0,
            copies: !new,
            ..ASKING
        },
        reader,
    )
}

/// What sits over the letters of a peer.
#[derive(Clone, Debug)]
enum Stage {
    /// Nothing: the peer reads letters alone.
    Letters,
    /// Words cut after the signs after which surprise is usually higher by this many bits.
    Usual(f32),
    /// The same, not knowing the word before.
    Within(f32),
    /// Words cut after the space, told; or after spaces and signs.
    Told(bool),
    /// Words cut at random, with this chance before each letter.
    Random(f64),
    /// Counts of the last letters, up to this many, with no words.
    Sliding(usize),
}

/// How the words of a peer gather into phrases (experiment 46).
#[derive(Clone, Debug)]
enum Phrases {
    Whole,
    /// A phrase ends after the words after which the word before usually helps least, by this many bits.
    Usual(f32),
    /// After the words that hold a full stop.
    Told,
    /// After a word, with this chance.
    Random(f64),
    /// After the words whose last sign alone usually tells most of the next word (experiment 47).
    Signs(f32),
}

#[derive(Clone, Debug)]
struct Row {
    stage: Stage,
    /// A stage in each peer; otherwise one over all of them.
    each: bool,
    /// Peers are born new; otherwise as copies of the reading peer, their stage included.
    new: bool,
    /// Words before the one before also counted, up to this many more, within a phrase (experiment 46).
    further: usize,
    phrases: Phrases,
    /// What is taken from each count after these further words, if not the usual discount.
    deeper: Option<f32>,
    /// A word that begins a phrase is also counted after the start of a phrase (experiment 47).
    starts: bool,
    /// What follows the last sign of the word before is counted and used to foresee (experiment 47).
    signed: bool,
}

impl Row {
    fn name(&self) -> String {
        let stage = match self.stage {
            Stage::Letters => "letters alone".to_string(),
            Stage::Usual(_) => "words".to_string(),
            Stage::Within(_) => "words".to_string(),
            Stage::Told(false) => "words told after the space".to_string(),
            Stage::Told(true) => "words told after spaces and signs".to_string(),
            Stage::Random(_) => "words at random".to_string(),
            Stage::Sliding(most) => format!("counts of {most} letters"),
        };
        let place = match (&self.stage, self.each) {
            (Stage::Letters, _) => "",
            (_, true) => " in each peer",
            (_, false) => " over all peers",
        };
        let before = match self.stage {
            Stage::Within(_) => ", not the word before",
            _ => "",
        };
        let born = if self.new {
            ", born new"
        } else {
            ", born as copies"
        };
        let further = match self.further {
            0 => String::new(),
            n => format!(", {} words before", n + 1),
        };
        let deeper = match self.deeper {
            Some(d) => format!(", discounted {d}"),
            None => String::new(),
        };
        let phrases = match self.phrases {
            Phrases::Whole => "",
            Phrases::Usual(_) => ", phrases learned",
            Phrases::Told => ", phrases told",
            Phrases::Random(_) => ", phrases at random",
            Phrases::Signs(_) => ", phrases learned by last sign",
        };
        let starts = if self.starts {
            ", phrase starts known"
        } else {
            ""
        };
        let signed = if self.signed {
            ", what follows each last sign counted"
        } else {
            ""
        };
        format!("{stage}{place}{before}{further}{deeper}{phrases}{starts}{signed}{born}")
    }

    fn phrasing(&self) -> Phrasing {
        match self.phrases {
            Phrases::Whole => Phrasing::Whole,
            Phrases::Usual(rise) => Phrasing::Usual(rise),
            Phrases::Told => Phrasing::After(vec![FULL_STOP]),
            Phrases::Random(chance) => Phrasing::Random(chance, 1),
            Phrases::Signs(rise) => Phrasing::Signs(rise),
        }
    }

    fn chunking(&self) -> Option<(Chunking, bool)> {
        match self.stage {
            Stage::Letters => None,
            Stage::Usual(rise) => Some((Chunking::Usual(rise), true)),
            Stage::Within(rise) => Some((Chunking::Usual(rise), false)),
            Stage::Told(false) => Some((Chunking::After(vec![SPACE]), true)),
            Stage::Told(true) => Some((Chunking::After(vec![SPACE, 40, 41, APOSTROPHE]), true)),
            Stage::Random(chance) => Some((Chunking::Random(chance, 1), true)),
            Stage::Sliding(most) => Some((Chunking::Sliding(most), true)),
        }
    }
}

fn is_letter(l: u8) -> bool {
    l < SPACE
}

/// Before which letters words begin: a letter after a space or a sign.
fn starts(text: &[u8]) -> Vec<bool> {
    (0..text.len())
        .map(|i| i > 0 && is_letter(text[i]) && !is_letter(text[i - 1]))
        .collect()
}

/// Words: runs of letters, the apostrophe kept inside.
fn words(text: &[u8]) -> Vec<Vec<u8>> {
    text.split(|&l| !is_letter(l) && l != APOSTROPHE)
        .filter(|w| w.iter().any(|&l| is_letter(l)))
        .map(|w| w.to_vec())
        .collect()
}

fn spelled(letters: &[u8]) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    letters.iter().map(|&l| alphabet[l as usize]).collect()
}

/// A letter drawn from the odds, as the chat draws at its usual warmth.
fn draw(odds: &Odds, rng: &mut StdRng) -> u8 {
    let odds = floored(odds);
    let mut left = rng.random::<f64>() * odds.iter().map(|&p| f64::from(p)).sum::<f64>();
    for (n, &p) in odds.iter().enumerate() {
        left -= f64::from(p);
        if left <= 0.0 {
            return n as u8;
        }
    }
    LETTERS as u8 - 1
}

/// Reads the course, each letter scored before it is learned; returns the mean bits of the scored letters of each
/// book.
fn read(reader: &mut dyn Reader, text: &[u8], scored: &[Range<usize>]) -> Vec<f64> {
    let mut sums = vec![0.0; scored.len()];
    for (i, &l) in text.iter().enumerate() {
        let odds = reader.expects();
        let b = f64::from(bits(&odds, l));
        for (sum, range) in sums.iter_mut().zip(scored) {
            if range.contains(&i) {
                *sum += b;
            }
        }
        reader.learns(l);
    }
    sums.iter()
        .zip(scored)
        .map(|(s, r)| s / r.len() as f64)
        .collect()
}

/// The words of a course: of each book, and the pairs that follow each other.
#[derive(Clone)]
struct Known {
    first: HashSet<Vec<u8>>,
    last: HashSet<Vec<u8>>,
    pairs: HashSet<(Vec<u8>, Vec<u8>)>,
    triples: HashSet<Vec<Vec<u8>>>,
}

impl Known {
    fn of(text: &[u8]) -> Known {
        let (a, b) = text.split_at(MOST);
        let all = words(text);
        Known {
            first: words(a).into_iter().collect(),
            last: words(b).into_iter().collect(),
            pairs: all
                .windows(2)
                .map(|p| (p[0].clone(), p[1].clone()))
                .collect(),
            triples: all.windows(3).map(|t| t.to_vec()).collect(),
        }
    }
}

/// What it says, drawn from a copy that learns nothing, and how close to the words of the books.
fn says(reader: &dyn Reader, seed: u64, known: &Known) -> Value {
    let mut copy = reader.copy();
    let mut rng = StdRng::seed_from_u64(seed);
    let mut said = Vec::with_capacity(SAYS);
    for _ in 0..SAYS {
        let odds = copy.expects();
        let l = draw(&odds, &mut rng);
        copy.reads(l);
        said.push(l);
    }
    let mut w = words(&said);
    // The first may finish a word of the book, the last is cut.
    if w.len() > 2 {
        w.remove(0);
        w.pop();
    }
    let real = w
        .iter()
        .filter(|w| known.first.contains(*w) || known.last.contains(*w))
        .count();
    let seen = w
        .windows(2)
        .filter(|p| known.pairs.contains(&(p[0].clone(), p[1].clone())))
        .count();
    // Of the words of only one book, those of the book read last.
    let one: Vec<bool> = w
        .iter()
        .filter(|w| known.first.contains(*w) != known.last.contains(*w))
        .map(|w| known.last.contains(w))
        .collect();
    json!({
        "words": w.len(), "real": real as f64 / w.len().max(1) as f64,
        "pairs": seen as f64 / w.len().saturating_sub(1).max(1) as f64,
        "last": one.iter().filter(|&&l| l).count() as f64 / one.len().max(1) as f64,
        "triples": w.windows(3).filter(|t| known.triples.contains(*t)).count() as f64
            / w.len().saturating_sub(2).max(1) as f64,
        "sample": spelled(&said[..400]),
    })
}

/// Where chunks began, against where words begin, in the scored letters of each book.
fn cuts(begins: &[usize], told: &[bool]) -> Value {
    let mut cuts = vec![false; told.len()];
    for &c in begins.iter().filter(|&&c| c < told.len()) {
        cuts[c] = true;
    }
    let f = [
        scored(&cuts[..MOST], &told[..MOST], WARM),
        scored(&cuts, told, MOST + WARM),
    ];
    json!({
        "f1": (f[0][2] + f[1][2]) / 2.0, "precision": (f[0][0] + f[1][0]) / 2.0,
        "recall": (f[0][1] + f[1][1]) / 2.0,
        "chunks": begins.len() as f64 / told.len() as f64,
    })
}

fn run(row: &Row, p: Wording, text: &[u8], known: &Known, seed: u64) -> Value {
    let scored_ranges = [WARM..MOST, MOST + WARM..2 * MOST];
    let told = starts(text);
    let began = std::time::Instant::now();
    let letters = || Box::new(Reads::new(READING));
    let (bits, said, cut, after, holds, count) = match row.chunking() {
        None => {
            let mut r = peers(letters(), row.new);
            let b = read(&mut r, text, &scored_ranges);
            let said = says(&r, seed, known);
            (b, said, Value::Null, Value::Null, r.holds(), r.peers().0)
        }
        Some((chunking, before)) => {
            let p = Wording {
                before,
                further: row.further,
                deeper: row.deeper.unwrap_or(p.deeper),
                ..p
            };
            if row.each {
                let stage = Words::new(p, Reads::new(READING), chunking).phrased(row.phrasing());
                let stage = if row.starts { stage.starting() } else { stage };
                let stage = if row.signed { stage.signing() } else { stage };
                let mut r = peers(Box::new(stage), row.new);
                let b = read(&mut r, text, &scored_ranges);
                // The signs after which the reading peer cuts, and the words after which it ends a phrase.
                let after = json!(spelled(&r.reader().cuts_after()));
                let ends = r.reader().ends_phrases();
                let cells = r.reader().words();
                let mut said = says(&r, seed, known);
                said["cells with a full stop"] = json!(
                    cells.iter().filter(|(w, _)| w.contains(&FULL_STOP)).count() as f64
                        / cells.len().max(1) as f64
                );
                said["phrase ends"] = json!(ends.len());
                said["by sign"] = json!(matches!(row.phrases, Phrases::Signs(_)));
                said["with a full stop"] =
                    json!(ends.iter().filter(|w| w.contains(&FULL_STOP)).count());
                // All the last signs of phrase ends; the eight words met most for phrase ends by word.
                let shown = if matches!(row.phrases, Phrases::Signs(_)) {
                    ends.len()
                } else {
                    8
                };
                said["most"] = json!(
                    ends.iter()
                        .take(shown)
                        .map(|w| spelled(w))
                        .collect::<Vec<_>>()
                );
                // Phrases that ended after a word whose last sign is a full stop, against all phrase ends and all
                // such words, as the reading peer learned.
                let counts = r.reader().phrase_counts();
                if let Some(&(stops, after_stops)) = counts.get(FULL_STOP as usize) {
                    let ends: u64 = counts.iter().map(|c| c.1).sum();
                    let precision = after_stops as f64 / ends.max(1) as f64;
                    let recall = after_stops as f64 / stops.max(1) as f64;
                    said["precision"] = json!(precision);
                    said["recall"] = json!(recall);
                    said["f1"] = json!(
                        2.0 * precision * recall / (precision + recall).max(f64::MIN_POSITIVE)
                    );
                }
                (b, said, Value::Null, after, r.holds(), r.peers().0)
            } else {
                let mut r = Words::new(p, peers(letters(), row.new), chunking).logged();
                let b = read(&mut r, text, &scored_ranges);
                let after = json!(spelled(&r.usual()));
                let c = cuts(r.begins().unwrap_or(&[]), &told);
                let said = says(&r, seed, known);
                (b, said, c, after, r.holds(), r.letters().peers().0)
            }
        }
    };
    json!({
        "row": row.name(), "bits": bits, "said": said, "cuts": cut, "after": after, "holds": holds,
        "peers": count, "learned": matches!(row.stage, Stage::Usual(_) | Stage::Within(_)),
        "secs": began.elapsed().as_secs(),
    })
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len().max(1) as f64
}

fn sd(x: &[f64]) -> f64 {
    let m = mean(x);
    (x.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (x.len().max(2) - 1) as f64).sqrt()
}

/// Mean bits per letter of a run, over its two books; or what it said, by this measure.
fn field(r: &Value, f: &str) -> f64 {
    match f {
        "bits" => mean(
            &r["bits"]
                .as_array()
                .expect("bits")
                .iter()
                .map(|b| b.as_f64().unwrap_or(0.0))
                .collect::<Vec<_>>(),
        ),
        _ => r["said"][f].as_f64().unwrap_or(0.0),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().unwrap_or_else(|| "target/texts".into());
    let set = args.next().unwrap_or_else(|| "official".into());
    let experiment: u32 = args.next().map_or(45, |e| e.parse().expect("45, 46 or 47"));
    assert!((45..=47).contains(&experiment), "45, 46 or 47");
    // French books, then English books.
    let (french, english): (Vec<&str>, Vec<&str>) = match (set.as_str(), experiment) {
        ("practice", _) => (vec!["4791", "12993"], vec!["2852", "1874"]),
        // The predictions are written from these.
        ("rehearsal", 45) => (
            vec!["799", "5126", "15059", "12783"],
            vec!["2097", "3289", "479", "778"],
        ),
        // The official books of experiment 32, never read by a stage of words before experiment 45; then the
        // rehearsal books of experiment 46.
        ("official", 45) | ("rehearsal", 46) | ("rehearsal", 47) => (
            vec!["800", "4548", "15058", "15057"],
            vec!["139", "903", "113", "146"],
        ),
        // The official books of experiment 33, read by no stage of words with spaces.
        ("official", 46) => (
            vec!["5097", "14287", "13456", "12979"],
            vec!["244", "108", "770", "836"],
        ),
        // The rehearsal books of experiment 45, read by stages of words in its practice, by none with phrases.
        ("official", 47) => (
            vec!["799", "5126", "15059", "12783"],
            vec!["2097", "3289", "479", "778"],
        ),
        _ => panic!("practice, rehearsal or official"),
    };
    let book = |id: &str| -> Vec<u8> {
        let text = std::fs::read_to_string(format!("{folder}/{id}.txt"))
            .unwrap_or_else(|_| panic!("run python3 examples/reading/texts.py {id}"));
        let l = letters(&text);
        assert!(l.len() >= MOST, "{id} is too short");
        l[..MOST].to_vec()
    };
    let mut courses = Vec::new();
    for f in &french {
        for e in &english {
            courses.push((format!("{f} then {e}"), [book(f), book(e)].concat()));
            courses.push((format!("{e} then {f}"), [book(e), book(f)].concat()));
        }
    }
    let p = Wording {
        born: env("BORN", STACKING.born),
        longest: env("LONGEST", STACKING.longest),
        discount: env("DISCOUNT", STACKING.discount),
        before: true,
        further: 0,
        deeper: env("DEEPER", STACKING.deeper),
    };
    let usual = env("USUAL", USUALLY);
    let (chance, sliding) = (env("CHANCE", 0.18), env("SLIDING", 5));
    let row = |stage: Stage, each: bool, new: bool| Row {
        stage,
        each,
        new,
        further: 0,
        phrases: Phrases::Whole,
        deeper: None,
        starts: false,
        signed: false,
    };
    let (phrase_rise, phrase_chance, most) = (
        env("PHRASES", 1.0),
        env("PHRASE_CHANCE", 0.08),
        env("FURTHER", 2),
    );
    let trusted = env("TRUSTED", 0.9);
    let words = |further: usize, phrases: Phrases| Row {
        further,
        phrases,
        ..row(Stage::Usual(usual), true, true)
    };
    let rows: Vec<Row> = if experiment == 45 {
        vec![
            row(Stage::Letters, false, false),
            row(Stage::Usual(usual), true, true),
            row(Stage::Within(usual), true, true),
            row(Stage::Told(false), true, true),
            row(Stage::Told(true), true, true),
            row(Stage::Random(chance), true, true),
            row(Stage::Sliding(sliding), true, true),
            row(Stage::Usual(usual), false, false),
            row(Stage::Usual(usual), true, false),
            row(Stage::Letters, false, true),
        ]
    } else if experiment == 47 {
        let signs = env("SIGNS", TELLS);
        let starting = |phrases: Phrases| Row {
            starts: true,
            ..words(most, phrases)
        };
        vec![
            words(most, Phrases::Whole),
            starting(Phrases::Signs(signs)),
            words(most, Phrases::Signs(signs)),
            starting(Phrases::Told),
            words(most, Phrases::Told),
            starting(Phrases::Usual(phrase_rise)),
            starting(Phrases::Random(phrase_chance)),
            Row {
                signed: true,
                ..words(most, Phrases::Whole)
            },
        ]
    } else {
        vec![
            row(Stage::Letters, false, false),
            words(0, Phrases::Whole),
            words(1, Phrases::Whole),
            words(most, Phrases::Whole),
            Row {
                deeper: Some(trusted),
                ..words(most, Phrases::Whole)
            },
            words(most, Phrases::Usual(phrase_rise)),
            words(most, Phrases::Told),
            words(most, Phrases::Random(phrase_chance)),
        ]
    };
    let only: String = env("ONLY", String::new());
    let rows: Vec<Row> = rows
        .into_iter()
        .enumerate()
        .filter(|(k, r)| {
            only.is_empty() || *k == 0 || (experiment == 46 && *k == 1) || r.name().contains(&only)
        })
        .map(|(_, r)| r)
        .collect();
    if experiment == 45 {
        println!(
            "experiment 45: {} courses of 2 books, {MOST} letters each, the last {} of each scored; words cut where \
             surprise is usually more than {usual} bits higher; born {}, longest {}, discount {}; chance {chance}, \
             counts of {sliding}",
            courses.len(),
            MOST - WARM,
            p.born,
            p.longest,
            p.discount
        );
    } else if experiment == 47 {
        println!(
            "experiment 47: {} courses of 2 books, {MOST} letters each, the last {} of each scored; words cut where \
             surprise is usually more than {usual} bits higher; born {}, longest {}, discount {}; up to {} words before, \
             deeper {}; phrases end after the last signs that alone usually spare the next word more than {} bits more \
             than all last signs, or after the words after which the word before spares it {phrase_rise} bits less, or \
             at random with a chance of {phrase_chance}",
            courses.len(),
            MOST - WARM,
            p.born,
            p.longest,
            p.discount,
            most + 1,
            p.deeper,
            env("SIGNS", TELLS)
        );
    } else {
        println!(
            "experiment 46: {} courses of 2 books, {MOST} letters each, the last {} of each scored; words cut where \
             surprise is usually more than {usual} bits higher; born {}, longest {}, discount {}; up to {} words before; \
             phrases end where the word before usually spares the next word more than {phrase_rise} bits less, or at \
             random with a chance of {phrase_chance}; a row discounted {trusted}; deeper {}",
            courses.len(),
            MOST - WARM,
            p.born,
            p.longest,
            p.discount,
            most + 1,
            p.deeper
        );
    }
    let started = std::time::Instant::now();
    let knowns: Vec<Known> = courses.iter().map(|(_, text)| Known::of(text)).collect();
    // A few runs at a time: every run of the 32 courses at once held 41.6 GB on a 48 GB machine, which then stopped.
    let jobs: Vec<(usize, usize)> = (0..courses.len())
        .flat_map(|c| (0..rows.len()).map(move |r| (c, r)))
        .collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<Value>>> = Mutex::new(vec![None; jobs.len()]);
    thread::scope(|scope| {
        for _ in 0..env("THREADS", 12).max(1) {
            scope.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(c, r)) = jobs.get(k) else { break };
                    let value = run(&rows[r], p, &courses[c].1, &knowns[c], c as u64 + 1);
                    done.lock().expect("results")[k] = Some(value);
                }
            });
        }
    });
    let mut done = done.into_inner().expect("results").into_iter();
    let results: Vec<Vec<Value>> = (0..courses.len())
        .map(|_| {
            (0..rows.len())
                .map(|_| done.next().flatten().expect("a run"))
                .collect()
        })
        .collect();
    for ((name, _), rs) in courses.iter().zip(&results) {
        for r in rs {
            let b = r["bits"].as_array().expect("bits");
            let s = &r["said"];
            let cut = if r["cuts"].is_null() {
                String::new()
            } else {
                format!(
                    "; cuts F1 {:.3}, {:.3} chunks per letter",
                    r["cuts"]["f1"].as_f64().unwrap_or(0.0),
                    r["cuts"]["chunks"].as_f64().unwrap_or(0.0)
                )
            };
            let after = match r["after"].as_str() {
                Some(a) if r["learned"] == json!(true) => format!("; cuts after {a:?}"),
                _ => String::new(),
            };
            let triples = if experiment >= 46 {
                let ends = match s["phrase ends"].as_u64() {
                    Some(n) if n > 0 && s["by sign"] == json!(true) => format!(
                        "; ends phrases after words whose last sign is one of {n} ({})",
                        s["most"]
                            .as_array()
                            .map(|m| m
                                .iter()
                                .filter_map(|w| w.as_str())
                                .collect::<Vec<_>>()
                                .join("|"))
                            .unwrap_or_default()
                    ),
                    Some(n) if n > 0 => format!(
                        "; ends phrases after {n} words, {} with a full stop ({}); {:.3} of its words hold one",
                        s["with a full stop"],
                        s["most"]
                            .as_array()
                            .map(|m| m
                                .iter()
                                .filter_map(|w| w.as_str())
                                .collect::<Vec<_>>()
                                .join("|"))
                            .unwrap_or_default(),
                        s["cells with a full stop"].as_f64().unwrap_or(0.0)
                    ),
                    _ => String::new(),
                };
                let found = match s["f1"].as_f64() {
                    Some(f1) if experiment == 47 => format!(
                        "; phrase ends after a full stop: precision {:.3}, recall {:.3}, F1 {f1:.3}",
                        s["precision"].as_f64().unwrap_or(0.0),
                        s["recall"].as_f64().unwrap_or(0.0)
                    ),
                    _ => String::new(),
                };
                format!(
                    ", triples {:.3}{ends}{found}",
                    s["triples"].as_f64().unwrap_or(0.0)
                )
            } else {
                String::new()
            };
            println!(
                "{name}, {}: bits {:.4} and {:.4}; said {} words, real {:.3}, pairs {:.3}, last book {:.3}{triples}{cut}\
                 {after}; {} peers; holds {}; {} s",
                r["row"].as_str().unwrap_or(""),
                b[0].as_f64().unwrap_or(0.0),
                b[1].as_f64().unwrap_or(0.0),
                s["words"],
                s["real"].as_f64().unwrap_or(0.0),
                s["pairs"].as_f64().unwrap_or(0.0),
                s["last"].as_f64().unwrap_or(0.0),
                r["peers"],
                r["holds"],
                r["secs"]
            );
        }
    }
    // Over the courses, against letters alone (experiment 45) or words as in experiment 45 (46).
    let base = match experiment {
        46 => rows
            .iter()
            .position(|r| r.name() == "words in each peer, born new")
            .unwrap_or(0),
        _ => 0,
    };
    let measures: &[&str] = if experiment >= 46 {
        &["bits", "real", "pairs", "triples"]
    } else {
        &["bits", "real", "pairs"]
    };
    let mut summary = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let of = |f: &str| -> Vec<f64> { results.iter().map(|rs| field(&rs[k], f)).collect() };
        let mut line = format!(
            "{}: bits {:.4}, real words {:.3}, pairs {:.3}, last book {:.3}",
            row.name(),
            mean(&of("bits")),
            mean(&of("real")),
            mean(&of("pairs")),
            mean(&of("last"))
        );
        if experiment >= 46 {
            line += &format!(", triples {:.3}", mean(&of("triples")));
        }
        if experiment == 47 && results.iter().any(|rs| rs[k]["said"]["f1"].is_number()) {
            line += &format!(
                "\n  phrase ends after a full stop: precision {:.3}, recall {:.3}, F1 {:.3}",
                mean(&of("precision")),
                mean(&of("recall")),
                mean(&of("f1"))
            );
        }
        if k != base && base < rows.len() {
            for &f in measures {
                let d: Vec<f64> = results
                    .iter()
                    .map(|rs| field(&rs[k], f) - field(&rs[base], f))
                    .collect();
                let better = d
                    .iter()
                    .filter(|&&x| if f == "bits" { x < 0.0 } else { x > 0.0 })
                    .count();
                line += &format!(
                    "\n  {f} against \"{}\": {:+.4}, sd {:.4}, better in {better} of {}",
                    rows[base].name(),
                    mean(&d),
                    sd(&d),
                    d.len()
                );
            }
        }
        let cut: Vec<&Value> = results
            .iter()
            .map(|rs| &rs[k]["cuts"])
            .filter(|c| !c.is_null())
            .collect();
        if !cut.is_empty() {
            let f1: Vec<f64> = cut
                .iter()
                .map(|c| c["f1"].as_f64().unwrap_or(0.0))
                .collect();
            let chunks: Vec<f64> = cut
                .iter()
                .map(|c| c["chunks"].as_f64().unwrap_or(0.0))
                .collect();
            line += &format!(
                "\n  cuts F1 {:.3} (from {:.3} to {:.3}), {:.3} chunks per letter",
                mean(&f1),
                f1.iter().cloned().fold(f64::MAX, f64::min),
                f1.iter().cloned().fold(0.0, f64::max),
                mean(&chunks)
            );
        }
        if matches!(row.stage, Stage::Usual(_) | Stage::Within(_)) {
            let after: Vec<&str> = results
                .iter()
                .map(|rs| rs[k]["after"].as_str().unwrap_or(""))
                .collect();
            let space = after.iter().filter(|&&a| a == " ").count();
            line += &format!(
                "\n  cuts after the space alone in {space} of {} courses (the reading peer's stage, or the one over all)",
                after.len()
            );
        }
        let holds: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["holds"].as_f64().unwrap_or(0.0))
            .collect();
        let secs: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["secs"].as_f64().unwrap_or(0.0))
            .collect();
        let count: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["peers"].as_f64().unwrap_or(0.0))
            .collect();
        line += &format!(
            "\n  {:.2} peers at the end, numbers held {:.0}, {:.1} s a course",
            mean(&count),
            mean(&holds),
            mean(&secs)
        );
        println!("{line}");
        summary.push(json!({
            "row": row.name(), "bits": mean(&of("bits")), "real": mean(&of("real")), "pairs": mean(&of("pairs")),
            "triples": mean(&of("triples")), "sample": results[0][k]["said"]["sample"],
        }));
    }
    println!("{} s", started.elapsed().as_secs());
    let path = match (set.as_str(), experiment) {
        ("official", 45) => "target/stacking.html".to_string(),
        (_, 45) => format!("target/stacking-{set}.html"),
        ("official", n) => format!("target/stacking-{n}.html"),
        (_, n) => format!("target/stacking-{n}-{set}.html"),
    };
    let rows_html: String = summary
        .iter()
        .map(|s| {
            let three = if experiment >= 46 {
                format!("<td>{:.1} %</td>", 100.0 * s["triples"].as_f64().unwrap_or(0.0))
            } else {
                String::new()
            };
            format!(
                "<tr><td>{}</td><td>{:.3}</td><td>{:.1} %</td><td>{:.1} %</td>{three}<td class=s>{}</td></tr>",
                s["row"].as_str().unwrap_or(""),
                s["bits"].as_f64().unwrap_or(0.0),
                100.0 * s["real"].as_f64().unwrap_or(0.0),
                100.0 * s["pairs"].as_f64().unwrap_or(0.0),
                s["sample"].as_str().unwrap_or("")
            )
        })
        .collect();
    let html = format!(
        "<!doctype html><meta charset=utf-8><title>Experiment {experiment}: words in SPIN</title><style>body{{background:\
         #050607;color:#d8dcd2;font:12.5px ui-monospace,Menlo,monospace;margin:32px}}h1{{font-size:14px;color:\
         #d4ff3f}}table{{border-collapse:collapse}}td,th{{border-bottom:1px solid #1c2020;padding:8px 10px;\
         text-align:left;vertical-align:top}}.s{{max-width:560px;color:#9aa096}}</style><h1>Experiment {experiment} \
         ({set}): words in SPIN's peers</h1><p>{} courses of 2 books; bits per letter on the scored letters; words said \
         that are words of the two books; pairs (and runs of three) of words said that follow each other in them. \
         Samples: what SPIN said after the course {}.</p><table><tr><th>Row</th><th>Bits</th><th>Real words</th>\
         <th>Pairs seen</th>{}<th>What it said</th></tr>{rows_html}</table>",
        courses.len(),
        courses[0].0,
        if experiment >= 46 {
            "<th>Three seen</th>"
        } else {
            ""
        }
    );
    std::fs::write(&path, html).expect("the page");
    println!("{path}");
}
