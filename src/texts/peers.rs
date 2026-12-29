//! Peers that read: several readers, each with what it learned, and no one above them. One reads at a time. When it is
//! surprised for long, or while it is young, it sends its last letters to the others, who taste them and answer how
//! surprised they were; the text goes to the least surprised on these same letters, or a new peer is born. A peer born
//! a newborn first learns beside the one reading, and is given the text only once it is the least surprised. The kind
//! of a text is not given: only surprise is.
//!
//! The peers live in one program and talk through counted messages. Nothing is sent over a network, and there is no
//! delay.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::texts::reading::{Odds, Reader, bits};

/// How peers ask each other.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Asking {
    /// Peers there may be, at most.
    pub peers: usize,
    /// Weight of a letter in how surprised the reading peer was lately.
    pub lately: f32,
    /// Weight of a letter in how surprised it usually is, when it is more surprised than usual; ten times more when it
    /// is less, so that what it usually feels follows it down as it learns.
    pub usual: f32,
    /// Bits above the usual that make it surprised.
    pub worse: f32,
    /// Surprised letters in a row before it asks; twice as many after each time asking changed nothing, until it is
    /// no longer surprised.
    pub patience: u32,
    /// Last letters it sends to be tasted. Peers are compared on how surprised they were on these.
    pub taste: usize,
    /// How many bits fewer than the reading peer another must take on these letters to be given the text; `born` as
    /// many if the reading peer is young.
    pub better: f32,
    /// Bits above its usual the reading peer must take on these letters, when no other peer does better, for a new
    /// peer to be born.
    pub born: f32,
    /// A peer is young for this many letters: it asks every `confirm` letters and gives birth to no one; a newborn
    /// learning beside the reading peer is given up if it was not given the text by then.
    pub trial: u64,
    pub confirm: u64,
    /// A new peer starts from a copy of the least surprised one, and reads at once; otherwise, from a newborn that
    /// learns beside the reading peer.
    pub copies: bool,
    /// Every peer tastes every letter, and the text goes at once to the least surprised on the last letters.
    pub everyone: bool,
}

/// Set on the practice books.
pub const ASKING: Asking = Asking {
    peers: 4,
    lately: 0.01,
    usual: 1e-4,
    worse: 0.5,
    patience: 300,
    taste: 500,
    better: 0.2,
    born: 1.5,
    trial: 20_000,
    confirm: 2_000,
    copies: true,
    everyone: false,
};

struct Peer {
    reader: Box<dyn Reader + Send>,
    /// How surprised it was lately, and usually, in bits per letter, while it read.
    lately: f32,
    usual: f32,
    /// Whether it read long enough to know how surprised it usually is.
    known: bool,
    /// Letters it read, or learned beside the reading peer, since it was born.
    age: u64,
    /// Bits it took on the last letters it read or tasted.
    bits: VecDeque<f32>,
}

impl Peer {
    fn new(reader: Box<dyn Reader + Send>) -> Self {
        Self {
            reader,
            lately: 0.0,
            usual: 0.0,
            known: false,
            age: 0,
            bits: VecDeque::new(),
        }
    }

    fn copy(&self) -> Self {
        Self {
            reader: self.reader.copy(),
            lately: self.lately,
            usual: self.usual,
            known: self.known,
            age: self.age,
            bits: self.bits.clone(),
        }
    }

    fn keeps(&mut self, surprise: f32, taste: usize) {
        self.bits.push_back(surprise);
        if self.bits.len() > taste {
            self.bits.pop_front();
        }
    }

    /// Bits per letter on the last letters it read or tasted.
    fn window(&self) -> f32 {
        self.bits.iter().sum::<f32>() / self.bits.len().max(1) as f32
    }

    /// Tastes these letters without learning, and keeps what each cost it.
    fn tastes(&mut self, letters: &VecDeque<u8>, taste: usize) -> f32 {
        self.bits.clear();
        for &letter in letters {
            let surprise = bits(&self.reader.expects(), letter);
            self.reader.reads(letter);
            self.keeps(surprise, taste);
        }
        self.window()
    }

