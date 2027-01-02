//! From letters to words: a reader's own surprise tells where chunks begin.
//!
//! The text is read without its spaces and signs, as speech is heard, and the places where words began are kept
//! apart, only to score the cuts.

use std::collections::HashMap;

use super::attention::{Attending, Attention};
use super::reading::{LETTERS, Odds, Reader, bits, floored, letters};
use super::senses::{Senses, Sensing};

/// Letters of a text without its spaces and signs, and whether each began a word.
pub fn spoken(text: &[u8]) -> (Vec<u8>, Vec<bool>) {
    let signs = letters(" .,'");
    let (mut heard, mut starts) = (Vec::new(), Vec::new());
    let mut after = true;
    for &letter in text {
        if signs.contains(&letter) {
            after = true;
        } else {
            heard.push(letter);
            starts.push(after);
            after = false;
        }
    }
    (heard, starts)
}

/// How unsure these odds were, in bits.
pub fn unsure(odds: &Odds) -> f32 {
    floored(odds)
        .iter()
        .map(|&p| if p > 0.0 { -p * p.log2() } else { 0.0 })
        .sum()
}

/// What a cut is decided on, at each letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Bits of the letter that came.
    Surprise,
    /// How unsure the odds were before it came.
    Unsure,
}

/// Where cuts go, from a signal: before a letter whose signal rose by more than `rise` over the letter before, and
/// does not rise again at the next one. Decided one letter late.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cutting {
    pub signal: Signal,
    pub rise: f32,
}

/// Cuts before letters, from the signal of each letter: `cuts[i]` is true if a chunk begins at letter `i`.
pub fn cuts(p: Cutting, signal: &[f32]) -> Vec<bool> {
    let n = signal.len();
    (0..n)
        .map(|i| {
            i == 0
                || (signal[i] - signal[i - 1] > p.rise
                    && (i + 1 == n || signal[i + 1] <= signal[i]))
        })
        .collect()
}

/// How well cuts find the starts of words, from letter `from` on: precision, recall and F1.
pub fn scored(cuts: &[bool], starts: &[bool], from: usize) -> [f64; 3] {
    let (mut both, mut cut, mut start) = (0u64, 0u64, 0u64);
    for i in from..cuts.len() {
        both += u64::from(cuts[i] && starts[i]);
        cut += u64::from(cuts[i]);
        start += u64::from(starts[i]);
    }
    let precision = both as f64 / cut.max(1) as f64;
    let recall = both as f64 / start.max(1) as f64;
    let f1 = 2.0 * precision * recall / (precision + recall).max(f64::MIN_POSITIVE);
    [precision, recall, f1]
}

/// Share of chunks, from letter `from` on, that are exactly a word: cut at both ends, and nowhere inside.
pub fn whole(cuts: &[bool], starts: &[bool], from: usize) -> [f64; 3] {
    let chunks = |marks: &[bool]| -> Vec<(usize, usize)> {
        let begins: Vec<usize> = (from..marks.len()).filter(|&i| marks[i]).collect();
        begins.windows(2).map(|w| (w[0], w[1])).collect()
    };
    let found = chunks(cuts);
    let words: std::collections::HashSet<(usize, usize)> = chunks(starts).into_iter().collect();
    let right = found.iter().filter(|c| words.contains(c)).count();
    let precision = right as f64 / found.len().max(1) as f64;
    let recall = right as f64 / words.len().max(1) as f64;
    let f1 = 2.0 * precision * recall / (precision + recall).max(f64::MIN_POSITIVE);
    [precision, recall, f1]
}

/// A number drawn between 0 and 1 (SplitMix64), from a state it moves on.
pub fn drawn(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// Where the chunks of a reader of words begin.
#[derive(Debug, Clone)]
pub enum Chunking {
    /// Where the signal of the reader of letters rises, as [`cuts`] does. A cut before a letter is decided once the
    /// next one is read, but the next one is expected both ways: each letter that may come is expected as if the cut
    /// were made, if that letter would make it.
    Signal(Cutting),
    /// At random, before each letter with this chance: a control.
    Random(f64, u64),
    /// Told before which letters chunks begin, as [`spoken`] keeps where words began. A cut before a letter is known
    /// once that letter is read, so that the next is expected after it, as by the signal.
    Told(Vec<bool>),
    /// No chunks: the counts of the last letters, up to this many, over the odds of the reader of letters. A control.
    Sliding(usize),
    /// After the signs after which the surprise of the reader of letters is usually higher, by more than this many
    /// bits, than after all letters: learned as it reads, from its own surprise. A cut after a sign is known as soon
    /// as the sign is read, so that the next letter is expected as the first of a chunk.
    Usual(f32),
    /// After these signs, told: a control, known as soon as the sign is read, as the usual ones.
    After(Vec<u8>),
}

/// Times a sign is met before the surprise after it can cut.
const MET: u32 = 50;

/// How chunks gather into phrases: the chunks before the one before are counted only within a phrase.
#[derive(Debug, Clone)]
pub enum Phrasing {
    /// No phrases: the chunks before are counted across everything.
    Whole,
    /// A phrase ends after the chunks after which the chunk before usually helps least to foresee the next one:
    /// the bits its letters are spared by knowing it, rather than only the letters of the chunk begun, are lower,
    /// by more than this many bits, than after all chunks, once it was met 20 times. Learned as it reads, from its
    /// own surprise, and measured whatever the phrases. Only with chunks cut after signs (`Usual` or `After`),
    /// whose end is known as soon as their last letter is read.
    Usual(f32),
    /// A phrase ends after the chunks whose last sign, before the sign they were cut after, tells most of what
    /// comes next: the bits that knowing only this last sign usually spares the letters of the next chunk, against
    /// knowing only the letters of that chunk begun, are higher, by more than this many bits, than for all last
    /// signs, once 20 chunks ended with it. Learned as it reads, from its own surprise, whatever the phrases.
    Signs(f32),
    /// After the chunks that hold one of these signs: told.
    After(Vec<u8>),
    /// After the chunks that are exactly these letters, as a mark of turns: told.
    Word(Vec<u8>),
    /// After a chunk, with this chance: a control.
    Random(f64, u64),
}

/// Times a chunk is met before the surprise after it can end a phrase.
const MET_PHRASE: u32 = 20;

/// The code of the start of a phrase, as a context: it meets no chunk (top bit 0) and no run of cells (length 15).
const START: Code = (1 << 127) | (15 << 120);

/// The code of what follows the chunks of this last sign, as a context: it meets no chunk and no run (length 14).
fn sign_context(sign: u8) -> Code {
    (1 << 127) | (14 << 120) | Code::from(sign)
}

/// The last sign of a chunk before the sign it was cut after.
fn final_sign(chunk: &[u8]) -> u8 {
    if chunk.len() >= 2 {
        chunk[chunk.len() - 2]
    } else {
        chunk[0]
    }
}

/// One code for a run of cells, the last one last: it never meets the code of a chunk, whose top bit is 0.
fn joined(cells: &[Code]) -> Code {
    let mut h: u128 = 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c834;
    for &c in cells {
        h ^= c;
        h = h.wrapping_mul(0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645);
        h ^= h >> 61;
    }
    (h & ((1 << 120) - 1)) | ((cells.len() as u128) << 120) | (1 << 127)
}

/// How a reader of words reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wording {
    /// Times a chunk is met before it is a cell, and what follows it is counted after it.
    pub born: u32,
    /// Longest chunk counted, in letters.
    pub longest: usize,
    /// What is taken from each count, to leave room for what was never seen, as for counts.
    pub discount: f32,
    /// What follows is also counted after the cell before: the chunk before is known, not only the letters of the
    /// chunk begun.
    pub before: bool,
    /// What follows is also counted after the chunks before the one before, up to this many more, within a phrase.
    pub further: usize,
    /// What is taken from each count after these further chunks, seen less often.
    pub deeper: f32,
}

