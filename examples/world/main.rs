//! Experiment 51: can SPIN link the words of French sentences to what it sees, in a small world of shapes and colours?
//!
//!     cargo run --release --example world -- [practice | rehearsal | official]
//!
//! Each course is a world of its own (`src/worlds/shapes.rs`): scenes of one to three shapes on a grid of 6 by 6, each
//! followed by a French sentence naming one of them, then a silence: "qq <what the retina hands over> qq il y a une
//! croix verte en haut à gauche. qq ". The retina hands over four marks for each coloured cell (its colour, the pattern
//! of its neighbours of the same colour, its row, its column), pseudo-words of consonants drawn again for each world.
//! One colour of each shape is never seen while learning: the pairs held. SPIN's peers read as in the chat's way of
//! dialogues: with no attention; with attention to the line before each turn as in experiment 49, saying no word of the
//! line again; with its odds multiplied rather than mixed (`SEEING`); and so while each sentence names a thing of
//! another scene (a control). Then it is asked, on copies: how many bits a sentence takes after its own scene and
//! after another; which of four scenes a sentence fits best; which colour, shape and quarter it names best after a
//! scene, against the three others; what it says after a scene of one thing. `THREADS` runs at a time (8); `TIMES`,
//! `COPY`, `EQUAL` settings (practice). Writes `target/world.json` and `target/world.html` (or
//! `target/world-practice.json`...).

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ludri::texts::attention::{Attending, SEEING};
use ludri::texts::peers::{ASKING, Asking, Peers};
use ludri::texts::reading::{
    ALPHABET, LETTERS, Odds, READING, Reader, Reads, bits, floored, letters,
};
use ludri::texts::words::{Chunking, STACKING, USUALLY, Wording, Words};
use ludri::worlds::shapes::{COLOURS, PLACES, Retina, SHAPES, SIDE, Scene, TEMPLATES, World, said};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

/// Scenes and their sentences read in each course.
const EPISODES: usize = 3_000;
/// Scenes asked of each count of things, of pairs seen; scenes of one thing of a pair held.
const TESTS: usize = 20;
const HELD: usize = 40;
/// Scenes of one thing after which SPIN says something, and letters it may say.
const SAMPLED: usize = 20;
const ANSWER: usize = 80;
/// The turn mark, as in the chat's dialogues.
const MARK: &str = "qq ";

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
    /// Each sentence read names a thing of another scene.
    blind: bool,
}

/// A scene asked about: the thing named, the way it is said, three other scenes that do not hold that shape of that
/// colour in that quarter, with as many things, and three more such scenes that hold another thing in that quarter.
struct Test {
    scene: Scene,
    named: usize,
    template: usize,
    others: Vec<Scene>,
    near: Vec<Scene>,
}

/// A world: what is read, with or without sentences of other scenes, the letters of sentences in it, and the tests.
struct Course {
    /// Scenes asked about of one, two and three things read during the course, and read with the same sentence.
    read: Vec<(usize, usize)>,
    seed: u64,
    retina: Retina,
    held: [usize; 4],
    text: Vec<u8>,
    sentences: Vec<bool>,
    blind: Vec<u8>,
    blind_sentences: Vec<bool>,
    seen: Vec<Test>,
    held_tests: Vec<Test>,
}

fn test(world: &mut World, scene: Scene) -> Test {
    let named = world.below(scene.things.len());
    let template = world.below(TEMPLATES);
    let thing = scene.things[named];
    let (mut others, mut near) = (Vec::new(), Vec::new());
    while others.len() < 3 {
        let other = world.scene(scene.things.len());
        if !other.holds(&thing) {
            others.push(other);
        }
    }
    while near.len() < 3 {
        let other = world.scene(scene.things.len());
        if !other.holds(&thing) && other.things.iter().any(|t| t.place == thing.place) {
            near.push(other);
        }
    }
    Test {
        scene,
        named,
        template,
        others,
        near,
    }
}

