//! Reading, letter by letter: each reader says how likely each letter is to come next, then sees it.
//!
//! The body keeps memories of the contexts it meets, as the one of [`crate::worlds::physics`] does of what it smells. Each
//! memory belongs to one letter, the last one read, and has links from what it reads to each letter that may come.
//! Each of these corrects its links by its own error. Its rivals count what came after each context, or are a small
//! network. Any of them may sort texts: keep a reader for each kind of text it finds, from how often letters come.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Letters, accents, a space and three signs. All else is dropped before reading.
pub const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyzéèêàâçùûîôëïœ .,'";
pub const LETTERS: usize = 43;

/// The places of these letters in [`ALPHABET`]. Panics on any other.
pub fn letters(text: &str) -> Vec<u8> {
    let alphabet: Vec<char> = ALPHABET.chars().collect();
    assert_eq!(alphabet.len(), LETTERS);
    text.chars()
        .map(|c| {
            alphabet
                .iter()
                .position(|&a| a == c)
                .expect("a letter of the alphabet") as u8
        })
        .collect()
}

pub type Odds = [f32; LETTERS];

/// All readers are scored on these odds: a letter is never given less than 1 chance in 43,000.
pub fn floored(odds: &Odds) -> Odds {
    odds.map(|odds| 0.999 * odds + 0.001 / LETTERS as f32)
}

/// Bits it takes to tell this letter, with these odds.
pub fn bits(odds: &Odds, letter: u8) -> f32 {
    -floored(odds)[letter as usize].log2()
}

pub trait Reader {
    /// How likely each letter is to come next. They add up to 1.
    fn expects(&mut self) -> Odds;
    /// The letter that came, from which it learns.
    fn learns(&mut self, letter: u8);
    /// The letter that came, from which it learns nothing.
    fn reads(&mut self, letter: u8);
    /// The letter that came, from which it learns, aiming at these odds rather than at the letter alone: at what
    /// another reader expected, mixed with the letter. Only bodies can, for now.
    fn learns_towards(&mut self, letter: u8, aim: &Odds) {
        let _ = (letter, aim);
        unimplemented!("only bodies learn towards odds");
    }
    /// Goes back to where a text begins, keeping all it learned: to read letters again from the start of a window.
    /// Only bodies can, for now.
    fn rewinds(&mut self) {
        unimplemented!("only bodies go back");
    }
    /// Learns the letter twice at the same place, then moves on, as after learning it once. Only bodies can, for now.
    fn learns_twice(&mut self, letter: u8) {
        let _ = letter;
        unimplemented!("only bodies learn twice");
    }
    /// Marks where it is in the text, to go back there after reading on for a while. Only bodies can, for now.
    fn marks(&mut self) {
        unimplemented!("only bodies mark their place");
    }
    /// Goes back to where it marked its place, keeping all it learned: as if it had not read on since.
    fn returns(&mut self) {
        unimplemented!("only bodies go back to their place");
    }
    /// Numbers it holds.
    fn holds(&self) -> usize;
    /// A copy, to be asked without changing this one.
    fn copy(&self) -> Box<dyn Reader + Send>;
    /// Products it takes to expect, then learn, the next letter, as it is now.
    fn work(&self) -> usize;
    /// Products it takes to expect the next letter without learning it, as it is now.
    fn tastes(&self) -> usize {
        self.work()
    }
    /// Kinds of text it found.
    fn sorted(&self) -> usize {
        1
    }
    /// Letters and answers its parts sent each other, since it began.
    fn messages(&self) -> u64 {
        0
    }
    /// Which of its parts reads now.
    fn speaking(&self) -> usize {
        0
    }
    /// It will not be asked for a while: it may put away what it holds, and wake when it is asked again.
    fn sleeps(&mut self) {}
    /// Notes its parts sent on a wire, their bytes, and bytes of parts moved whole, since it began.
    fn traffic(&self) -> [u64; 3] {
        [0; 3]
    }
    /// A copy of the part that read first, if it has parts.
    fn first(&self) -> Option<Box<dyn Reader + Send>> {
        None
    }
    /// Chunks it keeps as words, the most met first, with the times each was met, if it has a stage of words.
    fn words(&self) -> Vec<(Vec<u8>, u32)> {
        Vec::new()
    }
    /// Signs after which it cuts words, if it learned them.
    fn cuts_after(&self) -> Vec<u8> {
        Vec::new()
    }
    /// Words after which it ends a phrase, the most met first, if it has phrases.
    fn ends_phrases(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }
    /// For each last sign of its words, the words that ended with it and the phrases that ended after them.
    fn phrase_counts(&self) -> Vec<(u64, u64)> {
        Vec::new()
    }
    /// The words of the line it attends to, with their weights, if it attends.
    fn attended(&self) -> Vec<(Vec<u8>, f32)> {
        Vec::new()
    }
    /// The words it foresees in the turn begun, with their masses, the heaviest first, if it attends.
    fn foreseen(&self) -> Vec<(Vec<u8>, f32)> {
        Vec::new()
    }
    /// Its placed words, each with its nearest words, if it places its words.
    fn neighbours(&self) -> Vec<(Vec<u8>, Vec<Vec<u8>>)> {
        Vec::new()
    }
    /// Times it placed its words, and the share of words whose family changed between two placings in a row.
    fn placing(&self) -> (u32, f64) {
        (0, 0.0)
    }
}