    /// Expects the letter, then learns or reads it.
    fn takes(&mut self, letter: u8, learns: bool, taste: usize) {
        let surprise = bits(&self.reader.expects(), letter);
        if learns {
            self.reader.learns(letter);
        } else {
            self.reader.reads(letter);
        }
        self.keeps(surprise, taste);
    }
}

pub struct Peers {
    p: Asking,
    peers: Vec<Peer>,
    /// The peer that reads.
    now: usize,
    /// A newborn learning beside it.
    trying: Option<Peer>,
    /// The last letters, kept by the reading peer to be sent.
    last: VecDeque<u8>,
    /// The odds the reading peer gave for the coming letter, if asked already.
    given: Option<Odds>,
    /// Surprised letters in a row, and how many it waits for before it asks.
    strange: u32,
    wait: u32,
    /// Letters since peers last compared themselves.
    since: u64,
    newborn: Box<dyn Reader + Send>,
    messages: u64,
    /// Products spent by peers other than the reading one while it read this letter, and the last letter.
    owed: usize,
    spent: usize,
}

impl Peers {
    pub fn new(p: Asking, mut reader: Box<dyn Reader + Send>) -> Self {
        let mut first = Peer::new(reader.copy());
        // Kept to make newborns from, never read.
        reader.sleeps();
        // The first peer is not young: no one was there before it to ask.
        first.age = p.trial + 1;
        Self {
            p,
            newborn: reader,
            peers: vec![first],
            now: 0,
            trying: None,
            last: VecDeque::with_capacity(p.taste + 1),
            given: None,
            strange: 0,
            wait: p.patience,
            since: 0,
            messages: 0,
            owed: 0,
            spent: 0,
        }
    }

    /// Peers there are, and the one that reads.
    pub fn peers(&self) -> (usize, usize) {
        (self.peers.len(), self.now)
    }

    /// Whether a newborn learns beside the reading peer.
    pub fn trying(&self) -> bool {
        self.trying.is_some()
    }

    /// Letters before a peer knows how surprised it usually is.
    fn warm(&self) -> u64 {
        (3.0 / self.p.lately) as u64
    }

    fn owes(&mut self, work: usize) {
        self.owed += work;
    }

    fn reads_letter(&mut self, letter: u8, learns: bool) {
        let p = self.p;
        let odds = match self.given.take() {
            Some(odds) => odds,
            None => self.peers[self.now].reader.expects(),
        };
        let surprise = bits(&odds, letter);
        self.last.push_back(letter);
        if self.last.len() > p.taste {
            self.last.pop_front();
        }
        let (now, warm) = (self.now, self.warm());
        let mut spent = 0;
        for (i, peer) in self.peers.iter_mut().enumerate() {
            if i == now {
                if learns {
                    peer.reader.learns(letter);
                } else {
                    peer.reader.reads(letter);
                }
                peer.keeps(surprise, p.taste);
            } else if p.everyone {
                // Is sent the letter, tastes it, and answers how surprised it was.
                spent += peer.reader.tastes();
                peer.takes(letter, false, p.taste);
                self.messages += 2;
            }
        }
        if let Some(peer) = &mut self.trying {
            // Is sent the letter, learns from it, and answers how surprised it was.
            spent += peer.reader.work();
            peer.takes(letter, learns, p.taste);
            peer.age += 1;
            self.messages += 2;
            if peer.age > p.trial {
                self.trying = None;
            }
        }
        self.owes(spent);
        let reading = &mut self.peers[now];
        reading.age += 1;
        if !reading.known && reading.lately == 0.0 {
            reading.lately = surprise;
            reading.usual = surprise;
        }
        reading.lately += p.lately * (surprise - reading.lately);
        let follows = if !reading.known {
            // Fast at first, as what it feels lately may still be moving.
            p.lately
        } else if reading.lately < reading.usual {
            10.0 * p.usual
        } else {
            p.usual
        };
        reading.usual += follows * (reading.lately - reading.usual);
        if reading.age > warm {
            reading.known = true;
        }
        if reading.lately > reading.usual + p.worse {
            self.strange += 1;
        } else {
            self.strange = 0;
            self.wait = p.patience;
        }
        self.since += 1;
        let young = reading.age <= p.trial || self.trying.is_some();
        let full = self.last.len() == p.taste;
        if p.everyone {
            if full {
                self.compares(learns);
            }
        } else if self.strange > self.wait {
            self.strange = 0;
            self.wait = if self.compares(learns) {
                p.patience
            } else {
                self.wait.saturating_mul(2)
            };
        } else if young && full && self.since >= p.confirm {
            self.compares(learns);
        }
    }

