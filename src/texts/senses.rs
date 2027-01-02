//! The sense of words by their neighbours (experiment 50): two words that come after and before the same words are
//! near, as "lundi" and "mardi", or "orléans" and "paris".
//!
//! As it learns, a stage of words counts, for each word, the words just before it and just after it. Now and then it
//! places its most met words: each gets a list of counts over the most met words on its left and on its right,
//! weighted by how much more often they meet than by chance, and its nearest words are those whose lists look most
//! like its own. Words near each other form a family, named after its most met word. No tensor and no gradient: the
//! space of meanings is made of counts.

use std::collections::HashMap;

type Code = u128;

/// How a stage of words places its words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sensing {
    /// A word is placed once met this many times, and only the most met are placed.
    pub met: u32,
    pub words: usize,
    /// The most met words whose nearness counts, on the left and on the right.
    pub features: usize,
    /// Nearest words kept for each word, and how near a more met word must be to take it into its family.
    pub near: usize,
    pub family: f32,
    /// Chunks learned between two placings.
    pub every: usize,
    /// The stage also counts what follows the family of the word before, and uses it for words before met fewer
    /// than `rare` times (0: all of them).
    pub classes: bool,
    pub rare: u32,
    /// Attention's links from a word of the line serve its nearest words too, with this share.
    pub links: f32,
    /// Nearest words drawn at random among the placed ones, with the same nearness: a control.
    pub random: bool,
}

/// Chosen on practice in experiment 50.
pub const SENSING: Sensing = Sensing {
    met: 5,
    words: 3_000,
    features: 1_000,
    near: 10,
    family: 0.3,
    every: 20_000,
    classes: true,
    rare: 0,
    links: 0.5,
    random: false,
};

#[derive(Debug, Clone)]
pub struct Senses {
    pub p: Sensing,
    /// For each word, the words just before it and just after it, with the times.
    left: HashMap<Code, HashMap<Code, u32>>,
    right: HashMap<Code, HashMap<Code, u32>>,
    /// The chunk before, and chunks learned since the last placing.
    last: Code,
    since: usize,
    /// For each placed word, its nearest words, the nearest first; and the most met word of its family.
    near: HashMap<Code, Vec<(Code, f32)>>,
    family: HashMap<Code, Code>,
    draws: u64,
    placings: u32,
    /// Over the placings after the first, the share of words placed both times whose family changed.
    changed: f64,
}

impl Senses {
    pub fn new(p: Sensing) -> Self {
        Self {
            p,
            left: HashMap::new(),
            right: HashMap::new(),
            last: 0,
            since: 0,
            near: HashMap::new(),
            family: HashMap::new(),
            draws: 11,
            placings: 0,
            changed: 0.0,
        }
    }

    /// A chunk ended; `met` holds the times each chunk was met. Learning, it counts its neighbours, and now and
    /// then places the words again.
    pub fn ended(&mut self, code: Code, learns: bool, met: &HashMap<Code, (u32, Vec<u8>)>) {
        if learns && code != 0 && self.last != 0 {
            *self
                .left
                .entry(code)
                .or_default()
                .entry(self.last)
                .or_insert(0) += 1;
            *self
                .right
                .entry(self.last)
                .or_default()
                .entry(code)
                .or_insert(0) += 1;
            self.since += 1;
            if self.since >= self.p.every {
                self.place(met);
                self.since = 0;
            }
        }
        // A chunk read without learning is no neighbour of the next one learned.
        self.last = if learns { code } else { 0 };
    }

