//! Experiments 39 to 44: can many peers find which of them should read by asking only a few neighbours? With
//! neighbours scored by their help? Do they read better if they learn from the neighbour they asked? If they expect
//! the next letters together, deliberating? If the reading peer learns from what they expected together? If a peer
//! learns twice the letters that surprised it most, alone?
//!
//!     cargo run --release --example neighbours -- [texts folder] [practice | official] [39 | 40 | 41 | 42 | 43 | 44]
//!
//! Experiments 40 to 44 write `target/neighbours-40.html` to `target/neighbours-44.html` (or
//! `target/neighbours-practice-40.html`...). `SEEDS`, `KINDS` and `ONLY` (rows whose name holds these words, and
//! asking all) shorten a run; `FADES` and `WEAK` change the scores, `MIXES` the share of what the peer asked
//! expected, `DELIBERATES` and `VOICE` how long peers deliberate and the share of voices spread evenly, and `HEEDS`,
//! `DWELLS` and `SURPRISED` how the reading peer learns from its council, `RELEARNS` and `DRAWN` how a peer learns its
//! surprising letters twice, or letters drawn (practice).
//!
//! Each kind of text is a book written with its own cipher: its letters swapped for others, the same way all along.
//! Peers read every kind once in order, which makes them; then kinds come back, either at random or mostly after the
//! kinds they usually follow. Peers ask all the others, or only a few neighbours, with word of mouth or not. Writes
//! `target/neighbours.html` (or `target/neighbours-practice.html`).

use std::thread;

use ludri::texts::peers::{ASKING, Asking, Peers};
use ludri::texts::reading::{ALPHABET, READING, Reader, Reads, bits, letters};
use ludri::texts::words::drawn;
use serde_json::{Value, json};

/// Letters a kind is read for at each visit; visits after the first, by kind.
const VISIT: usize = 4_000;
const RETURNS: usize = 6;
/// Neighbours each peer asks, when it asks only neighbours.
const NEIGHBOURS: usize = 3;
/// Chance that a kind is followed by one of its two usual next kinds, when kinds have habits.
const HABIT: f64 = 0.85;

/// Peers born and given texts sooner than in experiment 33, as visits here are short: set on practice.
const SETTINGS: Asking = Asking {
    trial: 2_000,
    confirm: 1_000,
    patience: 100,
    born: 1.0,
    ..ASKING
};

/// A cipher of the letters, leaving spaces and signs as they are.
fn cipher(seed: u64) -> Vec<u8> {
    let signs = letters(" .,'");
    let all = ALPHABET.chars().count() as u8;
    let mut swapped: Vec<u8> = (0..all).filter(|l| !signs.contains(l)).collect();
    let mut state = seed;
    for i in (1..swapped.len()).rev() {
        let j = ((drawn(&mut state) * (i + 1) as f64) as usize).min(i);
        swapped.swap(i, j);
    }
    let mut map: Vec<u8> = (0..all).collect();
    let mut k = 0;
    for l in 0..all {
        if !signs.contains(&l) {
            map[l as usize] = swapped[k];
            k += 1;
        }
    }
    map
}

/// The order of kinds: each once in order, then `RETURNS` times as many visits, at random or with habits, no kind
/// more often than `most` of it.
fn order(kinds: usize, habits: bool, seed: u64, most: &[usize]) -> Vec<usize> {
    let mut state = 77 + 1_000 * seed;
    let pick = |state: &mut u64, n: usize| ((drawn(state) * n as f64) as usize).min(n - 1);
    // Two usual next kinds, drawn: not the kind read next in the first pass, whose peers met at birth.
    let usual: Vec<[usize; 2]> = (0..kinds)
        .map(|k| {
            let mut two = [k, k];
            for slot in 0..2 {
                while two[slot] == k
                    || two[slot] == (k + 1) % kinds
                    || (slot == 1 && two[1] == two[0])
                {
                    two[slot] = pick(&mut state, kinds);
                }
            }
            two
        })
        .collect();
    let mut all: Vec<usize> = (0..kinds).collect();
    let mut last = kinds - 1;
    while all.len() < kinds * (1 + RETURNS) {
        let mut next = if habits && drawn(&mut state) < HABIT {
            usual[last][pick(&mut state, 2)]
        } else {
            pick(&mut state, kinds)
        };
        // A kind whose part of its book is all read is not visited again: another is drawn.
        while all.iter().filter(|&&k| k == next).count() >= most[next] {
            next = pick(&mut state, kinds);
        }
        if next != last {
            all.push(next);
            last = next;
        }
    }
    all
}

