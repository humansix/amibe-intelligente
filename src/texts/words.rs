//! From letters to words: a reader's own surprise tells where chunks begin.
//!
//! The text is read without its spaces and signs, as speech is heard, and the places where words began are kept
//! apart, only to score the cuts.

use std::collections::HashMap;

use super::reading::{LETTERS, Odds, Reader, bits, floored, letters};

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
    /// Where the signal of the reader of letters rises, as [`cuts`] does.
    Signal(Cutting),
    /// At random, before each letter with this chance: a control.
    Random(f64, u64),
    /// Told where words began, as [`spoken`] keeps it: the best it could do.
    Told(Vec<bool>),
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
}

/// Chosen on practice books.
pub const WORDING: Wording = Wording {
    born: 2,
    longest: 16,
    discount: 0.8,
};

/// The end of a chunk, after the letters.
const END: usize = LETTERS;
const SYMBOLS: usize = LETTERS + 1;

/// A second stage over a reader of letters. It cuts what it reads into chunks, by the surprise of the reader of
/// letters, and keeps a cell for each chunk met often enough. It counts what came after the letters of the chunk
/// begun so far, alone and after the cell before. Its odds are those of the reader of letters, corrected by these
/// counts.
pub struct Words {
    p: Wording,
    letters: Box<dyn Reader + Send>,
    chunking: Chunking,
    /// State of the draws of random chunks.
    draws: u64,
    /// Letters read, from the start of the chunk before the one begun.
    text: Vec<u8>,
    /// Where the chunk begun starts in `text`, and where the one before started.
    start: usize,
    before: Option<usize>,
    /// Letters read since it began, to know where words began when it is told.
    read: usize,
    /// Signal of the last two letters, and odds of the reader of letters for the next.
    signal: [f32; 2],
    odds: Option<Odds>,
    /// What came after each context: `[next letter or end]`.
    seen: HashMap<u64, [u32; SYMBOLS]>,
    /// Chunks that ended.
    chunked: u64,
    /// Times each chunk was met, and how it is spelled.
    met: HashMap<u64, (u32, Vec<u8>)>,
}

