//! Attention by counting (experiment 49): what a stage of words says after a line depends on the line.
//!
//! When a turn ends, its most surprising words are kept in a notebook, weighted by their surprise. While the next
//! turn is read or said, the words that usually come in an answer to a line holding these words, more than in any
//! answer, and the words of the line themselves, are foreseen a little more. The links from words of a line to
//! words of its answer are counted, turn after turn, as it learns. No tensor and no gradient: surprise gives the
//! weights, counts give the links.

use std::collections::{HashMap, VecDeque};

use crate::texts::reading::{LETTERS, Odds};
use crate::texts::senses::Senses;

/// How a stage attends to the line before the turn begun.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attending {
    /// Words of the line kept in the notebook, the most surprising first (0: all of them).
    pub top: usize,
    /// All words of the line weigh the same, rather than by their surprise.
    pub equal: bool,
    /// Words that usually come in an answer to the words of the line are foreseen more.
    pub links: bool,
    /// Weight given to saying again the words of the line, against the links.
    pub copy: f32,
    /// How much the words attended to may weigh, at most, in the odds of the next letter, mixed with the stage's.
    pub weight: f32,
    /// If above 0, the odds of the next letter are multiplied rather than mixed (experiment 51): each by one plus this
    /// many times the share of the mass of the words attended to whose next letter it is, scaled down as `weight`
    /// is when that mass is small, then made to add up to one again. Attention then moves only the odds the stage
    /// leaves open: a letter the stage is sure of stays sure. 0: mixed, with `weight`.
    pub times: f32,
    /// Links learned from a line drawn at random among the last ones, rather than the line just before; the turn
    /// is still foreseen from the line just before: a control.
    pub random: bool,
}

/// Chosen on practice in experiment 49: all the words of the line, weighted by their surprise.
pub const ATTENDING: Attending = Attending {
    top: 0,
    equal: false,
    links: true,
    copy: 0.5,
    weight: 0.3,
    times: 0.0,
    random: false,
};

/// Chosen on practice in experiment 51, for scenes and the sentences that name what is in them: odds multiplied 30
/// times rather than mixed, and no word of the line said again.
pub const SEEING: Attending = Attending {
    copy: 0.0,
    times: 30.0,
    ..ATTENDING
};

/// A link counts once a word was in this many lines answered, and once it led to a word in this many answers.
const LINES: u32 = 3;
const PAIRS: u32 = 2;
/// Lines kept for the random control, and answer words attended to at most.
const EARLIER: usize = 50;
const CANDIDATES: usize = 300;
/// The mass of attended words at which they weigh half of `weight`.
const HALF: f32 = 0.1;

type Code = u128;

/// A word of a turn: its code, its letters, and how surprised the reader of letters was by them, in bits.
#[derive(Debug, Clone)]
struct Said {
    code: Code,
    letters: Vec<u8>,
    bits: f32,
    cell: bool,
}

#[derive(Debug, Clone)]
pub struct Attention {
    p: Attending,
    /// The code of the turn mark, as a chunk, and its letters.
    mark: Code,
    mark_letters: Vec<u8>,
    /// Words of the turn begun; the words of the line before, with their weights summing to 1.
    turn: Vec<Said>,
    notebook: Vec<(Said, f32)>,
    /// The line the turn begun is learned as an answer to: the line just before, or one drawn at random.
    teacher: Vec<(Said, f32)>,
    earlier: VecDeque<Vec<(Said, f32)>>,
    draws: u64,
    /// For each word of a line, the answers after it in which each word came; the lines answered that held it;
    /// the answers in which each word came; and the answers.
    links: HashMap<Code, HashMap<Code, u32>>,
    lines: HashMap<Code, u32>,
    answers: HashMap<Code, u32>,
    turns: u32,
    /// Words it may say in the turn begun, with the mass each is given, and their letters.
    candidates: Vec<(Vec<u8>, f32)>,
}

impl Attention {
    pub fn new(p: Attending, mark: Code, mark_letters: &[u8]) -> Self {
        Self {
            p,
            mark,
            mark_letters: mark_letters.to_vec(),
            turn: Vec::new(),
            notebook: Vec::new(),
            teacher: Vec::new(),
            earlier: VecDeque::new(),
            draws: 7,
            links: HashMap::new(),
            lines: HashMap::new(),
            answers: HashMap::new(),
            turns: 0,
            candidates: Vec::new(),
        }
    }