/// Chosen on practice books.
pub const WORDING: Wording = Wording {
    born: 2,
    longest: 16,
    discount: 0.8,
    before: true,
    further: 0,
    deeper: 0.8,
};

/// Chosen on practice books in experiment 45, for texts with spaces read by SPIN's peers.
pub const STACKING: Wording = Wording {
    born: 2,
    longest: 16,
    discount: 0.6,
    before: true,
    further: 0,
    deeper: 0.6,
};

/// Bits by which the surprise after a sign must usually pass the surprise after all letters for the sign to cut,
/// chosen with [`STACKING`].
pub const USUALLY: f32 = 1.0;

/// Bits by which a last sign must usually tell more of the next chunk than all last signs to end phrases
/// ([`Phrasing::Signs`]), chosen on practice books in experiment 47.
pub const TELLS: f32 = 0.6;

/// The end of a chunk, after the letters.
const END: usize = LETTERS;
const SYMBOLS: usize = LETTERS + 1;

/// Letters, exactly, 6 bits each: up to 21 letters. No letter is 0, so that no two lengths meet.
type Code = u128;

fn code(letters: &[u8]) -> Code {
    debug_assert!(letters.len() <= 21);
    letters
        .iter()
        .fold(0, |code, &letter| (code << 6) | (Code::from(letter) + 1))
}

/// A second stage over a reader of letters. It cuts what it reads into chunks, by the surprise of the reader of
/// letters, and keeps a cell for each chunk met often enough. It counts what came after the letters of the chunk
/// begun so far, alone and after the cell before. Its odds are those of the reader of letters, corrected by these
/// counts.
pub struct Words<L = Box<dyn Reader + Send>> {
    p: Wording,
    letters: L,
    chunking: Chunking,
    /// State of the draws of random chunks.
    draws: u64,
    /// Letters read: the chunk before, if any, then the chunk begun from `start`.
    text: Vec<u8>,
    start: usize,
    /// Letters read since it began.
    read: usize,
    /// Signal of the last letter; and, if it rose enough, the level under which the next letter's cuts before it.
    signal: f32,
    pending: Option<f32>,
    odds: Option<Odds>,
    /// The next letter is learned twice by the reader of letters.
    twice: bool,
    /// The letter before, and the bits of surprise after each sign, summed, with the times, and after all signs.
    previous: Option<u8>,
    usual: [(f64, u32); LETTERS],
    overall: (f64, u64),
    /// How chunks gather into phrases; the chunks of the phrase so far, the last one last (0 for one too long).
    phrasing: Phrasing,
    past: Vec<Code>,
    /// Its odds of the next letter knowing the chunk before, and knowing only the letters of the chunk begun; the
    /// bits the chunk before spared the letters of the chunk begun; the chunk before, which phrases do not clear;
    /// after each chunk, the bits it spared the chunk that came next, summed, with the times; and after all chunks.
    /// Then the state of the draws of random phrases.
    helped: Option<(Odds, Odds)>,
    last_chunk: Code,
    /// The last sign of the chunk before, and the bits it spared the next chunk, summed by last sign, with the
    /// times; chunks that ended with each last sign, and phrases that ended after them, as it learned.
    last_final: Option<u8>,
    sign_help: [(f64, u32); LETTERS],
    finals: [(u64, u64); LETTERS],
    /// A chunk that begins a phrase is also counted after the start of a phrase; the chunk begun begins one.
    /// What follows the last sign of the chunk before is counted, and used to foresee.
    signed: bool,
    starts: bool,
    at_start: bool,
    begun_help: f64,
    following: HashMap<Code, (f64, u32)>,
    all_following: (f64, u64),
    phrase_draws: u64,
    /// What came after each context, a cell (or 0) and letters: `[next letter or end]`.
    seen: HashMap<(Code, Code), [u32; SYMBOLS]>,
    /// Times each chunk was met, and how it is spelled.
    met: HashMap<Code, (u32, Vec<u8>)>,
    /// Chunks that ended, and where they began, if it keeps them.
    chunked: u64,
    log: Option<Vec<usize>>,
    /// Attention to the line before the turn begun (experiment 49), and the bits of the letters of the chunk begun,
    /// for the reader of letters.
    attention: Option<Attention>,
    word_bits: f32,
    /// The sense of its words by their neighbours (experiment 50).
    senses: Option<Senses>,
}

impl<L: Reader> Words<L> {
    pub fn new(p: Wording, letters: L, chunking: Chunking) -> Self {
        assert!(p.longest <= 21);
        assert!(
            p.further == 0 || matches!(chunking, Chunking::Usual(_) | Chunking::After(_)),
            "runs of chunks only with chunks cut after signs"
        );
        let seed = match chunking {
            Chunking::Random(_, seed) => seed,
            _ => 0,
        };
        Self {
            p,
            letters,
            chunking,
            draws: seed,
            text: Vec::new(),
            start: 0,
            read: 0,
            signal: 0.0,
            pending: None,
            odds: None,
            twice: false,
            previous: None,
            usual: [(0.0, 0); LETTERS],
            overall: (0.0, 0),
            phrasing: Phrasing::Whole,
            past: Vec::new(),
            helped: None,
            last_chunk: 0,
            last_final: None,
            sign_help: [(0.0, 0); LETTERS],
            finals: [(0, 0); LETTERS],
            signed: false,
            starts: false,
            at_start: false,
            begun_help: 0.0,
            following: HashMap::new(),
            all_following: (0.0, 0),
            phrase_draws: 0,
            seen: HashMap::new(),
            met: HashMap::new(),
            chunked: 0,
            log: None,
            attention: None,
            word_bits: 0.0,
            senses: None,
        }
    }

    /// The same, placing its words by their neighbours, and using their families and nearest words.
    pub fn sensing(mut self, p: Sensing) -> Self {
        self.senses = Some(Senses::new(p));
        self
    }