/// A boxed reader reads as the reader inside it.
impl Reader for Box<dyn Reader + Send> {
    fn expects(&mut self) -> Odds {
        (**self).expects()
    }
    fn learns(&mut self, letter: u8) {
        (**self).learns(letter)
    }
    fn reads(&mut self, letter: u8) {
        (**self).reads(letter)
    }
    fn learns_towards(&mut self, letter: u8, aim: &Odds) {
        (**self).learns_towards(letter, aim)
    }
    fn rewinds(&mut self) {
        (**self).rewinds()
    }
    fn learns_twice(&mut self, letter: u8) {
        (**self).learns_twice(letter)
    }
    fn marks(&mut self) {
        (**self).marks()
    }
    fn returns(&mut self) {
        (**self).returns()
    }
    fn holds(&self) -> usize {
        (**self).holds()
    }
    fn copy(&self) -> Box<dyn Reader + Send> {
        (**self).copy()
    }
    fn work(&self) -> usize {
        (**self).work()
    }
    fn tastes(&self) -> usize {
        (**self).tastes()
    }
    fn sorted(&self) -> usize {
        (**self).sorted()
    }
    fn messages(&self) -> u64 {
        (**self).messages()
    }
    fn speaking(&self) -> usize {
        (**self).speaking()
    }
    fn sleeps(&mut self) {
        (**self).sleeps()
    }
    fn traffic(&self) -> [u64; 3] {
        (**self).traffic()
    }
    fn first(&self) -> Option<Box<dyn Reader + Send>> {
        (**self).first()
    }
    fn words(&self) -> Vec<(Vec<u8>, u32)> {
        (**self).words()
    }
    fn cuts_after(&self) -> Vec<u8> {
        (**self).cuts_after()
    }
    fn ends_phrases(&self) -> Vec<Vec<u8>> {
        (**self).ends_phrases()
    }
    fn phrase_counts(&self) -> Vec<(u64, u64)> {
        (**self).phrase_counts()
    }
    fn attended(&self) -> Vec<(Vec<u8>, f32)> {
        (**self).attended()
    }
    fn foreseen(&self) -> Vec<(Vec<u8>, f32)> {
        (**self).foreseen()
    }
    fn neighbours(&self) -> Vec<(Vec<u8>, Vec<Vec<u8>>)> {
        (**self).neighbours()
    }
    fn placing(&self) -> (u32, f64) {
        (**self).placing()
    }
}

/// How the body reads.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// How fast links follow errors.
    pub rate: f32,
    /// Share of the trace of past letters kept at each letter.
    pub fades: f32,
    /// How far a context may be from a memory of its letter to belong to it.
    pub near: f32,
    /// Memories of each letter, at most.
    pub most: usize,
    /// How many memories are asked at once.
    pub asks: usize,
    /// How much the letter before the one before is felt, and for how much it counts in a context.
    pub earlier: f32,
}

/// The best of those tried on practice texts.
pub const READING: Reading = Reading {
    rate: 2.0,
    fades: 0.5,
    near: 0.6,
    most: 64,
    asks: 3,
    earlier: 1.0,
};

/// What it reads, from which it learns: the two letters before the last one, and what fades of those before.
pub const INPUTS: usize = 3 * LETTERS + 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Memory {
    /// The context it was made of.
    context: Vec<f32>,
    /// `[letter that may come][input]`.
    links: Vec<Vec<f32>>,
}

/// A body that reads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reads {
    p: Reading,
    /// By last letter.
    memories: Vec<Vec<Memory>>,
    last: u8,
    before: u8,
    earlier: u8,
    trace: Vec<f32>,
    /// Where it was in the text when it marked its place: the last three letters and the trace.
    #[serde(skip)]
    mark: Option<(u8, u8, u8, Vec<f32>)>,
}

impl Reads {
    pub fn new(p: Reading) -> Self {
        Self {
            p,
            memories: vec![Vec::new(); LETTERS],
            last: 26,
            before: 26,
            earlier: 26,
            trace: vec![0.0; LETTERS],
            mark: None,
        }
    }

    pub fn memories(&self) -> usize {
        self.memories.iter().map(Vec::len).sum()
    }

    fn inputs(&self) -> [f32; INPUTS] {
        let mut inputs = [0.0; INPUTS];
        inputs[self.before as usize] = 1.0;
        inputs[LETTERS + self.earlier as usize] = self.p.earlier;
        inputs[2 * LETTERS..3 * LETTERS].copy_from_slice(&self.trace);
        inputs[INPUTS - 1] = 1.0;
        inputs
    }

    /// The nearest memories of the last letter, and their share in the answer.
    fn nearest(&self, inputs: &[f32; INPUTS]) -> Vec<(usize, f32, f32)> {
        let mine = &self.memories[self.last as usize];
        let mut best: Vec<(usize, f32, f32)> = Vec::with_capacity(self.p.asks + 1);
        for (one, memory) in mine.iter().enumerate() {
            let far: f32 = memory
                .context
                .iter()
                .zip(inputs)
                .map(|(a, b)| (a - b) * (a - b))
                .sum();
            if best.len() < self.p.asks || far < best[best.len() - 1].1 {
                let at = best.partition_point(|other| other.1 <= far);
                best.insert(at, (one, far, 0.0));
                best.truncate(self.p.asks);
            }
        }
        for one in &mut best {
            one.1 = one.1.sqrt();
            one.2 = 1.0 / (one.1 + 0.05).powi(2);
        }
        let all: f32 = best.iter().map(|one| one.2).sum();
        best.iter_mut().for_each(|one| one.2 /= all);
        best
    }

    fn odds(&self, asked: &[(usize, f32, f32)], inputs: &[f32; INPUTS]) -> Odds {
        let mine = &self.memories[self.last as usize];
        let mut sway = [0.0; LETTERS];
        for &(one, _, share) in asked {
            for (sway, links) in sway.iter_mut().zip(&mine[one].links) {
                *sway += share * links.iter().zip(inputs).map(|(a, b)| a * b).sum::<f32>();
            }
        }
        let most = sway.iter().copied().fold(f32::MIN, f32::max);
        let odds = sway.map(|sway| (sway - most).exp());
        let all: f32 = odds.iter().sum();
        odds.map(|odds| odds / all)
    }

    fn moves_on(&mut self, letter: u8) {
        for (place, trace) in self.trace.iter_mut().enumerate() {
            *trace *= self.p.fades;
            if place == self.earlier as usize {
                *trace += 1.0 - self.p.fades;
            }
        }
        self.earlier = self.before;
        self.before = self.last;
        self.last = letter;
    }
}

impl Reader for Reads {
    fn expects(&mut self) -> Odds {
        let inputs = self.inputs();
        self.odds(&self.nearest(&inputs), &inputs)
    }

    fn learns(&mut self, letter: u8) {
        self.aims(letter, None);
    }

    fn learns_towards(&mut self, letter: u8, aim: &Odds) {
        self.aims(letter, Some(aim));
    }

    fn learns_twice(&mut self, letter: u8) {
        let place = (self.last, self.before, self.earlier, self.trace.clone());
        self.aims(letter, None);
        (self.last, self.before, self.earlier, self.trace) = place;
        self.aims(letter, None);
    }

    fn rewinds(&mut self) {
        self.last = 26;
        self.before = 26;
        self.earlier = 26;
        self.trace.iter_mut().for_each(|trace| *trace = 0.0);
    }

    fn marks(&mut self) {
        self.mark = Some((self.last, self.before, self.earlier, self.trace.clone()));
    }