    /// A chunk ended: a word of the turn, or the mark that ends it.
    pub fn ended(
        &mut self,
        code: Code,
        letters: &[u8],
        bits: f32,
        cell: bool,
        learns: bool,
        senses: Option<&Senses>,
    ) {
        if code != self.mark {
            if code != 0 {
                self.turn.push(Said {
                    code,
                    letters: letters.to_vec(),
                    bits,
                    cell,
                });
            }
            return;
        }
        // A turn in which nothing was said answers nothing (experiment 51).
        if learns && !self.teacher.is_empty() && !self.turn.is_empty() {
            self.learn();
        }
        let line = self.kept();
        self.teacher = if self.p.random && self.earlier.len() >= 2 {
            // A line drawn among the earlier ones, not the one just before.
            let k =
                (crate::texts::words::drawn(&mut self.draws) * self.earlier.len() as f64) as usize;
            self.earlier[k.min(self.earlier.len() - 1)].clone()
        } else {
            line.clone()
        };
        self.notebook = line.clone();
        self.earlier.push_back(line);
        if self.earlier.len() > EARLIER {
            self.earlier.pop_front();
        }
        self.turn.clear();
        self.candidates = self.scores(senses);
    }

    /// The turn that ended answered the notebook: its words are counted after each word of the notebook.
    fn learn(&mut self) {
        let mut answer: Vec<Code> = self
            .turn
            .iter()
            .filter(|s| s.cell)
            .map(|s| s.code)
            .collect();
        answer.sort_unstable();
        answer.dedup();
        self.turns += 1;
        for &a in &answer {
            *self.answers.entry(a).or_insert(0) += 1;
        }
        for (q, _) in &self.teacher {
            if !q.cell {
                continue;
            }
            *self.lines.entry(q.code).or_insert(0) += 1;
            let after = self.links.entry(q.code).or_default();
            for &a in &answer {
                *after.entry(a).or_insert(0) += 1;
            }
        }
    }

    /// The words of the turn that ended kept in the notebook, with their weights.
    fn kept(&self) -> Vec<(Said, f32)> {
        let mut words: Vec<Said> = self.turn.clone();
        // A word said twice weighs once, with its greater surprise.
        words.sort_by(|a, b| a.code.cmp(&b.code).then(b.bits.total_cmp(&a.bits)));
        words.dedup_by(|a, b| a.code == b.code);
        if !self.p.equal {
            words.sort_by(|a, b| b.bits.total_cmp(&a.bits));
            if self.p.top > 0 {
                words.truncate(self.p.top);
            }
        }
        let weights: Vec<f32> = words
            .iter()
            .map(|w| if self.p.equal { 1.0 } else { w.bits.max(0.0) })
            .collect();
        let all: f32 = weights.iter().sum();
        if all <= 0.0 {
            return Vec::new();
        }
        words
            .into_iter()
            .zip(weights)
            .map(|(w, x)| (w, x / all))
            .collect()
    }

    /// The words of the turn begun, each with the mass the notebook gives it: what the words of the line lead to
    /// more than any line does, and the words of the line themselves.
    fn scores(&self, senses: Option<&Senses>) -> Vec<(Vec<u8>, f32)> {
        let mut mass: HashMap<Code, (f32, Vec<u8>)> = HashMap::new();
        if self.p.links && self.turns > 0 {
            // Each word of the line, and its nearest words if the stage places its words, with a share.
            let mut sources: Vec<(Code, f32)> = Vec::new();
            for (q, w) in &self.notebook {
                sources.push((q.code, *w));
                if let Some(senses) = senses.filter(|s| s.p.links > 0.0) {
                    for &(v, near) in senses.near(q.code) {
                        sources.push((v, w * near * senses.p.links));
                    }
                }
            }
            for &(q, w) in &sources {
                let Some(&n) = self.lines.get(&q) else {
                    continue;
                };
                if n < LINES {
                    continue;
                }
                let Some(after) = self.links.get(&q) else {
                    continue;
                };
                for (&a, &k) in after {
                    if k < PAIRS {
                        continue;
                    }
                    let given = k as f32 / n as f32;
                    let usual =
                        self.answers.get(&a).copied().unwrap_or(0) as f32 / self.turns as f32;
                    let more = given - usual;
                    if more > 0.0 {
                        mass.entry(a).or_insert((0.0, Vec::new())).0 +=
                            (1.0 - self.p.copy) * w * more;
                    }
                }
            }
        }
        if self.p.copy > 0.0 {
            for (q, w) in &self.notebook {
                let entry = mass.entry(q.code).or_insert((0.0, Vec::new()));
                entry.0 += self.p.copy * w;
                entry.1 = q.letters.clone();
            }
        }
        let mut found: Vec<(Code, f32, Vec<u8>)> =
            mass.into_iter().map(|(c, (m, l))| (c, m, l)).collect();
        found.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        found.truncate(CANDIDATES);
        found
            .into_iter()
            .filter_map(|(c, m, l)| {
                let letters = if l.is_empty() { self.spelled(c)? } else { l };
                Some((letters, m))
            })
            .collect()
    }

