//! Experiment 38: can a reader find words by its own surprise, in a text without spaces, and read better with them?
//!
//!     cargo run --release --example words -- [texts folder] [practice | official]
//!
//! Each book is read without its spaces and signs, by a reader of letters alone, and by a second stage of words over
//! it, cut by the reader's surprise, by how unsure it was, at random, or where words began. Writes
//! `target/words.html` (or `target/words-practice.html`).

use std::collections::HashSet;
use std::thread;

use amibe_intelligente::texts::reading::{Counts, READING, Reader, Reads, bits, letters};
use amibe_intelligente::texts::words::{
    Chunking, Cutting, Signal, WORDING, Wording, Words, cuts, drawn, scored, spelled, spoken,
    unsure, whole,
};
use serde_json::{Value, json};

/// Letters read before anything is scored.
const WARM: usize = 50_000;
/// Cut where the surprise rises by more than 2 bits, or how unsure it was by more than 1.
const SURPRISE: Cutting = Cutting {
    signal: Signal::Surprise,
    rise: 2.0,
};
const UNSURE: Cutting = Cutting {
    signal: Signal::Unsure,
    rise: 1.0,
};
/// Random chunks are cut before a letter with this chance: about as often as by surprise, on practice.
const CHANCE: f64 = 0.2;

#[derive(Clone, Copy, Debug)]
enum Letters {
    Body,
    Counts(usize),
}

impl Letters {
    fn make(self) -> Box<dyn Reader + Send> {
        match self {
            Letters::Body => Box::new(Reads::new(READING)),
            Letters::Counts(order) => Box::new(Counts::new(order, 0.8, None, None)),
        }
    }

    fn name(self) -> String {
        match self {
            Letters::Body => "body".into(),
            Letters::Counts(order) => format!("counts of {order}"),
        }
    }
}

/// Reads all letters, each scored before it is learned, and returns the bits of each and how unsure it was.
fn read(reader: &mut dyn Reader, heard: &[u8]) -> (Vec<f32>, Vec<f32>) {
    let (mut surprise, mut doubt) = (
        Vec::with_capacity(heard.len()),
        Vec::with_capacity(heard.len()),
    );
    for &letter in heard {
        let odds = reader.expects();
        surprise.push(bits(&odds, letter));
        doubt.push(unsure(&odds));
        reader.learns(letter);
    }
    (surprise, doubt)
}

fn mean(xs: &[f32]) -> f64 {
    xs[WARM..].iter().map(|&x| f64::from(x)).sum::<f64>() / (xs.len() - WARM) as f64
}

/// Random cuts before letters, with this chance.
fn random(n: usize, chance: f64, seed: u64) -> Vec<bool> {
    let mut state = seed;
    (0..n)
        .map(|i| i == 0 || drawn(&mut state) < chance)
        .collect()
}