    fn returns(&mut self) {
        let (last, before, earlier, trace) = self.mark.take().expect("a place marked");
        self.last = last;
        self.before = before;
        self.earlier = earlier;
        self.trace = trace;
    }

    fn reads(&mut self, letter: u8) {
        self.moves_on(letter);
    }

    fn holds(&self) -> usize {
        self.memories() * (LETTERS * INPUTS + INPUTS)
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(self.clone())
    }

    fn work(&self) -> usize {
        let mine = self.memories[self.last as usize].len();
        let asked = self.p.asks.min(mine);
        // To find the memories, then to expect, then to learn.
        mine * INPUTS + 2 * asked * LETTERS * INPUTS
    }

    fn tastes(&self) -> usize {
        let mine = self.memories[self.last as usize].len();
        mine * INPUTS + self.p.asks.min(mine) * LETTERS * INPUTS
    }
}

impl Reads {
    /// Learns the letter that came, aiming at these odds if any, else at the letter alone.
    fn aims(&mut self, letter: u8, aim: Option<&Odds>) {
        let inputs = self.inputs();
        let mut asked = self.nearest(&inputs);
        let mine = &mut self.memories[self.last as usize];
        if asked.first().is_none_or(|one| one.1 > self.p.near) && mine.len() < self.p.most {
            // Starts from what the nearest one knows.
            let links = asked
                .first()
                .map_or(vec![vec![0.0; INPUTS]; LETTERS], |one| {
                    mine[one.0].links.clone()
                });
            mine.push(Memory {
                context: inputs.to_vec(),
                links,
            });
            asked = self.nearest(&inputs);
        }
        let odds = self.odds(&asked, &inputs);
        let strength: f32 = inputs.iter().map(|one| one * one).sum();
        let mine = &mut self.memories[self.last as usize];
        for &(one, _, share) in &asked {
            for (to, links) in mine[one].links.iter_mut().enumerate() {
                let wanted = aim.map_or(f32::from(to == letter as usize), |aim| aim[to]);
                let error = wanted - odds[to];
                let step = self.p.rate * share * error / strength;
                for (link, input) in links.iter_mut().zip(&inputs) {
                    *link += step * input;
                }
            }
        }
        self.moves_on(letter);
    }
}

/// How a reader finds by itself which kind of text it reads, from how often each letter came lately.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sorting {
    /// Kinds of text it may keep apart, at most.
    pub kinds: usize,
    /// Weight of a letter in how often each letter came lately.
    pub lately: f32,
    /// How far, adding the differences of all letters, what came lately may be from a kind to belong to it.
    pub apart: f32,
    /// Letters in a row unlike all known kinds before a new one is made.
    pub patience: u32,
    /// A new kind starts from a copy of the reader it was using; otherwise, from a newborn.
    pub copies: bool,
}

/// Set from how far apart the letters of the practice texts are.
pub const SORTING: Sorting = Sorting {
    kinds: 4,
    lately: 0.001,
    apart: 0.2,
    patience: 300,
    copies: true,
};

/// Share of the gap that a kind of text closes at each letter, between how often letters come in it and what came
/// lately, while the reader takes the text for this kind, once the kind is no longer young.
const FOLLOWS: f32 = 1e-4;

/// Any reader, with a reader of its own for each kind of text it finds. Only the one of the kind it takes the text
/// for expects and learns; the others read along, so that they know the last letters when their kind comes back.
pub struct Sorts {
    p: Sorting,
    readers: Vec<Box<dyn Reader + Send>>,
    /// How often each letter came in each kind, and letters read while the text was taken for it.
    often: Vec<Vec<f32>>,
    read: Vec<u64>,
    /// The kind it takes this text for.
    now: usize,
    lately: Vec<f32>,
    /// Letters in a row unlike all kinds it knows.
    strange: u32,
    age: u64,
    newborn: Box<dyn Reader + Send>,
}

impl Sorts {
    pub fn new(p: Sorting, reader: Box<dyn Reader + Send>) -> Self {
        Self {
            p,
            newborn: reader.copy(),
            readers: vec![reader],
            often: vec![vec![0.0; LETTERS]],
            read: vec![0],
            now: 0,
            lately: vec![0.0; LETTERS],
            strange: 0,
            age: 0,
        }
    }

    /// Kinds of text it knows, and the one it takes this text for.
    pub fn kinds(&self) -> (usize, usize) {
        (self.readers.len(), self.now)
    }

    /// How often letters came lately is known only after this many.
    fn warm(&self) -> u64 {
        (3.0 / self.p.lately) as u64
    }

    /// Finds which kind of text this is. If it learns, it may make a new kind.
    fn sorts(&mut self, letter: u8, learns: bool) {
        let p = self.p;
        for (place, often) in self.lately.iter_mut().enumerate() {
            *often *= 1.0 - p.lately;
            if place == letter as usize {
                *often += p.lately;
            }
        }
        self.age += 1;
        if p.kinds < 2 || self.age < self.warm() {
            return;
        }
        if self.age == self.warm() {
            self.often[0] = self.lately.clone();
        }
        let (nearest, gap) = self
            .often
            .iter()
            .map(|often| {
                often
                    .iter()
                    .zip(&self.lately)
                    .map(|(a, b)| (a - b).abs())
                    .sum::<f32>()
            })
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("one kind at least");
        if gap <= p.apart {
            self.now = nearest;
            self.strange = 0;
            // A kind follows what its texts are like: fast while it is young, as what came lately may still be
            // moving, then slowly.
            let follows = if self.read[nearest] < self.warm() {
                3.0 * p.lately
            } else {
                FOLLOWS
            };
            self.read[nearest] += 1;
            for (often, lately) in self.often[nearest].iter_mut().zip(&self.lately) {
                *often += follows * (lately - *often);
            }
            return;
        }
        self.strange += 1;
        if learns && self.strange > p.patience && self.readers.len() < p.kinds {
            let reader = if p.copies {
                self.readers[self.now].copy()
            } else {
                self.newborn.copy()
            };
            self.readers.push(reader);
            self.often.push(self.lately.clone());
            self.read.push(0);
            self.now = self.readers.len() - 1;
            self.strange = 0;
        }
    }
}

impl Reader for Sorts {
    fn expects(&mut self) -> Odds {
        self.readers[self.now].expects()
    }

