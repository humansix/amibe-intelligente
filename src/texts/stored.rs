//! The body that reads, with the links of its memories kept in any store of `storage::links`: in RAM, in a file
//! mapped in memory, or on disk behind a small cache. The contexts of its memories, small, stay in RAM. It reads and
//! learns exactly as `reading::Reads`, number for number.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::storage::links::Links;
use crate::texts::reading::{INPUTS, LETTERS, Odds, Reading};

/// What it keeps in RAM: all but the links.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Head {
    p: Reading,
    /// By last letter: the context of each memory, and the number of its links in the store.
    memories: Vec<Vec<(Vec<f32>, usize)>>,
    last: u8,
    before: u8,
    earlier: u8,
    trace: Vec<f32>,
    count: usize,
}

impl Head {
    /// The letter each record follows, by record.
    pub fn letters(&self) -> Vec<usize> {
        let mut letters = vec![0; self.count];
        for (letter, memories) in self.memories.iter().enumerate() {
            for &(_, id) in memories {
                letters[id] = letter;
            }
        }
        letters
    }

    /// Memories it holds, and so records in its store.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Written as bits, to be read back exactly.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut out: Vec<u8> = Vec::new();
        out.extend([self.last, self.before, self.earlier]);
        out.extend((self.count as u64).to_le_bytes());
        out.extend(
            self.trace
                .iter()
                .flat_map(|one| one.to_bits().to_le_bytes()),
        );
        for memories in &self.memories {
            out.extend((memories.len() as u32).to_le_bytes());
            for (context, id) in memories {
                out.extend((*id as u32).to_le_bytes());
                out.extend(context.iter().flat_map(|one| one.to_bits().to_le_bytes()));
            }
        }
        std::fs::write(path, out)
    }

    /// Panics if the file is shorter than what it says it holds.
    pub fn load(p: Reading, path: &Path) -> std::io::Result<Self> {
        let bytes = std::fs::read(path)?;
        let mut at = 0;
        let mut take = |n: usize| {
            let part = &bytes[at..at + n];
            at += n;
            part
        };
        let word = |part: &[u8]| u32::from_le_bytes(part.try_into().expect("4 bytes"));
        let numbers = |part: &[u8]| -> Vec<f32> {
            part.as_chunks::<4>()
                .0
                .iter()
                .map(|one| f32::from_bits(u32::from_le_bytes(*one)))
                .collect()
        };
        let letters = take(3).to_vec();
        let count = u64::from_le_bytes(take(8).try_into().expect("8 bytes")) as usize;
        let trace = numbers(take(4 * LETTERS));
        let mut memories = Vec::with_capacity(LETTERS);
        for _ in 0..LETTERS {
            let n = word(take(4)) as usize;
            let mut mine = Vec::with_capacity(n);
            for _ in 0..n {
                let id = word(take(4)) as usize;
                mine.push((numbers(take(4 * INPUTS)), id));
            }
            memories.push(mine);
        }
        Ok(Self {
            p,
            memories,
            last: letters[0],
            before: letters[1],
            earlier: letters[2],
            trace,
            count,
        })
    }

    /// Numbers it holds with its links, products to expect then learn the next letter, and to expect it only: as
    /// `reading::Reads` counts them.
    pub fn costs(&self) -> (usize, usize, usize) {
        let mine = self.memories[self.last as usize].len();
        let asked = self.p.asks.min(mine);
        (
            self.count * (LETTERS * INPUTS + INPUTS),
            mine * INPUTS + 2 * asked * LETTERS * INPUTS,
            mine * INPUTS + asked * LETTERS * INPUTS,
        )
    }
}

pub struct Stored<L: Links> {
    head: Head,
    links: L,
}

impl<L: Links> Stored<L> {
    pub fn new(p: Reading, links: L) -> Self {
        assert_eq!(links.size(), LETTERS * INPUTS);
        Self {
            head: Head {
                p,
                memories: vec![Vec::new(); LETTERS],
                last: 26,
                before: 26,
                earlier: 26,
                trace: vec![0.0; LETTERS],
                count: 0,
            },
            links,
        }
    }

    /// Wakes from what it kept in RAM and the store its links are in.
    pub fn wake(head: Head, links: L) -> Self {
        Self { head, links }
    }

    /// What it keeps in RAM, written where it is kept, and its links written to their store.
    pub fn sleep(&mut self) -> &Head {
        self.links.flush();
        &self.head
    }

    pub fn memories(&self) -> usize {
        self.head.count
    }

    pub fn links(&self) -> &L {
        &self.links
    }

    pub fn head(&self) -> &Head {
        &self.head
    }

    /// What it keeps in RAM and its store, to be put away.
    pub fn parts(self) -> (Head, L) {
        (self.head, self.links)
    }

    fn inputs(&self) -> [f32; INPUTS] {
        let h = &self.head;
        let mut inputs = [0.0; INPUTS];
        inputs[h.before as usize] = 1.0;
        inputs[LETTERS + h.earlier as usize] = h.p.earlier;
        inputs[2 * LETTERS..3 * LETTERS].copy_from_slice(&h.trace);
        inputs[INPUTS - 1] = 1.0;
        inputs
    }

