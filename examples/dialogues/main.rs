//! Experiment 48: does SPIN learn to take turns from plays, and does what it says after a line answer it?
//!
//!     python3 examples/reading/plays.py   # the plays, once
//!     cargo run --release --example dialogues -- [practice | rehearsal | official]
//!
//! Each course is two plays, a French one and an English one, or the other way round, 45,000 letters each. Each turn
//! of a play begins with the turn mark "qq", in place of the name of the character who speaks. SPIN's peers read them
//! as in the chat: each with a stage of words, counting after the three words before, born new. Rows read the plays
//! with the marks, without them, with marks at random places, or with each turn a phrase whose start is known. Then,
//! on turns of the last play not read, SPIN is given a line and its answer is compared with the line that follows it
//! in the play. `THREADS` runs at a time (12), `ONLY` rows (practice). Writes `target/dialogues.html` (or
//! `target/dialogues-practice.html`...).

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ludri::texts::peers::{ASKING, Asking, Peers};
use ludri::texts::reading::{
    ALPHABET, LETTERS, Odds, READING, Reader, Reads, bits, floored, letters,
};
use ludri::texts::words::{Chunking, Phrasing, STACKING, USUALLY, Wording, Words};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

/// Letters read of each play, and the first ones of each, not scored.
const MOST: usize = 45_000;
const WARM: usize = 22_500;
/// Letters at the start of a turn whose bits are measured apart.
const START: usize = 20;
/// Lines of the last play, not read, given to SPIN to answer; letters it may say in answer.
const LINES: usize = 40;
const ANSWER: usize = 200;
/// The turn mark, as the plays are cleaned.
const MARK: &str = "qq ";
const SPACE: u8 = 39;
const APOSTROPHE: u8 = 42;

fn env<T: std::str::FromStr>(name: &str, or: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

/// How a row shows the turns of the plays.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turns {
    /// The marks are taken out: the turns run on.
    Unmarked,
    /// Each turn begins with the mark.
    Marked,
    /// As many marks, at random places between words, the true ones taken out: a control.
    Random,
    /// Each turn begins with the mark, and a phrase ends after the mark: the first word of a turn is foreseen after
    /// the start of a phrase, and the words of the turn before are not counted as runs.
    Phrases,
}

impl Turns {
    fn name(self) -> &'static str {
        match self {
            Turns::Unmarked => "turns unmarked",
            Turns::Marked => "turns marked",
            Turns::Random => "marks at random places",
            Turns::Phrases => "turns marked, each a phrase with its start known",
        }
    }
}