/// The visits: kind, then its letters. Each kind reads its part of a book, from its start; if a kind comes back
/// more often than its part holds, it starts its part again, and the letters read again are counted.
fn visits(
    books: &[Vec<u8>],
    kinds: usize,
    habits: bool,
    seed: u64,
) -> (Vec<(usize, Vec<u8>)>, usize) {
    let ciphers: Vec<Vec<u8>> = (0..kinds)
        .map(|k| cipher(1_000 + k as u64 + 100_000 * seed))
        .collect();
    let per_book = kinds.div_ceil(books.len());
    let most: Vec<usize> = (0..kinds)
        .map(|k| books[k % books.len()].len() / per_book / VISIT)
        .collect();
    let mut at = vec![0usize; kinds];
    let mut again = 0;
    let course = order(kinds, habits, seed, &most)
        .into_iter()
        .map(|kind| {
            let book = &books[kind % books.len()];
            let part = book.len() / per_book;
            let start = (kind / books.len()) * part;
            if at[kind] + VISIT > part {
                at[kind] = 0;
            }
            let from = start + at[kind];
            at[kind] += VISIT;
            let text: Vec<u8> = book[from..from + VISIT]
                .iter()
                .map(|&l| ciphers[kind][l as usize])
                .collect();
            (kind, text)
        })
        .collect::<Vec<_>>();
    // Letters read a second time, from the start of their part.
    let mut read = vec![0usize; kinds];
    for (kind, _) in &course {
        read[*kind] += VISIT;
    }
    for (kind, &n) in read.iter().enumerate() {
        let part = books[kind % books.len()].len() / per_book;
        again += n.saturating_sub(part - part % VISIT);
    }
    (course, again)
}