    /// The letters of a word counted in answers, from its code.
    fn spelled(&self, code: Code) -> Option<Vec<u8>> {
        let mut letters = Vec::new();
        let mut c = code;
        while c > 0 {
            letters.push(((c & 63) - 1) as u8);
            c >>= 6;
        }
        letters.reverse();
        (!letters.is_empty()).then_some(letters)
    }

    /// The odds of the next letter, moved towards the words attended to that begin with the letters of the word
    /// begun, if there are any. The odds of going on with the mark are kept: attention does not make a turn end
    /// later.
    pub fn moves(&self, odds: Odds, begun: &[u8]) -> Odds {
        let mut next = [0f32; LETTERS];
        let mut m = 0.0;
        for (letters, mass) in &self.candidates {
            if letters.len() > begun.len() && letters.starts_with(begun) {
                next[letters[begun.len()] as usize] += mass;
                m += mass;
            }
        }
        if m <= 0.0 {
            return odds;
        }
        let mixed: Odds = if self.p.times > 0.0 {
            let gain = self.p.times * m / (m + HALF);
            let raised: Odds = std::array::from_fn(|i| odds[i] * (1.0 + gain * next[i] / m));
            let all: f32 = raised.iter().sum();
            std::array::from_fn(|i| raised[i] / all)
        } else {
            let share = self.p.weight * m / (m + HALF);
            std::array::from_fn(|i| (1.0 - share) * odds[i] + share * next[i] / m)
        };
        // The letter that would go on with the mark keeps its odds; the others share the rest as mixed.
        if begun.len() < self.mark_letters.len() && self.mark_letters.starts_with(begun) {
            let x = self.mark_letters[begun.len()] as usize;
            let rest = 1.0 - mixed[x];
            if rest > 0.0 {
                let scale = (1.0 - odds[x]) / rest;
                return std::array::from_fn(|i| if i == x { odds[x] } else { mixed[i] * scale });
            }
        }
        mixed
    }

    /// The words in the notebook, with their weights, the heaviest first.
    pub fn notebook(&self) -> Vec<(Vec<u8>, f32)> {
        self.notebook
            .iter()
            .map(|(s, w)| (s.letters.clone(), *w))
            .collect()
    }

    /// The words it foresees in the turn begun, with their masses, the heaviest first.
    pub fn foreseen(&self) -> Vec<(Vec<u8>, f32)> {
        self.candidates.clone()
    }

    /// Numbers it holds: links, and the counts beside them.
    pub fn holds(&self) -> usize {
        let pairs: usize = self.links.values().map(HashMap::len).sum();
        pairs * 5 + self.lines.len() * 5 + self.answers.len() * 5 + self.candidates.len() * 8
    }
}

#[cfg(test)]
mod tests {
    use crate::texts::reading::{Counts, Reader, bits, letters};
    use crate::texts::words::{Chunking, STACKING, Words, drawn};

    use super::*;

    /// Questions and their answers, each question leading to its own answer words.
    fn dialogue(seed: u64, count: usize) -> Vec<u8> {
        let pairs = [
            ("combien coûte le pain", "trois euros le pain"),
            ("où habite ton frère", "il habite à nantes"),
            ("quand part le train", "le train part demain"),
            ("qui a mangé la tarte", "le chat a mangé la tarte"),
            ("pourquoi pleure l'enfant", "parce qu'il a peur"),
        ];
        let mut state = seed;
        let mut text = String::new();
        for _ in 0..count {
            let (q, a) = pairs[(drawn(&mut state) * pairs.len() as f64) as usize];
            text += &format!("qq {q}. qq {a}. ");
        }
        letters(&text)
    }

    fn stage(p: Option<Attending>) -> Words<Counts> {
        let space = letters(" ")[0];
        let words = Words::new(
            STACKING,
            Counts::new(2, 0.8, None, None),
            Chunking::After(vec![space]),
        );
        match p {
            Some(p) => words.attending(p, &letters("qq ")),
            None => words,
        }
    }

    /// Bits of an answer after a line, on a copy.
    fn answer_bits(reader: &dyn Reader, line: &str, answer: &str) -> f32 {
        let mut copy = reader.copy();
        for l in letters(&format!("qq {line}. qq ")) {
            copy.expects();
            copy.reads(l);
        }
        letters(answer)
            .iter()
            .map(|&l| {
                let b = bits(&copy.expects(), l);
                copy.reads(l);
                b
            })
            .sum()
    }