/// SPIN as the chat makes it: peers asking all, learning twice the letters that surprised them, each with a stage of
/// words counting after the three words before, born new.
fn spin(turns: Turns) -> Peers {
    let stage = Words::new(
        Wording {
            further: 2,
            ..STACKING
        },
        Reads::new(READING),
        Chunking::Usual(USUALLY),
    );
    let stage = if turns == Turns::Phrases {
        stage.phrased(Phrasing::Word(letters(MARK))).starting()
    } else {
        stage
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

/// Where turns begin in a play: the index of the first letter of each mark.
fn marks(text: &[u8]) -> Vec<usize> {
    let mark = letters(MARK);
    (0..text.len().saturating_sub(mark.len()))
        .filter(|&i| text[i..i + mark.len()] == mark[..] && (i == 0 || text[i - 1] == SPACE))
        .collect()
}

/// The text a row reads, and where each true turn begins in it (its first letter after the mark, if any).
fn shown(text: &[u8], turns: Turns, seed: u64) -> (Vec<u8>, Vec<usize>) {
    let mark = letters(MARK);
    let at = marks(text);
    let bare = |keep: bool| -> (Vec<u8>, Vec<usize>) {
        let mut out = Vec::with_capacity(text.len());
        let mut starts = Vec::with_capacity(at.len());
        let mut next = at.iter().peekable();
        let mut i = 0;
        while i < text.len() {
            if next.peek() == Some(&&i) {
                next.next();
                if keep {
                    out.extend_from_slice(&mark);
                }
                starts.push(out.len());
                i += mark.len();
            } else {
                out.push(text[i]);
                i += 1;
            }
        }
        (out, starts)
    };
    match turns {
        Turns::Marked | Turns::Phrases => bare(true),
        Turns::Unmarked => bare(false),
        Turns::Random => {
            let (plain, starts) = bare(false);
            // As many marks before words drawn at random.
            let spaces: Vec<usize> = (1..plain.len())
                .filter(|&i| plain[i - 1] == SPACE && is_letter(plain[i]))
                .collect();
            let mut rng = StdRng::seed_from_u64(seed);
            let mut chosen: HashSet<usize> = HashSet::new();
            while chosen.len() < starts.len().min(spaces.len()) {
                chosen.insert(spaces[rng.random_range(0..spaces.len())]);
            }
            let mut out = Vec::with_capacity(plain.len() + chosen.len() * mark.len());
            let mut moved = Vec::with_capacity(starts.len());
            let mut s = starts.iter().peekable();
            for (i, &l) in plain.iter().enumerate() {
                if chosen.contains(&i) {
                    out.extend_from_slice(&mark);
                }
                while s.peek() == Some(&&i) {
                    moved.push(out.len());
                    s.next();
                }
                out.push(l);
            }
            (out, moved)
        }
    }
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

/// One course read by one row, then the lines answered.
fn run(turns: Turns, first: &[u8], last: &[u8], seed: u64) -> Value {
    let began = std::time::Instant::now();
    let (a, starts_a) = shown(&first[..MOST], turns, seed);
    let (b, starts_b) = shown(&last[..MOST], turns, seed + 1000);
    let text = [a.clone(), b].concat();
    let starts: Vec<usize> = starts_a
        .iter()
        .copied()
        .chain(starts_b.iter().map(|&s| s + a.len()))
        .collect();
    // The last half of each play as the row shows it: without marks, a play is shorter.
    let scored =
        |i: usize| (WARM..a.len()).contains(&i) || (a.len() + WARM..text.len()).contains(&i);
    // Letters at the start of true turns, and the letters of marks, in the scored letters.
    let mut start_letters = vec![false; text.len()];
    for &s in &starts {
        let end = (s + START).min(text.len());
        start_letters[s..end].iter_mut().for_each(|x| *x = true);
    }
    let mark = letters(MARK);
    let mut mark_letters = vec![false; text.len()];
    for i in marks(&text) {
        mark_letters[i..i + mark.len()]
            .iter_mut()
            .for_each(|x| *x = true);
    }
    let mut r = spin(turns);
    let (mut all, mut words_only, mut at_starts, mut at_marks) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, &l) in text.iter().enumerate() {
        let b = f64::from(bits(&r.expects(), l));
        if scored(i) {
            all.push(b);
            if start_letters[i] {
                at_starts.push(b);
            }
            if mark_letters[i] {
                at_marks.push(b);
            } else {
                // The letters of the plays, the same in every row.
                words_only.push(b);
            }
        }
        r.learns(l);
    }
    // Lines of the last play not read: each with the line that follows it.
    let rest = &last[MOST..];
    let at = marks(rest);
    let lines: Vec<(Vec<u8>, Vec<u8>)> = at
        .windows(3)
        .take(LINES)
        .map(|w| {
            (
                rest[w[0]..w[1]].to_vec(),
                rest[w[1] + mark.len()..w[2]].to_vec(),
            )
        })
        .collect();
    let mut rng = StdRng::seed_from_u64(seed);
    let (mut mark_bits, mut true_share, mut other_share, mut echo) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // Bits of each answer after its own line, and after another line: does the line help foresee its answer?
    let (mut after_own, mut after_other) = (Vec::new(), Vec::new());
    let given = |line: &[u8]| -> Vec<u8> {
        match turns {
            Turns::Unmarked | Turns::Random => line[mark.len()..].to_vec(),
            _ => line.to_vec(),
        }
    };
    let answer_bits = |line: &[u8], answer: &[u8]| -> f64 {
        let mut copy = r.copy();
        for &l in &given(line) {
            copy.expects();
            copy.reads(l);
        }
        let shown: Vec<u8> = match turns {
            Turns::Unmarked | Turns::Random => answer.to_vec(),
            _ => [mark.clone(), answer.to_vec()].concat(),
        };
        let skip = shown.len() - answer.len();
        let mut total = 0.0;
        for (i, &l) in shown.iter().enumerate() {
            let b = f64::from(bits(&copy.expects(), l));
            if i >= skip {
                total += b;
            }
            copy.reads(l);
        }
        total / answer.len().max(1) as f64
    };
    for (k, (line, answer)) in lines.iter().enumerate() {
        let other = &lines[(k + lines.len() / 2) % lines.len()].0;
        after_own.push(answer_bits(line, answer));
        after_other.push(answer_bits(other, answer));
    }
    let mut sample = String::new();
    // Answers that ended by saying the mark, as a turn ends, and their lengths against the true answers'.
    let (mut ended, mut said_lengths, mut true_lengths) = (0usize, Vec::new(), Vec::new());
    // Of those, the ones that ended after a full stop, as turns do.
    let mut after_stop = 0usize;
    let stop = letters(".")[0];
    for (k, (line, answer)) in lines.iter().enumerate() {
        let mut copy = r.copy();
        let said_line: Vec<u8> = match turns {
            Turns::Unmarked | Turns::Random => line[mark.len()..].to_vec(),
            _ => line.clone(),
        };
        for &l in &said_line {
            copy.expects();
            copy.reads(l);
        }
        if matches!(turns, Turns::Marked | Turns::Phrases) {
            // How surprised it is by the mark that begins the answer; then the mark is given.
            let mut b = 0.0;
            for &l in &mark {
                b += f64::from(bits(&copy.expects(), l));
                copy.reads(l);
            }
            mark_bits.push(b);
        }
        let mut said = Vec::with_capacity(ANSWER);
        for _ in 0..ANSWER {
            let l = draw(&copy.expects(), &mut rng);
            copy.reads(l);
            said.push(l);
            if said.ends_with(&mark) && said.len() > mark.len() {
                said.truncate(said.len() - mark.len());
                ended += 1;
                let last = said.iter().rev().find(|&&l| l != SPACE);
                after_stop += usize::from(last == Some(&stop));
                break;
            }
        }
        let said_words = words(&said);
        said_lengths.push(said.len() as f64);
        true_lengths.push(answer.len() as f64);
        let share = |other: &[u8]| -> f64 {
            let them: HashSet<Vec<u8>> = words(other).into_iter().collect();
            said_words.iter().filter(|w| them.contains(*w)).count() as f64
                / said_words.len().max(1) as f64
        };
        let other = &lines[(k + lines.len() / 2) % lines.len()].1;
        true_share.push(share(answer));
        other_share.push(share(other));
        echo.push(share(&line[mark.len()..]));
        if k < 3 {
            sample += &format!(
                "{} -> {} | ",
                spelled(&line[mark.len()..]).trim(),
                spelled(&said).trim()
            );
        }
    }
    json!({
        "row": turns.name(), "bits": mean(&words_only), "with marks": mean(&all), "starts": mean(&at_starts),
        "marks": if at_marks.is_empty() { Value::Null } else { json!(mean(&at_marks)) },
        "answered": lines.len(), "mark bits": if mark_bits.is_empty() { Value::Null } else { json!(mean(&mark_bits)) },
        "true": mean(&true_share), "other": mean(&other_share), "echo": mean(&echo),
        "after own": mean(&after_own), "after other": mean(&after_other),
        "ended": ended as f64 / lines.len().max(1) as f64, "said length": mean(&said_lengths),
        "after stop": after_stop as f64 / ended.max(1) as f64,
        "true length": mean(&true_lengths),
        "peers": r.peers().0, "holds": r.holds(), "sample": sample, "secs": began.elapsed().as_secs(),
    })
}

fn main() {
    let mut args = std::env::args().skip(1);
    let set = args.next().unwrap_or_else(|| "official".into());
    // French plays, then English plays.
    let (french, english): (Vec<&str>, Vec<&str>) = match set.as_str() {
        "practice" => (vec!["6318", "5130"], vec!["844", "3618"]),
        // The 8 plays that are not official, 32 courses; the practice courses are among them.
        "rehearsal" => (
            vec!["6318", "5130", "34841", "1256"],
            vec!["844", "3618", "885", "3490"],
        ),
        "official" => (
            vec!["20577", "36826", "20246", "20498"],
            vec!["3825", "1240", "24761", "383"],
        ),
        _ => panic!("practice, rehearsal or official"),
    };
    let play = |id: &str| -> Vec<u8> {
        let text = std::fs::read_to_string(format!("target/plays/clean/{id}.txt"))
            .unwrap_or_else(|_| panic!("run python3 examples/reading/plays.py {id}"));
        let l = letters(&text);
        // Enough letters after those read for the lines answered; 40 of them are checked on each course line.
        assert!(l.len() >= MOST + 4_000, "{id} is too short");
        l
    };
    let mut courses = Vec::new();
    for f in &french {
        for e in &english {
            courses.push((format!("{f} then {e}"), play(f), play(e)));
            courses.push((format!("{e} then {f}"), play(e), play(f)));
        }
    }
    let rows: Vec<Turns> = [
        Turns::Unmarked,
        Turns::Marked,
        Turns::Random,
        Turns::Phrases,
    ]
    .into_iter()
    .filter(|t| {
        let only: String = env("ONLY", String::new());
        only.is_empty() || t.name().contains(&only) || *t == Turns::Marked
    })
    .collect();
    println!(
        "experiment 48: {} courses of 2 plays, {MOST} letters each, the last {} of each scored; the first {START} \
         letters of each turn measured apart; {LINES} lines of the last play answered, {ANSWER} letters at most",
        courses.len(),
        MOST - WARM
    );
    let started = std::time::Instant::now();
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
                    let value = run(rows[r], &courses[c].1, &courses[c].2, c as u64 + 1);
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
    let f = |v: &Value, k: &str| v[k].as_f64();
    for ((name, _, _), rs) in courses.iter().zip(&results) {
        for r in rs {
            println!(
                "{name}, {}: bits {:.4}, turn starts {:.4}{}; answered {} lines{}: words of the answer in the true \
                 answer {:.3}, in another {:.3}, in the line {:.3}; bits of the true answer after its line {:.4}, after \
                 another {:.4}; answers ended by the mark {:.3}, after a full stop {:.3}, {:.0} letters long against \
                 {:.0}; {} peers; holds {}; {} s; {}",
                r["row"].as_str().unwrap_or(""),
                f(r, "bits").unwrap_or(0.0),
                f(r, "starts").unwrap_or(0.0),
                f(r, "marks").map_or(String::new(), |m| format!(", marks {m:.4}")),
                r["answered"],
                f(r, "mark bits").map_or(String::new(), |m| format!(
                    ", the mark after a line {m:.3} bits"
                )),
                f(r, "true").unwrap_or(0.0),
                f(r, "other").unwrap_or(0.0),
                f(r, "echo").unwrap_or(0.0),
                f(r, "after own").unwrap_or(0.0),
                f(r, "after other").unwrap_or(0.0),
                f(r, "ended").unwrap_or(0.0),
                f(r, "after stop").unwrap_or(0.0),
                f(r, "said length").unwrap_or(0.0),
                f(r, "true length").unwrap_or(0.0),
                r["peers"],
                r["holds"],
                r["secs"],
                r["sample"].as_str().unwrap_or("")
            );
        }
    }
    let base = rows.iter().position(|&t| t == Turns::Marked).unwrap_or(0);
    let mut summary = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let of =
            |key: &str| -> Vec<f64> { results.iter().filter_map(|rs| f(&rs[k], key)).collect() };
        let related: Vec<f64> = results
            .iter()
            .map(|rs| f(&rs[k], "true").unwrap_or(0.0) - f(&rs[k], "other").unwrap_or(0.0))
            .collect();
        let mut line = format!(
            "{}: bits {:.4}, turn starts {:.4}, answer words in the true answer {:.3}, in another {:.3}, in the line {:.3}",
            row.name(),
            mean(&of("bits")),
            mean(&of("starts")),
            mean(&of("true")),
            mean(&of("other")),
            mean(&of("echo"))
        );
        line += &format!(
            ", answers ended by the mark {:.3}, after a full stop {:.3}, {:.0} letters long against {:.0}",
            mean(&of("ended")),
            mean(&of("after stop")),
            mean(&of("said length")),
            mean(&of("true length"))
        );
        if !of("mark bits").is_empty() {
            line += &format!(
                ", the mark after a line {:.3} bits, marks {:.4}",
                mean(&of("mark bits")),
                mean(&of("marks"))
            );
        }
        line += &format!(
            "\n  answers closer to the true answer than to another: {:+.4}, sd {:.4}, in {} of {}",
            mean(&related),
            sd(&related),
            related.iter().filter(|&&x| x > 0.0).count(),
            related.len()
        );
        let helps: Vec<f64> = results
            .iter()
            .map(|rs| {
                f(&rs[k], "after own").unwrap_or(0.0) - f(&rs[k], "after other").unwrap_or(0.0)
            })
            .collect();
        line += &format!(
            "\n  bits of the true answer after its own line, against after another: {:+.4}, sd {:.4}, fewer in {} of {}",
            mean(&helps),
            sd(&helps),
            helps.iter().filter(|&&x| x < 0.0).count(),
            helps.len()
        );
        if k != base {
            for key in ["bits", "starts"] {
                let d: Vec<f64> = results
                    .iter()
                    .map(|rs| f(&rs[k], key).unwrap_or(0.0) - f(&rs[base], key).unwrap_or(0.0))
                    .collect();
                line += &format!(
                    "\n  {key} against \"{}\": {:+.4}, sd {:.4}, better in {} of {}",
                    rows[base].name(),
                    mean(&d),
                    sd(&d),
                    d.iter().filter(|&&x| x < 0.0).count(),
                    d.len()
                );
            }
        }
        let peers: Vec<f64> = results
            .iter()
            .map(|rs| f(&rs[k], "peers").unwrap_or(0.0))
            .collect();
        let holds: Vec<f64> = results
            .iter()
            .map(|rs| f(&rs[k], "holds").unwrap_or(0.0))
            .collect();
        line += &format!(
            "\n  {:.2} peers at the end, numbers held {:.0}",
            mean(&peers),
            mean(&holds)
        );
        println!("{line}");
        summary.push(json!({"row": row.name(), "bits": mean(&of("bits")), "starts": mean(&of("starts")),
            "true": mean(&of("true")), "other": mean(&of("other")), "sample": results[0][k]["sample"]}));
    }
    println!("{} s", started.elapsed().as_secs());
    let path = if set == "official" {
        "target/dialogues.html".to_string()
    } else {
        format!("target/dialogues-{set}.html")
    };
    let rows_html: String = summary
        .iter()
        .map(|s| {
            format!(
                "<tr><td>{}</td><td>{:.3}</td><td>{:.3}</td><td>{:.1} %</td><td>{:.1} %</td><td class=s>{}</td></tr>",
                s["row"].as_str().unwrap_or(""),
                s["bits"].as_f64().unwrap_or(0.0),
                s["starts"].as_f64().unwrap_or(0.0),
                100.0 * s["true"].as_f64().unwrap_or(0.0),
                100.0 * s["other"].as_f64().unwrap_or(0.0),
                s["sample"].as_str().unwrap_or("").replace(" | ", "<br>")
            )
        })
        .collect();
    let html = format!(
        "<!doctype html><meta charset=utf-8><title>Experiment 48: dialogues</title><style>body{{background:#050607;\
         color:#d8dcd2;font:12.5px ui-monospace,Menlo,monospace;margin:32px}}h1{{font-size:14px;color:#d4ff3f}}\
         table{{border-collapse:collapse}}td,th{{border-bottom:1px solid #1c2020;padding:8px 10px;text-align:left;\
         vertical-align:top}}.s{{max-width:620px;color:#9aa096}}</style><h1>Experiment 48 ({set}): dialogues</h1><p>{} \
         courses of 2 plays. Bits per letter; at the start of turns; words of SPIN's answers found in the true answer, \
         and in another. Samples: lines of the last play, then what SPIN said, after the course {}.</p><table><tr>\
         <th>Row</th><th>Bits</th><th>Turn starts</th><th>In the true answer</th><th>In another</th><th>Lines and \
         answers</th></tr>{rows_html}</table>",
        courses.len(),
        courses[0].0
    );
    std::fs::write(&path, html).expect("the page");
    println!("{path}");
}