    /// The context of the family of a chunk, if the stage counts families and the chunk has one.
    fn family(&self, cell: Code) -> Option<Code> {
        let senses = self.senses.as_ref().filter(|s| s.p.classes)?;
        (cell != 0)
            .then(|| senses.family(cell))
            .flatten()
            .map(|head| joined(&[head]))
    }

    /// The same, to foresee with: only for chunks in the family of another word, and met fewer than `rare` times,
    /// if set; a chunk alone in its family would be counted twice.
    fn family_used(&self, cell: Code) -> Option<Code> {
        let senses = self.senses.as_ref()?;
        let rare = senses.p.rare;
        if rare > 0 && self.met.get(&cell).is_some_and(|(n, _)| *n >= rare) {
            return None;
        }
        if senses.family(cell) == Some(cell) {
            return None;
        }
        self.family(cell)
    }

    /// The same, attending to the line before each turn, turns beginning with this mark, cut as a chunk.
    pub fn attending(mut self, p: Attending, mark: &[u8]) -> Self {
        assert!(
            matches!(self.chunking, Chunking::Usual(_) | Chunking::After(_)),
            "attention with chunks cut after signs"
        );
        self.attention = Some(Attention::new(p, code(mark), mark));
        self
    }

    /// The words of the line it attends to, with their weights.
    pub fn notebook(&self) -> Vec<(Vec<u8>, f32)> {
        self.attention
            .as_ref()
            .map(Attention::notebook)
            .unwrap_or_default()
    }

    /// The words attention foresees in the turn begun, if it attends.
    pub fn foreseen(&self) -> Vec<(Vec<u8>, f32)> {
        self.attention
            .as_ref()
            .map(Attention::foreseen)
            .unwrap_or_default()
    }

    /// The same, gathering its chunks into phrases this way.
    pub fn phrased(mut self, phrasing: Phrasing) -> Self {
        if let Phrasing::Usual(_) | Phrasing::Signs(_) = phrasing {
            assert!(
                matches!(self.chunking, Chunking::Usual(_) | Chunking::After(_)),
                "phrases learned from the surprise after chunks cut after signs"
            );
        }
        if let Phrasing::Random(_, seed) = phrasing {
            self.phrase_draws = seed;
        }
        self.phrasing = phrasing;
        self
    }

    /// The same, counting what follows the last sign of the chunk before, and using it to foresee.
    pub fn signing(mut self) -> Self {
        self.signed = true;
        self
    }

    /// The same, counting a chunk that begins a phrase after the start of a phrase too.
    pub fn starting(mut self) -> Self {
        self.starts = true;
        self
    }

    /// Chunks that ended with each last sign, and phrases that ended after them, as it learned.
    pub fn finals(&self) -> [(u64, u64); LETTERS] {
        self.finals
    }

    /// Cells after which it ends a phrase, the most met first; with `Signs`, the last signs after which it does.
    pub fn phrase_ends(&self) -> Vec<Vec<u8>> {
        if let Phrasing::Signs(_) = self.phrasing {
            return (0..LETTERS as u8)
                .filter(|&l| self.ends_phrase_after(0, &[l, l]))
                .map(|l| vec![l])
                .collect();
        }
        let mut ends: Vec<(u32, &Vec<u8>, Code)> = self
            .met
            .iter()
            .filter(|(_, (n, _))| *n >= self.p.born)
            .map(|(&id, (n, spelled))| (*n, spelled, id))
            .filter(|&(_, spelled, id)| self.ends_phrase_after(id, spelled))
            .collect();
        ends.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        ends.into_iter()
            .map(|(_, spelled, _)| spelled.clone())
            .collect()
    }

    /// Whether a phrase ends after this chunk, of this code and these letters, as it knows now; random phrases are
    /// drawn where chunks end.
    fn ends_phrase_after(&self, chunk: Code, letters: &[u8]) -> bool {
        match &self.phrasing {
            Phrasing::Signs(rise) => {
                if letters.is_empty() {
                    return false;
                }
                let (sum, times) = self.sign_help[final_sign(letters) as usize];
                times >= MET_PHRASE
                    && self.all_following.1 > 0
                    && sum / f64::from(times)
                        > self.all_following.0 / self.all_following.1 as f64 + f64::from(*rise)
            }
            Phrasing::Usual(rise) => {
                let (sum, times) = self.following.get(&chunk).copied().unwrap_or((0.0, 0));
                times >= MET_PHRASE
                    && self.all_following.1 > 0
                    && sum / f64::from(times)
                        < self.all_following.0 / self.all_following.1 as f64 - f64::from(*rise)
            }
            Phrasing::After(signs) => self
                .met
                .get(&chunk)
                .is_some_and(|(_, spelled)| spelled.iter().any(|l| signs.contains(l))),
            Phrasing::Word(word) => letters == word.as_slice(),
            Phrasing::Whole | Phrasing::Random(..) => false,
        }
    }

    /// The codes of runs of the cells before, of 2 letters... up to `further` + 1 chunks, the last one last, within
    /// the phrase; none once one of them is not a cell.
    fn heads(&self, past: &[Code]) -> Vec<Code> {
        let mut heads = Vec::new();
        for j in 2..=(1 + self.p.further).min(past.len()) {
            let run: Vec<Code> = past[past.len() - j..]
                .iter()
                .map(|&c| if self.is_cell(c) { c } else { 0 })
                .collect();
            if run.contains(&0) {
                break;
            }
            heads.push(joined(&run));
        }
        heads
    }

    fn is_cell(&self, id: Code) -> bool {
        id != 0 && self.met.get(&id).is_some_and(|(n, _)| *n >= self.p.born)
    }

    /// The same, keeping where each chunk that ended began.
    pub fn logged(mut self) -> Self {
        self.log = Some(Vec::new());
        self
    }

    /// The reader of letters under it.
    pub fn letters(&self) -> &L {
        &self.letters
    }

    /// Chunks that ended, since it began.
    pub fn chunked(&self) -> u64 {
        self.chunked
    }

    /// Where each chunk that ended began, in letters since it began, if it keeps them.
    pub fn begins(&self) -> Option<&[usize]> {
        self.log.as_deref()
    }

    /// Chunks met at least `born` times, most met first, with their counts.
    pub fn cells(&self) -> Vec<(Vec<u8>, u32)> {
        let mut cells: Vec<(Vec<u8>, u32)> = self
            .met
            .values()
            .filter(|(n, _)| *n >= self.p.born)
            .map(|(n, spelled)| (spelled.clone(), *n))
            .collect();
        cells.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        cells
    }

    /// Signs after which it cuts, learned from its surprise, with `Usual`.
    pub fn usual(&self) -> Vec<u8> {
        (0..LETTERS as u8).filter(|&l| self.cuts_after(l)).collect()
    }