    #[test]
    fn with_attention_an_answer_is_easier_after_its_own_line_and_a_copy_knows_the_same() {
        let text = dialogue(3, 2_000);
        let mut with = stage(Some(ATTENDING));
        let mut without = stage(None);
        for &l in &text {
            with.expects();
            with.learns(l);
            without.expects();
            without.learns(l);
        }
        let own = answer_bits(&with, "où habite ton frère", "il habite à nantes");
        let other = answer_bits(&with, "combien coûte le pain", "il habite à nantes");
        assert!(own + 1.0 < other, "{own} {other}");
        // Without attention, the line is out of reach: the answer costs about the same after any line.
        let own0 = answer_bits(&without, "où habite ton frère", "il habite à nantes");
        let other0 = answer_bits(&without, "combien coûte le pain", "il habite à nantes");
        assert!(
            (own0 - other0).abs() < (own - other).abs(),
            "{own0} {other0}"
        );
        // The notebook holds the most surprising words of the line, weights summing to one.
        let mut copy = with.copy();
        for l in letters("qq où habite ton frère. qq ") {
            copy.expects();
            copy.reads(l);
        }
        let notebook = copy.attended();
        let all: f32 = notebook.iter().map(|(_, w)| w).sum();
        assert!(
            (all - 1.0).abs() < 1e-4 && !notebook.is_empty(),
            "{notebook:?}"
        );
        // All the words of the line: "où", "habite", "ton", "frère".
        assert_eq!(notebook.len(), 4, "{notebook:?}");
        // A copy foresees the same.
        let mut a = with.copy();
        let mut b = with.copy();
        assert_eq!(a.expects().map(f32::to_bits), b.expects().map(f32::to_bits));
        // Its odds still add up to one.
        let all: f32 = copy.expects().iter().sum();
        assert!((all - 1.0).abs() < 1e-4, "{all}");
    }

    #[test]
    fn multiplied_odds_keep_a_sure_letter_sure_and_move_an_open_choice() {
        let mut a = Attention::new(SEEING, 1, &letters("qq "));
        a.candidates = vec![(letters("verte "), 0.2), (letters("bas "), 0.05)];
        let (i, v, r) = (letters("i")[0], letters("v")[0], letters("r")[0]);
        // The stage is sure of the next letter: it stays sure.
        let mut sure = [1e-4f32; LETTERS];
        sure[i as usize] = 1.0 - 1e-4 * (LETTERS - 1) as f32;
        let moved = a.moves(sure, &[]);
        assert!(moved[i as usize] > 0.99, "{}", moved[i as usize]);
        // Two letters are open: the one of the word attended to is raised.
        let mut open = [0f32; LETTERS];
        open[v as usize] = 0.5;
        open[r as usize] = 0.5;
        let moved = a.moves(open, &[]);
        assert!(moved[v as usize] > 0.9, "{}", moved[v as usize]);
        let all: f32 = moved.iter().sum();
        assert!((all - 1.0).abs() < 1e-5, "{all}");
        // Mixed as in experiment 49, the sure letter loses some of its odds.
        let mut b = Attention::new(ATTENDING, 1, &letters("qq "));
        b.candidates = a.candidates.clone();
        assert!(b.moves(sure, &[])[i as usize] < 0.9);
    }

    #[test]
    fn a_turn_in_which_nothing_was_said_answers_nothing() {
        let mut a = Attention::new(SEEING, 1, &letters("qq "));
        let said = |a: &mut Attention, code: Code| a.ended(code, &[0], 1.0, true, true, None);
        // A line, its answer, a silence, then a line after the silence.
        for code in [10, 1, 20, 1, 1, 30, 1] {
            said(&mut a, code);
        }
        assert_eq!(a.turns, 1);
        assert_eq!(a.lines.get(&10), Some(&1));
        // The answer was not learned as a line answered by the silence, nor the silence by the next line.
        assert_eq!(a.lines.get(&20), None);
        assert_eq!(a.answers.get(&30), None);
    }

    #[test]
    fn a_line_drawn_at_random_teaches_no_link_that_helps() {
        let text = dialogue(5, 2_000);
        let mut random = stage(Some(Attending {
            random: true,
            copy: 0.0,
            ..ATTENDING
        }));
        let mut links = stage(Some(Attending {
            copy: 0.0,
            ..ATTENDING
        }));
        for &l in &text {
            random.expects();
            random.learns(l);
            links.expects();
            links.learns(l);
        }
        let gap = |r: &dyn Reader| {
            answer_bits(r, "combien coûte le pain", "il habite à nantes")
                - answer_bits(r, "où habite ton frère", "il habite à nantes")
        };
        assert!(
            gap(&links) > 2.0 * gap(&random).max(0.1),
            "{} {}",
            gap(&links),
            gap(&random)
        );
    }
}
