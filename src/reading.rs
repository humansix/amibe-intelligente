//! Reading, letter by letter: each reader says how likely each letter is to come next, then sees it.
//!
//! The body keeps memories of the contexts it meets, as the one of [`crate::physics`] does of what it smells. Each
//! memory belongs to one letter, the last one read, and has links from what it reads to each letter that may come.
//! Each of these corrects its links by its own error. Its rival counts what came after each context.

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
    /// Numbers it holds.
    fn holds(&self) -> usize;
    /// A copy, to be asked without changing this one.
    fn copy(&self) -> Box<dyn Reader + Send>;
    /// Products it takes to expect, then learn, the next letter, as it is now.
    fn work(&self) -> usize;
    /// Kinds of text it found.
    fn sorted(&self) -> usize {
        1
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
    /// How many sets of memories it may keep, one for each kind of text it finds by itself. With one, it never
    /// sorts texts.
    pub kinds: usize,
    /// Weight of a letter in how often each letter came lately: what a kind of text is known by.
    pub lately: f32,
    /// How far, adding the differences of all letters, what came lately may be from a kind to belong to it.
    pub apart: f32,
    /// Letters in a row unlike all known kinds before a new one may be made. It is made only once what came lately
    /// has settled: when it has moved by less than half of `apart` in that many letters.
    pub patience: u32,
}

/// The best of those tried on practice texts.
pub const READING: Reading = Reading {
    rate: 2.0,
    fades: 0.5,
    near: 0.6,
    most: 64,
    asks: 3,
    earlier: 1.0,
    kinds: 1,
    lately: 0.001,
    apart: 0.2,
    patience: 300,
};

/// Share of the gap that a kind of text closes at each letter, between how often letters come in it and what came
/// lately, while the body takes the text for this kind, once the kind is no longer young.
const FOLLOWS: f32 = 1e-4;

/// The same, but it keeps a set of memories for each kind of text it finds.
pub const SORTING: Reading = Reading {
    kinds: 4,
    ..READING
};

/// What it reads, from which it learns: the two letters before the last one, and what fades of those before.
const INPUTS: usize = 3 * LETTERS + 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Memory {
    /// The context it was made of.
    context: Vec<f32>,
    /// `[letter that may come][input]`.
    links: Vec<Vec<f32>>,
}

/// A kind of text, and what the body knows of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Kind {
    /// How often each letter came in it.
    often: Vec<f32>,
    /// Letters read while the body took the text for this kind.
    #[serde(default)]
    read: u64,
    /// By last letter.
    memories: Vec<Vec<Memory>>,
}

/// A body that reads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reads {
    p: Reading,
    kinds: Vec<Kind>,
    /// The one it takes this text for.
    now: usize,
    /// How often each letter came lately, and for how many letters in a row it was like no kind it knows.
    lately: Vec<f32>,
    strange: u32,
    /// What came lately, `patience` letters ago, while it was like no kind.
    settling: Vec<f32>,
    age: u64,
    last: u8,
    before: u8,
    earlier: u8,
    trace: Vec<f32>,
}

impl Reads {
    pub fn new(p: Reading) -> Self {
        Self {
            p,
            kinds: vec![Kind {
                often: vec![0.0; LETTERS],
                read: 0,
                memories: vec![Vec::new(); LETTERS],
            }],
            now: 0,
            lately: vec![0.0; LETTERS],
            strange: 0,
            settling: vec![0.0; LETTERS],
            age: 0,
            last: 26,
            before: 26,
            earlier: 26,
            trace: vec![0.0; LETTERS],
        }
    }

    /// In all kinds.
    pub fn memories(&self) -> usize {
        let kinds = self.kinds.iter();
        kinds
            .map(|kind| kind.memories.iter().map(Vec::len).sum::<usize>())
            .sum()
    }

    /// Kinds of text it knows, and the one it takes this text for.
    pub fn kinds(&self) -> (usize, usize) {
        (self.kinds.len(), self.now)
    }

    /// How often letters came lately is known only after this many.
    fn warm(&self) -> u64 {
        (3.0 / self.p.lately) as u64
    }