/// A sentence up to the end of a word of it, at its start or after a space.
fn through<'a>(sentence: &'a str, word: &str) -> &'a str {
    let at = if sentence.starts_with(word) {
        0
    } else {
        sentence
            .find(&format!(" {word}"))
            .map(|i| i + 1)
            .expect("the word named is in the sentence")
    };
    &sentence[..at + word.len()]
}

/// The same things, in any order.
fn same(a: &Scene, b: &Scene) -> bool {
    a.things.len() == b.things.len() && a.things.iter().all(|t| b.things.contains(t))
}

fn course(seed: u64) -> Course {
    let mut world = World::new(seed);
    let retina = Retina::drawn(seed ^ 0x5151);
    let episodes: Vec<(Scene, usize, usize)> = (0..EPISODES)
        .map(|_| {
            let count = 1 + world.below(3);
            let scene = world.scene(count);
            let named = world.below(scene.things.len());
            (scene, named, world.below(TEMPLATES))
        })
        .collect();
    // The text read: each scene, then a sentence naming one of its things, or a thing of a scene far from it.
    let text = |blind: bool| -> (Vec<u8>, Vec<bool>) {
        let (mut text, mut sentences) = (Vec::new(), Vec::new());
        for (e, (scene, _, _)) in episodes.iter().enumerate() {
            let (other, named, template) = &episodes[if blind {
                (e + EPISODES / 2) % EPISODES
            } else {
                e
            }];
            let line = letters(&format!("{MARK}{} {MARK}", retina.sees(scene)));
            sentences.extend(std::iter::repeat_n(false, line.len()));
            text.extend(line);
            let sentence = letters(&other.things[*named].said(*template));
            sentences.extend(std::iter::repeat_n(true, sentence.len()));
            text.extend(sentence);
            // A silence after it: a turn in which nothing is said, so that the next scene answers nothing.
            let silence = letters(&format!(" {MARK}"));
            sentences.extend(std::iter::repeat_n(false, silence.len()));
            text.extend(silence);
        }
        (text, sentences)
    };
    let (seeing, sentences) = text(false);
    let (blind, blind_sentences) = text(true);
    let mut seen = Vec::new();
    for count in 1..=3 {
        for _ in 0..TESTS {
            let scene = world.scene(count);
            seen.push(test(&mut world, scene));
        }
    }
    let mut held_tests = Vec::new();
    for _ in 0..HELD {
        let scene = world.held_scene();
        held_tests.push(test(&mut world, scene));
    }
    // How many scenes asked about were read during the course, and how many with the very same sentence.
    let read: Vec<(usize, usize)> = (1..=3)
        .map(|count| {
            let tests: Vec<&Test> = seen
                .iter()
                .filter(|t| t.scene.things.len() == count)
                .collect();
            let met = tests
                .iter()
                .filter(|t| episodes.iter().any(|e| same(&e.0, &t.scene)))
                .count();
            let said = tests
                .iter()
                .filter(|t| {
                    let sentence = t.scene.things[t.named].said(t.template);
                    episodes
                        .iter()
                        .any(|e| same(&e.0, &t.scene) && e.0.things[e.1].said(e.2) == sentence)
                })
                .count();
            (met, said)
        })
        .collect();
    Course {
        read,
        seed,
        retina,
        held: world.held,
        text: seeing,
        sentences,
        blind,
        blind_sentences,
        seen,
        held_tests,
    }
}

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
    Peers::new(
        Asking {
            relearns: 5.0,
            copies: false,
            ..ASKING
        },
        Box::new(stage),
    )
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

/// The measures of one scene asked about.
const MEASURES: [&str; 13] = [
    "own",
    "other",
    "choice",
    "colour",
    "colour_any",
    "shape",
    "shape_any",
    "place",
    "place_any",
    "near",
    "colour_drop",
    "shape_drop",
    "place_drop",
];