#[derive(Clone, Copy)]
enum Row {
    Peers(&'static str, Asking),
    /// Each kind read by a body of its own, born as a copy of the one before at its first visit: the best peers
    /// could do, told which kind each text is.
    Told,
}

/// Which experiment: 39 (neighbours, hops, all before a birth) or 40 (neighbours scored by their help).
fn experiment() -> u32 {
    std::env::args().nth(3).map_or(39, |e| match e.as_str() {
        "39" => 39,
        "40" => 40,
        "41" => 41,
        "42" => 42,
        "43" => 43,
        "44" => 44,
        _ => panic!("experiment 39, 40, 41, 42, 43 or 44"),
    })
}

/// How help fades and when a neighbour is weak: `ASKING`'s, unless `FADES` or `WEAK` say otherwise.
fn scores() -> (f32, f32) {
    let env =
        |name: &str, or: f32| std::env::var(name).map_or(or, |v| v.parse().expect("a number"));
    (env("FADES", ASKING.fades), env("WEAK", ASKING.weak))
}

/// The share of what the peer asked expected, in what the reading peer aims at when it learns from it: `ASKING`'s,
/// unless `MIXES` says otherwise.
fn mixes() -> f32 {
    std::env::var("MIXES").map_or(ASKING.mixes, |v| v.parse().expect("a number"))
}

/// Letters peers deliberate for after a near miss, and the share of voices spread evenly after each letter:
/// `ASKING`'s, unless `DELIBERATES` or `VOICE` say otherwise.
fn deliberation() -> (u64, f32) {
    let deliberates = std::env::var("DELIBERATES").map_or(4_000, |v| v.parse().expect("a number"));
    let voice = std::env::var("VOICE").map_or(ASKING.voice, |v| v.parse().expect("a number"));
    (deliberates, voice)
}

/// How the reading peer learns from its council: the share of the council's odds it aims at; the bits less surprise
/// the council must have given a letter for it to learn that letter twice; and, for the control, the bits of its own
/// surprise. `HEEDS`, `DWELLS` and `SURPRISED` change them.
fn council_learning() -> (f32, f32, f32) {
    let env =
        |name: &str, or: f32| std::env::var(name).map_or(or, |v| v.parse().expect("a number"));
    (
        env("HEEDS", 0.05),
        env("DWELLS", 0.2),
        env("SURPRISED", 6.4),
    )
}

/// How a peer learns its surprising letters twice: the bits of its own surprise from which it does, and the chance per
/// letter of the control with letters drawn. `RELEARNS` and `DRAWN` change them.
fn relearning() -> (f32, f32) {
    let env =
        |name: &str, or: f32| std::env::var(name).map_or(or, |v| v.parse().expect("a number"));
    (env("RELEARNS", 5.0), env("DRAWN", 0.23))
}

/// The same row without learning again, without deliberating, or without learning from its council, for a row that
/// does.
fn base(row: &str) -> Option<&str> {
    let at = row
        .rfind(", relearning")
        .or_else(|| row.rfind(", heeding"))
        .or_else(|| row.rfind(", dwelling"))
        .or_else(|| row.rfind(", taught"))
        .or_else(|| row.rfind(", rehearsed"))
        .or_else(|| row.rfind(", deliberating"))?;
    Some(&row[..at])
}

/// Letters after a lesson, and at the start of a visit, whose bits are kept apart.
const AFTER: usize = 2_000;

fn rows() -> Vec<Row> {
    let all = every_row();
    match std::env::var("ONLY") {
        Ok(words) => all
            .into_iter()
            .filter(|r| match r {
                // Asking all is kept: the others are scored against it.
                Row::Peers(name, _) => *name == "all" || name.contains(words.as_str()),
                Row::Told => "told".contains(words.as_str()),
            })
            .collect(),
        Err(_) => all,
    }
}

fn every_row() -> Vec<Row> {
    let near = Asking {
        neighbours: NEIGHBOURS,
        ..SETTINGS
    };
    let hops = |h: usize| Asking { hops: h, ..near };
    if experiment() == 44 {
        let (_, voice) = deliberation();
        let (_, dwells, _) = council_learning();
        let (relearns, drawn) = relearning();
        let always = Asking {
            always: true,
            voice,
            ..near
        };
        let relearning = |a: Asking| Asking { relearns, ..a };
        return vec![
            Row::Peers("all", SETTINGS),
            Row::Peers("neighbours", near),
            Row::Peers("neighbours, relearning", relearning(near)),
            Row::Peers(
                "neighbours, relearning a letter late",
                Asking {
                    relearns_late: true,
                    ..relearning(near)
                },
            ),
            Row::Peers(
                "neighbours, relearning drawn letters",
                Asking {
                    relearns_drawn: drawn,
                    ..near
                },
            ),
            // Every letter learned twice: is it surprise that counts, or learning more?
            Row::Peers(
                "neighbours, relearning every letter",
                Asking {
                    relearns_drawn: 1.0,
                    ..near
                },
            ),
            Row::Peers("all, relearning", relearning(SETTINGS)),
            Row::Peers("neighbours, deliberating always", always),
            Row::Peers(
                "neighbours, deliberating always, relearning",
                relearning(always),
            ),
            Row::Peers(
                "neighbours, deliberating always, dwelling",
                Asking { dwells, ..always },
            ),
            Row::Told,
        ];
    }
    if experiment() == 43 {
        let (deliberates, voice) = deliberation();
        let (heeds, dwells, surprised) = council_learning();
        let deliberating = Asking {
            deliberates,
            voice,
            ..near
        };
        let always = Asking {
            always: true,
            voice,
            ..near
        };
        let heeding = |a: Asking| Asking { heeds, ..a };
        let dwelling = |a: Asking| Asking { dwells, ..a };
        return vec![
            Row::Peers("all", SETTINGS),
            Row::Peers("neighbours", near),
            Row::Peers("neighbours, deliberating", deliberating),
            Row::Peers("neighbours, deliberating, dwelling", dwelling(deliberating)),
            Row::Peers("neighbours, deliberating always", always),
            Row::Peers(
                "neighbours, deliberating always, heeding the council",
                heeding(always),
            ),
            Row::Peers(
                "neighbours, deliberating always, heeding itself",
                Asking {
                    echoes: true,
                    ..heeding(always)
                },
            ),
            Row::Peers(
                "neighbours, deliberating always, dwelling",
                dwelling(always),
            ),
            Row::Peers(
                "neighbours, deliberating always, dwelling a letter late",
                Asking {
                    late: true,
                    ..dwelling(always)
                },
            ),
            Row::Peers(
                "neighbours, deliberating always, dwelling where surprised",
                Asking {
                    dwells: surprised,
                    surprised: true,
                    ..always
                },
            ),
            Row::Told,
        ];
    }
    if experiment() == 42 {
        let floods = |a: Asking| Asking { floods: true, ..a };
        let (deliberates, voice) = deliberation();
        let deliberating = |a: Asking| Asking {
            deliberates,
            voice,
            ..a
        };
        let all = floods(near);
        return vec![
            Row::Peers("all", SETTINGS),
            Row::Peers("neighbours", near),
            Row::Peers("neighbours, deliberating", deliberating(near)),
            Row::Peers(
                "neighbours, deliberating with one drawn",
                Asking {
                    blindly: true,
                    ..deliberating(near)
                },
            ),
            Row::Peers(
                "neighbours, deliberating with a blank",
                Asking {
                    blank: true,
                    ..deliberating(near)
                },
            ),
            Row::Peers(
                "neighbours, deliberating with equal voices",
                Asking {
                    voice: 1.0,
                    ..deliberating(near)
                },
            ),
            Row::Peers(
                "neighbours, deliberating widely",
                Asking {
                    widely: true,
                    ..deliberating(near)
                },
            ),
            Row::Peers(
                "neighbours, deliberating always",
                Asking {
                    always: true,
                    voice,
                    ..near
                },
            ),
            Row::Peers(
                "neighbours, deliberating always with a blank",
                Asking {
                    always: true,
                    blank: true,
                    voice,
                    ..near
                },
            ),
            Row::Peers("neighbours, all before a birth", all),
            Row::Peers(
                "neighbours, all before a birth, deliberating",
                deliberating(all),
            ),
            Row::Peers(
                "neighbours, all before a birth, deliberating always",
                Asking {
                    always: true,
                    voice,
                    ..all
                },
            ),
            Row::Told,
        ];
    }
    if experiment() == 41 {
        let floods = |a: Asking| Asking { floods: true, ..a };
        let taught = |a: Asking| Asking {
            teaches: true,
            mixes: mixes(),
            ..a
        };
        let rehearsed = |a: Asking| Asking {
            rehearses: true,
            ..a
        };
        let field = |a: Asking| Asking {
            chooses: true,
            ..taught(a)
        };
        let shared = |a: Asking| Asking {
            shared: true,
            ..taught(a)
        };
        let all = floods(near);
        return vec![
            Row::Peers("all", SETTINGS),
            Row::Peers("neighbours", near),
            Row::Peers("neighbours, taught", taught(near)),
            Row::Peers("neighbours, taught in its field", field(near)),
            Row::Peers("neighbours, taught what others know", shared(near)),
            Row::Peers("neighbours, rehearsed", rehearsed(near)),
            Row::Peers("neighbours, all before a birth", all),
            Row::Peers("neighbours, all before a birth, taught", taught(all)),
            Row::Peers(
                "neighbours, all before a birth, taught in its field",
                field(all),
            ),
            Row::Peers(
                "neighbours, all before a birth, taught what others know",
                shared(all),
            ),
            Row::Peers("neighbours, all before a birth, rehearsed", rehearsed(all)),
            // The share at 1: the reading peer aims at what the peer asked expected alone.
            Row::Peers(
                "neighbours, all before a birth, taught fully",
                Asking {
                    mixes: 1.0,
                    ..taught(all)
                },
            ),
            // With the same steps as taught, and nothing from another peer.
            Row::Peers(
                "neighbours, all before a birth, rehearsed softly",
                Asking {
                    softly: true,
                    mixes: mixes(),
                    ..rehearsed(all)
                },
            ),
            Row::Told,
        ];
    }
    if experiment() == 40 {
        let (fades, weak) = scores();
        let scored = |a: Asking| Asking {
            scored: true,
            fades,
            weak,
            ..a
        };
        let floods = |a: Asking| Asking { floods: true, ..a };
        return vec![
            Row::Peers("all", SETTINGS),
            Row::Peers("neighbours", near),
            Row::Peers("scored neighbours", scored(near)),
            Row::Peers("neighbours, all before a birth", floods(near)),
            Row::Peers(
                "scored neighbours, all before a birth",
                scored(floods(near)),
            ),
            Row::Peers("neighbours, 2 hops, all before a birth", floods(hops(2))),
            Row::Peers(
                "scored neighbours, 2 hops, all before a birth",
                scored(floods(hops(2))),
            ),
            Row::Peers(
                "drawn neighbours, 2 hops, all before a birth",
                Asking {
                    drawn: true,
                    ..floods(hops(2))
                },
            ),
            Row::Told,
        ];
    }
    vec![
        Row::Peers("all", SETTINGS),
        Row::Peers("neighbours", near),
        Row::Peers("neighbours, 2 hops", hops(2)),
        Row::Peers("neighbours, any hops", hops(usize::MAX)),
        Row::Peers(
            "neighbours, all before a birth",
            Asking {
                floods: true,
                ..near
            },
        ),
        Row::Peers(
            "neighbours, 2 hops, all before a birth",
            Asking {
                floods: true,
                ..hops(2)
            },
        ),
        Row::Peers(
            "drawn neighbours, 2 hops, all before a birth",
            Asking {
                drawn: true,
                floods: true,
                ..hops(2)
            },
        ),
        Row::Told,
    ]
}

/// Scores of the visits after the first of each kind, in two halves: links form in the first, the second is scored.
#[derive(Default)]
struct Half {
    bits: f64,
    letters: usize,
    messages: u64,
    visits: usize,
    /// Visits in which the peer that read this kind last was already reading, as it read the kind before; in which it
    /// was handed the text after; and in which it read at the end. Letters before the hand-over.
    kept: usize,
    found: usize,
    ended: usize,
    turns: Vec<usize>,
    /// Comparisons, and peers asked in them.
    asked: u64,
    /// Bits and letters in the first `AFTER` letters of each visit.
    start: (f64, usize),
    /// Bits of what the reading peer itself expected, before any council.
    own: f64,
}

/// What a row read in the half scored: the bits of each letter, the letters after which it learned again (after a
/// near miss: a peer asked did better than the reading peer, but not by enough to take the text), at least `AFTER`
/// letters apart, and the letters peers expected together, deliberating.
#[derive(Default)]
struct Read {
    bits: Vec<f32>,
    near: Vec<usize>,
    together: Vec<usize>,
}

impl Read {
    /// Bits per letter of this row and of another on the letters this one read deliberating; and how many.
    fn together(&self, other: &Read) -> (f64, f64, usize) {
        let mut sums = (0.0, 0.0, 0);
        for &at in &self.together {
            sums.0 += f64::from(self.bits[at]);
            sums.1 += f64::from(other.bits[at]);
            sums.2 += 1;
        }
        let n = sums.2.max(1) as f64;
        (sums.0 / n, sums.1 / n, sums.2)
    }