    fn cuts_after(&self, letter: u8) -> bool {
        match &self.chunking {
            Chunking::Usual(rise) => {
                let (sum, times) = self.usual[letter as usize];
                times >= MET
                    && self.overall.1 > 0
                    && sum / f64::from(times)
                        > self.overall.0 / self.overall.1 as f64 + f64::from(*rise)
            }
            Chunking::After(signs) => signs.contains(&letter),
            _ => false,
        }
    }

    /// The cell of this chunk, or 0 if it is not one.
    fn cell(&self, chunk: &[u8]) -> Code {
        if chunk.is_empty() || chunk.len() > self.p.longest {
            return 0;
        }
        let id = code(chunk);
        if self.met.get(&id).is_some_and(|(n, _)| *n >= self.p.born) {
            id
        } else {
            0
        }
    }

    /// Counts after each of these contexts, from the first, mixed over `base`.
    fn mixed(&self, contexts: &[(Code, Code)], base: [f32; SYMBOLS]) -> [f32; SYMBOLS] {
        let mut odds = base;
        for context in contexts {
            let Some(counts) = self.seen.get(context) else {
                continue;
            };
            let all: u32 = counts.iter().sum();
            let kinds = counts.iter().filter(|&&n| n > 0).count() as f32;
            // Runs of further cells have the top bit set.
            let discount = if context.0 >> 127 == 1 {
                self.p.deeper
            } else {
                self.p.discount
            };
            let left = discount * kinds / all as f32;
            odds = std::array::from_fn(|i| {
                (counts[i] as f32 - discount).max(0.0) / all as f32 + left * odds[i]
            });
        }
        odds
    }

    /// Odds of the next letter after the chunk `before`, in the chunk begun with `begun`.
    fn after(&self, before: &[u8], begun: &[u8], base: [f32; SYMBOLS]) -> Odds {
        self.after_runs(before, begun, base, true)
    }

    /// The same, with or without the runs of further chunks.
    fn after_runs(&self, before: &[u8], begun: &[u8], base: [f32; SYMBOLS], runs: bool) -> Odds {
        if begun.len() > self.p.longest {
            return std::array::from_fn(|i| base[i]);
        }
        let (cell, letters) = (
            if self.p.before { self.cell(before) } else { 0 },
            code(begun),
        );
        // From the least to the most told: the letters of the chunk begun; what follows the last sign of the chunk
        // before; the start of a phrase; the chunk before; runs of the chunks before it.
        let mut contexts = vec![(0, letters)];
        if runs
            && self.signed
            && let Some(sign) = self.last_final
        {
            contexts.push((sign_context(sign), letters));
        }
        if runs && self.starts && self.at_start {
            contexts.push((START, letters));
        }
        if runs && let Some(family) = self.family_used(cell) {
            contexts.push((family, letters));
        }
        if cell != 0 {
            contexts.push((cell, letters));
            if runs && self.p.further > 0 {
                contexts.extend(
                    self.heads(&self.past)
                        .into_iter()
                        .map(|head| (head, letters)),
                );
            }
        }
        let next = self.mixed(&contexts, base);
        let mut odds: Odds = std::array::from_fn(|i| next[i]);
        if next[END] > 0.0 {
            // The chunk may end here: then comes the first letter of the next, after this one.
            let cell = if self.p.before { self.cell(begun) } else { 0 };
            let id = code(begun);
            let ends =
                runs && (self.starts || self.p.further > 0) && self.ends_phrase_after(id, begun);
            let mut contexts = vec![(0, 0)];
            if runs && self.signed && !begun.is_empty() {
                contexts.push((sign_context(final_sign(begun)), 0));
            }
            if runs && self.starts && ends {
                contexts.push((START, 0));
            }
            if runs && let Some(family) = self.family_used(cell) {
                contexts.push((family, 0));
            }
            if cell != 0 {
                contexts.push((cell, 0));
                // Random phrase ends are drawn only where chunks end: here the runs go on.
                if runs && self.p.further > 0 && !ends {
                    let mut past = self.past.clone();
                    past.push(id);
                    contexts.extend(self.heads(&past).into_iter().map(|head| (head, 0)));
                }
            }
            let first = self.mixed(&contexts, base);
            let all: f32 = first[..LETTERS].iter().sum();
            for (i, odds) in odds.iter_mut().enumerate() {
                *odds += next[END] * first[i] / all;
            }
        }
        odds
    }

    /// Odds of the next letter knowing only the letters of the chunk begun, not the chunks before.
    fn alone(&self, begun: &[u8], base: [f32; SYMBOLS]) -> Odds {
        self.alone_with(begun, base, None)
    }

    /// The same, knowing also the last sign of the chunk before, if given.
    fn alone_with(&self, begun: &[u8], base: [f32; SYMBOLS], sign: Option<u8>) -> Odds {
        if begun.len() > self.p.longest {
            return std::array::from_fn(|i| base[i]);
        }
        let next = match sign {
            Some(sign) => self.mixed(&[(0, code(begun)), (sign_context(sign), code(begun))], base),
            None => self.mixed(&[(0, code(begun))], base),
        };
        let mut odds: Odds = std::array::from_fn(|i| next[i]);
        if next[END] > 0.0 {
            let first = self.mixed(&[(0, 0)], base);
            let all: f32 = first[..LETTERS].iter().sum();
            for (i, odds) in odds.iter_mut().enumerate() {
                *odds += next[END] * first[i] / all;
            }
        }
        odds
    }