/// One course read by one row, then asked.
fn run(row: Row, course: &Course) -> Value {
    let began = std::time::Instant::now();
    let (text, sentences) = if row.blind {
        (&course.blind, &course.blind_sentences)
    } else {
        (&course.text, &course.sentences)
    };
    let mut r = spin(row);
    let (mut said_bits, mut seen_bits) = (Vec::new(), Vec::new());
    for (i, &l) in text.iter().enumerate() {
        let b = f64::from(bits(&r.expects(), l));
        if i >= text.len() / 2 {
            if sentences[i] {
                said_bits.push(b);
            } else {
                seen_bits.push(b);
            }
        }
        r.learns(l);
    }
    // A copy that read a scene and the mark of the turn after it; the bits a sentence takes on a copy of it.
    let after = |scene: &Scene| -> Box<dyn Reader + Send> {
        let mut copy = Reader::copy(&r);
        for l in letters(&format!("{MARK}{} {MARK}", course.retina.sees(scene))) {
            copy.expects();
            copy.reads(l);
        }
        copy
    };
    let cost = |state: &(dyn Reader + Send), sentence: &str| -> f64 {
        let mut copy = state.copy();
        letters(sentence)
            .iter()
            .map(|&l| {
                let b = f64::from(bits(&copy.expects(), l));
                copy.reads(l);
                b
            })
            .sum()
    };
    let judge = |t: &Test| -> [f64; 13] {
        let thing = t.scene.things[t.named];
        let state = after(&t.scene);
        let apart: Vec<_> = t.others.iter().map(&after).collect();
        let true_said = thing.said(t.template);
        let own = cost(&*state, &true_said);
        let others: Vec<f64> = apart.iter().map(|o| cost(&**o, &true_said)).collect();
        let near: Vec<f64> = t
            .near
            .iter()
            .map(|o| cost(&*after(o), &true_said))
            .collect();
        let length = letters(&true_said).len() as f64;
        // The ones of four found best: several tie when the scene changes nothing; the credit is then shared.
        let best = |scores: &[f64]| -> Vec<usize> {
            let least = scores.iter().copied().fold(f64::INFINITY, f64::min);
            (0..scores.len()).filter(|&k| scores[k] == least).collect()
        };
        let share = |chosen: &[usize], right: &dyn Fn(usize) -> bool| -> f64 {
            chosen.iter().filter(|&&k| right(k)).count() as f64 / chosen.len().max(1) as f64
        };
        // The true sentence, or the same with another colour, shape or quarter: the bits each takes after its own
        // scene; and, over its letters up to the end of the word named, how many fewer than after the three other
        // scenes on average, what seeing this scene adds whatever the habits of the sentences. The letters after
        // that word are left out: those of a pair never read start from odds so low that any lift lowers them much.
        let costs = |truth: usize,
                     sentence: &dyn Fn(usize) -> String,
                     word: &dyn Fn(usize) -> String|
         -> (Vec<f64>, Vec<f64>) {
            let sentences: Vec<String> = (0..4).map(sentence).collect();
            let after_own: Vec<f64> = (0..4)
                .map(|k| {
                    if k == truth {
                        own
                    } else {
                        cost(&*state, &sentences[k])
                    }
                })
                .collect();
            let drops: Vec<f64> = (0..4)
                .map(|k| {
                    let part = through(&sentences[k], &word(k));
                    let before: Vec<f64> = apart.iter().map(|o| cost(&**o, part)).collect();
                    cost(&*state, part) - mean(&before)
                })
                .collect();
            (after_own, drops)
        };
        let hue = |shape: usize, c: usize| {
            let (he, she) = COLOURS[c];
            if SHAPES[shape].1 { she } else { he }.to_string()
        };
        let (colour, colour_drop) = costs(
            thing.colour,
            &|c| said(thing.shape, c, thing.place, t.template),
            &|c| hue(thing.shape, c),
        );
        let (shape, shape_drop) = costs(
            thing.shape,
            &|s| said(s, thing.colour, thing.place, t.template),
            &|s| SHAPES[s].0.to_string(),
        );
        let (place, place_drop) = costs(
            thing.place,
            &|p| said(thing.shape, thing.colour, p, t.template),
            &|p| PLACES[p].to_string(),
        );
        let (colour, shape, place) = (best(&colour), best(&shape), best(&place));
        let things = &t.scene.things;
        // Its own scene is chosen of four if no other is cheaper, shared with those as cheap.
        let chosen = |rivals: &[f64]| -> f64 {
            if rivals.iter().any(|&o| o < own) {
                0.0
            } else {
                1.0 / (1 + rivals.iter().filter(|&&o| o == own).count()) as f64
            }
        };
        [
            own / length,
            others[0] / length,
            chosen(&others),
            share(&colour, &|c| c == thing.colour),
            share(&colour, &|c| things.iter().any(|x| x.colour == c)),
            share(&shape, &|s| s == thing.shape),
            share(&shape, &|s| things.iter().any(|x| x.shape == s)),
            share(&place, &|p| p == thing.place),
            share(&place, &|p| things.iter().any(|x| x.place == p)),
            chosen(&near),
            share(&best(&colour_drop), &|c| c == thing.colour),
            share(&best(&shape_drop), &|s| s == thing.shape),
            share(&best(&place_drop), &|p| p == thing.place),
        ]
    };
    let gathered = |tests: &[&Test]| -> Value {
        let judged: Vec<[f64; 13]> = tests.iter().map(|t| judge(t)).collect();
        let mut m = serde_json::Map::new();
        for (k, name) in MEASURES.iter().enumerate() {
            let v: Vec<f64> = judged.iter().map(|j| j[k]).collect();
            m.insert(name.to_string(), json!(mean(&v)));
        }
        m.insert("scenes".into(), json!(tests.len()));
        Value::Object(m)
    };
    let mut seen = serde_json::Map::new();
    for count in 1..=3 {
        let tests: Vec<&Test> = course
            .seen
            .iter()
            .filter(|t| t.scene.things.len() == count)
            .collect();
        seen.insert(count.to_string(), gathered(&tests));
    }
    let held = gathered(&course.held_tests.iter().collect::<Vec<_>>());
    // What it says after a scene of one thing: whether it names its colour, its shape and its quarter.
    let mut rng = StdRng::seed_from_u64(course.seed);
    let (mut colour, mut shape, mut place) = (0usize, 0usize, 0usize);
    let mut samples = Vec::new();
    let ones: Vec<&Test> = course
        .seen
        .iter()
        .filter(|t| t.scene.things.len() == 1)
        .take(SAMPLED)
        .collect();
    for t in &ones {
        let thing = t.scene.things[0];
        let mut copy = after(&t.scene);
        let mark = letters(MARK);
        let mut out = Vec::with_capacity(ANSWER);
        for _ in 0..ANSWER {
            let l = draw(&copy.expects(), &mut rng);
            copy.reads(l);
            out.push(l);
            if out.ends_with(&mark) {
                out.truncate(out.len() - mark.len());
                break;
            }
        }
        let text = spelled(&out);
        let words: Vec<&str> = text
            .split([' ', ',', '.'])
            .filter(|w| !w.is_empty())
            .collect();
        let has = |w: &str| words.contains(&w);
        colour += usize::from(has(COLOURS[thing.colour].0) || has(COLOURS[thing.colour].1));
        shape += usize::from(has(SHAPES[thing.shape].0));
        place += usize::from(
            PLACES[thing.place]
                .split(' ')
                .filter(|w| w.len() > 2)
                .all(has),
        );
        if samples.len() < 4 {
            let grid: Vec<Vec<i64>> = t
                .scene
                .grid()
                .iter()
                .map(|row| row.iter().map(|c| c.map_or(-1, |c| c as i64)).collect())
                .collect();
            samples
                .push(json!({"grid": grid, "truth": thing.said(t.template), "said": text.trim()}));
        }
    }
    // What attention foresees after the first scene asked about, and the signs after which words are cut.
    let foreseen: Vec<String> = after(&course.seen[0].scene)
        .foreseen()
        .iter()
        .take(8)
        .map(|(w, m)| format!("{} {m:.3}", spelled(w).trim()))
        .collect();
    let n = ones.len().max(1) as f64;
    json!({
        "row": row.name, "said_bits": mean(&said_bits), "seen_bits": mean(&seen_bits), "seen": seen, "held": held,
        "sampled": {"colour": colour as f64 / n, "shape": shape as f64 / n, "place": place as f64 / n},
        "samples": samples, "foreseen": foreseen.join(", "), "cuts": spelled(&r.cuts_after()),
        "peers": r.peers().0, "holds": r.holds(), "secs": began.elapsed().as_secs(),
    })
}