    fn learns(&mut self, letter: u8) {
        for (kind, reader) in self.readers.iter_mut().enumerate() {
            if kind == self.now {
                reader.learns(letter);
            } else {
                reader.reads(letter);
            }
        }
        self.sorts(letter, true);
    }

    fn reads(&mut self, letter: u8) {
        self.readers
            .iter_mut()
            .for_each(|reader| reader.reads(letter));
        self.sorts(letter, false);
    }

    fn holds(&self) -> usize {
        let readers: usize = self.readers.iter().map(|reader| reader.holds()).sum();
        readers + self.often.len() * LETTERS
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(Sorts {
            p: self.p,
            readers: self.readers.iter().map(|reader| reader.copy()).collect(),
            often: self.often.clone(),
            read: self.read.clone(),
            now: self.now,
            lately: self.lately.clone(),
            strange: self.strange,
            age: self.age,
            newborn: self.newborn.copy(),
        })
    }

    fn work(&self) -> usize {
        // How often letters came lately, how far it is from each kind, then the reader of this kind.
        LETTERS + self.often.len() * LETTERS + self.readers[self.now].work()
    }

    fn sorted(&self) -> usize {
        self.readers.len()
    }

    fn speaking(&self) -> usize {
        self.now
    }
}

/// Counts what came after each of the last few letters, and mixes the longer contexts with the shorter ones.
#[derive(Debug, Clone, PartialEq)]
pub struct Counts {
    /// Longest context, in letters.
    pub order: usize,
    /// What is taken from each count, to leave room for what was never seen.
    pub discount: f32,
    /// If any, contexts share this many places, and those that fall on the same one are counted together.
    pub places: Option<usize>,
    /// If any, the counts of a context are halved when they add up to more than this: what came lately weighs more.
    pub most: Option<u32>,
    seen: Vec<HashMap<u64, [u32; LETTERS]>>,
    past: Vec<u8>,
}

impl Counts {
    pub fn new(order: usize, discount: f32, places: Option<usize>, most: Option<u32>) -> Self {
        Self {
            order,
            discount,
            places,
            most,
            seen: vec![HashMap::new(); order + 1],
            past: Vec::new(),
        }
    }

    fn key(&self, length: usize) -> u64 {
        let context = &self.past[self.past.len() - length..];
        let key = context.iter().fold(length as u64, |key, &letter| {
            key * 64 + u64::from(letter) + 1
        });
        match self.places {
            // Mixed, so that near contexts do not all fall together.
            Some(places) => key.wrapping_mul(0x9e37_79b9_7f4a_7c15) % places as u64,
            None => key,
        }
    }

    fn lengths(&self) -> std::ops::RangeInclusive<usize> {
        0..=self.order.min(self.past.len())
    }
}

impl Reader for Counts {
    fn expects(&mut self) -> Odds {
        let mut odds = [1.0 / LETTERS as f32; LETTERS];
        for length in self.lengths() {
            let Some(counts) = self.seen[length].get(&self.key(length)) else {
                continue;
            };
            let all: u32 = counts.iter().sum();
            let kinds = counts.iter().filter(|&&n| n > 0).count() as f32;
            let left = self.discount * kinds / all as f32;
            odds = std::array::from_fn(|i| {
                (counts[i] as f32 - self.discount).max(0.0) / all as f32 + left * odds[i]
            });
        }
        odds
    }

    fn learns(&mut self, letter: u8) {
        for length in self.lengths() {
            let key = self.key(length);
            let counts = self.seen[length].entry(key).or_insert([0; LETTERS]);
            counts[letter as usize] += 1;
            if let Some(most) = self.most
                && counts.iter().sum::<u32>() > most
            {
                // Rounded up, so that what was seen is not forgotten all at once.
                counts
                    .iter_mut()
                    .for_each(|count| *count = count.div_ceil(2));
            }
        }
        self.reads(letter);
    }

    fn reads(&mut self, letter: u8) {
        self.past.push(letter);
        if self.past.len() > 2 * self.order + 64 {
            self.past.drain(..self.past.len() - self.order);
        }
    }

    fn holds(&self) -> usize {
        self.seen.iter().map(|one| one.len() * (LETTERS + 1)).sum()
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(self.clone())
    }

    fn work(&self) -> usize {
        // To mix the odds of each context, then to count; and to add the counts, if they may be halved.
        let lengths = self.order + 1;
        lengths * LETTERS + lengths + self.most.map_or(0, |_| lengths * LETTERS)
    }

    fn tastes(&self) -> usize {
        (self.order + 1) * LETTERS
    }
}

/// A small network of the usual kind, for comparison: the last few letters, a layer of hidden units, then the odds
/// of each letter. All its links learn by backpropagation of the error, at each letter.
#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    /// Letters it sees.
    pub sees: usize,
    pub rate: f32,
    hidden: Vec<Vec<f32>>,
    biases: Vec<f32>,
    out: Vec<Vec<f32>>,
    past: Vec<u8>,
    /// If more than none, it keeps this many moments drawn evenly from all it learned, and learns one of them again
    /// at each letter: the usual way to keep a network from forgetting.
    replay: usize,
    kept: Vec<(Vec<usize>, u8)>,
    learned: u64,
    dice: u64,
}

impl Network {
    pub fn new(sees: usize, units: usize, rate: f32, seed: u64) -> Self {
        let mut dice = <crate::base::dice::Dice as rand::SeedableRng>::seed_from_u64(seed);
        let spread = 1.0 / (sees as f32).sqrt();
        let mut drawn = |n: usize, spread: f32| -> Vec<f32> {
            (0..n)
                .map(|_| spread * (2.0 * rand::RngExt::random::<f32>(&mut dice) - 1.0))
                .collect()
        };
        Self {
            sees,
            rate,
            hidden: (0..units).map(|_| drawn(sees * LETTERS, spread)).collect(),
            biases: vec![0.0; units],
            out: (0..LETTERS)
                .map(|_| drawn(units + 1, 1.0 / (units as f32).sqrt()))
                .collect(),
            past: vec![26; sees],
            replay: 0,
            kept: Vec::new(),
            learned: 0,
            dice: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
        }
    }

    /// The same, which also learns again moments kept from all it learned.
    pub fn replaying(self, kept: usize) -> Self {
        Self {
            replay: kept,
            ..self
        }
    }