    /// The chunk begun ended before letter `to` of `text`. If it learns, what came after each of its letters is
    /// counted, alone and after the cell before.
    fn ends(&mut self, to: usize, learns: bool) {
        if to <= self.start {
            return;
        }
        self.chunked += 1;
        let begun = self.read - (self.text.len() - self.start);
        if let Some(log) = &mut self.log {
            log.push(begun);
        }
        let cell = if self.p.before {
            self.cell(&self.text[..self.start])
        } else {
            0
        };
        let chunk = self.text[self.start..to].to_vec();
        let heads = if cell != 0 && self.p.further > 0 {
            self.heads(&self.past)
        } else {
            Vec::new()
        };
        let family = self.family(cell);
        if learns && chunk.len() <= self.p.longest {
            for k in 0..=chunk.len() {
                let next = chunk.get(k).map_or(END, |&letter| letter as usize);
                let letters = code(&chunk[..k]);
                self.seen.entry((0, letters)).or_insert([0; SYMBOLS])[next] += 1;
                if cell != 0 {
                    self.seen.entry((cell, letters)).or_insert([0; SYMBOLS])[next] += 1;
                }
                for &head in &heads {
                    self.seen.entry((head, letters)).or_insert([0; SYMBOLS])[next] += 1;
                }
                if let Some(family) = family {
                    self.seen.entry((family, letters)).or_insert([0; SYMBOLS])[next] += 1;
                }
                if self.starts && self.at_start {
                    self.seen.entry((START, letters)).or_insert([0; SYMBOLS])[next] += 1;
                }
                if (self.signed || matches!(self.phrasing, Phrasing::Signs(_)))
                    && let Some(sign) = self.last_final
                {
                    self.seen
                        .entry((sign_context(sign), letters))
                        .or_insert([0; SYMBOLS])[next] += 1;
                }
            }
            self.met.entry(code(&chunk)).or_insert((0, chunk.clone())).0 += 1;
        }
        if !matches!(self.phrasing, Phrasing::Whole) || self.p.further > 0 {
            // What the chunk before spared this one, by the chunk before, or by its last sign.
            let last = self.last_chunk;
            if learns && matches!(self.phrasing, Phrasing::Usual(_)) && last != 0 {
                let following = self.following.entry(last).or_insert((0.0, 0));
                following.0 += self.begun_help;
                following.1 += 1;
                self.all_following.0 += self.begun_help;
                self.all_following.1 += 1;
            }
            if learns
                && matches!(self.phrasing, Phrasing::Signs(_))
                && let Some(sign) = self.last_final
            {
                let help = &mut self.sign_help[sign as usize];
                help.0 += self.begun_help;
                help.1 += 1;
                self.all_following.0 += self.begun_help;
                self.all_following.1 += 1;
            }
            self.last_final = Some(final_sign(&chunk));
            let id = if chunk.len() <= self.p.longest {
                code(&chunk)
            } else {
                0
            };
            self.last_chunk = id;
            self.past.push(id);
            if self.past.len() > 1 + self.p.further {
                self.past.remove(0);
            }
            let ends = match self.phrasing {
                Phrasing::Random(chance, _) => drawn(&mut self.phrase_draws) < chance,
                _ => self.ends_phrase_after(id, &chunk),
            };
            if learns {
                let finals = &mut self.finals[final_sign(&chunk) as usize];
                finals.0 += 1;
                finals.1 += u64::from(ends);
            }
            if ends {
                self.past.clear();
            }
            self.at_start = ends;
        }
        self.begun_help = 0.0;
        if self.attention.is_some() {
            let id = if chunk.len() <= self.p.longest {
                code(&chunk)
            } else {
                0
            };
            let cell = self.is_cell(id);
            let bits = std::mem::take(&mut self.word_bits);
            if let Some(attention) = &mut self.attention {
                attention.ended(id, &chunk, bits, cell, learns, self.senses.as_ref());
            }
        }
        if self.senses.is_some() {
            let id = if chunk.len() <= self.p.longest {
                code(&chunk)
            } else {
                0
            };
            if let Some(senses) = &mut self.senses {
                senses.ended(id, learns, &self.met);
            }
        }
        // Only the chunk that ended is kept, before the one begun.
        self.text.drain(..self.start);
        self.start = to - self.start;
    }

    /// The reader of letters learns the letter, twice if asked, or only reads it.
    fn passes(&mut self, letter: u8, learns: bool) {
        match (learns, std::mem::take(&mut self.twice)) {
            (true, true) => self.letters.learns_twice(letter),
            (true, false) => self.letters.learns(letter),
            _ => self.letters.reads(letter),
        }
    }

    fn moves_on(&mut self, letter: u8, learns: bool) {
        let odds = self.odds.take().unwrap_or_else(|| self.letters.expects());
        if let Chunking::Sliding(most) = self.chunking {
            if learns {
                for length in 0..=most.min(self.text.len()) {
                    let context = (0, code(&self.text[self.text.len() - length..]));
                    self.seen.entry(context).or_insert([0; SYMBOLS])[letter as usize] += 1;
                }
            }
            self.passes(letter, learns);
            self.text.push(letter);
            if self.text.len() > most {
                self.text.remove(0);
            }
            self.read += 1;
            return;
        }
        let now = match &self.chunking {
            Chunking::Signal(Cutting {
                signal: Signal::Surprise,
                ..
            })
            | Chunking::Usual(_) => bits(&odds, letter),
            Chunking::Signal(_) => unsure(&odds),
            _ => 0.0,
        };
        if self.attention.is_some() {
            self.word_bits += bits(&odds, letter);
        }
        if let Some((with, alone)) = self.helped.take()
            && learns
        {
            self.begun_help += f64::from(bits(&alone, letter) - bits(&with, letter));
        }
        self.passes(letter, learns);
        self.text.push(letter);
        self.read += 1;
        let last = self.text.len() - 1;
        match &self.chunking {
            Chunking::Signal(p) => {
                // A cut before the letter before, if it rose and this one does not rise again.
                let rise = p.rise;
                if let Some(level) = self.pending.take()
                    && now <= level
                {
                    self.ends(last - 1, learns);
                }
                if self.read >= 2 && now - self.signal > rise {
                    self.pending = Some(now);
                }
                self.signal = now;
            }
            Chunking::Random(chance, _) => {
                let chance = *chance;
                if self.read >= 2 && drawn(&mut self.draws) < chance {
                    self.ends(last, learns);
                }
            }
            Chunking::Told(starts) => {
                if self.read >= 2 && starts.get(self.read - 1).copied().unwrap_or(false) {
                    self.ends(last, learns);
                }
            }
            Chunking::Usual(_) | Chunking::After(_) => {
                if learns && let Some(before) = self.previous {
                    let usual = &mut self.usual[before as usize];
                    usual.0 += f64::from(now);
                    usual.1 += 1;
                    self.overall.0 += f64::from(now);
                    self.overall.1 += 1;
                }
                self.previous = Some(letter);
                if self.cuts_after(letter) {
                    self.ends(last + 1, learns);
                }
            }
            Chunking::Sliding(_) => unreachable!(),
        }
    }
}

