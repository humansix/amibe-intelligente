//! Experiment 50: does a sense of words by their neighbours, made of counts, help SPIN foresee, and answer?
//!
//!     python3 examples/reading/claire.py   # Claire's parts, once (see that file)
//!     cargo run --release --example senses -- [practice | rehearsal | official]
//!
//! Each course reads French conversations from Claire-Dialogue-French: spoken conversations (interviews recorded in
//! Orléans, then TCOF and CFPP) and scenes of classical theatre, each turn begun by the mark "qq", 200,000 letters of
//! spoken conversations and 400,000 of theatre, in even pieces. SPIN's peers read them as in the chat's way of
//! dialogues, attending to the line before each turn (experiment 49). Rows add a sense of words by their neighbours
//! (`src/texts/senses.rs`): the families of words in what follows the word before, the nearest words in attention's
//! links, both, or nearest words drawn at random. The sense found is measured on lists of French words of a kind
//! (numbers, days, months, family, body, pronouns...), and answers as in experiment 49. `THREADS` runs at a time (8),
//! `ONLY` rows, `FAMILY`, `LINKS`, `NEAR`, `EVERY` settings (practice). Writes `target/senses.html` (or
//! `target/senses-practice.html`...).

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ludri::texts::attention::{ATTENDING, Attending};
use ludri::texts::peers::{ASKING, Asking, Peers};
use ludri::texts::reading::{
    ALPHABET, LETTERS, Odds, READING, Reader, Reads, bits, floored, letters,
};
use ludri::texts::senses::{SENSING, Sensing};
use ludri::texts::words::{Chunking, STACKING, USUALLY, Wording, Words};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

/// Letters read of spoken conversations and of plays in each course.
const SPOKEN: usize = 200_000;
const PLAYED: usize = 400_000;
/// Lines answered of each kind, and letters SPIN may say in answer.
const LINES: usize = 40;
/// A course's answers of a kind count in the summary only with at least this many lines.
const FEWEST: usize = 20;
const ANSWER: usize = 200;
/// Conversations of interviews read at most in a course, and scenes of plays; the next ones give the lines answered.
const INTERVIEWS: usize = 5;
const SCENES: usize = 140;
/// The turn mark, as the texts are cleaned.
const MARK: &str = "qq ";
const SPACE: u8 = 39;
const APOSTROPHE: u8 = 42;