    fn draw(&mut self, below: u64) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        self.dice % below
    }

    /// Where the letters seen fall among the inputs.
    fn seen(&self) -> Vec<usize> {
        let past = &self.past[self.past.len() - self.sees..];
        past.iter()
            .enumerate()
            .map(|(i, &letter)| i * LETTERS + letter as usize)
            .collect()
    }

    fn forward(&self, seen: &[usize]) -> (Vec<f32>, Odds) {
        let units: Vec<f32> = self
            .hidden
            .iter()
            .zip(&self.biases)
            .map(|(links, bias)| (bias + seen.iter().map(|&i| links[i]).sum::<f32>()).tanh())
            .collect();
        let sway: Vec<f32> = self
            .out
            .iter()
            .map(|links| {
                links[units.len()] + links.iter().zip(&units).map(|(a, b)| a * b).sum::<f32>()
            })
            .collect();
        let most = sway.iter().copied().fold(f32::MIN, f32::max);
        let odds: Vec<f32> = sway.iter().map(|sway| (sway - most).exp()).collect();
        let all: f32 = odds.iter().sum();
        (units, std::array::from_fn(|i| odds[i] / all))
    }

    fn moves_on(&mut self, letter: u8) {
        self.past.push(letter);
        if self.past.len() > 4 * self.sees + 64 {
            self.past.drain(..self.past.len() - self.sees);
        }
    }
}

impl Reader for Network {
    fn expects(&mut self) -> Odds {
        self.forward(&self.seen()).1
    }

    fn learns(&mut self, letter: u8) {
        let seen = self.seen();
        self.learns_from(&seen, letter);
        if self.replay > 0 {
            if !self.kept.is_empty() {
                let at = self.draw(self.kept.len() as u64) as usize;
                let (seen, letter) = self.kept[at].clone();
                self.learns_from(&seen, letter);
            }
            // Each moment learned has the same chance to be kept.
            self.learned += 1;
            if self.kept.len() < self.replay {
                self.kept.push((seen, letter));
            } else {
                let at = self.draw(self.learned) as usize;
                if at < self.replay {
                    self.kept[at] = (seen, letter);
                }
            }
        }
        self.moves_on(letter);
    }

    fn reads(&mut self, letter: u8) {
        self.moves_on(letter);
    }

    fn holds(&self) -> usize {
        let links =
            self.hidden.len() * (self.sees * LETTERS + 1) + LETTERS * (self.hidden.len() + 1);
        links + self.kept.len() * (self.sees + 1)
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(self.clone())
    }

    fn work(&self) -> usize {
        // Forward: a sum for each unit and letter seen, then a product for each letter and unit. Back: the error of
        // each unit, then the change of each link used. Twice, if it learns a kept moment again.
        let units = self.hidden.len();
        let once =
            units * self.sees + LETTERS * (units + 1) + 2 * LETTERS * units + units * self.sees;
        once * if self.replay > 0 { 2 } else { 1 }
    }

    fn tastes(&self) -> usize {
        let units = self.hidden.len();
        units * self.sees + LETTERS * (units + 1)
    }
}

impl Network {
    fn learns_from(&mut self, seen: &[usize], letter: u8) {
        let (units, odds) = self.forward(seen);
        let errors: Vec<f32> = (0..LETTERS)
            .map(|to| f32::from(to == letter as usize) - odds[to])
            .collect();
        let back: Vec<f32> = (0..units.len())
            .map(|unit| {
                let sum: f32 = self
                    .out
                    .iter()
                    .zip(&errors)
                    .map(|(links, e)| links[unit] * e)
                    .sum();
                sum * (1.0 - units[unit] * units[unit])
            })
            .collect();
        for (links, error) in self.out.iter_mut().zip(&errors) {
            for (link, unit) in links.iter_mut().zip(&units) {
                *link += self.rate * error * unit;
            }
            links[units.len()] += self.rate * error;
        }
        for ((links, bias), back) in self.hidden.iter_mut().zip(&mut self.biases).zip(&back) {
            for &i in seen {
                links[i] += self.rate * back;
            }
            *bias += self.rate * back;
        }
    }
}

/// What happens to a reader when the second text comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    GoesOn,
    /// Starts afresh, as a newborn would.
    Newborn,
    /// Stops learning.
    Stops,
    /// Is told: a newborn of the same kind reads the second text, and the first one comes back with the first text.
    Told,
}

/// How a reader did on a course: a first text, a second, then the first again.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    /// Bits per letter, by block, all along.
    pub curve: Vec<f32>,
    /// Bits per letter on a part of the first text it never learns, asked on a copy that learns nothing: at the end
    /// of the first text, and at the end of the second.
    pub kept: [f32; 2],
    /// Numbers held at the end of the first text and of the second, by all its readers.
    pub holds: [usize; 2],
    /// Products per letter, on average, in each of the three parts.
    pub work: [f64; 3],
    /// Kinds of text found by the end.
    pub sorted: usize,
    /// Messages per letter, on average, in each of the three parts.
    pub messages: [f64; 3],
    /// Letters into each part before another of its parts reads than the one reading when the part began.
    pub turns: [Option<usize>; 3],
    /// Times the part that reads changed in each part, and the one reading at the end of each.
    pub changes: [usize; 3],
    pub ends: [usize; 3],
    /// Notes sent on a wire, their bytes, and bytes moved whole, in each of the three parts.
    pub traffic: [[u64; 3]; 3],
    /// As `kept`, asked of the part that read first alone, if it has parts.
    pub first: [Option<f32>; 2],
}

/// Bits per letter of a copy of this reader, which only reads.
pub fn asked(reader: &dyn Reader, text: &[u8]) -> f32 {
    let mut copy = reader.copy();
    let mut all = 0.0;
    for &letter in text {
        all += bits(&copy.expects(), letter);
        copy.reads(letter);
    }
    all / text.len() as f32
}