fn main() {
    let set = std::env::args().nth(1).unwrap_or_else(|| "official".into());
    // The first world of each set; worlds differ by their seed only.
    let (courses, first) = match set.as_str() {
        "practice" => (8, 0),
        "rehearsal" => (32, 100),
        "official" => (32, 1_000),
        _ => panic!("practice, rehearsal or official"),
    };
    // Attention as in experiment 49, saying no word of the line again; and its odds multiplied rather than mixed.
    let seeing = Attending {
        times: env("TIMES", SEEING.times),
        copy: env("COPY", SEEING.copy),
        equal: env("EQUAL", SEEING.equal),
        ..SEEING
    };
    let mixed = Attending {
        times: 0.0,
        ..seeing
    };
    let rows = [
        Row {
            name: "no attention",
            attending: None,
            blind: false,
        },
        Row {
            name: "attention mixed",
            attending: Some(mixed),
            blind: false,
        },
        Row {
            name: "attention multiplied",
            attending: Some(seeing),
            blind: false,
        },
        Row {
            name: "attention multiplied, sentences of other scenes",
            attending: Some(seeing),
            blind: true,
        },
    ];
    let courses: Vec<Course> = (0..courses).map(|k| course(first + k as u64)).collect();
    println!(
        "experiment 51: {} worlds (seeds {} to {}, marks drawn from the seed ^ 0x5151), {EPISODES} scenes read in each \
         with a sentence naming one of their things, then a silence; in the control, the sentence of the scene {} \
         scenes away; the last half scored on the letters of sentences; asked: {TESTS} scenes of each count of things \
         (1 to 3), {HELD} of one thing of a pair held, each with 3 other scenes and 3 with another thing in the same \
         quarter; {SAMPLED} answers of at most {ANSWER} letters, drawn at warmth 1; peers as in the chat's dialogues \
         (further 2, relearning at 5 bits, peers born new); attention with copy {}, equal {}, mixed with weight {} or \
         multiplied {} times, a turn with nothing said answering nothing, otherwise as in experiment 49",
        courses.len(),
        first,
        first + courses.len() as u64 - 1,
        EPISODES / 2,
        seeing.copy,
        seeing.equal,
        mixed.weight,
        seeing.times
    );
    for c in &courses {
        let held: Vec<String> = c
            .held
            .iter()
            .enumerate()
            .map(|(s, &col)| format!("{} {}", SHAPES[s].0, COLOURS[col].0))
            .collect();
        println!(
            "world {}: {} letters read, {} of sentences; pairs held: {}; marks of colours: {}; scenes asked about read \
             during the course (with the same sentence): 1 thing {} ({}), 2 things {} ({}), 3 things {} ({}) of {TESTS} \
             each",
            c.seed,
            c.text.len(),
            c.sentences.iter().filter(|&&s| s).count(),
            held.join(", "),
            (0..4)
                .map(|k| c.retina.colour(k).to_string())
                .collect::<Vec<_>>()
                .join(" "),
            c.read[0].0,
            c.read[0].1,
            c.read[1].0,
            c.read[1].1,
            c.read[2].0,
            c.read[2].1
        );
    }
    for count in 0..3 {
        let all = (courses.len() * TESTS).max(1) as f64;
        println!(
            "scenes of {} asked about, read during the course: {:.3}, with the same sentence: {:.3}",
            ["one thing", "two things", "three things"][count],
            courses.iter().map(|c| c.read[count].0).sum::<usize>() as f64 / all,
            courses.iter().map(|c| c.read[count].1).sum::<usize>() as f64 / all
        );
    }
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
                    let value = run(rows[r], &courses[c]);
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
    let num = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    for (course, rs) in courses.iter().zip(&results) {
        for r in rs {
            let part = |v: &Value| {
                format!(
                    "own {:.4}, other {:.4}, of four {:.3}, same quarter {:.3}, colour {:.3} ({:.3}), shape {:.3} \
                     ({:.3}), place {:.3} ({:.3}), by what seeing adds {:.3} {:.3} {:.3}",
                    num(&v["own"]),
                    num(&v["other"]),
                    num(&v["choice"]),
                    num(&v["near"]),
                    num(&v["colour"]),
                    num(&v["colour_any"]),
                    num(&v["shape"]),
                    num(&v["shape_any"]),
                    num(&v["place"]),
                    num(&v["place_any"]),
                    num(&v["colour_drop"]),
                    num(&v["shape_drop"]),
                    num(&v["place_drop"])
                )
            };
            println!(
                "world {}, {}: bits of sentences {:.4}, of scenes {:.4}; seen 1: {}; seen 2: {}; seen 3: {}; held: {}; \
                 said colour {:.2}, shape {:.2}, place {:.2}; {} peers; cuts after \"{}\"; foreseen: {}; {} s",
                course.seed,
                r["row"].as_str().unwrap_or(""),
                num(&r["said_bits"]),
                num(&r["seen_bits"]),
                part(&r["seen"]["1"]),
                part(&r["seen"]["2"]),
                part(&r["seen"]["3"]),
                part(&r["held"]),
                num(&r["sampled"]["colour"]),
                num(&r["sampled"]["shape"]),
                num(&r["sampled"]["place"]),
                r["peers"],
                r["cuts"].as_str().unwrap_or(""),
                r["foreseen"].as_str().unwrap_or(""),
                r["secs"]
            );
        }
    }
    // Summaries, from the values at full precision.
    let column = |k: usize, f: &dyn Fn(&Value) -> f64| -> Vec<f64> {
        results.iter().map(|rs| f(&rs[k])).collect()
    };
    type Part = dyn Fn(&Value) -> &Value;
    let groups: [(&str, &Part); 4] = [
        ("seen, 1 thing", &|v: &Value| &v["seen"]["1"]),
        ("seen, 2 things", &|v: &Value| &v["seen"]["2"]),
        ("seen, 3 things", &|v: &Value| &v["seen"]["3"]),
        ("held, 1 thing", &|v: &Value| &v["held"]),
    ];
    let mut summary = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let mut line = format!(
            "{}: bits of sentences {:.4}, of scenes {:.4}; said after a scene of one thing: colour {:.3}, shape {:.3}, \
             place {:.3}; courses with more than one peer: {}",
            row.name,
            mean(&column(k, &|v| num(&v["said_bits"]))),
            mean(&column(k, &|v| num(&v["seen_bits"]))),
            mean(&column(k, &|v| num(&v["sampled"]["colour"]))),
            mean(&column(k, &|v| num(&v["sampled"]["shape"]))),
            mean(&column(k, &|v| num(&v["sampled"]["place"]))),
            column(k, &|v| v["peers"].as_f64().unwrap_or(0.0))
                .iter()
                .filter(|&&p| p > 1.0)
                .count()
        );
        for (name, g) in &groups {
            let gap = column(k, &|v| num(&g(v)["own"]) - num(&g(v)["other"]));
            line += &format!(
                "\n  {name}: own scene against another {:+.4} bits per letter, sd {:.4}, lower in {} of {}; of four \
                 {:.3}, same quarter {:.3}; colour {:.3} (any present {:.3}), shape {:.3} ({:.3}), place {:.3} ({:.3}); \
                 by what seeing adds: colour {:.3}, shape {:.3}, place {:.3}",
                mean(&gap),
                sd(&gap),
                gap.iter().filter(|&&x| x < 0.0).count(),
                gap.len(),
                mean(&column(k, &|v| num(&g(v)["choice"]))),
                mean(&column(k, &|v| num(&g(v)["near"]))),
                mean(&column(k, &|v| num(&g(v)["colour"]))),
                mean(&column(k, &|v| num(&g(v)["colour_any"]))),
                mean(&column(k, &|v| num(&g(v)["shape"]))),
                mean(&column(k, &|v| num(&g(v)["shape_any"]))),
                mean(&column(k, &|v| num(&g(v)["place"]))),
                mean(&column(k, &|v| num(&g(v)["place_any"]))),
                mean(&column(k, &|v| num(&g(v)["colour_drop"]))),
                mean(&column(k, &|v| num(&g(v)["shape_drop"]))),
                mean(&column(k, &|v| num(&g(v)["place_drop"])))
            );
        }
        if k > 0 {
            let d = column(k, &|v| num(&v["said_bits"]));
            let base = column(0, &|v| num(&v["said_bits"]));
            let d: Vec<f64> = d.iter().zip(&base).map(|(a, b)| a - b).collect();
            line += &format!(
                "\n  bits of sentences against \"{}\": {:+.4}, sd {:.4}, lower in {} of {}",
                rows[0].name,
                mean(&d),
                sd(&d),
                d.iter().filter(|&&x| x < 0.0).count(),
                d.len()
            );
        }
        println!("{line}");
        summary.push(line);
    }
    // Attention multiplied against no attention and against its control, world by world.
    for (against, base) in [("no attention", 0), ("its control", 3)] {
        for (name, g) in &groups {
            let pick = |k: usize, f: &dyn Fn(&Value) -> f64| column(k, &|v| f(g(v)));
            let gap = |v: &Value| num(&v["own"]) - num(&v["other"]);
            let mut line = format!("{name}, attention multiplied against {against}:");
            let d: Vec<f64> = pick(2, &gap)
                .iter()
                .zip(&pick(base, &gap))
                .map(|(x, y)| x - y)
                .collect();
            line += &format!(
                " gap {:+.4}, sd {:.4}, lower in {} of {};",
                mean(&d),
                sd(&d),
                d.iter().filter(|&&x| x < 0.0).count(),
                d.len()
            );
            for m in [
                "choice",
                "near",
                "colour",
                "shape",
                "place",
                "colour_drop",
                "shape_drop",
                "place_drop",
            ] {
                let d: Vec<f64> = pick(2, &|v| num(&v[m]))
                    .iter()
                    .zip(&pick(base, &|v| num(&v[m])))
                    .map(|(x, y)| x - y)
                    .collect();
                line += &format!(
                    " {m} {:+.3} (higher in {})",
                    mean(&d),
                    d.iter().filter(|&&x| x > 0.0).count()
                );
            }
            println!("{line}");
            summary.push(line);
        }
        let said = |k: usize, m: &str| column(k, &|v| num(&v["sampled"][m]));
        let mut line =
            format!("said after a scene of one thing, attention multiplied against {against}:");
        for m in ["colour", "shape", "place"] {
            let d: Vec<f64> = said(2, m)
                .iter()
                .zip(&said(base, m))
                .map(|(x, y)| x - y)
                .collect();
            line += &format!(
                " {m} {:+.3} (higher in {})",
                mean(&d),
                d.iter().filter(|&&x| x > 0.0).count()
            );
        }
        println!("{line}");
        summary.push(line);
    }
    println!("{} s in all", started.elapsed().as_secs());
    let suffix = if set == "official" {
        String::new()
    } else {
        format!("-{set}")
    };
    let all = json!({"set": set, "results": results, "summary": summary});
    std::fs::write(
        format!("target/world{suffix}.json"),
        serde_json::to_string_pretty(&all).expect("json"),
    )
    .expect("writes the results");
    std::fs::write(
        format!("target/world{suffix}.html"),
        page(&set, &rows, &results, &summary),
    )
    .expect("writes the page");
}