fn env<T: std::str::FromStr>(name: &str, or: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

#[derive(Clone, Copy, Debug)]
struct Row {
    name: &'static str,
    attending: Option<Attending>,
    sensing: Option<Sensing>,
}

/// Lists of French words of a kind, given to measure the sense found, never to learn it.
const KINDS: [&[&str]; 9] = [
    &[
        "deux",
        "trois",
        "quatre",
        "cinq",
        "six",
        "sept",
        "huit",
        "neuf",
        "dix",
        "onze",
        "douze",
        "quinze",
        "vingt",
        "trente",
        "quarante",
        "cinquante",
        "soixante",
        "cent",
        "mille",
    ],
    &[
        "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ],
    &[
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    &[
        "père", "mère", "frère", "soeur", "fils", "fille", "oncle", "tante", "mari", "femme",
        "cousin", "cousine", "enfant", "enfants", "parents",
    ],
    &[
        "tête", "main", "mains", "bras", "jambe", "jambes", "pied", "pieds", "yeux", "oeil",
        "bouche", "nez", "coeur", "dos",
    ],
    &[
        "je", "tu", "il", "elle", "nous", "vous", "ils", "elles", "on",
    ],
    &[
        "le", "la", "les", "un", "une", "des", "du", "au", "aux", "ce", "cette", "ces", "mon",
        "ma", "mes", "ton", "ta", "tes", "son", "sa", "ses",
    ],
    &[
        "suis", "es", "est", "sommes", "êtes", "sont", "ai", "as", "avons", "avez", "ont", "étais",
        "était", "étaient", "avait",
    ],
    &[
        "paris",
        "orléans",
        "lyon",
        "marseille",
        "tours",
        "nantes",
        "bordeaux",
        "rome",
        "londres",
        "france",
    ],
];

/// What the nearest words tell of the sense found.
struct Sense {
    /// The share of each listed word's 5 nearest words of its own kind, on the mean, and what drawing them at random
    /// among the placed words would give.
    found: f64,
    chance: f64,
    /// Chunks of listed words placed ("est " and "est, " count apart, and as the same kind), the words they spell,
    /// and all the chunks placed.
    listed: usize,
    words: usize,
    placed: usize,
    /// The share found for each kind, if one of its words is placed.
    kinds: Vec<Option<f64>>,
}

fn sense(placed: &[(Vec<u8>, Vec<Vec<u8>>)]) -> Sense {
    let trimmed = |w: &[u8]| -> String {
        let end = w
            .iter()
            .rposition(|&l| l < SPACE || l == APOSTROPHE)
            .map_or(0, |e| e + 1);
        spelled(&w[..end])
    };
    let kind_of = |w: &str| KINDS.iter().position(|k| k.contains(&w));
    let kinds: Vec<Option<usize>> = placed.iter().map(|(w, _)| kind_of(&trimmed(w))).collect();
    let mut counts = [0usize; KINDS.len()];
    for k in kinds.iter().flatten() {
        counts[*k] += 1;
    }
    let (mut found, mut chance, mut listed) = (0.0, 0.0, 0usize);
    let mut by_kind = [(0.0, 0usize); KINDS.len()];
    let mut spelled_words = HashSet::new();
    for ((w, near), kind) in placed.iter().zip(&kinds) {
        let Some(k) = kind else { continue };
        let near: Vec<&Vec<u8>> = near.iter().take(5).collect();
        if near.is_empty() {
            continue;
        }
        listed += 1;
        spelled_words.insert(trimmed(w));
        let share = near
            .iter()
            .filter(|v| kind_of(&trimmed(v)) == Some(*k))
            .count() as f64
            / near.len() as f64;
        found += share;
        by_kind[*k].0 += share;
        by_kind[*k].1 += 1;
        chance += (counts[*k] - 1) as f64 / (placed.len().max(2) - 1) as f64;
    }
    let n = listed.max(1) as f64;
    Sense {
        found: found / n,
        chance: chance / n,
        listed,
        words: spelled_words.len(),
        placed: placed.len(),
        kinds: by_kind
            .iter()
            .map(|&(f, n)| (n > 0).then(|| f / n as f64))
            .collect(),
    }
}

/// Short names of the kinds, in the order of `KINDS`.
const KIND_NAMES: [&str; 9] = [
    "numbers",
    "days",
    "months",
    "family",
    "body",
    "pronouns",
    "determiners",
    "être and avoir",
    "places",
];

/// SPIN as the chat makes it in dialogues, attending or not.
fn spin(row: Row) -> Peers {
    let stage = Words::new(
        Wording {
            further: 2,
            ..STACKING
        },
        Reads::new(READING),
        Chunking::Usual(USUALLY),
    );
    let stage = match row.attending {
        Some(p) => stage.attending(p, &letters(MARK)),
        None => stage,
    };
    let stage = match row.sensing {
        Some(p) => stage.sensing(p),
        None => stage,
    };
    Peers::new(
        Asking {
            relearns: 5.0,
            copies: false,
            ..ASKING
        },
        Box::new(stage),
    )
}

fn is_letter(l: u8) -> bool {
    l < SPACE
}

/// Words: runs of letters, the apostrophe kept inside; the mark is not a word.
fn words(text: &[u8]) -> Vec<Vec<u8>> {
    let mark = letters(MARK.trim());
    text.split(|&l| !is_letter(l) && l != APOSTROPHE)
        .filter(|w| w.iter().any(|&l| is_letter(l)) && *w != mark.as_slice())
        .map(|w| w.to_vec())
        .collect()
}

/// The turns of a conversation, each without its mark.
fn turns(conversation: &[u8]) -> Vec<Vec<u8>> {
    let mark = letters(MARK);
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut i = 0;
    let mut begun: Option<usize> = None;
    while i + mark.len() <= conversation.len() {
        if conversation[i..i + mark.len()] == mark[..] && (i == 0 || conversation[i - 1] == SPACE) {
            if let Some(b) = begun {
                out.push(conversation[b..i].to_vec());
            }
            begun = Some(i + mark.len());
            i += mark.len();
        } else {
            i += 1;
        }
    }
    if let Some(b) = begun {
        out.push(conversation[b..].to_vec());
    }
    out.into_iter()
        .map(|t| {
            let end = t.iter().rposition(|&l| l != SPACE).map_or(0, |e| e + 1);
            t[..end].to_vec()
        })
        .filter(|t| !t.is_empty())
        .collect()
}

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

fn spelled(text: &[u8]) -> String {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    text.iter().map(|&l| alphabet[l as usize]).collect()
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len().max(1) as f64
}

fn sd(x: &[f64]) -> f64 {
    let m = mean(x);
    (x.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (x.len().max(2) - 1) as f64).sqrt()
}

/// What a course reads, and the lines it answers: (line, answer) pairs of interviews and of plays.
struct Course {
    name: String,
    text: Vec<u8>,
    /// Letters of spoken conversations read, and their share of the scored half.
    spoken_read: usize,
    spoken_scored: f64,
    spoken: Vec<(Vec<u8>, Vec<u8>)>,
    played: Vec<(Vec<u8>, Vec<u8>)>,
}

/// Pairs of a turn and the turn after it, from these conversations, spread over them.
fn pairs(conversations: &[Vec<u8>]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let all: Vec<(Vec<u8>, Vec<u8>)> = conversations
        .iter()
        .flat_map(|c| {
            let t = turns(c);
            (0..t.len().saturating_sub(1))
                .map(|k| (t[k].clone(), t[k + 1].clone()))
                .collect::<Vec<_>>()
        })
        .filter(|(line, answer)| !words(line).is_empty() && !words(answer).is_empty())
        .collect();
    let step = (all.len() / LINES).max(1);
    all.into_iter().step_by(step).take(LINES).collect()
}

/// Conversations cut into pieces of about 3,000 letters, at turns, in their order.
fn pieces(conversations: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mark = letters(MARK);
    let mut out = Vec::new();
    for c in conversations {
        let mut begun = 0;
        let mut i = 0;
        while i + mark.len() <= c.len() {
            if i - begun >= 3_000 && c[i..i + mark.len()] == mark[..] && c[i - 1] == SPACE {
                out.push(c[begun..i - 1].to_vec());
                begun = i;
            }
            i += 1;
        }
        if begun < c.len() {
            out.push(c[begun..].to_vec());
        }
    }
    out
}

/// Conversations from `from` on, until `most` letters, at most `count` of them, the last one cut at a turn.
fn taken(pool: &[Vec<u8>], from: usize, count: usize, most: usize) -> Vec<Vec<u8>> {
    let mark = letters(MARK);
    let mut out = Vec::new();
    let mut left = most;
    for c in pool.iter().skip(from).take(count) {
        if left == 0 {
            break;
        }
        if c.len() <= left {
            out.push(c.clone());
            left -= c.len();
        } else {
            // Cut before the last mark that fits.
            let cut = (0..left.saturating_sub(mark.len()))
                .rev()
                .find(|&i| c[i..i + mark.len()] == mark[..] && (i == 0 || c[i - 1] == SPACE))
                .unwrap_or(0);
            if cut > 0 {
                out.push(c[..cut].to_vec());
            }
            left = 0;
        }
    }
    out
}

/// One course read by one row, then the lines answered.
fn run(row: Row, course: &Course, seed: u64) -> Value {
    let began = std::time::Instant::now();
    let text = &course.text;
    let mark = letters(MARK);
    let mut mark_letters = vec![false; text.len()];
    for i in 0..text.len().saturating_sub(mark.len()) {
        if text[i..i + mark.len()] == mark[..] && (i == 0 || text[i - 1] == SPACE) {
            mark_letters[i..i + mark.len()]
                .iter_mut()
                .for_each(|x| *x = true);
        }
    }
    let mut r = spin(row);
    let (mut scored, mut marks) = (Vec::new(), Vec::new());
    for (i, &l) in text.iter().enumerate() {
        let b = f64::from(bits(&r.expects(), l));
        if i >= text.len() / 2 {
            if mark_letters[i] {
                marks.push(b);
            } else {
                scored.push(b);
            }
        }
        r.learns(l);
    }
    // The sense found, on the lists of words of a kind, and the nearest words of a few of them.
    let placed_words = r.neighbours();
    let sense = sense(&placed_words);
    let (placings, changed) = r.placing();
    let mut examples = String::new();
    for w in ["lundi", "trois", "père", "paris", "main", "je", "était"] {
        let key = letters(&format!("{w} "));
        if let Some((_, near)) = placed_words.iter().find(|(x, _)| *x == key) {
            let near: Vec<String> = near
                .iter()
                .take(5)
                .map(|v| spelled(v).trim().to_string())
                .collect();
            examples += &format!("{w}: {} | ", near.join(", "));
        }
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let mut measures = serde_json::Map::new();
    let mut sample = String::new();
    for (kind, set) in [("spoken", &course.spoken), ("played", &course.played)] {
        // Bits of each answer after its own line, and after another line.
        let answer_bits = |line: &[u8], answer: &[u8]| -> f64 {
            let mut copy = r.copy();
            for &l in &[mark.clone(), line.to_vec(), vec![SPACE]].concat() {
                copy.expects();
                copy.reads(l);
            }
            let mut total = 0.0;
            for (i, &l) in [mark.clone(), answer.to_vec()].concat().iter().enumerate() {
                let b = f64::from(bits(&copy.expects(), l));
                if i >= mark.len() {
                    total += b;
                }
                copy.reads(l);
            }
            total / answer.len().max(1) as f64
        };
        let (mut own, mut other, mut true_share, mut other_share, mut copied, mut ended) = (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            0usize,
        );
        for (k, (line, answer)) in set.iter().enumerate() {
            let another = &set[(k + set.len() / 2) % set.len()];
            own.push(answer_bits(line, answer));
            other.push(answer_bits(&another.0, answer));
            // What it says after the line and the mark.
            let mut copy = r.copy();
            for &l in &[mark.clone(), line.clone(), vec![SPACE], mark.clone()].concat() {
                copy.expects();
                copy.reads(l);
            }
            let mut said = Vec::with_capacity(ANSWER);
            for _ in 0..ANSWER {
                let l = draw(&copy.expects(), &mut rng);
                copy.reads(l);
                said.push(l);
                if said.ends_with(&mark) && said.len() > mark.len() {
                    said.truncate(said.len() - mark.len());
                    ended += 1;
                    break;
                }
            }
            let said_words = words(&said);
            let share = |other: &[u8]| -> f64 {
                let them: HashSet<Vec<u8>> = words(other).into_iter().collect();
                said_words.iter().filter(|w| them.contains(*w)).count() as f64
                    / said_words.len().max(1) as f64
            };
            true_share.push(share(answer));
            other_share.push(share(&another.1));
            copied.push(share(line));
            if k < 3 {
                sample += &format!("{} -> {} | ", spelled(line).trim(), spelled(&said).trim());
            }
        }
        measures.insert(
            kind.to_string(),
            json!({
                "own": mean(&own), "other": mean(&other), "true": mean(&true_share), "another": mean(&other_share),
                "copied": mean(&copied), "ended": ended as f64 / set.len().max(1) as f64, "lines": set.len(),
            }),
        );
    }
    json!({
        "row": row.name, "bits": mean(&scored), "marks": mean(&marks), "sense": sense.found, "chance": sense.chance,
        "listed": sense.listed, "words": sense.words, "placed": sense.placed, "kinds": sense.kinds, "placings": placings,
        "changed": changed, "examples": examples, "answers": measures, "peers": r.peers().0, "holds": r.holds(),
        "sample": sample, "secs": began.elapsed().as_secs(),
    })
}

fn main() {
    let set = std::env::args().nth(1).unwrap_or_else(|| "official".into());
    // The first interview and the first scene of each set, and the step between courses.
    // Spoken conversations are those of ESLO, then TCOF, then CFPP; the official ones were read by no experiment.
    let (courses, interview, scene) = match set.as_str() {
        "practice" => (8, 0, 0),
        // Conversations of TCOF that the official set does not read, to practise on them.
        "practice-tcof" => (8, 552, 0),
        "rehearsal" => (32, 48, 1_280),
        "official" => (32, 360, 10_000),
        _ => panic!("practice, practice-tcof, rehearsal or official"),
    };
    let pool = |part: &str| -> Vec<Vec<u8>> {
        std::fs::read_to_string(format!("target/data/claire/clean/{part}.txt"))
            .unwrap_or_else(|_| panic!("run python3 examples/reading/claire.py {part}"))
            .lines()
            .map(letters)
            .collect()
    };
    let interviews: Vec<Vec<u8>> = ["ESLO_interview", "TCOF_adults", "CFPP"]
        .iter()
        .flat_map(|p| pool(p))
        .collect();
    let plays = pool("TheatreClassique");
    let courses: Vec<Course> = (0..courses)
        .map(|k| {
            let (i, s) = (interview + k * (INTERVIEWS + 1), scene + k * (SCENES + 20));
            let spoken = taken(&interviews, i, INTERVIEWS, SPOKEN);
            let played = taken(&plays, s, SCENES, PLAYED);
            // Pieces of about 3,000 letters, cut at turns, from the pool of which the least share was read so far:
            // spoken conversations and scenes spread over the whole course, however much there is of each, in their
            // order.
            let (a, b) = (pieces(&played), pieces(&spoken));
            let (all_a, all_b) = (
                a.iter().map(Vec::len).sum::<usize>().max(1),
                b.iter().map(Vec::len).sum::<usize>().max(1),
            );
            let (mut x, mut y) = (a.iter().peekable(), b.iter().peekable());
            let (mut read_a, mut read_b) = (0usize, 0usize);
            let mut text = Vec::new();
            let mut spans = Vec::new();
            while x.peek().is_some() || y.peek().is_some() {
                let from_plays =
                    y.peek().is_none() || (x.peek().is_some() && read_a * all_b <= read_b * all_a);
                let piece = if from_plays {
                    let p = x.next().expect("a piece");
                    read_a += p.len();
                    p
                } else {
                    let p = y.next().expect("a piece");
                    read_b += p.len();
                    p
                };
                spans.push((text.len(), text.len() + piece.len(), !from_plays));
                text.extend_from_slice(piece);
                text.push(SPACE);
            }
            let half = text.len() / 2;
            let spoken_scored = spans
                .iter()
                .filter(|s| s.2)
                .map(|&(b, e, _)| e.saturating_sub(b.max(half)))
                .sum::<usize>() as f64
                / (text.len() - half).max(1) as f64;
            Course {
                name: format!("conversations {i} and scenes {s}"),
                text,
                spoken_read: read_b,
                spoken_scored,
                spoken: pairs(&interviews[i + INTERVIEWS..i + INTERVIEWS + 1]),
                played: pairs(&plays[s + SCENES..s + SCENES + 20]),
            }
        })
        .collect();
    let row = |name: &'static str, sensing: Option<Sensing>| Row {
        name,
        attending: Some(ATTENDING),
        sensing,
    };
    // The settings of the senses, changed on practice.
    let tested = Sensing {
        family: env("FAMILY", SENSING.family),
        links: env("LINKS", SENSING.links),
        near: env("NEAR", SENSING.near),
        every: env("EVERY", SENSING.every),
        rare: env("RARE", SENSING.rare),
        ..SENSING
    };
    let rows: Vec<Row> = [
        row("attention, no senses", None),
        row(
            "families of the word before",
            Some(Sensing {
                links: 0.0,
                ..tested
            }),
        ),
        row(
            "nearest words in attention's links",
            Some(Sensing {
                classes: false,
                ..tested
            }),
        ),
        row("families and nearest words", Some(tested)),
        row(
            "families and nearest words, drawn at random",
            Some(Sensing {
                random: true,
                ..tested
            }),
        ),
    ]
    .into_iter()
    .enumerate()
    .filter(|(k, r)| {
        let only: String = env("ONLY", String::new());
        only.is_empty() || *k == 0 || r.name.contains(&only)
    })
    .map(|(_, r)| r)
    .collect();
    println!(
        "experiment 50: {} courses, at most {SPOKEN} letters of spoken conversations and {PLAYED} of plays each, spread \
         over the course; the last half scored; at most {LINES} lines of each answered, {ANSWER} letters at most, a \
         course's answers counted with at least {FEWEST} lines; attention as in experiment 49; words placed once met {} \
         times, the {} most met, over the {} most met, {} nearest, families at {} for words met fewer than {} times (0: \
         all), every {} words, links shared {}",
        courses.len(),
        tested.met,
        tested.words,
        tested.features,
        tested.near,
        tested.family,
        tested.rare,
        tested.every,
        tested.links
    );
    for c in &courses {
        println!(
            "{}: {} letters of spoken conversations, {} in all; spoken share of the scored half {:.3}; lines answered: \
             spoken {}, played {}",
            c.name,
            c.spoken_read,
            c.text.len(),
            c.spoken_scored,
            c.spoken.len(),
            c.played.len()
        );
    }
    let shares: Vec<f64> = courses.iter().map(|c| c.spoken_scored).collect();
    println!(
        "spoken letters read {:.0} on the mean, fewest {}; spoken share of the scored half {:.3}, lowest {:.3}; \
         courses with at least {FEWEST} spoken lines: {} of {}",
        mean(
            &courses
                .iter()
                .map(|c| c.spoken_read as f64)
                .collect::<Vec<_>>()
        ),
        courses.iter().map(|c| c.spoken_read).min().unwrap_or(0),
        mean(&shares),
        shares.iter().copied().fold(f64::INFINITY, f64::min),
        courses.iter().filter(|c| c.spoken.len() >= FEWEST).count(),
        courses.len()
    );
    let started = std::time::Instant::now();
    let jobs: Vec<(usize, usize)> = (0..courses.len())
        .flat_map(|c| (0..rows.len()).map(move |r| (c, r)))
        .collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<Value>>> = Mutex::new(vec![None; jobs.len()]);
    thread::scope(|scope| {
        for _ in 0..env("THREADS", 8).max(1) {
            scope.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(c, r)) = jobs.get(k) else { break };
                    let value = run(rows[r], &courses[c], c as u64 + 1);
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
    let f = |v: &Value, kind: &str, key: &str| v["answers"][kind][key].as_f64().unwrap_or(0.0);
    for (course, rs) in courses.iter().zip(&results) {
        for r in rs {
            let mut line = format!(
                "{}, {}: bits {:.4}, marks {:.4}; sense {:.4}, by chance {:.4}, of {} listed words among {} placed; {} \
                 words listed; placed {} times, families changed {:.3}",
                course.name,
                r["row"].as_str().unwrap_or(""),
                r["bits"].as_f64().unwrap_or(0.0),
                r["marks"].as_f64().unwrap_or(0.0),
                r["sense"].as_f64().unwrap_or(0.0),
                r["chance"].as_f64().unwrap_or(0.0),
                r["listed"],
                r["placed"],
                r["words"],
                r["placings"],
                r["changed"].as_f64().unwrap_or(0.0)
            );
            if let Some(e) = r["examples"].as_str().filter(|e| !e.is_empty()) {
                line += &format!("; nearest words: {e}");
            }
            for kind in ["spoken", "played"] {
                line += &format!(
                    "; {kind}: true answer after its line {:.4}, after another {:.4}, words of the answer in the true \
                     answer {:.3}, in another {:.3}, in the line {:.3}, ended by the mark {:.3}",
                    f(r, kind, "own"),
                    f(r, kind, "other"),
                    f(r, kind, "true"),
                    f(r, kind, "another"),
                    f(r, kind, "copied"),
                    f(r, kind, "ended")
                );
            }
            line += &format!(
                "; {} peers; holds {}; {} s; {}",
                r["peers"],
                r["holds"],
                r["secs"],
                r["sample"].as_str().unwrap_or("")
            );
            println!("{line}");
        }
    }
    let mut summary = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let col = |kind: &str, key: &str| -> Vec<f64> {
            results.iter().map(|rs| f(&rs[k], kind, key)).collect()
        };
        let bits: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["bits"].as_f64().unwrap_or(0.0))
            .collect();
        let marks: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["marks"].as_f64().unwrap_or(0.0))
            .collect();
        let of = |key: &str| -> Vec<f64> {
            results
                .iter()
                .map(|rs| rs[k][key].as_f64().unwrap_or(0.0))
                .collect()
        };
        let mut line = format!(
            "{}: bits {:.4}, marks {:.4}; sense {:.4}, by chance {:.4}, {:.0} listed words placed of {:.0}",
            row.name,
            mean(&bits),
            mean(&marks),
            mean(&of("sense")),
            mean(&of("chance")),
            mean(&of("listed")),
            mean(&of("placed"))
        );
        if mean(&of("placed")) > 0.0 {
            let kinds: Vec<String> = KIND_NAMES
                .iter()
                .enumerate()
                .map(|(j, name)| {
                    let v: Vec<f64> = results
                        .iter()
                        .filter_map(|rs| rs[k]["kinds"][j].as_f64())
                        .collect();
                    format!("{name} {:.3} ({})", mean(&v), v.len())
                })
                .collect();
            line += &format!(
                "\n  sense by kind (courses): {}\n  {:.1} words listed, placed {:.1} times, families changed {:.3}",
                kinds.join(", "),
                mean(&of("words")),
                mean(&of("placings")),
                mean(&of("changed"))
            );
        }
        if k > 0 {
            let d: Vec<f64> = results
                .iter()
                .map(|rs| {
                    rs[k]["bits"].as_f64().unwrap_or(0.0) - rs[0]["bits"].as_f64().unwrap_or(0.0)
                })
                .collect();
            line += &format!(
                "\n  bits against \"{}\": {:+.4}, sd {:.4}, better in {} of {}",
                rows[0].name,
                mean(&d),
                sd(&d),
                d.iter().filter(|&&x| x < 0.0).count(),
                d.len()
            );
        }
        // Own line against another, for the page, over the same courses as the summary.
        let mut page = serde_json::Map::new();
        for kind in ["spoken", "played"] {
            // Only the courses with enough lines of this kind.
            let results: Vec<&Vec<Value>> = results
                .iter()
                .filter(|rs| rs[0]["answers"][kind]["lines"].as_u64().unwrap_or(0) >= FEWEST as u64)
                .collect();
            let col = |kind: &str, key: &str| -> Vec<f64> {
                results.iter().map(|rs| f(&rs[k], kind, key)).collect()
            };
            let helps: Vec<f64> = results
                .iter()
                .map(|rs| f(&rs[k], kind, "own") - f(&rs[k], kind, "other"))
                .collect();
            let closer: Vec<f64> = results
                .iter()
                .map(|rs| f(&rs[k], kind, "true") - f(&rs[k], kind, "another"))
                .collect();
            page.insert(kind.to_string(), json!(mean(&helps)));
            line += &format!(
                "\n  {kind}: true answer after its line {:.4}, after another {:.4}; own line against another {:+.4}, \
                 sd {:.4}, fewer in {} of {}; words closer to the true answer {:+.4}, sd {:.4}, in {} of {}; in the \
                 line {:.3}; ended by the mark {:.3}",
                mean(&col(kind, "own")),
                mean(&col(kind, "other")),
                mean(&helps),
                sd(&helps),
                helps.iter().filter(|&&x| x < 0.0).count(),
                helps.len(),
                mean(&closer),
                sd(&closer),
                closer.iter().filter(|&&x| x > 0.0).count(),
                closer.len(),
                mean(&col(kind, "copied")),
                mean(&col(kind, "ended"))
            );
            if k > 0 {
                let gaps: Vec<f64> = results
                    .iter()
                    .map(|rs| {
                        (f(&rs[k], kind, "own") - f(&rs[k], kind, "other"))
                            - (f(&rs[0], kind, "own") - f(&rs[0], kind, "other"))
                    })
                    .collect();
                line += &format!(
                    "\n  {kind}: own line against another, against \"{}\": {:+.4}, sd {:.4}, more negative in {} of {}",
                    rows[0].name,
                    mean(&gaps),
                    sd(&gaps),
                    gaps.iter().filter(|&&x| x < 0.0).count(),
                    gaps.len()
                );
                let d: Vec<f64> = results
                    .iter()
                    .map(|rs| f(&rs[k], kind, "own") - f(&rs[0], kind, "own"))
                    .collect();
                line += &format!(
                    "\n  {kind}: true answer after its line against \"{}\": {:+.4}, sd {:.4}, fewer in {} of {}",
                    rows[0].name,
                    mean(&d),
                    sd(&d),
                    d.iter().filter(|&&x| x < 0.0).count(),
                    d.len()
                );
            }
        }
        let holds: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["holds"].as_f64().unwrap_or(0.0))
            .collect();
        let secs: Vec<f64> = results
            .iter()
            .map(|rs| rs[k]["secs"].as_f64().unwrap_or(0.0))
            .collect();
        line += &format!(
            "\n  numbers held {:.0}, {:.1} s a course",
            mean(&holds),
            mean(&secs)
        );
        println!("{line}");
        summary.push(json!({
            "row": row.name, "bits": mean(&bits), "spoken": page["spoken"], "played": page["played"],
            "sample": results[0][k]["sample"],
        }));
    }
    println!("{} s", started.elapsed().as_secs());
    let path = if set == "official" {
        "target/senses.html".to_string()
    } else {
        format!("target/senses-{set}.html")
    };
    let rows_html: String = summary
        .iter()
        .map(|s| {
            format!(
                "<tr><td>{}</td><td>{:.3}</td><td>{:+.4}</td><td>{:+.4}</td><td class=s>{}</td></tr>",
                s["row"].as_str().unwrap_or(""),
                s["bits"].as_f64().unwrap_or(0.0),
                s["spoken"].as_f64().unwrap_or(0.0),
                s["played"].as_f64().unwrap_or(0.0),
                s["sample"].as_str().unwrap_or("").replace(" | ", "<br>")
            )
        })
        .collect();
    let html = format!(
        "<!doctype html><meta charset=utf-8><title>Experiment 50: senses</title><style>body{{background:#050607;\
         color:#d8dcd2;font:12.5px ui-monospace,Menlo,monospace;margin:32px}}h1{{font-size:14px;color:#d4ff3f}}\
         table{{border-collapse:collapse}}td,th{{border-bottom:1px solid #1c2020;padding:8px 10px;text-align:left;\
         vertical-align:top}}.s{{max-width:620px;color:#9aa096}}</style><h1>Experiment 50 ({set}): senses</h1><p>{} \
         courses of French conversations. Bits per letter; bits of the true answer after its own line minus after \
         another line (below zero: the line helps), for spoken conversations and plays. Samples: lines, then what \
         SPIN said, after the first course: 3 spoken, then 3 of plays.</p><table><tr><th>Row</th><th>Bits</th><th>Spoken</th><th>Plays</th>\
         <th>Lines and answers</th></tr>{rows_html}</table>",
        courses.len()
    );
    std::fs::write(&path, html).expect("the page");
    println!("{path}");
}