    /// Peers compare how surprised they were on the last letters: from what they tasted all along if every peer
    /// tastes every letter, otherwise by being sent them. The text goes to the least surprised, if it does better than
    /// the reading peer; or else, if the reading peer is surprised and not young, a new peer is born. Whether either
    /// happened.
    fn compares(&mut self, learns: bool) -> bool {
        let changed = self.weighs(learns);
        if !self.p.everyone {
            // The peers asked will not be asked again for a while, nor the one that gave the text away.
            let now = self.now;
            for (i, peer) in self.peers.iter_mut().enumerate() {
                if i != now {
                    peer.reader.sleeps();
                }
            }
        }
        changed
    }

    fn weighs(&mut self, learns: bool) -> bool {
        let p = self.p;
        let now = self.now;
        self.since = 0;
        let mine = self.peers[now].window();
        let mut best: Option<(usize, f32)> = None;
        for i in 0..self.peers.len() {
            if i == now {
                continue;
            }
            let tasted = if p.everyone {
                self.peers[i].window()
            } else {
                self.messages += self.last.len() as u64 + 1;
                let work = self.last.len() * self.peers[i].reader.tastes();
                self.owes(work);
                self.peers[i].tastes(&self.last, p.taste)
            };
            if best.is_none_or(|(_, b)| tasted < b) {
                best = Some((i, tasted));
            }
        }
        let trying = self.trying.as_ref().map(|peer| peer.window());
        let others = best.map_or(f32::INFINITY, |(_, b)| b);
        let warm = self.warm();
        // A newborn learning beside the reading peer is given the text once it does as well, if the reading peer is
        // surprised: so the reading peer keeps what it knew.
        let surprised = mine > self.peers[now].usual + p.worse;
        if let Some(tried) = trying
            && surprised
            && tried <= mine
            && tried <= others
            && self.trying.as_ref().is_some_and(|peer| peer.age > warm)
        {
            let mut peer = self.trying.take().expect("a newborn");
            peer.age = 0;
            self.peers.push(peer);
            self.gives(self.peers.len() - 1);
            return true;
        }
        // A young peer is still learning its kind of text: it gives it away only to one far better.
        let better = if self.peers[now].age > p.trial {
            p.better
        } else {
            p.born
        };
        if let Some((i, tasted)) = best
            && tasted < mine - better
        {
            self.trying = None;
            self.gives(i);
            return true;
        }
        let reading = &self.peers[now];
        if learns
            && self.peers.len() < p.peers
            && self.trying.is_none()
            && reading.age > p.trial
            && reading.known
            && mine > reading.usual + p.born
        {
            if p.copies {
                // From the least surprised peer, which may be the one reading.
                let from = match best {
                    Some((i, tasted)) if tasted < mine => i,
                    _ => now,
                };
                let mut born = self.peers[from].copy();
                born.age = 0;
                self.peers.push(born);
                self.gives(self.peers.len() - 1);
            } else {
                // The newborn is sent the last letters, then learns beside the reading peer.
                let mut born = Peer::new(self.newborn.copy());
                self.messages += self.last.len() as u64;
                self.owes(self.last.len() * born.reader.tastes());
                born.tastes(&self.last, p.taste);
                self.trying = Some(born);
            }
            return true;
        }
        false
    }

    fn gives(&mut self, to: usize) {
        self.messages += 1;
        self.now = to;
        self.strange = 0;
        let reading = &mut self.peers[to];
        if reading.known {
            reading.lately = reading.window();
        }
    }
}

impl Reader for Peers {
    fn expects(&mut self) -> Odds {
        let odds = self.peers[self.now].reader.expects();
        self.given = Some(odds);
        odds
    }