    fn nearest(&self, inputs: &[f32; INPUTS]) -> Vec<(usize, f32, f32)> {
        let h = &self.head;
        let mine = &h.memories[h.last as usize];
        let mut best: Vec<(usize, f32, f32)> = Vec::with_capacity(h.p.asks + 1);
        for (one, (context, _)) in mine.iter().enumerate() {
            let far: f32 = context
                .iter()
                .zip(inputs)
                .map(|(a, b)| (a - b) * (a - b))
                .sum();
            if best.len() < h.p.asks || far < best[best.len() - 1].1 {
                let at = best.partition_point(|other| other.1 <= far);
                best.insert(at, (one, far, 0.0));
                best.truncate(h.p.asks);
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

    fn odds(&mut self, asked: &[(usize, f32, f32)], inputs: &[f32; INPUTS]) -> Odds {
        let last = self.head.last as usize;
        let mut sway = [0.0; LETTERS];
        for &(one, _, share) in asked {
            let id = self.head.memories[last][one].1;
            let links = self.links.get(id);
            for (sway, links) in sway.iter_mut().zip(links.as_chunks::<INPUTS>().0) {
                *sway += share * links.iter().zip(inputs).map(|(a, b)| a * b).sum::<f32>();
            }
        }
        let most = sway.iter().copied().fold(f32::MIN, f32::max);
        let odds = sway.map(|sway| (sway - most).exp());
        let all: f32 = odds.iter().sum();
        odds.map(|odds| odds / all)
    }

    fn moves_on(&mut self, letter: u8) {
        let h = &mut self.head;
        for (place, trace) in h.trace.iter_mut().enumerate() {
            *trace *= h.p.fades;
            if place == h.earlier as usize {
                *trace += 1.0 - h.p.fades;
            }
        }
        h.earlier = h.before;
        h.before = h.last;
        h.last = letter;
    }

    pub fn expects(&mut self) -> Odds {
        let inputs = self.inputs();
        let asked = self.nearest(&inputs);
        self.odds(&asked, &inputs)
    }

    pub fn learns(&mut self, letter: u8) {
        let inputs = self.inputs();
        let mut asked = self.nearest(&inputs);
        let last = self.head.last as usize;
        let p = self.head.p;
        if asked.first().is_none_or(|one| one.1 > p.near) && self.head.memories[last].len() < p.most
        {
            // Starts from what the nearest one knows.
            let from = asked.first().map(|one| self.head.memories[last][one.0].1);
            let id = self.links.add(from);
            self.head.memories[last].push((inputs.to_vec(), id));
            self.head.count += 1;
            asked = self.nearest(&inputs);
        }
        let odds = self.odds(&asked, &inputs);
        let strength: f32 = inputs.iter().map(|one| one * one).sum();
        for &(one, _, share) in &asked {
            let id = self.head.memories[last][one].1;
            let links = self.links.get_mut(id);
            for (to, links) in links.as_chunks_mut::<INPUTS>().0.iter_mut().enumerate() {
                let error = f32::from(to == letter as usize) - odds[to];
                let step = p.rate * share * error / strength;
                for (link, input) in links.iter_mut().zip(&inputs) {
                    *link += step * input;
                }
            }
        }
        self.moves_on(letter);
    }

    pub fn reads(&mut self, letter: u8) {
        self.moves_on(letter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::links::{Cached, Logged, Mapped, Plain, Ram, Sqlite};
    use crate::texts::reading::{READING, Reader, Reads, letters};

    fn text() -> Vec<u8> {
        letters(&"le petit chat dort sur le mur, the cat sleeps on the wall. ".repeat(40))
    }

    /// Reads and the reader on a store give the same odds, bit for bit, at every letter.
    fn same<L: Links>(links: L) {
        let mut plain = Reads::new(READING);
        let mut stored = Stored::new(READING, links);
        for &letter in &text() {
            let (a, b) = (plain.expects(), stored.expects());
            assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits));
            plain.learns(letter);
            stored.learns(letter);
        }
        assert_eq!(plain.memories(), stored.memories());
    }

    #[test]
    fn every_store_reads_as_the_body() {
        let dir = std::env::temp_dir().join(format!("stored-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let size = LETTERS * INPUTS;
        same(Ram::new(size));
        same(Logged::create(&dir.join("logged"), size, 9, 4).unwrap());
        same(Mapped::open(&dir.join("mapped"), size, READING.most * LETTERS, 0).unwrap());
        same(Cached::new(
            Plain::create(&dir.join("plain")).unwrap(),
            size,
            2,
        ));
        same(Cached::new(
            Sqlite::create(&dir.join("db")).unwrap(),
            size,
            2,
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn it_wakes_where_it_slept() {
        let path = std::env::temp_dir().join(format!("stored-wake-{}", std::process::id()));
        let size = LETTERS * INPUTS;
        let room = READING.most * LETTERS;
        let text = text();
        let mut whole = Stored::new(READING, Ram::new(size));
        let mut first = Stored::new(READING, Mapped::open(&path, size, room, 0).unwrap());
        for &letter in &text[..800] {
            whole.learns(letter);
            first.learns(letter);
        }
        let head = serde_json::to_string(first.sleep()).unwrap();
        drop(first);
        let head: Head = serde_json::from_str(&head).unwrap();
        let count = head.count;
        let mut woken = Stored::wake(head, Mapped::open(&path, size, room, count).unwrap());
        for &letter in &text[800..] {
            assert_eq!(whole.expects(), woken.expects());
            whole.learns(letter);
            woken.learns(letter);
        }
        std::fs::remove_file(&path).unwrap();
    }
}