    /// Places the most met words: each near those whose neighbours look like its own.
    pub fn place(&mut self, met: &HashMap<Code, (u32, Vec<u8>)>) {
        self.placings += 1;
        let mut ranked: Vec<(Code, u32)> = met
            .iter()
            .filter(|(_, (n, _))| *n >= self.p.met)
            .map(|(&c, (n, _))| (c, *n))
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let features: HashMap<Code, usize> = ranked
            .iter()
            .take(self.p.features)
            .enumerate()
            .map(|(i, &(c, _))| (c, i))
            .collect();
        ranked.truncate(self.p.words);
        let words: Vec<Code> = ranked.iter().map(|&(c, _)| c).collect();
        let f = features.len();
        // Counts over the features, left then right.
        let rows: Vec<Vec<(usize, f32)>> = words
            .iter()
            .map(|w| {
                let mut row: Vec<(usize, f32)> = Vec::new();
                for (side, counts) in [(0, self.left.get(w)), (f, self.right.get(w))] {
                    if let Some(counts) = counts {
                        for (v, &n) in counts {
                            if let Some(&i) = features.get(v) {
                                row.push((side + i, n as f32));
                            }
                        }
                    }
                }
                row
            })
            .collect();
        // Weighted by how much more often they meet than by chance (positive pointwise mutual information).
        let mut columns = vec![0f32; 2 * f];
        let mut all = 0f32;
        let totals: Vec<f32> = rows
            .iter()
            .map(|row| {
                let t: f32 = row.iter().map(|&(_, n)| n).sum();
                for &(i, n) in row {
                    columns[i] += n;
                }
                all += t;
                t
            })
            .collect();
        let vectors: Vec<Vec<(usize, f32)>> = rows
            .iter()
            .zip(&totals)
            .map(|(row, &t)| {
                let mut v: Vec<(usize, f32)> = row
                    .iter()
                    .filter_map(|&(i, n)| {
                        let x = (n * all / (t * columns[i])).ln();
                        (x > 0.0).then_some((i, x))
                    })
                    .collect();
                let norm = v.iter().map(|&(_, x)| x * x).sum::<f32>().sqrt();
                if norm > 0.0 {
                    v.iter_mut().for_each(|e| e.1 /= norm);
                }
                v
            })
            .collect();
        let mut postings: Vec<Vec<(usize, f32)>> = vec![Vec::new(); 2 * f];
        for (j, v) in vectors.iter().enumerate() {
            for &(i, x) in v {
                postings[i].push((j, x));
            }
        }
        // Each word's nearest words, by the cosine of their weighted counts.
        let mut near: HashMap<Code, Vec<(Code, f32)>> = HashMap::new();
        let mut scores = vec![0f32; words.len()];
        let mut touched: Vec<usize> = Vec::new();
        for (i, v) in vectors.iter().enumerate() {
            for &(k, x) in v {
                for &(j, y) in &postings[k] {
                    if j != i {
                        if scores[j] == 0.0 {
                            touched.push(j);
                        }
                        scores[j] += x * y;
                    }
                }
            }
            let mut found: Vec<(usize, f32)> = touched.iter().map(|&j| (j, scores[j])).collect();
            for &j in &touched {
                scores[j] = 0.0;
            }
            touched.clear();
            found.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            found.truncate(self.p.near);
            let mut list: Vec<(Code, f32)> =
                found.into_iter().map(|(j, s)| (words[j], s)).collect();
            if self.p.random && words.len() > 1 {
                // The same nearness, to other words drawn at random.
                for e in list.iter_mut() {
                    let k = (crate::texts::words::drawn(&mut self.draws) * (words.len() - 1) as f64)
                        as usize;
                    let k = k.min(words.len() - 2);
                    e.0 = words[if k >= i { k + 1 } else { k }];
                }
            }
            near.insert(words[i], list);
        }
        // Families: each word joins the family of the nearest more met word that is near enough.
        let rank: HashMap<Code, usize> = words.iter().enumerate().map(|(i, &c)| (c, i)).collect();
        let mut family: HashMap<Code, Code> = HashMap::new();
        for (i, &w) in words.iter().enumerate() {
            let head = near
                .get(&w)
                .into_iter()
                .flatten()
                .filter(|&&(v, s)| s >= self.p.family && rank.get(&v).is_some_and(|&r| r < i))
                .map(|&(v, _)| family.get(&v).copied().unwrap_or(v))
                .next()
                .unwrap_or(w);
            family.insert(w, head);
        }
        let both: Vec<(&Code, &Code)> = family
            .iter()
            .filter(|(w, _)| self.family.contains_key(w))
            .collect();
        if !both.is_empty() {
            let moved = both.iter().filter(|(w, h)| self.family[w] != **h).count();
            self.changed += moved as f64 / both.len() as f64;
        }
        self.near = near;
        self.family = family;
    }

    /// The share of words placed at two placings in a row whose family changed, on the mean.
    pub fn changed(&self) -> f64 {
        self.changed / self.placings.saturating_sub(1).max(1) as f64
    }

    /// The nearest words of a word, the nearest first, if it is placed.
    pub fn near(&self, code: Code) -> &[(Code, f32)] {
        self.near.get(&code).map_or(&[], Vec::as_slice)
    }

    /// The most met word of the family of a word, if it is placed.
    pub fn family(&self, code: Code) -> Option<Code> {
        self.family.get(&code).copied()
    }