    fn learns(&mut self, letter: u8) {
        self.reads_letter(letter, true);
        self.spent = std::mem::take(&mut self.owed);
    }

    fn reads(&mut self, letter: u8) {
        self.reads_letter(letter, false);
        self.spent = std::mem::take(&mut self.owed);
    }

    fn holds(&self) -> usize {
        // Each peer also holds how surprised it was lately and usually.
        let trying = self
            .trying
            .as_ref()
            .map_or(0, |peer| peer.reader.holds() + 2);
        trying
            + self
                .peers
                .iter()
                .map(|peer| peer.reader.holds() + 2)
                .sum::<usize>()
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(Peers {
            p: self.p,
            peers: self.peers.iter().map(Peer::copy).collect(),
            now: self.now,
            trying: self.trying.as_ref().map(Peer::copy),
            last: self.last.clone(),
            given: self.given,
            strange: self.strange,
            wait: self.wait,
            since: self.since,
            newborn: self.newborn.copy(),
            messages: self.messages,
            owed: self.owed,
            spent: self.spent,
        })
    }

    fn work(&self) -> usize {
        // The reading peer, and what the others spent on the last letter.
        self.peers[self.now].reader.work() + self.spent
    }

    fn sorted(&self) -> usize {
        self.peers.len()
    }

    fn messages(&self) -> u64 {
        self.messages
    }

    fn speaking(&self) -> usize {
        self.now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::reading::{Counts, Way, asked, course, letters};

    /// Letters drawn at random among a few, so that the text can be learned only so far.
    fn drawn(among: &str, length: usize, seed: u64) -> Vec<u8> {
        let among = letters(among);
        let mut state = seed;
        (0..length)
            .map(|_| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                among[(state >> 33) as usize % among.len()]
            })
            .collect()
    }

    fn french(length: usize) -> Vec<u8> {
        drawn("aeiouéèêàâçù", length, 1)
    }

    fn english(length: usize) -> Vec<u8> {
        drawn("bcdfghjklmnpqrstvwxyz", length, 2)
    }

    fn counts() -> Box<dyn Reader + Send> {
        Box::new(Counts::new(3, 0.8, None, None))
    }

    fn read(reader: &mut Peers, text: &[u8], learns: bool) {
        for &letter in text {
            reader.expects();
            if learns {
                reader.learns(letter);
            } else {
                reader.reads(letter);
            }
        }
    }