/// A page with the summary and a few scenes, with what SPIN said after them.
fn page(set: &str, rows: &[Row], results: &[Vec<Value>], summary: &[String]) -> String {
    const FILLS: [&str; 4] = ["#d64541", "#3b6fd4", "#2e9e52", "#e6b422"];
    let mut scenes = String::new();
    for (k, row) in rows.iter().enumerate() {
        scenes += &format!("<h2>{}</h2><div class=\"scenes\">", row.name);
        for s in results[0][k]["samples"].as_array().into_iter().flatten() {
            let mut svg = format!(
                "<svg viewBox=\"0 0 {w} {w}\" width=\"120\" height=\"120\" role=\"img\"><rect width=\"{w}\" height=\"{w}\" \
                 class=\"ground\"/>",
                w = SIDE * 10
            );
            for (r, cells) in s["grid"].as_array().into_iter().flatten().enumerate() {
                for (c, cell) in cells.as_array().into_iter().flatten().enumerate() {
                    if let Some(colour) = cell.as_i64().filter(|&x| x >= 0) {
                        svg += &format!(
                            "<rect x=\"{}\" y=\"{}\" width=\"9\" height=\"9\" fill=\"{}\"/>",
                            c * 10,
                            r * 10,
                            FILLS[colour as usize]
                        );
                    }
                }
            }
            svg += "</svg>";
            scenes += &format!(
                "<figure>{svg}<figcaption><b>true:</b> {}<br><b>SPIN:</b> {}</figcaption></figure>",
                s["truth"].as_str().unwrap_or(""),
                s["said"].as_str().unwrap_or("")
            );
        }
        scenes += "</div>";
    }
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">\
         <title>Experiment 51</title><style>:root{{--bg:#fafaf7;--fg:#222;--ground:#eceae4}}\
         @media (prefers-color-scheme: dark){{:root{{--bg:#1c1c1a;--fg:#eee;--ground:#333}}}}\
         body{{background:var(--bg);color:var(--fg);font:15px/1.5 system-ui;margin:0 auto;max-width:1000px;padding:16px}}\
         pre{{white-space:pre-wrap;font-size:13px}}.scenes{{display:flex;flex-wrap:wrap;gap:16px}}\
         figure{{margin:0;width:220px}}.ground{{fill:var(--ground)}}</style></head><body>\
         <h1>Experiment 51: a small world of shapes and colours ({set})</h1>\
         <p>Scenes of the first world, and what SPIN said after them.</p>{scenes}<h2>Summary</h2><pre>{}</pre></body></html>",
        summary.join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_is_cut_after_the_word_named() {
        let first = said(1, 2, 0, 0);
        assert_eq!(first, "il y a une croix verte en haut à gauche.");
        assert_eq!(through(&first, "croix"), "il y a une croix");
        assert_eq!(through(&first, "verte"), "il y a une croix verte");
        assert_eq!(
            through(&first, "en haut à gauche"),
            "il y a une croix verte en haut à gauche"
        );
        let place_first = said(0, 1, 3, 2);
        assert_eq!(place_first, "en bas à droite, un carré bleu.");
        assert_eq!(through(&place_first, "en bas à droite"), "en bas à droite");
        assert_eq!(
            through(&place_first, "bleu"),
            "en bas à droite, un carré bleu"
        );
    }
}