/// Reads the three parts, each letter scored before it is learned.
pub fn course(
    make: &dyn Fn() -> Box<dyn Reader + Send>,
    way: Way,
    parts: [&[u8]; 3],
    held: &[u8],
    block: usize,
) -> Course {
    let mut reader = make();
    let mut other: Option<Box<dyn Reader + Send>> = None;
    let mut curve = Vec::new();
    let (mut work, mut kept, mut holds) = ([0.0; 3], [0.0; 2], [0; 2]);
    let (mut messages, mut turns) = ([0.0; 3], [None; 3]);
    let (mut changes, mut ends) = ([0; 3], [0; 3]);
    let mut traffic = [[0; 3]; 3];
    let mut first_alone = [None; 2];
    for (part, text) in parts.iter().enumerate() {
        match (part, way) {
            (1, Way::Newborn) => reader = make(),
            (1, Way::Told) => other = Some(std::mem::replace(&mut reader, make())),
            (2, Way::Told) => reader = other.take().expect("the first one"),
            _ => {}
        }
        let learns = !(way == Way::Stops && part > 0);
        let (sent, speaking, wired) = (reader.messages(), reader.speaking(), reader.traffic());
        ends[part] = speaking;
        let mut sum = 0.0;
        for (i, &letter) in text.iter().enumerate() {
            work[part] += reader.work() as f64;
            sum += bits(&reader.expects(), letter);
            if learns {
                reader.learns(letter);
            } else {
                reader.reads(letter);
            }
            if turns[part].is_none() && reader.speaking() != speaking {
                turns[part] = Some(i + 1);
            }
            if reader.speaking() != ends[part] {
                changes[part] += 1;
                ends[part] = reader.speaking();
            }
            if (i + 1) % block == 0 {
                curve.push(sum / block as f32);
                sum = 0.0;
            }
        }
        work[part] /= text.len() as f64;
        messages[part] = (reader.messages() - sent) as f64 / text.len() as f64;
        traffic[part] = std::array::from_fn(|k| reader.traffic()[k] - wired[k]);
        if part < 2 {
            let first = other.as_deref().unwrap_or(reader.as_ref());
            kept[part] = asked(first, held);
            first_alone[part] = first.first().map(|alone| asked(alone.as_ref(), held));
            holds[part] = reader.holds() + other.as_ref().map_or(0, |o| o.holds());
        }
    }
    Course {
        curve,
        kept,
        holds,
        work,
        sorted: reader.sorted(),
        messages,
        turns,
        changes,
        ends,
        traffic,
        first: first_alone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(reader: &mut (impl Reader + ?Sized), text: &[u8], learns: bool) -> f32 {
        let mut all = 0.0;
        for &letter in text {
            all += bits(&reader.expects(), letter);
            if learns {
                reader.learns(letter);
            } else {
                reader.reads(letter);
            }
        }
        all / text.len() as f32
    }

    fn repeated(times: usize) -> Vec<u8> {
        letters(&"le chat dort. le chien court. ".repeat(times))
    }

    #[test]
    fn a_body_aiming_at_the_letter_alone_learns_as_from_the_letter() {
        let text = repeated(40);
        let (mut one, mut other) = (Reads::new(READING), Reads::new(READING));
        for &letter in &text {
            one.learns(letter);
            let mut aim = [0.0; LETTERS];
            aim[letter as usize] = 1.0;
            other.learns_towards(letter, &aim);
        }
        assert_eq!(one, other);
        // Aiming elsewhere, it learns otherwise.
        let flat = [1.0 / LETTERS as f32; LETTERS];
        other.learns_towards(text[0], &flat);
        one.learns(text[0]);
        assert_ne!(one, other);
    }

    #[test]
    fn a_body_that_goes_back_and_reads_the_last_letters_again_is_where_it_was() {
        let text =
            letters(&"le petit chat dort sur le mur, the cat sleeps on the wall. ".repeat(30));
        let mut body = Reads::new(READING);
        read(&mut body, &text, true);
        let before = body.clone();
        body.rewinds();
        assert_ne!(body, before);
        read(&mut body, &text[text.len() - 500..], false);
        assert_eq!(body, before);
    }

    #[test]
    fn a_body_that_goes_back_to_the_place_it_marked_is_as_if_it_had_not_read_on() {
        let text =
            letters(&"le petit chat dort sur le mur, the cat sleeps on the wall. ".repeat(30));
        let mut body = Reads::new(READING);
        read(&mut body, &text[..1_000], true);
        let before = body.clone();
        body.marks();
        read(&mut body, &text[1_000..1_300], false);
        assert_ne!(body.expects(), before.clone().expects());
        body.returns();
        assert_eq!(body, before);
    }

    #[test]
    fn a_body_that_learns_a_letter_twice_ends_where_once_would_and_expects_it_more() {
        let text =
            letters(&"le petit chat dort sur le mur, the cat sleeps on the wall. ".repeat(30));
        let mut once = Reads::new(READING);
        read(&mut once, &text[..500], true);
        let mut twice = once.clone();
        let letter = text[500];
        once.marks();
        twice.marks();
        once.learns(letter);
        twice.learns_twice(letter);
        assert_eq!(
            (once.last, once.before, once.earlier, &once.trace),
            (twice.last, twice.before, twice.earlier, &twice.trace)
        );
        once.returns();
        twice.returns();
        let l = letter as usize;
        assert!(twice.expects()[l] > once.expects()[l]);
    }

    #[test]
    fn no_letter_is_given_less_than_a_floor() {
        let mut sure = [0.0; LETTERS];
        sure[0] = 1.0;
        assert!((bits(&sure, 1) - (LETTERS as f32 / 0.001).log2()).abs() < 1e-3);
    }

    #[test]
    fn the_alphabet_has_all_its_letters() {
        assert_eq!(letters("a'"), [0, 42]);
        assert_eq!(letters("œ ").len(), 2);
    }

    #[test]
    fn odds_add_up_to_one() {
        let text = repeated(20);
        let mut readers: Vec<Box<dyn Reader>> = vec![
            Box::new(Reads::new(READING)),
            Box::new(Counts::new(3, 0.7, None, None)),
            Box::new(Counts::new(3, 0.7, Some(50), Some(20))),
            Box::new(Network::new(3, 8, 0.1, 1)),
        ];
        for reader in &mut readers {
            for &letter in &text {
                let all: f32 = reader.expects().iter().sum();
                assert!((all - 1.0).abs() < 1e-3, "{all}");
                reader.learns(letter);
            }
        }
    }

    #[test]
    fn a_reader_learns_what_repeats_and_one_that_only_reads_does_not() {
        let text = repeated(200);
        let unknown = (LETTERS as f32).log2();
        let mut body = Reads::new(READING);
        read(&mut body, &text, true);
        assert!(read(&mut body, &repeated(5), false) < 0.5);
        let mut idle = Reads::new(READING);
        read(&mut idle, &text, false);
        assert!((read(&mut idle, &repeated(5), false) - unknown).abs() < 0.1);
        let mut counts = Counts::new(4, 0.7, None, None);
        read(&mut counts, &text, true);
        assert!(read(&mut counts, &repeated(5), false) < 0.3);
    }

    #[test]
    fn memories_belong_to_a_letter_and_are_bounded() {
        let mut body = Reads::new(Reading { most: 2, ..READING });
        read(&mut body, &repeated(50), true);
        assert!(body.memories.iter().all(|mine| mine.len() <= 2));
        assert_eq!(body.memories[letters("z")[0] as usize].len(), 0);
        assert_eq!(body.holds(), body.memories() * (LETTERS + 1) * INPUTS);
        // Finding the memories is counted, then expecting and learning with the nearest.
        body.reads(letters("e")[0]);
        let mine = body.memories[body.last as usize].len();
        assert_eq!(
            body.work(),
            mine * INPUTS + 2 * mine.min(3) * LETTERS * INPUTS
        );
    }

    #[test]
    fn the_network_learns_what_repeats() {
        let mut network = Network::new(4, 32, 0.1, 1);
        read(&mut network, &repeated(300), true);
        assert!(read(&mut network, &repeated(5), false) < 0.5);
    }

    #[test]
    fn counts_with_a_most_follow_what_came_lately() {
        let mut lately = Counts::new(1, 0.5, None, Some(16));
        let mut all = Counts::new(1, 0.5, None, None);
        let (old, new) = (letters(&"ab".repeat(500)), letters(&"ac".repeat(30)));
        for reader in [&mut lately as &mut dyn Reader, &mut all] {
            read_dyn(reader, &old);
            read_dyn(reader, &new);
        }
        let c = letters("c")[0] as usize;
        let after_a = |reader: &mut Counts| {
            reader.reads(0);
            reader.expects()[c]
        };
        assert!(after_a(&mut lately) > 0.8 && after_a(&mut all) < 0.2);
        assert!(
            lately.seen[1]
                .values()
                .all(|counts| counts.iter().sum::<u32>() <= 16)
        );
    }

    fn read_dyn(reader: &mut dyn Reader, text: &[u8]) {
        for &letter in text {
            reader.learns(letter);
        }
    }

    fn other() -> Vec<u8> {
        letters(&"wxyz kkk wqy. ".repeat(500))
    }

    #[test]
    fn a_reader_that_sorts_finds_a_new_kind_of_text_and_the_old_one_again() {
        for copies in [true, false] {
            let p = Sorting { copies, ..SORTING };
            let mut sorts = Sorts::new(p, Box::new(Reads::new(READING)));
            read(&mut sorts, &repeated(200), true);
            assert_eq!(sorts.kinds(), (1, 0));
            let text = other();
            let mut at = 0;
            while sorts.kinds().0 < 2 {
                sorts.learns(text[at]);
                at += 1;
            }
            let known = read(sorts.readers[0].copy().as_mut(), &repeated(5), false);
            let holds = sorts.readers[0].holds();
            read(&mut sorts, &text[at..], true);
            assert_eq!(sorts.kinds(), (2, 1));
            // Once the new kind is made, the first reader only reads the other text: it learns nothing more of it.
            let first = sorts.readers[0].copy();
            assert_eq!(first.holds(), holds);
            let mut first = first;
            assert!((read(first.as_mut(), &repeated(5), false) - known).abs() < 0.05);
            // The reader of the new kind is the one that expects, and the first one has read along.
            let mut alongside = sorts.readers[0].copy();
            assert_eq!(sorts.expects(), sorts.readers[1].expects());
            let more = repeated(3);
            for &letter in &more {
                sorts.learns(letter);
                alongside.reads(letter);
            }
            assert_eq!(sorts.readers[0].expects(), alongside.expects());
            read(&mut sorts, &repeated(100), false);
            assert_eq!(sorts.kinds(), (2, 0));
            assert_eq!(sorts.expects(), sorts.readers[0].expects());
        }
    }

    #[test]
    fn a_new_kind_starts_from_a_copy_or_from_a_newborn() {
        let unknown = (LETTERS as f32).log2();
        for copies in [true, false] {
            let mut sorts = Sorts::new(
                Sorting { copies, ..SORTING },
                Box::new(Counts::new(3, 0.7, None, None)),
            );
            read(&mut sorts, &repeated(200), true);
            // The new kind is made while its letters were still like the old text's for a while: stop just then.
            let text = other();
            let mut at = 0;
            while sorts.kinds().0 < 2 {
                sorts.learns(text[at]);
                at += 1;
            }
            assert!(at > SORTING.patience as usize && at < 3000, "{at}");
            let made = read(sorts.readers[1].copy().as_mut(), &repeated(5), false);
            if copies {
                assert!(made < 0.5, "{made}");
            } else {
                assert!((made - unknown).abs() < 0.1, "{made}");
            }
        }
    }

    #[test]
    fn a_reader_that_only_reads_or_may_keep_one_kind_never_makes_one() {
        let mut idle = Sorts::new(SORTING, Box::new(Reads::new(READING)));
        read(&mut idle, &repeated(200), true);
        read(&mut idle, &other(), false);
        assert_eq!(idle.kinds().0, 1);
        let p = Sorting {
            kinds: 1,
            ..SORTING
        };
        let mut one = Sorts::new(p, Box::new(Reads::new(READING)));
        read(&mut one, &repeated(200), true);
        read(&mut one, &other(), true);
        assert_eq!(one.kinds(), (1, 0));
    }

    #[test]
    fn a_reader_that_sorts_counts_all_its_readers_and_its_search() {
        let mut sorts = Sorts::new(SORTING, Box::new(Counts::new(3, 0.7, None, None)));
        read(&mut sorts, &repeated(200), true);
        read(&mut sorts, &other(), true);
        let held: usize = sorts.readers.iter().map(|r| r.holds()).sum();
        assert_eq!(sorts.holds(), held + 2 * LETTERS);
        assert_eq!(sorts.work(), 3 * LETTERS + sorts.readers[1].work());
    }

    #[test]
    fn readers_that_only_read_learn_nothing() {
        let text = repeated(50);
        let readers: Vec<Box<dyn Reader + Send>> = vec![
            Box::new(Reads::new(READING)),
            Box::new(Counts::new(3, 0.7, None, Some(20))),
            Box::new(Network::new(3, 8, 0.1, 1)),
            Box::new(Network::new(3, 8, 0.1, 1).replaying(50)),
            Box::new(Sorts::new(
                SORTING,
                Box::new(Counts::new(3, 0.7, None, None)),
            )),
        ];
        let unknown = (LETTERS as f32).log2();
        for mut reader in readers {
            for &letter in &text {
                reader.reads(letter);
            }
            assert!((read_box(&mut reader, &repeated(2)) - unknown).abs() < 0.3);
            assert_eq!(reader.holds(), reader.copy().holds());
        }
    }

    fn read_box(reader: &mut Box<dyn Reader + Send>, text: &[u8]) -> f32 {
        let mut all = 0.0;
        for &letter in text {
            all += bits(&reader.expects(), letter);
            reader.reads(letter);
        }
        all / text.len() as f32
    }

    #[test]
    fn a_network_that_replays_keeps_moments_from_all_it_learned() {
        let mut network = Network::new(3, 8, 0.05, 1).replaying(100);
        let (old, new) = (letters(&"ab".repeat(2000)), letters(&"cd".repeat(2000)));
        read(&mut network, &old, true);
        read(&mut network, &new, true);
        assert_eq!(network.kept.len(), 100);
        let olds = network
            .kept
            .iter()
            .filter(|(_, letter)| *letter < 2)
            .count();
        assert!((25..=75).contains(&olds), "{olds}");
        let mut plain = Network::new(3, 8, 0.05, 1);
        assert_eq!(network.work(), 2 * plain.work());
        read(&mut plain, &old, true);
        read(&mut plain, &new, true);
        let test = letters(&"ab".repeat(20));
        assert!(read(&mut network, &test, false) < read(&mut plain, &test, false) - 0.2);
    }

    #[test]
    fn a_copy_leaves_the_reader_as_it_was_and_expects_the_same() {
        let mut body = Reads::new(READING);
        read(&mut body, &repeated(20), true);
        let before = body.clone();
        let mut copy = body.copy();
        assert_eq!(copy.expects(), body.expects());
        for &letter in &repeated(5) {
            copy.learns(letter);
        }
        assert_eq!(body, before);
        let mut readers: Vec<Box<dyn Reader + Send>> = vec![
            Box::new(Counts::new(3, 0.7, None, Some(20))),
            Box::new(Network::new(3, 8, 0.1, 1).replaying(10)),
            Box::new(Sorts::new(SORTING, Box::new(Reads::new(READING)))),
        ];
        for reader in &mut readers {
            for &letter in &repeated(20) {
                reader.learns(letter);
            }
            let mut copy = reader.copy();
            assert_eq!(copy.expects(), reader.expects());
            assert_eq!(copy.holds(), reader.holds());
            for &letter in &repeated(2) {
                reader.learns(letter);
                copy.learns(letter);
            }
            assert_eq!(copy.expects(), reader.expects());
        }
    }

    /// A reader that only writes down what is asked of it.
    struct Spy {
        born: usize,
        log: std::sync::Arc<std::sync::Mutex<Vec<(usize, char, u8)>>>,
    }

    impl Reader for Spy {
        fn expects(&mut self) -> Odds {
            self.log.lock().unwrap().push((self.born, 'e', 0));
            [1.0 / LETTERS as f32; LETTERS]
        }
        fn learns(&mut self, letter: u8) {
            self.log.lock().unwrap().push((self.born, 'l', letter));
        }
        fn reads(&mut self, letter: u8) {
            self.log.lock().unwrap().push((self.born, 'r', letter));
        }
        fn holds(&self) -> usize {
            1
        }
        fn copy(&self) -> Box<dyn Reader + Send> {
            Box::new(Spy {
                born: 100 + self.born,
                log: self.log.clone(),
            })
        }
        fn work(&self) -> usize {
            1
        }
    }

    #[test]
    fn a_course_scores_each_letter_before_learning_it_and_makes_newborns() {
        let (first, second, back, held) = ([1, 2], [3, 4], [5], [9]);
        for way in [Way::GoesOn, Way::Newborn, Way::Stops, Way::Told] {
            let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let born = std::sync::atomic::AtomicUsize::new(0);
            let make = || -> Box<dyn Reader + Send> {
                let n = born.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Box::new(Spy {
                    born: n,
                    log: log.clone(),
                })
            };
            let done = course(&make, way, [&first, &second, &back], &held, 1);
            assert_eq!(done.curve.len(), 5);
            let log = log.lock().unwrap().clone();
            // Only copies are asked the held part, and they only read it.
            let asked: Vec<_> = log.iter().filter(|e| e.0 >= 100).collect();
            assert!(asked.iter().all(|e| e.1 == 'e' || (e.1 == 'r' && e.2 == 9)));
            let main: Vec<_> = log.iter().filter(|e| e.0 < 100).collect();
            let seen: Vec<_> = main
                .iter()
                .filter(|e| e.1 != 'e')
                .map(|e| (e.0, e.1, e.2))
                .collect();
            let expected: Vec<(usize, char, u8)> = match way {
                Way::GoesOn => vec![
                    (0, 'l', 1),
                    (0, 'l', 2),
                    (0, 'l', 3),
                    (0, 'l', 4),
                    (0, 'l', 5),
                ],
                Way::Newborn => vec![
                    (0, 'l', 1),
                    (0, 'l', 2),
                    (1, 'l', 3),
                    (1, 'l', 4),
                    (1, 'l', 5),
                ],
                Way::Stops => vec![
                    (0, 'l', 1),
                    (0, 'l', 2),
                    (0, 'r', 3),
                    (0, 'r', 4),
                    (0, 'r', 5),
                ],
                Way::Told => vec![
                    (0, 'l', 1),
                    (0, 'l', 2),
                    (1, 'l', 3),
                    (1, 'l', 4),
                    (0, 'l', 5),
                ],
            };
            assert_eq!(seen, expected, "{way:?}");
            // Each letter is expected, by the reader that then sees it, just before.
            for (i, e) in main.iter().enumerate() {
                if e.1 != 'e' {
                    assert_eq!((main[i - 1].0, main[i - 1].1), (e.0, 'e'));
                }
            }
            let holds = if way == Way::Told { [1, 2] } else { [1, 1] };
            assert_eq!(done.holds, holds);
        }
    }

    #[test]
    fn counts_in_few_places_hold_less() {
        let text = letters(&"une phrase qui change un peu chaque fois. ".repeat(3));
        let mut all = Counts::new(4, 0.7, None, None);
        let mut few = Counts::new(4, 0.7, Some(10), None);
        read(&mut all, &text, true);
        read(&mut few, &text, true);
        assert!(few.holds() <= 5 * 10 * (LETTERS + 1));
        assert!(few.holds() < all.holds());
    }
}