fn book(folder: &str, id: &str) -> Value {
    let text =
        letters(&std::fs::read_to_string(format!("{folder}/{id}.txt")).expect("cleaned texts"));
    let (heard, starts) = spoken(&text);
    let real: HashSet<String> = spelled(&text)
        .split([' ', '.', ',', '\''])
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect();
    let words = starts[WARM..].iter().filter(|&&s| s).count();
    let (heard, starts, real) = (&heard, &starts, &real);
    let rows: Vec<Value> = thread::scope(|scope| {
        let mut jobs = Vec::new();
        for inner in [Letters::Body, Letters::Counts(5), Letters::Counts(8)] {
            jobs.push(scope.spawn(move || {
                // The reader of letters alone, then its stages, some of which need where it cut.
                let mut reader = inner.make();
                let (surprise, doubt) = read(reader.as_mut(), heard);
                let mut cut_rows = Vec::new();
                for (rule, p, signal) in [("surprise", SURPRISE, &surprise), ("unsure", UNSURE, &doubt)] {
                    let cut = cuts(p, signal);
                    let rate = cut[WARM..].iter().filter(|&&c| c).count() as f64 / (heard.len() - WARM) as f64;
                    let chance = random(heard.len(), rate, 7);
                    let ([pr, rc, f], [w, _, _]) = (scored(&cut, starts, WARM), whole(&cut, starts, WARM));
                    let ([rp, rr, rf], [rw, _, _]) = (scored(&chance, starts, WARM), whole(&chance, starts, WARM));
                    cut_rows.push(json!({"reader": inner.name(), "rule": rule, "rate": rate,
                        "precision": pr, "recall": rc, "f1": f, "words": w,
                        "random": {"precision": rp, "recall": rr, "f1": rf, "words": rw}}));
                }
                let mut rows = vec![json!({"reader": inner.name(), "stage": "alone", "bits": mean(&surprise),
                    "holds": reader.holds(), "work": reader.work(), "cuts": cut_rows})];
                if matches!(inner, Letters::Counts(8)) {
                    return rows;
                }
                // Cuts by surprise, one letter later: as many, as far apart, in the wrong place.
                let cut = cuts(SURPRISE, &surprise);
                let shifted: Vec<bool> = (0..cut.len()).map(|i| i > 0 && cut[i - 1]).collect();
                let stages: Vec<(&str, Chunking)> = vec![
                    ("surprise", Chunking::Signal(SURPRISE)),
                    ("surprise, no cell before", Chunking::Signal(SURPRISE)),
                    ("unsure", Chunking::Signal(UNSURE)),
                    ("random", Chunking::Random(CHANCE, 1)),
                    ("surprise, one letter later", Chunking::Told(shifted)),
                    ("counts of 5 over it, no chunks", Chunking::Sliding(5)),
                    ("told", Chunking::Told(starts.clone())),
                ];
                let stage_rows: Vec<Value> = thread::scope(|scope| {
                    let jobs: Vec<_> = stages
                        .into_iter()
                        .map(|(stage, chunking)| {
                            scope.spawn(move || {
                                // Without cells, no chunk counts what follows it.
                                let p = if stage.ends_with("no cell before") {
                                    Wording { born: u32::MAX, ..WORDING }
                                } else {
                                    WORDING
                                };
                                let has_cells = p.born != u32::MAX && !matches!(chunking, Chunking::Sliding(_));
                                let mut words = Words::new(p, inner.make(), chunking);
                                let (bits, _) = read(&mut words, heard);
                                let cells = words.cells();
                                let long: Vec<&(Vec<u8>, u32)> = cells.iter().filter(|(c, _)| c.len() >= 2).collect();
                                let share = |k: usize| {
                                    let k = k.min(long.len());
                                    long[..k].iter().filter(|(c, _)| real.contains(&spelled(c))).count() as f64
                                        / k.max(1) as f64
                                };
                                let top: Vec<String> = cells.iter().take(40).map(|(c, _)| spelled(c)).collect();
                                json!({"reader": inner.name(), "stage": stage, "bits": mean(&bits),
                                    "holds": words.holds(), "work": words.work(), "chunks": words.chunked(),
                                    "cells": has_cells.then_some(cells.len()),
                                    "real100": has_cells.then(|| share(100)), "real1000": has_cells.then(|| share(1000)),
                                    "top": top.join(" ")})
                            })
                        })
                        .collect();
                    jobs.into_iter().map(|job| job.join().expect("a stage")).collect()
                });
                rows.extend(stage_rows);
                rows
            }));
        }
        jobs.into_iter()
            .flat_map(|job| job.join().expect("a reader"))
            .collect()
    });
    json!({"book": id, "letters": heard.len(), "per_word": (heard.len() - WARM) as f64 / words as f64, "rows": rows})
}

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().unwrap_or_else(|| "target/texts".into());
    let set = args.next().unwrap_or_else(|| "official".into());
    // French adventure, French children, English adventure, English children.
    let books: Vec<&str> = match set.as_str() {
        "practice" => vec!["4791", "12993", "2852", "1874"],
        // The official books of experiment 33, never read before for words.
        "official" => vec![
            "5097", "14287", "13456", "12979", "244", "108", "770", "836",
        ],
        _ => panic!("practice or official"),
    };
    let started = std::time::Instant::now();
    let results: Vec<Value> = thread::scope(|scope| {
        let jobs: Vec<_> = books
            .iter()
            .map(|&id| scope.spawn(|| book(&folder, id)))
            .collect();
        jobs.into_iter()
            .map(|job| job.join().expect("a book"))
            .collect()
    });
    let seconds = started.elapsed().as_secs_f64();
    for b in &results {
        println!(
            "{} ({} letters, {:.2} a word):",
            b["book"],
            b["letters"],
            b["per_word"].as_f64().unwrap()
        );
        for r in b["rows"].as_array().unwrap() {
            print!(
                "  {} {}: {:.3} bits/letter",
                r["reader"].as_str().unwrap(),
                r["stage"].as_str().unwrap(),
                r["bits"].as_f64().unwrap()
            );
            if let Some(cells) = r.get("cells").filter(|c| !c.is_null()) {
                print!(
                    "; {cells} cells, real {:.2} of 100, {:.2} of 1000",
                    r["real100"].as_f64().unwrap(),
                    r["real1000"].as_f64().unwrap()
                );
            }
            println!();
            for c in r
                .get("cuts")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let f = |v: &Value, k: &str| v[k].as_f64().unwrap();
                println!(
                    "    cut by {}: rate {:.3}, P {:.3} R {:.3} F1 {:.3} words {:.3} | random P {:.3} R {:.3} F1 {:.3} words {:.3}",
                    c["rule"].as_str().unwrap(),
                    f(c, "rate"),
                    f(c, "precision"),
                    f(c, "recall"),
                    f(c, "f1"),
                    f(c, "words"),
                    f(&c["random"], "precision"),
                    f(&c["random"], "recall"),
                    f(&c["random"], "f1"),
                    f(&c["random"], "words")
                );
            }
        }
    }
    println!("{seconds:.0} s");
    let data = json!({"set": set, "seconds": seconds, "books": results});
    let page = include_str!("page.html").replace("/* data */ null", &data.to_string());
    let path = if set == "official" {
        "target/words.html".to_string()
    } else {
        format!("target/words-{set}.html")
    };
    std::fs::write(&path, page).expect("the page");
    println!("{path}");
}