    /// Every placed word, with its nearest words.
    pub fn placed(&self) -> impl Iterator<Item = (&Code, &Vec<(Code, f32)>)> {
        self.near.iter()
    }

    /// Times the words were placed.
    pub fn placings(&self) -> u32 {
        self.placings
    }

    /// Numbers it holds: counts of neighbours, nearest words and families.
    pub fn holds(&self) -> usize {
        let counts: usize = self.left.values().map(HashMap::len).sum::<usize>()
            + self.right.values().map(HashMap::len).sum::<usize>();
        counts * 5 + self.near.values().map(Vec::len).sum::<usize>() * 5 + self.family.len() * 8
    }
}

#[cfg(test)]
mod tests {
    use crate::texts::reading::{Counts, Reader, letters};
    use crate::texts::words::{Chunking, STACKING, Words, drawn};

    use super::*;

    /// Sentences where the days come in the same places, and the numbers in others.
    fn text(seed: u64, count: usize) -> Vec<u8> {
        let days = ["lundi", "mardi", "mercredi", "jeudi", "vendredi"];
        let numbers = ["deux", "trois", "quatre", "cinq", "six"];
        let names = ["pierre", "marie", "paul", "julie", "louis"];
        let mut state = seed;
        fn pick(state: &mut u64, list: &[&'static str]) -> &'static str {
            list[(drawn(state) * list.len() as f64) as usize]
        }
        let mut out = String::new();
        for _ in 0..count {
            let (d, n, m) = (
                pick(&mut state, &days),
                pick(&mut state, &numbers),
                pick(&mut state, &names),
            );
            out += &match (drawn(&mut state) * 3.0) as usize {
                0 => format!("le {d} matin {m} part. "),
                1 => format!("{m} a {n} ans et {n} chats. "),
                _ => format!("à bientôt, {m}, à {d} prochain. "),
            };
        }
        letters(&out)
    }

    #[test]
    fn words_met_in_the_same_places_are_near_and_form_a_family() {
        let p = Sensing {
            every: 2_000,
            met: 5,
            ..SENSING
        };
        let space = letters(" ")[0];
        let mut words = Words::new(
            STACKING,
            Counts::new(2, 0.8, None, None),
            Chunking::After(vec![space]),
        )
        .sensing(p);
        for &l in &text(3, 3_000) {
            words.expects();
            words.learns(l);
        }
        let placed = words.neighbours();
        let near = |w: &str| -> Vec<String> {
            let w = letters(&format!("{w} "));
            placed
                .iter()
                .find(|(x, _)| *x == w)
                .map(|(_, n)| {
                    n.iter()
                        .take(4)
                        .map(|v| {
                            v.iter()
                                .map(|&l| {
                                    crate::texts::reading::ALPHABET
                                        .chars()
                                        .nth(l as usize)
                                        .unwrap()
                                })
                                .collect()
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let days = ["lundi ", "mardi ", "mercredi ", "jeudi ", "vendredi "];
        let numbers = ["deux ", "trois ", "quatre ", "cinq ", "six "];
        let mardi = near("mardi");
        assert!(
            mardi.iter().filter(|w| days.contains(&w.as_str())).count() >= 3,
            "{mardi:?}"
        );
        let trois = near("trois");
        assert!(
            trois
                .iter()
                .filter(|w| numbers.contains(&w.as_str()))
                .count()
                >= 3,
            "{trois:?}"
        );
        // A copy places the same.
        let copy = words.copy();
        assert_eq!(copy.neighbours().len(), placed.len());
    }

    #[test]
    fn drawn_at_random_the_nearest_words_keep_no_sense() {
        let p = Sensing {
            every: 2_000,
            met: 5,
            random: true,
            ..SENSING
        };
        let space = letters(" ")[0];
        let mut words = Words::new(
            STACKING,
            Counts::new(2, 0.8, None, None),
            Chunking::After(vec![space]),
        )
        .sensing(p);
        for &l in &text(3, 3_000) {
            words.expects();
            words.learns(l);
        }
        let days: Vec<Vec<u8>> = ["lundi ", "mardi ", "mercredi ", "jeudi ", "vendredi "]
            .iter()
            .map(|d| letters(d))
            .collect();
        let (mut same, mut all) = (0, 0);
        for (w, near) in words.neighbours() {
            if days.contains(&w) {
                all += near.len().min(4);
                same += near.iter().take(4).filter(|v| days.contains(v)).count();
            }
        }
        assert!(all > 0 && same * 2 < all, "{same} of {all}");
    }
}