    #[test]
    fn peers_that_sleep_in_files_read_as_peers_in_ram() {
        use crate::texts::reading::{READING, Reads};
        use crate::texts::sleeping::Sleeps;
        let dir = std::env::temp_dir().join(format!("peers-sleep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for copies in [true, false] {
            let p = Asking {
                trial: 2_000,
                confirm: 500,
                taste: 200,
                patience: 50,
                copies,
                ..ASKING
            };
            let mut ram = Peers::new(p, Box::new(Reads::new(READING)));
            let mut files = Peers::new(p, Box::new(Sleeps::new(READING, &dir).unwrap()));
            let one = letters(&"le petit chat dort sur le mur de la maison. ".repeat(180));
            let two = letters(&"the quick brown dog jumps over the old wall. ".repeat(180));
            let text: Vec<u8> = [&one[..], &two[..], &one[..3_000]].concat();
            for (i, &letter) in text.iter().enumerate() {
                assert_eq!(
                    ram.expects().map(f32::to_bits),
                    files.expects().map(f32::to_bits),
                    "letter {i}, copies {copies}"
                );
                ram.learns(letter);
                files.learns(letter);
                assert_eq!(ram.work(), files.work());
                if i % 5_000 == 0 {
                    assert_eq!(
                        asked(ram.copy().as_ref(), &text[..500]).to_bits(),
                        asked(files.copy().as_ref(), &text[..500]).to_bits()
                    );
                }
            }
            assert_eq!(ram.peers(), files.peers());
            // A copy is born and reads; a newborn learns beside the reading peer, sent each letter.
            assert!(
                ram.peers().0 > 1 || (!copies && ram.messages() > 1_000),
                "copies {copies}"
            );
            assert_eq!(ram.messages(), files.messages());
            assert_eq!(ram.holds(), files.holds());
        }
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            0,
            "no file left behind"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_kind_of_text_needs_one_peer_and_no_message() {
        let mut peers = Peers::new(ASKING, counts());
        read(&mut peers, &french(50_000), true);
        assert_eq!(peers.peers(), (1, 0));
        assert_eq!(peers.messages(), 0);
    }

    #[test]
    fn a_new_kind_gets_a_peer_of_its_own_and_the_first_comes_back() {
        for copies in [true, false] {
            let p = Asking { copies, ..ASKING };
            let mut peers = Peers::new(p, counts());
            read(&mut peers, &french(40_000), true);
            read(&mut peers, &english(40_000), true);
            assert_eq!(peers.peers(), (2, 1), "copies {copies}");
            // Once the second peer reads, the first learns nothing.
            let first = peers.peers[0].reader.holds();
            read(&mut peers, &english(4_000), true);
            assert_eq!(peers.peers[0].reader.holds(), first, "copies {copies}");
            // A newborn knows nothing of the first text, so the first peer gets it back. A copy knew it, and may keep
            // reading it.
            if !copies {
                read(&mut peers, &french(3_000), true);
                assert_eq!(peers.peers(), (2, 0));
            }
            assert!(peers.messages() > 0);
        }
    }

    #[test]
    fn a_copy_that_only_reads_chooses_a_peer_but_gives_birth_to_no_one() {
        let p = Asking {
            copies: false,
            ..ASKING
        };
        let mut peers = Peers::new(p, counts());
        read(&mut peers, &french(40_000), true);
        let mut copy = peers.copy();
        for &letter in &english(40_000) {
            copy.expects();
            copy.reads(letter);
        }
        assert_eq!(copy.sorted(), 1);
        read(&mut peers, &english(40_000), true);
        let mut copy = peers.copy();
        for &letter in &french(3_000) {
            copy.expects();
            copy.reads(letter);
        }
        assert_eq!((copy.sorted(), copy.speaking()), (2, 0));
    }

    #[test]
    fn when_every_peer_tastes_every_letter_each_one_costs_messages_and_work() {
        let p = Asking {
            everyone: true,
            ..ASKING
        };
        let mut peers = Peers::new(p, counts());
        read(&mut peers, &french(40_000), true);
        read(&mut peers, &english(40_000), true);
        assert_eq!(peers.peers().0, 2);
        let (sent, alone) = (peers.messages(), peers.peers[1].reader.work());
        peers.expects();
        peers.learns(0);
        assert_eq!(peers.messages() - sent, 2);
        // The work of the reading peer, and of the other, which tasted the letter; asked twice, the same.
        assert_eq!(peers.work(), alone + peers.peers[0].reader.tastes());
        assert_eq!(peers.work(), alone + peers.peers[0].reader.tastes());
    }

    #[test]
    fn tasting_costs_less_than_reading_for_the_body() {
        let mut body = crate::texts::reading::Reads::new(crate::texts::reading::READING);
        for &letter in &french(5_000) {
            body.learns(letter);
        }
        assert!(body.tastes() < body.work());
    }

    #[test]
    fn a_course_counts_the_messages_and_when_another_peer_reads() {
        let (a, b) = (french(60_000), english(40_000));
        let done = course(
            &|| {
                let p = Asking {
                    copies: false,
                    ..ASKING
                };
                Box::new(Peers::new(p, counts()))
            },
            Way::GoesOn,
            [&a[..40_000], &b[..40_000], &a[40_000..50_000]],
            &a[50_000..52_000],
            10_000,
        );
        assert!(done.turns[0].is_none());
        assert!(done.turns[1].is_some_and(|t| t < 3_000), "{:?}", done.turns);
        assert!(done.turns[2].is_some_and(|t| t < 3_000), "{:?}", done.turns);
        assert!(done.messages[1] > 0.0 && done.messages[1] < 0.5);
        assert_eq!(done.sorted, 2);
    }
}