impl<L: Reader + Send + 'static> Reader for Words<L> {
    fn expects(&mut self) -> Odds {
        let letters = self.letters.expects();
        self.odds = Some(letters);
        let base: [f32; SYMBOLS] =
            std::array::from_fn(|i| if i < LETTERS { letters[i] } else { 0.0 });
        let odds = if let Chunking::Sliding(most) = self.chunking {
            let contexts: Vec<(Code, Code)> = (0..=most.min(self.text.len()))
                .map(|length| (0, code(&self.text[self.text.len() - length..])))
                .collect();
            let next = self.mixed(&contexts, base);
            std::array::from_fn(|i| next[i])
        } else {
            let (before, begun) = self.text.split_at(self.start);
            let odds = self.after(before, begun, base);
            match (self.pending, &self.chunking) {
                (Some(level), Chunking::Signal(p)) if begun.len() > 1 => {
                    // The last letter may begin a chunk: it does if the next one does not rise again.
                    let cut =
                        self.after(&begun[..begun.len() - 1], &begun[begun.len() - 1..], base);
                    let sure = unsure(&letters);
                    std::array::from_fn(|x| {
                        let next = match p.signal {
                            Signal::Surprise => bits(&letters, x as u8),
                            Signal::Unsure => sure,
                        };
                        if next <= level { cut[x] } else { odds[x] }
                    })
                }
                _ => odds,
            }
        };
        let all: f32 = odds.iter().sum();
        let odds = odds.map(|odds| odds / all);
        let odds = match &self.attention {
            Some(attention) => attention.moves(odds, &self.text[self.start..]),
            None => odds,
        };
        if matches!(self.phrasing, Phrasing::Usual(_) | Phrasing::Signs(_))
            && !matches!(self.chunking, Chunking::Sliding(_))
        {
            // What the word before spares, or only its last sign, whatever the phrases: runs cut by phrases would
            // measure their own cuts.
            let (before, begun) = self.text.split_at(self.start);
            let with = if let Phrasing::Signs(_) = self.phrasing {
                self.alone_with(begun, base, self.last_final)
            } else {
                self.after_runs(before, begun, base, false)
            };
            let alone = self.alone(begun, base);
            let (a, b): (f32, f32) = (with.iter().sum(), alone.iter().sum());
            self.helped = Some((with.map(|odds| odds / a), alone.map(|odds| odds / b)));
        }
        odds
    }

    fn learns(&mut self, letter: u8) {
        self.moves_on(letter, true);
    }

    fn reads(&mut self, letter: u8) {
        self.moves_on(letter, false);
    }

    /// The reader of letters learns it twice, if it can; the stage counts it once, as it counts chunks.
    fn learns_twice(&mut self, letter: u8) {
        self.twice = true;
        self.moves_on(letter, true);
    }

    fn holds(&self) -> usize {
        let met: usize = self
            .met
            .values()
            .map(|(_, spelled)| spelled.len() + 5)
            .sum();
        // A context is two codes of 4 numbers each; so is a chunk and what it spared the next.
        self.letters.holds()
            + self.seen.len() * (SYMBOLS + 8)
            + met
            + self.following.len() * 7
            + self.past.len() * 4
            + self.attention.as_ref().map_or(0, Attention::holds)
            + self.senses.as_ref().map_or(0, Senses::holds)
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(Words::<Box<dyn Reader + Send>> {
            p: self.p,
            letters: self.letters.copy(),
            chunking: self.chunking.clone(),
            draws: self.draws,
            text: self.text.clone(),
            start: self.start,
            read: self.read,
            signal: self.signal,
            pending: self.pending,
            odds: self.odds,
            twice: false,
            previous: self.previous,
            usual: self.usual,
            overall: self.overall,
            phrasing: self.phrasing.clone(),
            past: self.past.clone(),
            helped: self.helped,
            last_chunk: self.last_chunk,
            last_final: self.last_final,
            sign_help: self.sign_help,
            finals: self.finals,
            signed: self.signed,
            starts: self.starts,
            at_start: self.at_start,
            begun_help: self.begun_help,
            following: self.following.clone(),
            all_following: self.all_following,
            phrase_draws: self.phrase_draws,
            seen: self.seen.clone(),
            met: self.met.clone(),
            chunked: self.chunked,
            log: self.log.clone(),
            attention: self.attention.clone(),
            word_bits: self.word_bits,
            senses: self.senses.clone(),
        })
    }

    fn messages(&self) -> u64 {
        self.letters.messages()
    }

    fn speaking(&self) -> usize {
        self.letters.speaking()
    }

    fn sorted(&self) -> usize {
        self.letters.sorted()
    }

    fn traffic(&self) -> [u64; 3] {
        self.letters.traffic()
    }

    fn words(&self) -> Vec<(Vec<u8>, u32)> {
        self.cells()
    }

    fn cuts_after(&self) -> Vec<u8> {
        self.usual()
    }

    fn ends_phrases(&self) -> Vec<Vec<u8>> {
        self.phrase_ends()
    }

    fn attended(&self) -> Vec<(Vec<u8>, f32)> {
        self.notebook()
    }

    fn foreseen(&self) -> Vec<(Vec<u8>, f32)> {
        Words::foreseen(self)
    }

    fn neighbours(&self) -> Vec<(Vec<u8>, Vec<Vec<u8>>)> {
        let Some(senses) = &self.senses else {
            return Vec::new();
        };
        let spelled = |c: &Code| self.met.get(c).map(|(_, s)| s.clone());
        senses
            .placed()
            .filter_map(|(w, near)| {
                Some((
                    spelled(w)?,
                    near.iter().filter_map(|(v, _)| spelled(v)).collect(),
                ))
            })
            .collect()
    }

    fn placing(&self) -> (u32, f64) {
        self.senses
            .as_ref()
            .map_or((0, 0.0), |s| (s.placings(), s.changed()))
    }

    fn phrase_counts(&self) -> Vec<(u64, u64)> {
        self.finals.to_vec()
    }

    fn work(&self) -> usize {
        // Up to four contexts mixed over the odds of the letters and an end, twice when a cut is pending, and the
        // letters of each chunk counted twice, about once a letter.
        let contexts = match self.chunking {
            Chunking::Sliding(most) => most + 1,
            _ => (4 + 2 * self.p.further) * if self.pending.is_some() { 2 } else { 1 } + 2,
        };
        self.letters.work() + 2 * contexts * SYMBOLS
    }
}