fn key(cell: Option<u64>, letters: &[u8]) -> u64 {
    let start = cell.map_or(1, |cell| cell.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 2);
    letters.iter().fold(start, |key, &letter| {
        (key ^ (u64::from(letter) + 1)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Words {
    pub fn new(p: Wording, letters: Box<dyn Reader + Send>, chunking: Chunking) -> Self {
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
            before: None,
            read: 0,
            signal: [0.0; 2],
            odds: None,
            seen: HashMap::new(),
            chunked: 0,
            met: HashMap::new(),
        }
    }

    /// Chunks that ended, since it began.
    pub fn chunked(&self) -> u64 {
        self.chunked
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

    /// The cell of the chunk from `from` to `to` in `text`, if it is one.
    fn cell(&self, from: usize, to: usize) -> Option<u64> {
        let chunk = &self.text[from..to];
        let id = key(None, chunk);
        (chunk.len() <= self.p.longest && self.met.get(&id).is_some_and(|(n, _)| *n >= self.p.born))
            .then_some(id)
    }

    /// Counts for these letters of a chunk, alone then after its cell, mixed over `base`.
    fn mixed(&self, cell: Option<u64>, letters: &[u8], base: [f32; SYMBOLS]) -> [f32; SYMBOLS] {
        let mut odds = base;
        if letters.len() > self.p.longest {
            return odds;
        }
        let contexts = [
            Some(key(None, letters)),
            cell.map(|cell| key(Some(cell), letters)),
        ];
        for context in contexts.into_iter().flatten() {
            let Some(counts) = self.seen.get(&context) else {
                continue;
            };
            let all: u32 = counts.iter().sum();
            let kinds = counts.iter().filter(|&&n| n > 0).count() as f32;
            let left = self.p.discount * kinds / all as f32;
            odds = std::array::from_fn(|i| {
                (counts[i] as f32 - self.p.discount).max(0.0) / all as f32 + left * odds[i]
            });
        }
        odds
    }

    /// The chunk begun ended before letter `to` of `text`. If it learns, what came after each of its letters is
    /// counted, alone and after the cell before.
    fn ends(&mut self, to: usize, learns: bool) {
        self.chunked += 1;
        let from = self.start;
        let cell = self.before.and_then(|before| self.cell(before, from));
        let chunk = self.text[from..to].to_vec();
        if learns && chunk.len() <= self.p.longest {
            for k in 0..=chunk.len() {
                let next = chunk.get(k).map_or(END, |&letter| letter as usize);
                let contexts = [
                    Some(key(None, &chunk[..k])),
                    cell.map(|cell| key(Some(cell), &chunk[..k])),
                ];
                for context in contexts.into_iter().flatten() {
                    self.seen.entry(context).or_insert([0; SYMBOLS])[next] += 1;
                }
            }
            self.met.entry(key(None, &chunk)).or_insert((0, chunk)).0 += 1;
        }
        // Only the chunk that ended is kept, before the one begun.
        self.text.drain(..from);
        self.start = to - from;
        self.before = Some(0);
    }

    fn moves_on(&mut self, letter: u8, learns: bool) {
        let odds = self.odds.take().unwrap_or_else(|| self.letters.expects());
        let now = match &self.chunking {
            Chunking::Signal(Cutting {
                signal: Signal::Surprise,
                ..
            }) => bits(&odds, letter),
            Chunking::Signal(_) => unsure(&odds),
            _ => 0.0,
        };
        if learns {
            self.letters.learns(letter);
        } else {
            self.letters.reads(letter);
        }
        self.text.push(letter);
        self.read += 1;
        // Whether a chunk began at the letter before, decided now.
        let at = self.read - 2;
        let cut = self.read >= 2
            && match &self.chunking {
                Chunking::Signal(p) => {
                    self.signal[1] - self.signal[0] > p.rise && now <= self.signal[1]
                }
                Chunking::Random(chance, _) => drawn(&mut self.draws) < *chance,
                Chunking::Told(starts) => starts.get(at).copied().unwrap_or(false),
            };
        self.signal = [self.signal[1], now];
        if cut {
            let to = self.text.len() - 2;
            if to > self.start {
                self.ends(to, learns);
            }
        }
    }
}

impl Reader for Words {
    fn expects(&mut self) -> Odds {
        let letters = self.letters.expects();
        self.odds = Some(letters);
        let base: [f32; SYMBOLS] =
            std::array::from_fn(|i| if i < LETTERS { letters[i] } else { 0.0 });
        let cell = self.before.and_then(|before| self.cell(before, self.start));
        let next = self.mixed(cell, &self.text[self.start..], base);
        let mut odds: Odds = std::array::from_fn(|i| next[i]);
        if next[END] > 0.0 {
            // The chunk may end here: then comes the first letter of the next, after this one.
            let first = self.mixed(self.cell(self.start, self.text.len()), &[], base);
            let all: f32 = first[..LETTERS].iter().sum();
            for (i, odds) in odds.iter_mut().enumerate() {
                *odds += next[END] * first[i] / all;
            }
        }
        let all: f32 = odds.iter().sum();
        odds.map(|odds| odds / all)
    }

    fn learns(&mut self, letter: u8) {
        self.moves_on(letter, true);
    }

    fn reads(&mut self, letter: u8) {
        self.moves_on(letter, false);
    }

    fn holds(&self) -> usize {
        let met: usize = self
            .met
            .values()
            .map(|(_, spelled)| spelled.len() + 2)
            .sum();
        self.letters.holds() + self.seen.len() * (SYMBOLS + 1) + met
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(Words {
            p: self.p,
            letters: self.letters.copy(),
            chunking: self.chunking.clone(),
            draws: self.draws,
            text: self.text.clone(),
            start: self.start,
            before: self.before,
            read: self.read,
            signal: self.signal,
            odds: self.odds,
            seen: self.seen.clone(),
            chunked: self.chunked,
            met: self.met.clone(),
        })
    }

    fn work(&self) -> usize {
        // Four contexts mixed over the odds of the letters and an end, and the letters of the chunk counted after
        // each, about once a letter.
        self.letters.work() + 4 * 2 * SYMBOLS + 2 * SYMBOLS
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
    fn a_reader_of_words_cuts_where_cuts_go_one_letter_late() {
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
            Box::new(Counts::new(3, 0.8, None, None)),
            Chunking::Signal(p),
        );
        for &l in &heard {
            words.expects();
            words.learns(l);
        }
        let decided = (1..heard.len() - 1).filter(|&i| cut[i]).count() as u64;
        assert!(decided > 10);
        assert_eq!(words.chunked(), decided);
    }

    #[test]
    fn told_where_words_begin_it_keeps_cells_of_the_words_and_reads_them_better() {
        use crate::texts::reading::Counts;
        // Two letters do not tell which word comes after "ch"; the word before does.
        let (heard, starts) = spoken(&letters(&"le chat dort. un chien court. ".repeat(60)));
        let mut words = Words::new(
            WORDING,
            Box::new(Counts::new(2, 0.8, None, None)),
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
            Box::new(Reads::new(super::super::reading::READING)),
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
            Box::new(Counts::new(1, 0.8, None, None)),
            Chunking::Random(0.2, 3),
        );
        for &l in &heard {
            words.expects();
            words.learns(l);
        }
        let rate = words.chunked() as f64 / heard.len() as f64;
        assert!((rate - 0.2).abs() < 0.03, "{rate}");
    }
}