    /// Bits per letter of this row and of another, on the `AFTER` letters after each time this one learned again; and
    /// how many letters.
    fn after(&self, other: &Read) -> (f64, f64, usize) {
        let mut sums = (0.0, 0.0, 0);
        for &at in &self.near {
            for i in at..(at + AFTER).min(self.bits.len()) {
                sums.0 += f64::from(self.bits[i]);
                sums.1 += f64::from(other.bits[i]);
                sums.2 += 1;
            }
        }
        let n = sums.2.max(1) as f64;
        (sums.0 / n, sums.1 / n, sums.2)
    }
}

fn run(row: Row, kinds: usize, course: &[(usize, Vec<u8>)]) -> (Value, Read) {
    let mut read = Read::default();
    let started = std::time::Instant::now();
    let mut holds = 0;
    let mut replaced = 0;
    let mut unchanged = 0;
    let mut openings = [0.0; 8];
    let mut taught = (0, 0);
    let mut deliberated = (0, 0);
    let mut dwelt = 0;
    let mut surprising = 0;
    let mut halves = [Half::default(), Half::default(), Half::default()];
    let half = |v: usize| {
        if v < kinds {
            0
        } else if v < kinds + (course.len() - kinds) / 2 {
            1
        } else {
            2
        }
    };
    let (name, made) = match row {
        Row::Told => {
            let mut bodies: Vec<Option<Box<dyn Reader + Send>>> =
                (0..kinds).map(|_| None).collect();
            let mut last: Option<usize> = None;
            for (v, (kind, text)) in course.iter().enumerate() {
                let h = &mut halves[half(v)];
                if bodies[*kind].is_none() {
                    bodies[*kind] = Some(match last {
                        None => Box::new(Reads::new(READING)),
                        Some(before) => bodies[before].as_ref().expect("a body").copy(),
                    });
                }
                let body = bodies[*kind].as_mut().expect("a body");
                for (i, &l) in text.iter().enumerate() {
                    let b = bits(&body.expects(), l);
                    h.bits += f64::from(b);
                    h.own += f64::from(b);
                    if i < AFTER {
                        h.start.0 += f64::from(b);
                        h.start.1 += 1;
                    }
                    body.learns(l);
                }
                h.letters += text.len();
                h.visits += 1;
                last = Some(*kind);
            }
            ("told".to_string(), kinds)
        }
        Row::Peers(name, p) => {
            let p = Asking {
                peers: 2 * kinds,
                ..p
            };
            let mut peers = Peers::new(p, Box::new(Reads::new(READING)));
            let mut last_reader = vec![usize::MAX; kinds];
            let mut asking_then = (0, 0);
            let mut unchanged_then = 0;
            let mut replaced_then = 0;
            let mut openings_then = [0.0; 8];
            let mut taught_then = (0, 0);
            let mut deliberated_then = (0, 0);
            let mut dwelt_then = 0;
            let mut surprising_then = 0;
            // Letters until another lesson is kept.
            let mut left: usize = 0;
            for (v, (kind, text)) in course.iter().enumerate() {
                if half(v) == 2 && (v == 0 || half(v - 1) != 2) {
                    asking_then = peers.asking();
                    unchanged_then = peers.unchanged();
                    replaced_then = peers.replaced();
                    openings_then = peers.openings();
                    taught_then = peers.taught();
                    deliberated_then = peers.deliberated();
                    dwelt_then = peers.dwelt();
                    surprising_then = peers.dwelt_surprising();
                }
                let h = &mut halves[half(v)];
                let sent = peers.messages();
                let before = last_reader[*kind];
                let kept = peers.peers().1 == before;
                let mut turn = None;
                for (i, &l) in text.iter().enumerate() {
                    let b = bits(&peers.expects(), l);
                    h.bits += f64::from(b);
                    h.own += f64::from(peers.own().map_or(b, |own| bits(&own, l)));
                    if i < AFTER {
                        h.start.0 += f64::from(b);
                        h.start.1 += 1;
                    }
                    let lessons = peers.taught().0;
                    let together = peers.deliberating();
                    peers.learns(l);
                    if half(v) == 2 {
                        if together {
                            read.together.push(read.bits.len());
                        }
                        read.bits.push(b);
                        left = left.saturating_sub(1);
                        if peers.taught().0 > lessons && left == 0 {
                            read.near.push(read.bits.len());
                            left = AFTER;
                        }
                    }
                    if !kept && turn.is_none() && peers.peers().1 == before {
                        turn = Some(i + 1);
                    }
                }
                let end = peers.peers().1;
                if v >= kinds {
                    h.kept += usize::from(kept);
                    h.found += usize::from(turn.is_some());
                    h.ended += usize::from(end == before);
                    h.turns.extend(turn);
                }
                last_reader[*kind] = end;
                h.letters += text.len();
                h.messages += peers.messages() - sent;
                h.visits += 1;
            }
            // Comparisons and peers asked in the half scored.
            let (compared, asked) = peers.asking();
            halves[2].asked = asked - asking_then.1;
            halves[1].asked = compared - asking_then.0;
            holds = peers.holds();
            replaced = peers.replaced() - replaced_then;
            unchanged = peers.unchanged() - unchanged_then;
            openings = std::array::from_fn(|i| peers.openings()[i] - openings_then[i]);
            taught = (
                peers.taught().0 - taught_then.0,
                peers.taught().1 - taught_then.1,
            );
            deliberated = (
                peers.deliberated().0 - deliberated_then.0,
                peers.deliberated().1 - deliberated_then.1,
            );
            dwelt = peers.dwelt() - dwelt_then;
            surprising = peers.dwelt_surprising() - surprising_then;
            (name.to_string(), peers.peers().0)
        }
    };
    let score = |h: &Half| {
        let mut turns = h.turns.clone();
        turns.sort_unstable();
        json!({
            "bits": h.bits / h.letters as f64,
            "messages": h.messages as f64 / h.letters as f64,
            "visits": h.visits, "kept": h.kept, "found": h.found, "ended": h.ended,
            "median": turns.get(turns.len() / 2),
            "start": h.start.0 / h.start.1.max(1) as f64,
            "own": h.own / h.letters as f64,
        })
    };
    let value = json!({
        "row": name, "kinds": kinds, "peers": made,
        "first": score(&halves[0]), "forming": score(&halves[1]), "scored": score(&halves[2]),
        "compared": halves[1].asked, "asked": halves[2].asked,
        "seconds": started.elapsed().as_secs_f64(), "bytes": 4 * holds, "replaced": replaced, "unchanged": unchanged, "openings": openings,
        "taught": taught.0, "lessons": taught.1, "together": deliberated.0, "heard": deliberated.1, "dwelt": dwelt, "surprising": surprising,
    });
    (value, read)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().unwrap_or_else(|| "target/texts".into());
    let set = args.next().unwrap_or_else(|| "official".into());
    let ids: Vec<&str> = match set.as_str() {
        "practice" => vec![
            "4791", "12993", "2852", "1874", "799", "15059", "2097", "479",
        ],
        "official" => vec![
            "5097", "14287", "13456", "12979", "244", "108", "770", "836",
        ],
        _ => panic!("practice or official"),
    };
    let books: Vec<Vec<u8>> = ids
        .iter()
        .map(|id| {
            letters(&std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"))
        })
        .collect();
    let sizes: Vec<usize> = std::env::var("KINDS")
        .map(|k| k.split(',').map(|n| n.parse().expect("a number")).collect())
        .unwrap_or_else(|_| vec![8, 16, 32]);
    let seeds: Vec<u64> = std::env::var("SEEDS")
        .map(|k| k.split(',').map(|n| n.parse().expect("a number")).collect())
        .unwrap_or_else(|_| vec![1, 2, 3]);
    let started = std::time::Instant::now();
    if experiment() == 40 {
        let (fades, weak) = scores();
        println!("experiment 40: help fades by {fades}, weak below {weak}");
    }
    if experiment() == 41 {
        println!(
            "experiment 41: what the peer asked expected weighs {}",
            mixes()
        );
    }
    if experiment() == 42 {
        let (deliberates, voice) = deliberation();
        println!(
            "experiment 42: peers deliberate for {deliberates} letters, {voice} of the voices spread evenly"
        );
    }
    if experiment() == 43 {
        let (deliberates, voice) = deliberation();
        let (heeds, dwells, surprised) = council_learning();
        println!(
            "experiment 43: peers deliberate for {deliberates} letters, {voice} of the voices spread evenly; the reading peer heeds {heeds} of the council, or dwells on letters the council knew {dwells} bits better, or {surprised} bits surprising"
        );
    }
    if experiment() == 44 {
        let (_, voice) = deliberation();
        let (_, dwells, _) = council_learning();
        let (relearns, drawn) = relearning();
        println!(
            "experiment 44: the reading peer learns twice the letters that surprised it by {relearns} bits or more, or letters drawn with a chance of {drawn}; councils at every letter with {voice} of the voices spread evenly, dwelling on letters the council knew {dwells} bits better"
        );
    }
    let mut results = Vec::new();
    for &seed in &seeds {
        for &kinds in &sizes {
            for habits in [false, true] {
                let (course, again) = visits(&books, kinds, habits, seed);
                if std::env::var("DRY").is_ok() {
                    println!(
                        "seed {seed}, {kinds} kinds, habits {habits}: {} visits, {again} letters read again",
                        course.len()
                    );
                    continue;
                }
                let done: Vec<(Value, Read)> = thread::scope(|scope| {
                    let jobs: Vec<_> = rows()
                        .into_iter()
                        .map(|row| {
                            let course = &course;
                            scope.spawn(move || run(row, kinds, course))
                        })
                        .collect();
                    jobs.into_iter()
                        .map(|job| job.join().expect("a row"))
                        .collect()
                });
                // Against the same row without learning again, on the same letters.
                let reads: Vec<(String, &Read)> = done
                    .iter()
                    .map(|(r, read)| (r["row"].as_str().unwrap_or("").to_string(), read))
                    .collect();
                let afters: Vec<Option<(f64, f64, usize)>> = reads
                    .iter()
                    .map(|(name, read)| {
                        let base = base(name)?;
                        let (_, other) = reads.iter().find(|(n, _)| n == base)?;
                        Some(if experiment() >= 42 {
                            read.together(other)
                        } else {
                            read.after(other)
                        })
                    })
                    .collect();
                for (mut r, after) in done.into_iter().map(|(r, _)| r).zip(afters) {
                    if let Some((mine, base, n)) = after {
                        r["scored"]["after"] = json!(mine);
                        r["scored"]["base after"] = json!(base);
                        r["scored"]["afters"] = json!(n);
                    }
                    let s = &r["scored"];
                    println!(
                        "seed {seed}, {kinds} kinds, {}, {}: {} peers; scored bits {:.3}, messages {:.3}; kept {}, found {} of {} (end {}), median {}; asked {} in {} comparisons; {:.1} GB; again {again}; {:.0} s",
                        if habits { "habits" } else { "random" },
                        r["row"].as_str().unwrap_or(""),
                        r["peers"],
                        s["bits"].as_f64().unwrap_or(0.0),
                        s["messages"].as_f64().unwrap_or(0.0),
                        s["kept"],
                        s["found"],
                        s["visits"],
                        s["ended"],
                        s["median"],
                        r["asked"],
                        r["compared"],
                        r["bytes"].as_f64().unwrap_or(0.0) / 1e9,
                        r["seconds"].as_f64().unwrap_or(0.0)
                    );
                    if std::env::var("OPENINGS").is_ok() && r["row"] != json!("told") {
                        let o = |i: usize| r["openings"][i].as_f64().unwrap_or(0.0);
                        println!(
                            "  openings: {} near misses ({:.3} bit on average); hand-overs {} to a neighbour, {} to another, {} back; born from the reader {}, a neighbour {}, another {}",
                            o(0),
                            o(1) / o(0).max(1.0),
                            o(2),
                            o(3),
                            o(7),
                            o(4),
                            o(5),
                            o(6)
                        );
                    }
                    if experiment() == 41 && r["row"] != json!("told") {
                        println!(
                            "  learned again {} times, sent {} numbers; {} near misses; start of visits {:.3}",
                            r["taught"],
                            r["lessons"],
                            r["openings"][0],
                            s["start"].as_f64().unwrap_or(0.0)
                        );
                        if let Some(n) = s["afters"].as_u64() {
                            println!(
                                "  after the lessons {:.3} bits on {n} letters, {:.3} on the same letters without learning again",
                                s["after"].as_f64().unwrap_or(0.0),
                                s["base after"].as_f64().unwrap_or(0.0)
                            );
                        }
                    }
                    if experiment() >= 42 && r["row"] != json!("told") {
                        println!(
                            "  deliberated on {} letters, {} numbers sent; {} near misses; start of visits {:.3}",
                            r["together"],
                            r["heard"],
                            r["openings"][0],
                            s["start"].as_f64().unwrap_or(0.0)
                        );
                        if experiment() >= 43 {
                            println!(
                                "  own bits {:.3}; learned twice {} letters",
                                s["own"].as_f64().unwrap_or(0.0),
                                r["dwelt"]
                            );
                        }
                        if experiment() >= 44 && r["surprising"].as_u64().unwrap_or(0) > 0 {
                            println!(
                                "  {} of the letters learned twice had surprised it by the threshold themselves",
                                r["surprising"]
                            );
                        }
                        if let Some(n) = s["afters"].as_u64().filter(|&n| n > 0) {
                            println!(
                                "  on the letters read together {:.3} bits on {n} letters, {:.3} {}",
                                s["after"].as_f64().unwrap_or(0.0),
                                s["base after"].as_f64().unwrap_or(0.0),
                                if experiment() >= 43 {
                                    "in the row it is scored against"
                                } else {
                                    "without deliberating"
                                }
                            );
                        }
                    }
                    if experiment() == 40 && r["row"] != json!("told") {
                        println!(
                            "  {} of {} comparisons changed nothing; {} neighbours replaced",
                            r["unchanged"], r["compared"], r["replaced"]
                        );
                    }
                    r["habits"] = json!(habits);
                    r["seed"] = json!(seed);
                    r["again"] = json!(again);
                    results.push(r);
                }
                if std::env::var("DRY").is_err() {
                    write(&set, started.elapsed().as_secs_f64(), &results, false);
                }
            }
        }
    }
    if std::env::var("DRY").is_ok() {
        return;
    }
    // Over the seeds: bits, and bits more than asking all, mean and range; peers asked per comparison.
    for &kinds in &sizes {
        for habits in [false, true] {
            let of = |row: &str| -> Vec<&Value> {
                results
                    .iter()
                    .filter(|r| {
                        r["kinds"] == json!(kinds)
                            && r["habits"] == json!(habits)
                            && r["row"] == json!(row)
                    })
                    .collect()
            };
            let all = of("all");
            for row in rows().iter().map(|r| match r {
                Row::Peers(name, _) => *name,
                Row::Told => "told",
            }) {
                let these = of(row);
                let bits: Vec<f64> = these
                    .iter()
                    .map(|r| r["scored"]["bits"].as_f64().unwrap_or(0.0))
                    .collect();
                let more: Vec<f64> = these
                    .iter()
                    .zip(&all)
                    .map(|(r, a)| {
                        r["scored"]["bits"].as_f64().unwrap_or(0.0)
                            - a["scored"]["bits"].as_f64().unwrap_or(0.0)
                    })
                    .collect();
                let per: Vec<f64> = these
                    .iter()
                    .map(|r| {
                        r["asked"].as_f64().unwrap_or(0.0)
                            / r["compared"].as_f64().unwrap_or(1.0).max(1.0)
                    })
                    .collect();
                let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
                // Comparisons that changed nothing, over all comparisons, summed over the seeds.
                let (nothing, compared) = these.iter().fold((0.0, 0.0), |(n, c), r| {
                    (
                        n + r["unchanged"].as_f64().unwrap_or(0.0),
                        c + r["compared"].as_f64().unwrap_or(0.0),
                    )
                });
                let low = more.iter().copied().fold(f64::MAX, f64::min);
                let high = more.iter().copied().fold(f64::MIN, f64::max);
                println!(
                    "{kinds} kinds, {}, {row}: bits {:.3}, more than all {:+.3} [{low:+.3}, {high:+.3}], asked {:.1} per comparison",
                    if habits { "habits" } else { "random" },
                    mean(&bits),
                    mean(&more),
                    mean(&per)
                );
                if experiment() == 40 {
                    println!(
                        "  asked {:.3} per comparison; changed nothing {:.3} of comparisons",
                        mean(&per),
                        nothing / compared.max(1.0)
                    );
                }
                if experiment() >= 41 && row != "told" {
                    let field = |r: &Value, f: &str| r["scored"][f].as_f64().unwrap_or(0.0);
                    let of_all =
                        |f: &str| mean(&these.iter().map(|r| field(r, f)).collect::<Vec<_>>());
                    let peers = mean(
                        &these
                            .iter()
                            .map(|r| r["peers"].as_f64().unwrap_or(0.0))
                            .collect::<Vec<_>>(),
                    );
                    let sum = |f: &dyn Fn(&Value) -> f64| these.iter().map(|r| f(r)).sum::<f64>();
                    if experiment() >= 42 {
                        println!(
                            "  start of visits {:.3}, messages {:.3}, peers {:.1}; deliberated on {} letters, at {} near misses, over the seeds",
                            of_all("start"),
                            of_all("messages"),
                            peers,
                            sum(&|r| r["together"].as_f64().unwrap_or(0.0)),
                            sum(&|r| r["openings"][0].as_f64().unwrap_or(0.0))
                        );
                        if experiment() >= 43 {
                            println!(
                                "  own bits {:.3}; learned twice {} letters, over the seeds",
                                of_all("own"),
                                sum(&|r| r["dwelt"].as_f64().unwrap_or(0.0))
                            );
                        }
                        let surprising = sum(&|r| r["surprising"].as_f64().unwrap_or(0.0));
                        if experiment() >= 44 && surprising > 0.0 {
                            println!(
                                "  {surprising} of the letters learned twice had surprised it by the threshold themselves, over the seeds"
                            );
                        }
                    } else {
                        println!(
                            "  start of visits {:.3}, messages {:.3}, peers {:.1}; learned again {} times at {} near misses, over the seeds",
                            of_all("start"),
                            of_all("messages"),
                            peers,
                            sum(&|r| r["taught"].as_f64().unwrap_or(0.0)),
                            sum(&|r| r["openings"][0].as_f64().unwrap_or(0.0))
                        );
                    }
                    // Seed by seed, against the same row without learning again.
                    if let Some(base) = base(row) {
                        let bases = of(base);
                        let fields: &[&str] = if experiment() >= 43 {
                            &["bits", "own", "after", "start"]
                        } else {
                            &["bits", "after", "start"]
                        };
                        for &f in fields {
                            let name = match (f, experiment()) {
                                ("after", 42..) => "together",
                                _ => f,
                            };
                            let d: Vec<f64> = these
                                .iter()
                                .zip(&bases)
                                // Seeds with no lesson have no letters after one.
                                .filter(|(r, _)| f != "after" || field(r, "afters") > 0.0)
                                .map(|(r, b)| match f {
                                    // On the same letters, those after the lessons of this row.
                                    "after" => field(r, "after") - field(r, "base after"),
                                    _ => field(r, f) - field(b, f),
                                })
                                .collect();
                            // Rows with no letters read together have nothing to compare on them.
                            if d.is_empty() {
                                continue;
                            }
                            let m = mean(&d);
                            let sd = (d.iter().map(|x| (x - m) * (x - m)).sum::<f64>()
                                / (d.len().max(2) - 1) as f64)
                                .sqrt();
                            let low = d.iter().copied().fold(f64::MAX, f64::min);
                            let high = d.iter().copied().fold(f64::MIN, f64::max);
                            println!(
                                "  {name} against \"{base}\": {m:+.3} [{low:+.3}, {high:+.3}], sd {sd:.3}, lower in {} of {}",
                                d.iter().filter(|x| **x < 0.0).count(),
                                d.len()
                            );
                        }
                    }
                }
            }
        }
    }
    let seconds = started.elapsed().as_secs_f64();
    println!("{seconds:.0} s");
    println!("{}", write(&set, seconds, &results, true));
}

/// Of the page's name: none for experiment 39.
fn suffix() -> &'static str {
    match experiment() {
        40 => "-40",
        41 => "-41",
        42 => "-42",
        43 => "-43",
        44 => "-44",
        _ => "",
    }
}

/// Writes the page, which reloads itself until the run is done.
fn write(set: &str, seconds: f64, results: &[Value], done: bool) -> String {
    let (fades, weak) = scores();
    let data = json!({"set": set, "seconds": seconds, "visit": VISIT, "returns": RETURNS,
        "neighbours": NEIGHBOURS, "habit": HABIT, "experiment": experiment(), "fades": fades, "weak": weak,
        "done": done, "results": results});
    let page = include_str!("page.html").replace("/* data */ null", &data.to_string());
    let path = if set == "official" {
        format!("target/neighbours{}.html", suffix())
    } else {
        format!("target/neighbours-{set}{}.html", suffix())
    };
    std::fs::write(&path, page).expect("the page");
    path
}