    /// Finds which kind of text this is. If it learns, it may make a new kind, which starts from what it knows of
    /// the one it took the text for until then.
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
            self.kinds[0].often = self.lately.clone();
        }
        let far =
            |a: &[f32], b: &[f32]| -> f32 { a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum() };
        let (nearest, gap) = self
            .kinds
            .iter()
            .map(|kind| far(&kind.often, &self.lately))
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("one kind at least");
        if gap <= p.apart {
            self.now = nearest;
            self.strange = 0;
            // A kind follows what its texts are like: fast while it is young, as what came lately may still be
            // settling, then slowly.
            let young = self.warm();
            let kind = &mut self.kinds[nearest];
            let follows = if kind.read < young {
                3.0 * p.lately
            } else {
                FOLLOWS
            };
            kind.read += 1;
            for (often, lately) in kind.often.iter_mut().zip(&self.lately) {
                *often += follows * (lately - *often);
            }
            return;
        }
        self.strange += 1;
        if self.strange % p.patience != 1 % p.patience {
            return;
        }
        let settled = self.strange > 1 && far(&self.settling, &self.lately) < p.apart / 2.0;
        self.settling = self.lately.clone();
        if learns && settled && self.kinds.len() < p.kinds {
            let memories = self.kinds[self.now].memories.clone();
            self.kinds.push(Kind {
                often: self.lately.clone(),
                read: 0,
                memories,
            });
            self.now = self.kinds.len() - 1;
            self.strange = 0;
        }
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
        let mine = &self.kinds[self.now].memories[self.last as usize];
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
        let mine = &self.kinds[self.now].memories[self.last as usize];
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

    fn moves_on(&mut self, letter: u8, learns: bool) {
        self.sorts(letter, learns);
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
        let inputs = self.inputs();
        let mut asked = self.nearest(&inputs);
        let mine = &mut self.kinds[self.now].memories[self.last as usize];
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
        let mine = &mut self.kinds[self.now].memories[self.last as usize];
        for &(one, _, share) in &asked {
            for (to, links) in mine[one].links.iter_mut().enumerate() {
                let error = f32::from(to == letter as usize) - odds[to];
                let step = self.p.rate * share * error / strength;
                for (link, input) in links.iter_mut().zip(&inputs) {
                    *link += step * input;
                }
            }
        }
        self.moves_on(letter, true);
    }

    fn reads(&mut self, letter: u8) {
        self.moves_on(letter, false);
    }

    fn holds(&self) -> usize {
        self.memories() * (LETTERS * INPUTS + INPUTS) + self.kinds.len() * LETTERS
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(self.clone())
    }

    fn sorted(&self) -> usize {
        self.kinds.len()
    }

    fn work(&self) -> usize {
        let mine = self.kinds[self.now].memories[self.last as usize].len();
        let asked = self.p.asks.min(mine);
        // To find the kind of text and the memories, then to expect and to learn.
        self.kinds.len() * LETTERS + mine * INPUTS + 2 * asked * LETTERS * INPUTS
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
        2 * (self.order + 1) * LETTERS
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
}

impl Network {
    pub fn new(sees: usize, units: usize, rate: f32, seed: u64) -> Self {
        let mut dice = <crate::dice::Dice as rand::SeedableRng>::seed_from_u64(seed);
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
        }
    }

    /// Where the letters seen fall among the inputs.
    fn seen(&self) -> Vec<usize> {
        let past = &self.past[self.past.len() - self.sees..];
        past.iter()
            .enumerate()
            .map(|(i, &letter)| i * LETTERS + letter as usize)
            .collect()
    }

    fn forward(&self) -> (Vec<f32>, Odds) {
        let seen = self.seen();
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
        self.forward().1
    }

    fn learns(&mut self, letter: u8) {
        let seen = self.seen();
        let (units, odds) = self.forward();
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
            for &i in &seen {
                links[i] += self.rate * back;
            }
            *bias += self.rate * back;
        }
        self.moves_on(letter);
    }

    fn reads(&mut self, letter: u8) {
        self.moves_on(letter);
    }

    fn holds(&self) -> usize {
        self.hidden.len() * (self.sees * LETTERS + 1) + LETTERS * (self.hidden.len() + 1)
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(self.clone())
    }

    fn work(&self) -> usize {
        // Forward twice, then back.
        3 * self.hidden.len() * (self.sees + 2 * LETTERS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(reader: &mut impl Reader, text: &[u8], learns: bool) -> f32 {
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
        let memories = &body.kinds[0].memories;
        assert!(memories.iter().all(|mine| mine.len() <= 2));
        assert_eq!(memories[letters("z")[0] as usize].len(), 0);
        assert_eq!(
            body.holds(),
            body.memories() * (LETTERS + 1) * INPUTS + LETTERS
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

    #[test]
    fn a_body_finds_a_new_kind_of_text_and_the_old_one_again() {
        let mut body = Reads::new(SORTING);
        let (one, other) = (repeated(200), letters(&"wxyz kkk wqy. ".repeat(500)));
        read(&mut body, &one, true);
        assert_eq!(body.kinds(), (1, 0));
        let before = body.kinds[0].clone();
        read(&mut body, &other, true);
        assert_eq!(body.kinds(), (2, 1));
        let made = body.kinds[1].clone();
        read(&mut body, &one, false);
        assert_eq!(body.kinds(), (2, 0));
        // The second kind started from what it knew of the first, then learned on its own.
        assert!(made.memories[26].len() >= before.memories[26].len());
        // One that only reads never makes a kind.
        let mut idle = Reads::new(SORTING);
        read(&mut idle, &one, true);
        read(&mut idle, &other, false);
        assert_eq!(idle.kinds().0, 1);
        let _ = before;
    }

    #[test]
    fn one_kind_only_never_sorts() {
        let mut body = Reads::new(READING);
        read(&mut body, &repeated(200), true);
        read(&mut body, &letters(&"wxyz kkk wqy. ".repeat(500)), true);
        assert_eq!(body.kinds(), (1, 0));
    }

    #[test]
    fn a_copy_leaves_the_reader_as_it_was() {
        let mut body = Reads::new(READING);
        read(&mut body, &repeated(20), true);
        let before = body.clone();
        let mut copy = body.copy();
        for &letter in &repeated(5) {
            copy.learns(letter);
        }
        assert_eq!(body, before);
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