/// The letters' places, so that a word may be printed.
pub fn spelled(letters: &[u8]) -> String {
    let alphabet: Vec<char> = super::reading::ALPHABET.chars().collect();
    debug_assert_eq!(alphabet.len(), LETTERS);
    letters.iter().map(|&l| alphabet[l as usize]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spoken_text_drops_spaces_and_signs_and_keeps_where_words_began() {
        let (heard, starts) = spoken(&letters("le chat, l'eau."));
        assert_eq!(spelled(&heard), "lechatleau");
        let begins: Vec<usize> = (0..starts.len()).filter(|&i| starts[i]).collect();
        assert_eq!(begins, vec![0, 2, 6, 7]);
    }

    #[test]
    fn cuts_go_where_the_signal_rises_and_are_scored_against_the_words() {
        let signal = [3.0, 1.0, 1.0, 4.0, 2.0, 1.0, 5.0, 6.5, 1.0];
        let p = Cutting {
            signal: Signal::Surprise,
            rise: 1.0,
        };
        let cut = cuts(p, &signal);
        // At 3 it rises and falls after; at 6 it rises but rises again at 7, which is cut.
        let begins: Vec<usize> = (0..cut.len()).filter(|&i| cut[i]).collect();
        assert_eq!(begins, vec![0, 3, 7]);
        let starts = [true, false, false, true, false, false, true, false, false];
        let [precision, recall, _] = scored(&cut, &starts, 0);
        assert!((precision - 2.0 / 3.0).abs() < 1e-9 && (recall - 2.0 / 3.0).abs() < 1e-9);
        // Chunks 0..3 is a word; 3..7 is not.
        assert_eq!(whole(&cut, &starts, 0)[0], 0.5);
    }

    #[test]
    fn odds_that_know_nothing_are_most_unsure() {
        let flat = [1.0 / LETTERS as f32; LETTERS];
        assert!((unsure(&flat) - (LETTERS as f32).log2()).abs() < 1e-3);
        let mut sure = [0.0; LETTERS];
        sure[0] = 1.0;
        assert!(unsure(&sure) < 0.1);
    }

    fn sample() -> Vec<u8> {
        letters(&"le chat voit le chien. le chien voit le chat, et le chat dort. ".repeat(40))
    }

    #[test]
    fn a_reader_of_words_cuts_where_cuts_go() {
        use crate::texts::reading::Counts;
        let (heard, _) = spoken(&sample());
        let p = Cutting {
            signal: Signal::Surprise,
            rise: 1.0,
        };
        let mut alone = Counts::new(3, 0.8, None, None);
        let signal: Vec<f32> = heard
            .iter()
            .map(|&l| {
                let b = bits(&alone.expects(), l);
                alone.learns(l);
                b
            })
            .collect();
        let cut = cuts(p, &signal);
        let mut words = Words::new(
            WORDING,
            Counts::new(3, 0.8, None, None),
            Chunking::Signal(p),
        )
        .logged();
        for &l in &heard {
            words.expects();
            words.learns(l);
        }
        // A chunk is logged when it ends, so the last is not; the first begins at 0.
        let decided: Vec<usize> = (0..heard.len() - 1).filter(|&i| cut[i]).collect();
        let logged = words.begins().unwrap();
        assert!(logged.len() > 10);
        assert_eq!(logged, &decided[..logged.len()]);
        assert!(decided.len() - logged.len() <= 1);
        assert_eq!(words.chunked(), logged.len() as u64);
    }

    #[test]
    fn codes_of_letters_never_meet() {
        let a = letters("abcdefghijklmnopqrstuvwxyzéèêàâçùûîôëïœ");
        let mut codes = HashMap::new();
        for &x in &a {
            for &y in &a {
                assert!(codes.insert(code(&[x, y]), ()).is_none());
                assert!(!codes.contains_key(&code(&[x])));
            }
        }
        assert_ne!(code(&letters("ad")), code(&letters("e")));
        assert_ne!(code(&[]), code(&letters("a")));
    }

    #[test]
    fn sliding_counts_over_the_letters_read_better_on_what_repeats() {
        use crate::texts::reading::Counts;
        let (heard, _) = spoken(&sample());
        let mut over = Words::new(
            WORDING,
            Counts::new(0, 0.8, None, None),
            Chunking::Sliding(4),
        );
        let mut alone = Counts::new(0, 0.8, None, None);
        let (mut theirs, mut its) = (0.0, 0.0);
        for &l in &heard {
            theirs += bits(&over.expects(), l);
            its += bits(&alone.expects(), l);
            over.learns(l);
            alone.learns(l);
        }
        assert!(theirs < 0.5 * its, "{theirs} {its}");
        assert!(over.cells().is_empty() && over.chunked() == 0);
    }

    #[test]
    fn told_where_words_begin_it_keeps_cells_of_the_words_and_reads_them_better() {
        use crate::texts::reading::Counts;
        // Two letters do not tell which word comes after "ch"; the word before does.
        let (heard, starts) = spoken(&letters(&"le chat dort. un chien court. ".repeat(60)));
        let mut words = Words::new(
            WORDING,
            Counts::new(2, 0.8, None, None),
            Chunking::Told(starts),
        );
        let mut alone = Counts::new(2, 0.8, None, None);
        let (mut theirs, mut its) = (0.0, 0.0);
        for (i, &l) in heard.iter().enumerate() {
            let (a, b) = (bits(&words.expects(), l), bits(&alone.expects(), l));
            if i > heard.len() / 2 {
                theirs += a;
                its += b;
            }
            words.learns(l);
            alone.learns(l);
        }
        let mut cells: Vec<String> = words.cells().iter().map(|(c, _)| spelled(c)).collect();
        cells.sort();
        assert_eq!(cells, ["chat", "chien", "court", "dort", "le", "un"]);
        assert!(theirs < 0.5 * its, "{theirs} {its}");
    }

    #[test]
    fn its_odds_add_up_to_one_a_copy_expects_the_same_and_reading_teaches_nothing() {
        use crate::texts::reading::Reads;
        let (heard, _) = spoken(&sample());
        let p = Cutting {
            signal: Signal::Surprise,
            rise: 1.0,
        };
        let mut words = Words::new(
            WORDING,
            Reads::new(super::super::reading::READING),
            Chunking::Signal(p),
        );
        for &l in &heard[..1500] {
            let odds = words.expects();
            assert!((odds.iter().sum::<f32>() - 1.0).abs() < 1e-4);
            words.learns(l);
        }
        let mut copy = words.copy();
        assert_eq!(copy.expects(), words.expects());
        let (holds, cells) = (words.holds(), words.cells());
        for &l in &heard[1500..] {
            words.expects();
            words.reads(l);
        }
        assert_eq!((words.holds(), words.cells()), (holds, cells));
    }

    #[test]
    fn random_chunks_come_at_their_chance() {
        use crate::texts::reading::Counts;
        let (heard, _) = spoken(&sample());
        let mut words = Words::new(
            WORDING,
            Counts::new(1, 0.8, None, None),
            Chunking::Random(0.2, 3),
        );
        for &l in &heard {
            words.expects();
            words.learns(l);
        }
        let rate = words.chunked() as f64 / heard.len() as f64;
        assert!((rate - 0.2).abs() < 0.03, "{rate}");
    }

    /// Words drawn at random, with spaces: what follows a space is hard to foresee, what follows a letter less.
    fn babble(seed: u64, count: usize) -> Vec<u8> {
        let vocabulary = [
            "le", "chat", "dort", "sur", "mur", "chien", "court", "dans", "pré", "petit", "l'eau",
        ];
        let mut state = seed;
        let text: Vec<&str> = (0..count)
            .map(|_| vocabulary[(drawn(&mut state) * vocabulary.len() as f64) as usize])
            .collect();
        letters(&text.join(" "))
    }

    #[test]
    fn it_learns_to_cut_after_the_space_by_its_surprise() {
        use crate::texts::reading::Counts;
        let text = babble(5, 3_000);
        let space = letters(" ")[0];
        let mut words = Words::new(
            STACKING,
            Counts::new(3, 0.8, None, None),
            Chunking::Usual(USUALLY),
        )
        .logged();
        // Not before it met the signs often enough.
        assert!(words.usual().is_empty());
        for &l in &text {
            words.expects();
            words.learns(l);
        }
        assert_eq!(words.usual(), vec![space]);
        // Once learned, each chunk begins after a space.
        let late: Vec<usize> = words
            .begins()
            .unwrap()
            .iter()
            .copied()
            .filter(|&b| b > 2_000)
            .collect();
        assert!(!late.is_empty());
        assert!(late.iter().all(|&b| text[b - 1] == space), "{late:?}");
        // Told to cut after the space, it cuts at the same places, from the start.
        let mut told = Words::new(
            STACKING,
            Counts::new(3, 0.8, None, None),
            Chunking::After(vec![space]),
        )
        .logged();
        for &l in &text {
            told.expects();
            told.learns(l);
        }
        let told_late: Vec<usize> = told
            .begins()
            .unwrap()
            .iter()
            .copied()
            .filter(|&b| b > 2_000)
            .collect();
        assert_eq!(told_late, late);
        // Its odds still add up to one, as a word begins.
        let all: f32 = words.expects().iter().sum();
        assert!((all - 1.0).abs() < 1e-4, "{all}");
    }

    #[test]
    fn knowing_the_word_before_reads_better_and_learning_twice_reaches_the_letters() {
        use crate::texts::reading::{Counts, READING, Reads};
        // A word follows another as a rule: each word is followed by the next of a list.
        let list = [
            "le", "chat", "dort", "sur", "le", "mur", "petit", "chien", "court", "dans", "le",
            "pré",
        ];
        let text = letters(&list.repeat(300).join(" "));
        let score = |before: bool| -> f32 {
            let p = Wording { before, ..STACKING };
            let mut words =
                Words::new(p, Counts::new(1, 0.8, None, None), Chunking::Usual(USUALLY));
            let mut bits_late = 0.0;
            for (i, &l) in text.iter().enumerate() {
                let odds = words.expects();
                if i > text.len() / 2 {
                    bits_late += bits(&odds, l);
                }
                words.learns(l);
            }
            bits_late
        };
        assert!(
            score(true) < score(false) * 0.8,
            "{} {}",
            score(true),
            score(false)
        );
        // Learning twice goes to the letters under it, which only bodies can.
        let mut words = Words::new(STACKING, Reads::new(READING), Chunking::Usual(USUALLY));
        let mut once = Words::new(STACKING, Reads::new(READING), Chunking::Usual(USUALLY));
        for &l in &text[..400] {
            words.expects();
            words.learns_twice(l);
            once.expects();
            once.learns(l);
        }
        assert_ne!(
            words.expects().map(f32::to_bits),
            once.expects().map(f32::to_bits)
        );
        assert_eq!(words.chunked(), once.chunked());
    }

    #[test]
    fn the_words_before_count_within_phrases_told_or_learned() {
        use crate::texts::reading::Counts;
        // Runs of code never meet the code of a chunk.
        assert_ne!(
            joined(&[code(&letters("le "))]) >> 127,
            code(&letters("le ")) >> 127
        );
        // A word follows the two before it as a rule, the word before alone does not tell it.
        let list = [
            "le", "chat", "dort.", "le", "chien", "court.", "un", "chat", "court.", "un", "chien",
            "dort.",
        ];
        let text = letters(&list.repeat(200).join(" "));
        let score = |further: usize, phrasing: Phrasing| -> (f32, Words<Counts>) {
            let p = Wording {
                further,
                ..STACKING
            };
            // Told to cut after the space: what is tested here is what follows the words, not where they end.
            let space = letters(" ")[0];
            let mut words = Words::new(
                p,
                Counts::new(1, 0.8, None, None),
                Chunking::After(vec![space]),
            )
            .phrased(phrasing);
            let mut late = 0.0;
            for (i, &l) in text.iter().enumerate() {
                let odds = words.expects();
                if i > text.len() / 2 {
                    late += bits(&odds, l);
                }
                words.learns(l);
            }
            (late, words)
        };
        let (once, _) = score(0, Phrasing::Whole);
        let (twice, _) = score(1, Phrasing::Whole);
        assert!(twice < once * 0.9, "{twice} {once}");
        // Told, a phrase ends after the words that hold a full stop, and only those.
        let stop = letters(".")[0];
        let (_, told) = score(1, Phrasing::After(vec![stop]));
        let ends = told.phrase_ends();
        assert!(
            !ends.is_empty() && ends.iter().all(|w| w.contains(&stop)),
            "{ends:?}"
        );
        // Learned, it keeps learning from its own help, and a copy knows the same.
        let (_, learned) = score(1, Phrasing::Usual(0.5));
        assert!(learned.all_following.1 > 1_000);
        let mut copy = learned.copy();
        let mut same = learned;
        assert_eq!(
            copy.expects().map(f32::to_bits),
            same.expects().map(f32::to_bits)
        );
    }

    #[test]
    fn it_learns_after_which_last_sign_phrases_end_and_knows_how_they_begin() {
        use crate::texts::reading::Counts;
        // Sentences of words drawn at random, each begun by "il" or "elle" and ended by a full stop: that a word
        // ends with a full stop tells much of the next one, that it ends with a letter does not.
        let middle = [
            "le", "chat", "dort", "sur", "mur", "chien", "court", "dans", "pré", "petit",
        ];
        let mut state = 9u64;
        let mut text = String::new();
        for _ in 0..600 {
            text += if drawn(&mut state) < 0.5 {
                "il"
            } else {
                "elle"
            };
            for _ in 0..3 + (drawn(&mut state) * 4.0) as usize {
                text += " ";
                text += middle[(drawn(&mut state) * middle.len() as f64) as usize];
            }
            text += ". ";
        }
        let text = letters(&text);
        let stop = letters(".")[0];
        let space = letters(" ")[0];
        let read = |starts: bool| -> (f32, Words<Counts>) {
            let p = Wording {
                further: 2,
                ..STACKING
            };
            let words = Words::new(
                p,
                Counts::new(1, 0.8, None, None),
                Chunking::After(vec![space]),
            )
            .phrased(Phrasing::Signs(USUALLY));
            let mut words = if starts { words.starting() } else { words };
            let mut late = 0.0;
            for (i, &l) in text.iter().enumerate() {
                let odds = words.expects();
                if i > text.len() / 2 {
                    late += bits(&odds, l);
                }
                words.learns(l);
            }
            (late, words)
        };
        let (with, words) = read(true);
        // The full stop, and only it, ends phrases; and phrases end after the words that end with it.
        assert_eq!(words.phrase_ends(), vec![vec![stop]]);
        let (stops, ends) = words.finals()[stop as usize];
        assert!(stops > 500 && ends > stops * 9 / 10, "{stops} {ends}");
        // Knowing where a phrase begins foresees better.
        let (without, _) = read(false);
        assert!(with < without, "{with} {without}");
        // A copy knows the same.
        let mut copy = words.copy();
        let mut same = words;
        assert_eq!(
            copy.expects().map(f32::to_bits),
            same.expects().map(f32::to_bits)
        );
    }
}
