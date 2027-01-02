//! Peers that read: several readers, each with what it learned, and no one above them. One reads at a time. When it is
//! surprised for long, or while it is young, it sends its last letters to the others, who taste them and answer how
//! surprised they were; the text goes to the least surprised on these same letters, or a new peer is born. A peer born
//! a newborn first learns beside the one reading, and is given the text only once it is the least surprised. The kind
//! of a text is not given: only surprise is.
//!
//! The peers live in one program and talk through counted messages, on a wire of `texts::wire`. Each message arrives
//! `delay` letters after it was sent, and the reading peer goes on reading meanwhile: only one comparison or hand-over
//! is on its way at a time. A peer given the text reads first, without learning, the letters it has not seen, sent
//! with the text. A peer born from a copy is born on a machine of its own: its body is counted in bytes moved, not
//! sent on the wire. With no delay, peers read exactly as when they did not use a wire.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::texts::reading::{LETTERS, Odds, Reader, bits};
use crate::texts::wire::{Message, Queue, TRYING, Wire};

/// In a council, a blank in place of a peer: it knows nothing, and gives every letter the same odds.
const BLANK: usize = usize::MAX;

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
    /// Letters the reading peer reads while a message travels from one peer to another.
    #[serde(default)]
    pub delay: u64,
    /// The reading peer learns nothing while it waits for answers it asked for because it was surprised, or while
    /// the text it gave away is on its way: what it reads then may not be its kind of text.
    #[serde(default)]
    pub pauses: bool,
    /// A peer that asks because it is surprised sends only the letters since it was, up to `taste`: those before may
    /// be of another kind of text.
    #[serde(default)]
    pub recent: bool,
    /// If not 0, a peer that compares sends its letters only to this many neighbours, not to all: those that took
    /// the text from it or gave it to it last, and, at birth, the peer that was reading and its first neighbours.
    #[serde(default)]
    pub neighbours: usize,
    /// When no peer asked does better, the letters go on to the neighbours of those asked last that were not asked
    /// yet, up to this many times: word of mouth.
    #[serde(default)]
    pub hops: usize,
    /// Neighbours are drawn at random at birth, not by who helped: a control. Each peer drawn takes the newborn in place
    /// of one of its own neighbours, drawn too.
    #[serde(default)]
    pub drawn: bool,
    /// Before a new peer is born, when the neighbours asked did no better, the letters go to every peer not asked
    /// yet, so that a birth does not make a peer twice for the same kind of text.
    #[serde(default)]
    pub floods: bool,
    /// Each neighbour has a score of help: it rises by 1 when the text goes to it or comes from it, and is multiplied
    /// by `fades` each time it was asked and the text did not go to it. The most helpful neighbour is asked alone
    /// first, the others only if it does no better, then hops; one whose score falls below `weak` is replaced by a
    /// neighbour of the best neighbour.
    #[serde(default)]
    pub scored: bool,
    #[serde(default = "fades")]
    pub fades: f32,
    #[serde(default = "weak")]
    pub weak: f32,
    /// When a peer asked did better than the reading peer on the letters compared, but not by enough to be given the
    /// text, the reading peer learns those letters again, aiming at what that peer expected of each, mixed with the
    /// letter itself: `mixes` is the share of what that peer expected. It learns from the peer it asked. Assumes no
    /// delay, and readers that can go back to where a text begins.
    #[serde(default)]
    pub teaches: bool,
    #[serde(default = "mixes")]
    pub mixes: f32,
    /// At the same moments, the reading peer learns those letters again from the letters alone, with no peer to learn
    /// from: a control for `teaches`.
    #[serde(default)]
    pub rehearses: bool,
    /// With `teaches`, the reading peer learns only in its own field: while it is young, or if it was not more than
    /// `worse` above its usual surprise on the letters compared. A text far from what it knows is left to others.
    #[serde(default)]
    pub chooses: bool,
    /// With `teaches`, the reading peer learns only what several peers know: if at least two of the peers asked did
    /// better than it on the letters compared. What only one knows is left to that one.
    #[serde(default)]
    pub shared: bool,
    /// With `rehearses`, the reading peer aims at what it expected itself, mixed with the letter by `mixes`, as
    /// `teaches` mixes what the peer asked expected: it learns the letters again with steps about `1 - mixes` as large
    /// (not exactly, when a memory is made). A control for `teaches` with the same steps, and nothing from another peer.
    #[serde(default)]
    pub softly: bool,
    /// When a peer asked did better than the reading peer on the letters compared, but not by enough to be given the
    /// text, the two expect the next `deliberates` letters together. Each says what it expects; the odds they give are
    /// what each said, weighed by its voice. Both start with the same voice. After each letter, each voice is multiplied
    /// by the odds its peer gave the letter that came, and a share `voice` of all voices is spread evenly, so that no
    /// peer is silenced for good. Only the reading peer learns, from the letter itself: peers decide as they would
    /// alone. Assumes no delay, and readers that can mark their place and go back to it.
    #[serde(default)]
    pub deliberates: u64,
    #[serde(default = "voice")]
    pub voice: f32,
    /// With `deliberates`, after every comparison that leaves the text where it is, with every peer asked.
    #[serde(default)]
    pub widely: bool,
    /// With `deliberates`, the peer that joins the reading peer at a near miss is drawn at random among the others, not
    /// the one that did best: a control.
    #[serde(default)]
    pub blindly: bool,
    /// The reading peer and its neighbours expect every letter together, with voices as with `deliberates`.
    #[serde(default)]
    pub always: bool,
    /// With `deliberates` or `always`, the reading peer deliberates with a blank in place of other peers: one that
    /// knows nothing and gives every letter the same odds. A control: what mixing in other odds gives by itself.
    #[serde(default)]
    pub blank: bool,
    /// With a council, the reading peer learns each letter read together aiming at what the council gave, mixed with
    /// the letter: `heeds` is the share of the council's odds (0: it learns from the letter alone).
    #[serde(default)]
    pub heeds: f32,
    /// With `heeds`, the reading peer aims at its own odds instead of the council's, with the same share: a control
    /// with the same steps, and nothing from the council.
    #[serde(default)]
    pub echoes: bool,
    /// With a council, the reading peer learns a letter read together twice, at the same place, when the council gave it
    /// at least `dwells` bits less surprise than the reading peer did (0: never).
    #[serde(default)]
    pub dwells: f32,
    /// With `dwells`, it learns twice the letter after each such letter, not the letter itself, whatever the council knew
    /// of it: a control with as many steps again, at nearly the same moments. The flag carries over a hand-over or the
    /// end of a visit, so, rarely, the letter after is another peer's or a visit's first.
    #[serde(default)]
    pub late: bool,
    /// With `dwells`, it learns twice the letters read together on which its own surprise was at least `dwells` bits,
    /// whatever the council gave: a control, on letters chosen by its own surprise.
    #[serde(default)]
    pub surprised: bool,
    /// The reading peer learns twice, at the same place, each letter on which its own surprise was at least `relearns`
    /// bits, with or without a council (0: never).
    #[serde(default)]
    pub relearns: f32,
    /// With `relearns`, it learns twice the letter after each such letter instead, whatever its surprise there: a
    /// control with about as many steps again (1.1 to 1.2 times as many on practice), at nearly the same moments. The flag carries over a hand-over or the end of a
    /// visit, as `late`'s.
    #[serde(default)]
    pub relearns_late: bool,
    /// The reading peer learns twice each letter with this chance, drawn whatever its surprise (0: never): a control
    /// for `relearns`, with letters not chosen.
    #[serde(default)]
    pub relearns_drawn: f32,
}

fn mixes() -> f32 {
    ASKING.mixes
}

fn fades() -> f32 {
    ASKING.fades
}

fn weak() -> f32 {
    ASKING.weak
}

fn voice() -> f32 {
    ASKING.voice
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
    delay: 0,
    pauses: false,
    recent: false,
    neighbours: 0,
    hops: 0,
    drawn: false,
    floods: false,
    scored: false,
    fades: 0.8,
    weak: 0.3,
    teaches: false,
    mixes: 0.25,
    rehearses: false,
    chooses: false,
    shared: false,
    softly: false,
    deliberates: 0,
    voice: 0.001,
    widely: false,
    blindly: false,
    always: false,
    blank: false,
    heeds: 0.0,
    echoes: false,
    dwells: 0.0,
    late: false,
    surprised: false,
    relearns: 0.0,
    relearns_late: false,
    relearns_drawn: 0.0,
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
    /// Bits it took on the last letters it read or tasted, each with the letter of the text at which it took them.
    bits: VecDeque<(u64, f32)>,
    /// The last letter of the text its reader has seen.
    seen: u64,
    /// How surprised it usually was, by letter, while it read: kept for as long as its bits.
    usuals: VecDeque<(u64, f32)>,
    /// The peers it asks, if it asks only neighbours, the most lately useful first (or the best scored first).
    neighbours: Vec<usize>,
    /// The help of each neighbour, if neighbours are scored.
    helps: Vec<f32>,
    /// Whether it reads on beside the reading peer, deliberating, from a place it marked and will go back to.
    marked: bool,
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
            seen: 0,
            usuals: VecDeque::new(),
            neighbours: Vec::new(),
            helps: Vec::new(),
            marked: false,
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
            seen: self.seen,
            usuals: self.usuals.clone(),
            neighbours: self.neighbours.clone(),
            helps: self.helps.clone(),
            marked: self.marked,
        }
    }

    /// This peer becomes its first neighbour; the last is dropped if there are too many.
    fn befriends(&mut self, peer: usize, most: usize) {
        let help = self.forget(peer);
        self.neighbours.insert(0, peer);
        self.helps.insert(0, help.unwrap_or(0.0) + 1.0);
        self.neighbours.truncate(most);
        self.helps.truncate(most);
    }

    /// This peer helped: its help rises by 1, a newcomer taking the place of the least helpful if there are too many.
    /// Neighbours stay sorted, best first.
    fn helped_by(&mut self, peer: usize, most: usize) {
        let help = self.forget(peer).map_or(1.0, |h| h + 1.0);
        if self.neighbours.len() >= most {
            self.neighbours.pop();
            self.helps.pop();
        }
        self.neighbours.push(peer);
        self.helps.push(help);
        self.sort();
    }

    /// Drops a neighbour, giving back its help.
    fn forget(&mut self, peer: usize) -> Option<f32> {
        let i = self.neighbours.iter().position(|&n| n == peer)?;
        self.neighbours.remove(i);
        Some(self.helps.remove(i))
    }

    fn sort(&mut self) {
        let mut both: Vec<(usize, f32)> = self
            .neighbours
            .iter()
            .copied()
            .zip(self.helps.iter().copied())
            .collect();
        both.sort_by(|a, b| b.1.total_cmp(&a.1));
        self.neighbours = both.iter().map(|b| b.0).collect();
        self.helps = both.iter().map(|b| b.1).collect();
    }

    fn keeps(&mut self, at: u64, surprise: f32, room: usize) {
        self.bits.push_back((at, surprise));
        if self.bits.len() > room {
            self.bits.pop_front();
        }
    }

    /// How surprised it usually was by this letter of the text, while it read.
    fn usual_by(&self, by: u64) -> Option<f32> {
        self.usuals
            .iter()
            .rev()
            .find(|(at, _)| *at <= by)
            .map(|&(_, u)| u)
    }

    /// Letters whose surprise it knew by this letter of the text.
    fn known_by(&self, by: u64) -> usize {
        self.bits.len()
            - self
                .bits
                .iter()
                .rev()
                .take_while(|(at, _)| *at > by)
                .count()
    }

    /// Bits per letter on the last `taste` letters it read or tasted by this letter of the text, if it had a whole
    /// window of them by then.
    fn window_by(&self, taste: usize, by: u64) -> Option<f32> {
        let known = self.known_by(by);
        if known < taste {
            return None;
        }
        let from = known - taste;
        let all: f32 = self.bits.range(from..known).map(|(_, b)| b).sum();
        Some(all / taste as f32)
    }

    /// Bits per letter on the last `taste` letters, or on as many as it has.
    fn window(&self, taste: usize) -> f32 {
        let known = self.bits.len();
        let from = known.saturating_sub(taste);
        let all: f32 = self.bits.range(from..known).map(|(_, b)| b).sum();
        all / (known - from).max(1) as f32
    }

    /// Tastes these letters without learning, and keeps what each cost it.
    fn tastes(&mut self, at: u64, letters: &[u8], taste: usize, room: usize) -> f32 {
        self.bits.clear();
        for &letter in letters {
            let surprise = bits(&self.reader.expects(), letter);
            self.reader.reads(letter);
            self.keeps(at, surprise, room);
        }
        self.window(taste)
    }

    /// Expects the letter, then learns or reads it.
    fn takes(&mut self, at: u64, letter: u8, learns: bool, room: usize) {
        let surprise = bits(&self.reader.expects(), letter);
        if learns {
            self.reader.learns(letter);
        } else {
            self.reader.reads(letter);
        }
        self.keeps(at, surprise, room);
    }
}

/// What is on its way, if anything.
#[derive(Clone, Copy)]
enum Pending {
    /// Peers were sent letters to taste: what the reading peer took on them, the answers awaited, the least
    /// surprised so far, and whether the reading peer learns and asked because it was surprised.
    Comparing {
        mine: f32,
        usual: f32,
        waiting: usize,
        best: Option<(usize, f32)>,
        learns: bool,
        surprised: bool,
        /// Times the letters went on to the neighbours of those asked (hops), and where those whose neighbours the
        /// next hop asks begin in `asked`. With scored neighbours, the reading peer's other neighbours are asked
        /// before any hop, and the next hop starts from all of them.
        hopped: usize,
        ring: usize,
    },
    /// The text was given to a peer.
    Handing,
}

pub struct Peers {
    p: Asking,
    peers: Vec<Peer>,
    /// The peer that reads.
    now: usize,
    /// A newborn learning beside it; or one on its way, sent the last letters to taste.
    trying: Option<Peer>,
    coming: bool,
    /// A peer born from a copy, on its way to a machine of its own.
    arriving: Option<Peer>,
    /// The last letters of the text, the last of them the letter `clock`.
    last: VecDeque<u8>,
    clock: u64,
    /// The odds the reading peer gave for the coming letter, if asked already.
    given: Option<Odds>,
    /// Surprised letters in a row, and how many it waits for before it asks.
    strange: u32,
    wait: u32,
    /// Letters since peers last compared themselves.
    since: u64,
    newborn: Box<dyn Reader + Send>,
    messages: u64,
    /// Products spent by peers other than the reading one while it read this letter, and the last letter, and by the
    /// reading peer's second step when it learns a letter twice.
    owed: usize,
    spent: usize,
    wire: Box<dyn Wire + Send>,
    pending: Option<Pending>,
    /// Bytes of bodies moved to machines of their own.
    moved: u64,
    /// Whether the letter being read is learned.
    learning: bool,
    /// Peers asked in the comparison on its way, and the state of the draws of neighbours at random.
    asked: Vec<usize>,
    draws: u64,
    /// Comparisons by sending letters, and peers sent them, since it began.
    compared: u64,
    tasters: u64,
    /// Whether the comparison on its way already went to every peer.
    flooded: bool,
    /// Neighbours replaced, being too weak, since it began.
    replaced: u64,
    /// Comparisons by sending letters after which the same peer read on and no peer was born, since it began.
    unchanged: u64,
    /// Where a peer could learn from another, since it began: see `openings`.
    openings: [f64; 8],
    /// The peer that gave the text to the one reading, the last time it changed hands.
    gave: Option<usize>,
    /// Times the reading peer learned letters again, since it began; and numbers it was sent to learn them from.
    taught: u64,
    lessons: u64,
    /// Peers asked in this comparison that did better than the reading peer.
    beaten: usize,
    /// Peers that expect the coming letters together, the reading peer first, each with its voice; letters left; and
    /// what the others expected of the coming letter, if they were asked already.
    council: Vec<(usize, f32)>,
    left: u64,
    heard: Option<Vec<Odds>>,
    /// Letters read together, and numbers the others sent for them, since it began.
    together: (u64, u64),
    /// The state of the draws of peers to deliberate with at random.
    blind: u64,
    /// Letters the reading peer learned twice, since it began; and whether it learns the next one twice, with `late`.
    dwelt: u64,
    dwells_next: bool,
    relearns_next: bool,
    /// Letters learned twice that had themselves surprised the reading peer by `relearns` bits.
    dwelt_surprising: u64,
    /// Draws for `relearns_drawn`.
    shuffled: u64,
}

impl Peers {
    pub fn new(p: Asking, reader: Box<dyn Reader + Send>) -> Self {
        Self::on(p, reader, Box::new(Queue::new()))
    }

    /// Peers whose messages travel on this wire.
    pub fn on(p: Asking, mut reader: Box<dyn Reader + Send>, wire: Box<dyn Wire + Send>) -> Self {
        // Help fades for those asked that did not take the text, known only once a comparison is decided.
        assert!(
            !p.scored || p.delay == 0,
            "scored neighbours assume no delay"
        );
        assert!(
            !(p.teaches || p.rehearses) || (p.delay == 0 && !p.recent && !p.everyone),
            "learning again assumes no delay, and that the last letters are those compared"
        );
        assert!(
            !(p.teaches && p.rehearses),
            "learning from a peer, or from the letters alone"
        );
        assert!(
            p.teaches || !(p.chooses || p.shared),
            "choosing what to learn from a peer"
        );
        assert!(p.rehearses || !p.softly, "rehearsing softly");
        assert!((0.0..=1.0).contains(&p.mixes), "a share");
        assert!(
            (p.deliberates == 0 && !p.always) || (p.delay == 0 && !p.everyone),
            "deliberating assumes no delay, and peers that do not all taste every letter"
        );
        assert!(
            !p.always || p.neighbours > 0,
            "deliberating with neighbours"
        );
        assert!(
            !(p.always && p.deliberates > 0),
            "deliberating always, or after comparisons"
        );
        assert!(
            p.deliberates > 0 || !(p.widely || p.blindly),
            "when to deliberate, and with whom"
        );
        assert!(
            !(p.widely && p.blindly),
            "with every peer asked, or one drawn"
        );
        assert!(
            !p.blank || ((p.deliberates > 0 || p.always) && !p.widely && !p.blindly),
            "deliberating with a blank, in place of other peers"
        );
        assert!(
            p.voice > 0.0 && p.voice <= 1.0,
            "a share of the voices, never none"
        );
        assert!(
            (0.0..=1.0).contains(&p.heeds),
            "a share of the council's odds"
        );
        assert!(p.dwells >= 0.0, "bits");
        assert!(
            (p.heeds == 0.0 && p.dwells == 0.0) || p.deliberates > 0 || p.always,
            "learning from a council, with one"
        );
        assert!(
            p.heeds == 0.0 || p.dwells == 0.0,
            "one way to learn from the council"
        );
        assert!(!p.echoes || p.heeds > 0.0, "echoes with heeds");
        assert!(!p.late || p.dwells > 0.0, "late with dwells");
        assert!(
            !p.surprised || (p.dwells > 0.0 && !p.late),
            "surprised with dwells, not late"
        );
        assert!(p.relearns >= 0.0, "bits");
        assert!(
            (0.0..=1.0).contains(&p.relearns_drawn),
            "a chance per letter"
        );
        assert!(
            !p.relearns_late || p.relearns > 0.0,
            "relearns_late with relearns"
        );
        assert!(
            p.relearns == 0.0 || p.relearns_drawn == 0.0,
            "letters chosen by surprise, or drawn"
        );
        assert!(
            (p.relearns == 0.0 && p.relearns_drawn == 0.0) || (p.heeds == 0.0 && p.dwells == 0.0),
            "one way to learn a letter again"
        );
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
            coming: false,
            arriving: None,
            last: VecDeque::with_capacity(p.taste + 1),
            clock: 0,
            given: None,
            strange: 0,
            wait: p.patience,
            since: 0,
            messages: 0,
            owed: 0,
            spent: 0,
            wire,
            pending: None,
            moved: 0,
            learning: true,
            asked: Vec::new(),
            draws: 0x5eed,
            compared: 0,
            tasters: 0,
            flooded: false,
            replaced: 0,
            unchanged: 0,
            openings: [0.0; 8],
            gave: None,
            taught: 0,
            lessons: 0,
            beaten: 0,
            council: Vec::new(),
            left: 0,
            heard: None,
            together: (0, 0),
            blind: 0xb1d,
            dwelt: 0,
            dwells_next: false,
            relearns_next: false,
            dwelt_surprising: 0,
            shuffled: 0x5eed,
        }
    }

    /// Comparisons made by sending letters, and peers sent them in all, since it began.
    pub fn asking(&self) -> (u64, u64) {
        (self.compared, self.tasters)
    }

    /// Letters peers read together, deliberating, and numbers the peers other than the reading one sent for them (what
    /// each expected of each letter), since it began.
    pub fn deliberated(&self) -> (u64, u64) {
        self.together
    }

    /// Whether peers expect the coming letter together.
    pub fn deliberating(&self) -> bool {
        self.council.len() > 1
    }

    /// What the reading peer itself expects of the coming letter, once asked for the odds.
    pub fn own(&self) -> Option<Odds> {
        self.given
    }

    /// Letters the reading peer learned twice, with `dwells`, `relearns` or `relearns_drawn`, since it began.
    pub fn dwelt(&self) -> u64 {
        self.dwelt
    }

    /// Of those, letters that had themselves surprised it by `relearns` bits: all of them with `relearns`, some with
    /// `relearns_late`.
    pub fn dwelt_surprising(&self) -> u64 {
        self.dwelt_surprising
    }

    /// Neighbours replaced, being too weak, since it began.
    pub fn replaced(&self) -> u64 {
        self.replaced
    }

    /// Comparisons by sending letters after which the same peer read on and no peer was born, since it began.
    /// Comparisons with no peer to ask are not counted.
    pub fn unchanged(&self) -> u64 {
        self.unchanged
    }

    /// Since it began: comparisons that changed nothing though a peer asked did better than the reading peer, by less
    /// than it takes to hand over, and the bits per letter it did better by, summed; hand-overs to a neighbour of the
    /// reading peer, and to another peer; peers born as copies of the reading peer, of one of its neighbours, and of
    /// another peer; and hand-overs back to the peer that gave the text, the last time it changed hands.
    pub fn openings(&self) -> [f64; 8] {
        self.openings
    }

    /// Times the reading peer learned the letters compared again (with `teaches` or `rehearses`), and numbers it was
    /// sent by the peers it learned from, since it began.
    pub fn taught(&self) -> (u64, u64) {
        (self.taught, self.lessons)
    }

    /// The neighbours of each peer, if peers ask only neighbours.
    pub fn neighbourhoods(&self) -> Vec<Vec<usize>> {
        self.peers
            .iter()
            .map(|peer| peer.neighbours.clone())
            .collect()
    }

    /// Peers that took or gave the text become each other's first neighbours, unless neighbours were drawn.
    fn met(&mut self, a: usize, b: usize) {
        let most = self.p.neighbours;
        if most == 0 || self.p.drawn || a == b {
            return;
        }
        let scored = self.p.scored;
        for (x, y) in [(a, b), (b, a)] {
            if let Some(peer) = self.peers.get_mut(x) {
                if scored {
                    peer.helped_by(y, most);
                } else {
                    peer.befriends(y, most);
                }
            }
        }
    }

    /// With scored neighbours, once a comparison is decided: the help of each neighbour of `reader` that was asked
    /// and did not take the text fades (the one that took it rose by 1 as it did), and one too weak is replaced by a
    /// neighbour of the best that is not already one, nor one just dropped.
    fn fades(&mut self, reader: usize, asked: &[usize]) {
        if !self.p.scored || self.p.neighbours == 0 {
            return;
        }
        let took = (self.now != reader).then_some(self.now);
        let (fade, weak) = (self.p.fades, self.p.weak);
        let reading = &mut self.peers[reader];
        for (n, h) in reading.neighbours.iter().zip(reading.helps.iter_mut()) {
            if asked.contains(n) && Some(*n) != took {
                *h *= fade;
            }
        }
        reading.sort();
        let weak_ones: Vec<usize> = reading
            .neighbours
            .iter()
            .zip(&reading.helps)
            .filter(|(_, h)| **h < weak)
            .map(|(n, _)| *n)
            .collect();
        let mut dropped = Vec::new();
        for w in weak_ones {
            let best = self.peers[reader]
                .neighbours
                .first()
                .copied()
                .filter(|&b| b != w);
            let new = best.and_then(|b| {
                self.peers[b].neighbours.iter().copied().find(|&n| {
                    n != reader
                        && !dropped.contains(&n)
                        && !self.peers[reader].neighbours.contains(&n)
                })
            });
            if let Some(new) = new {
                let reading = &mut self.peers[reader];
                let i = reading
                    .neighbours
                    .iter()
                    .position(|&n| n == w)
                    .expect("a neighbour");
                reading.neighbours[i] = new;
                reading.helps[i] = 2.0 * weak;
                reading.sort();
                dropped.push(w);
                self.replaced += 1;
            }
        }
    }

    /// The neighbours of a peer born from `from`, who will be peer `born`: `from` and its first neighbours; or, if
    /// drawn, peers drawn at random, each of which takes it as a neighbour in place of one drawn.
    fn neighbours_at_birth(&mut self, from: usize, born: usize) -> Vec<usize> {
        let most = self.p.neighbours;
        if most == 0 {
            return Vec::new();
        }
        if self.p.drawn {
            let mut pool: Vec<usize> = (0..self.peers.len()).collect();
            let mut chosen = Vec::new();
            while chosen.len() < most && !pool.is_empty() {
                let i = (crate::texts::words::drawn(&mut self.draws) * pool.len() as f64) as usize;
                chosen.push(pool.swap_remove(i.min(pool.len() - 1)));
            }
            for &c in &chosen {
                let slot = crate::texts::words::drawn(&mut self.draws);
                let peer = &mut self.peers[c];
                if peer.neighbours.len() < most {
                    peer.neighbours.push(born);
                    peer.helps.push(1.0);
                } else {
                    let i = ((slot * most as f64) as usize).min(most - 1);
                    peer.neighbours[i] = born;
                    peer.helps[i] = 1.0;
                }
            }
            return chosen;
        }
        let mut neighbours = vec![from];
        neighbours.extend(
            self.peers[from]
                .neighbours
                .iter()
                .copied()
                .filter(|&n| n != born),
        );
        neighbours.truncate(most);
        if self.p.scored {
            self.peers[from].helped_by(born, most);
        } else {
            self.peers[from].befriends(born, most);
        }
        neighbours
    }

    /// The reader of the reading peer.
    pub fn reader(&self) -> &(dyn Reader + Send) {
        &*self.peers[self.now].reader
    }

    /// Peers there are, and the one that reads.
    pub fn peers(&self) -> (usize, usize) {
        (self.peers.len(), self.now)
    }

    /// How the reading peer feels: how surprised it was lately and usually, in bits per letter, whether it read long
    /// enough to know its usual, surprised letters in a row, and how many it waits for before peers compare.
    pub fn mood(&self) -> (f32, f32, bool, u32, u32) {
        let peer = &self.peers[self.now];
        (peer.lately, peer.usual, peer.known, self.strange, self.wait)
    }

    /// Whether a newborn learns beside the reading peer.
    pub fn trying(&self) -> bool {
        self.trying.is_some()
    }

    /// Notes sent on the wire and their bytes, and bytes of bodies moved to machines of their own.
    pub fn traffic(&self) -> (u64, u64, u64) {
        let (notes, bytes) = self.wire.sent();
        (notes, bytes, self.moved)
    }

    /// Letters before a peer knows how surprised it usually is.
    fn warm(&self) -> u64 {
        (3.0 / self.p.lately) as u64
    }

    /// Bits kept by each peer: enough for the last letters as they were known two delays ago, and for the letters a
    /// peer given the text catches up on.
    fn room(&self) -> usize {
        2 * self.p.taste + 4 * self.p.delay as usize + 1
    }

    fn owes(&mut self, work: usize) {
        self.owed += work;
    }

    fn send(&mut self, message: Message) {
        let due = self.clock + self.p.delay;
        self.wire.send(due, message);
    }

    /// The last `n` letters of the text.
    fn latest(&self, n: usize) -> Vec<u8> {
        self.last
            .range(self.last.len().saturating_sub(n)..)
            .copied()
            .collect()
    }

    /// Letters of the text after this one, up to now.
    fn after(&self, seen: u64) -> Vec<u8> {
        self.latest((self.clock - seen.min(self.clock)) as usize)
    }

    fn reads_letter(&mut self, letter: u8, learns: bool) {
        let p = self.p;
        self.clock += 1;
        self.learning = learns;
        let t = self.clock;
        let room = self.room();
        let odds = match self.given.take() {
            Some(odds) => odds,
            None => self.peers[self.now].reader.expects(),
        };
        let surprise = bits(&odds, letter);
        self.last.push_back(letter);
        if self.last.len() > p.taste + 3 * p.delay as usize + 2 {
            self.last.pop_front();
        }
        let now = self.now;
        let warm = self.warm();
        let waits = matches!(
            self.pending,
            Some(
                Pending::Handing
                    | Pending::Comparing {
                        surprised: true,
                        ..
                    }
            )
        );
        let learning = learns && !(p.pauses && waits);
        // What the council gave, for the reading peer to learn from.
        let council = if self.council.len() > 1 && (p.heeds > 0.0 || p.dwells > 0.0) {
            self.heard.as_ref().map(|heard| self.mixes(&odds, heard))
        } else {
            None
        };
        let aim: Option<Odds> = council.filter(|_| p.heeds > 0.0).map(|given| {
            let from = if p.echoes { odds } else { given };
            std::array::from_fn(|l| {
                p.heeds * from[l] + (1.0 - p.heeds) * f32::from(l == letter as usize)
            })
        });
        let knew = council.is_some_and(|given| {
            p.dwells > 0.0
                && if p.surprised {
                    surprise >= p.dwells
                } else {
                    surprise - bits(&given, letter) >= p.dwells
                }
        });
        let next = std::mem::replace(&mut self.dwells_next, knew);
        // Letters chosen by the reading peer's own surprise, with or without a council; or drawn, for the control.
        let surprising = p.relearns > 0.0 && surprise >= p.relearns;
        let startled = if p.relearns_drawn > 0.0 {
            crate::texts::words::drawn(&mut self.shuffled) < f64::from(p.relearns_drawn)
        } else {
            surprising
        };
        let after = std::mem::replace(&mut self.relearns_next, startled);
        let twice = learning
            && (if p.late { next } else { knew } || if p.relearns_late { after } else { startled });
        let reading = &mut self.peers[now];
        let mut again = 0;
        if learning {
            if let Some(aim) = aim {
                reading.reader.learns_towards(letter, &aim);
            } else if twice {
                again = reading.reader.work();
                reading.reader.learns_twice(letter);
            } else {
                reading.reader.learns(letter);
            }
        } else {
            reading.reader.reads(letter);
        }
        reading.keeps(t, surprise, room);
        reading.seen = t;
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
        reading.usuals.push_back((t, reading.usual));
        if reading.usuals.len() > room {
            reading.usuals.pop_front();
        }
        let lately = reading.lately > reading.usual + p.worse;
        if twice {
            self.dwelt += 1;
            self.dwelt_surprising += u64::from(surprising);
            self.owes(again);
        }
        self.sits();
        if self.council.len() > 1 {
            self.listens(&odds, letter);
        }
        if p.everyone {
            for i in 0..self.peers.len() {
                if i != now {
                    // Is sent the letter, tastes it, and answers how surprised it was.
                    self.send(Message::Letter {
                        to: i,
                        letter,
                        learns: false,
                    });
                    self.messages += 2;
                }
            }
        }
        if self.trying.is_some() || self.coming {
            // Is sent the letter, learns from it, and answers how surprised it was.
            self.send(Message::Letter {
                to: TRYING,
                letter,
                learns,
            });
            self.messages += 2;
        }
        self.deliver();
        if lately {
            self.strange += 1;
        } else {
            self.strange = 0;
            self.wait = p.patience;
        }
        self.since += 1;
        if self.pending.is_some() {
            return;
        }
        // The peer reading now, which may have been given the text by a message just arrived.
        let young_reader = self.peers[self.now].age <= p.trial;
        let young = young_reader || self.trying.is_some() || self.coming;
        let full = self.last.len() >= p.taste;
        if p.everyone {
            // Its own window, as known two delays ago, is whole.
            let full = self.peers[self.now].known_by(t - (2 * p.delay).min(t)) >= p.taste;
            if full {
                self.compares(learns, false, p.taste);
            }
        } else if self.strange > self.wait {
            let surprised_for = self.strange as usize;
            self.strange = 0;
            self.compares(learns, true, surprised_for);
        } else if young && full && self.since >= p.confirm {
            self.compares(learns, false, p.taste);
        }
    }

    /// Takes every message due by now, and those they bring that are due too.
    fn deliver(&mut self) {
        loop {
            let due = self.wire.due(self.clock);
            if due.is_empty() {
                return;
            }
            for message in due {
                self.arrives(message);
            }
        }
    }

    fn arrives(&mut self, message: Message) {
        let p = self.p;
        let t = self.clock;
        let room = self.room();
        let sent = t - p.delay.min(t);
        match message {
            Message::Letter {
                to: TRYING,
                letter,
                learns,
            } => {
                if let Some(peer) = &mut self.trying {
                    let work = peer.reader.work();
                    peer.takes(t, letter, learns, room);
                    peer.seen = sent;
                    peer.age += 1;
                    if peer.age > p.trial {
                        self.trying = None;
                    }
                    self.owes(work);
                }
            }
            Message::Letter { to, letter, .. } => {
                if to != self.now
                    && let Some(peer) = self.peers.get_mut(to)
                    && peer.seen < sent
                {
                    let work = peer.reader.tastes();
                    peer.takes(t, letter, false, room);
                    peer.seen = sent;
                    self.owes(work);
                }
            }
            Message::Taste { to, letters } => {
                // A peer deliberating goes back to its place first, as if it had not read on.
                self.recalls(to);
                let work = letters.len() * self.peers[to].reader.tastes();
                self.owes(work);
                let peer = &mut self.peers[to];
                let tasted = peer.tastes(t, &letters, p.taste, room);
                peer.seen = sent;
                self.send(Message::Tasted {
                    from: to,
                    bits: tasted,
                });
            }
            Message::Tasted { from, bits } => {
                if let Some(Pending::Comparing {
                    mine,
                    usual,
                    waiting,
                    best,
                    learns,
                    surprised,
                    hopped,
                    ring,
                }) = self.pending
                {
                    let best = match best {
                        Some((_, b)) if bits >= b => best,
                        _ => Some((from, bits)),
                    };
                    if bits < mine {
                        self.beaten += 1;
                    }
                    if waiting > 1 {
                        self.pending = Some(Pending::Comparing {
                            mine,
                            usual,
                            waiting: waiting - 1,
                            best,
                            learns,
                            surprised,
                            hopped,
                            ring,
                        });
                    } else if let Some((next, hop)) =
                        self.relay(mine, usual, learns, best, hopped, ring)
                    {
                        // No peer asked does better: the letters go on to the other neighbours, or to the
                        // neighbours of those asked last. After the other neighbours, hops start from all the
                        // neighbours asked.
                        self.pending = Some(Pending::Comparing {
                            mine,
                            usual,
                            waiting: next.len(),
                            best,
                            learns,
                            surprised,
                            hopped: hopped + usize::from(hop),
                            ring: if hop { self.asked.len() } else { 0 },
                        });
                        let letters = self.latest(p.taste.min(self.last.len()));
                        self.tasters += next.len() as u64;
                        for i in next {
                            self.asked.push(i);
                            self.messages += letters.len() as u64 + 1;
                            self.send(Message::Taste {
                                to: i,
                                letters: letters.clone(),
                            });
                        }
                    } else {
                        self.pending = None;
                        let reader = self.now;
                        let own: Vec<usize> = self.peers[reader]
                            .neighbours
                            .iter()
                            .copied()
                            .filter(|n| self.asked.contains(n))
                            .collect();
                        let learns = learns && self.learning;
                        let born = self.peers.len();
                        self.decided(mine, usual, best, learns, surprised);
                        if self.now == reader && self.peers.len() == born && !self.coming {
                            self.unchanged += 1;
                        }
                        self.fades(reader, &own);
                    }
                }
            }
            Message::Born { letters } => {
                let mut born = Peer::new(self.newborn.copy());
                let work = letters.len() * born.reader.tastes();
                self.owes(work);
                born.tastes(t, &letters, p.taste, room);
                born.seen = sent;
                self.trying = Some(born);
                self.coming = false;
            }
            Message::Text { to, letters } => {
                if to == self.peers.len() {
                    let born = self.arriving.take().expect("a peer on its way");
                    self.peers.push(born);
                }
                self.recalls(to);
                // Reads, without learning, the letters it had not seen when the text was sent, which came with it,
                // then those read since, forwarded by the peer that gave the text away.
                // Letters it tasted while the text was on its way are not read again.
                let seen = self.peers[to].seen;
                let from = sent - letters.len() as u64;
                let skip = (seen.saturating_sub(from) as usize).min(letters.len());
                let since = self.after(sent.max(seen));
                self.messages += (letters.len() + since.len()) as u64;
                for letter in letters.into_iter().skip(skip).chain(since) {
                    let work = self.peers[to].reader.tastes();
                    self.owes(work);
                    self.peers[to].takes(t, letter, false, room);
                }
                self.peers[to].seen = t;
                self.pending = None;
                self.gives(to);
            }
        }
    }

    /// Peers compare how surprised they were on the last letters: from what they tasted all along if every peer
    /// tastes every letter, otherwise by being sent them. The text goes to the least surprised, if it does better than
    /// the reading peer; or else, if the reading peer is surprised and not young, a new peer is born.
    fn compares(&mut self, learns: bool, surprised: bool, surprised_for: usize) {
        let p = self.p;
        let taste = if p.recent && surprised {
            surprised_for.min(p.taste)
        } else {
            p.taste
        };
        let now = self.now;
        self.since = 0;
        if p.everyone {
            // What the others tasted is known as they answered: up to a delay ago, on letters sent two delays ago.
            let t = self.clock;
            let then = t - (2 * p.delay).min(t);
            let reading = &self.peers[now];
            let (Some(mine), Some(usual)) =
                (reading.window_by(p.taste, then), reading.usual_by(then))
            else {
                return;
            };
            let mut best: Option<(usize, f32)> = None;
            for (i, peer) in self.peers.iter().enumerate() {
                if i != now
                    && let Some(tasted) = peer.window_by(p.taste, t - p.delay.min(t))
                    && best.is_none_or(|(_, b)| tasted < b)
                {
                    best = Some((i, tasted));
                }
            }
            self.decided(mine, usual, best, learns, surprised);
            return;
        }
        let mine = self.peers[now].window(taste);
        let usual = self.peers[now].usual;
        self.asked = if p.neighbours > 0 && p.scored {
            // The most helpful neighbour first; the others only if it does no better.
            self.peers[now].neighbours.iter().copied().take(1).collect()
        } else if p.neighbours > 0 {
            self.peers[now].neighbours.clone()
        } else {
            (0..self.peers.len()).filter(|&i| i != now).collect()
        };
        let others = self.asked.len();
        self.flooded = false;
        self.beaten = 0;
        self.compared += 1;
        self.tasters += others as u64;
        if others == 0 {
            self.decided(mine, usual, None, learns, surprised);
            return;
        }
        self.pending = Some(Pending::Comparing {
            mine,
            usual,
            waiting: others,
            best: None,
            learns,
            surprised,
            hopped: 0,
            ring: 0,
        });
        let letters = self.latest(taste);
        for i in self.asked.clone() {
            self.messages += letters.len() as u64 + 1;
            self.send(Message::Taste {
                to: i,
                letters: letters.clone(),
            });
        }
        self.deliver();
    }

    /// What peers do once they know how surprised each was; and the reading peer waits longer before it asks again
    /// if it asked because it was surprised and nothing changed.
    fn decided(
        &mut self,
        mine: f32,
        usual: f32,
        best: Option<(usize, f32)>,
        learns: bool,
        surprised: bool,
    ) {
        let changed = self.weighs(mine, usual, best, learns);
        // Letters and surprises are counted again from when the answers are known.
        self.since = 0;
        if surprised {
            self.strange = 0;
            self.wait = if changed {
                self.p.patience
            } else {
                self.wait.saturating_mul(2)
            };
        }
        if !self.p.everyone {
            // The peers asked will not be asked again for a while, nor the one that gave the text away.
            let now = self.now;
            for (i, peer) in self.peers.iter_mut().enumerate() {
                if i != now {
                    peer.reader.sleeps();
                }
            }
        }
    }

    /// `mine` is how surprised the reading peer was on the letters compared, and `usual` how surprised it usually was
    /// then.
    fn weighs(&mut self, mine: f32, usual: f32, best: Option<(usize, f32)>, learns: bool) -> bool {
        let p = self.p;
        let now = self.now;
        let t = self.clock;
        // What the newborn learning beside the reading peer took is known as it answered, a delay ago.
        let trying = self
            .trying
            .as_ref()
            .and_then(|peer| peer.window_by(p.taste, t - p.delay.min(t)));
        let others = best.map_or(f32::INFINITY, |(_, b)| b);
        let warm = self.warm();
        // A newborn learning beside the reading peer is given the text once it does as well, if the reading peer is
        // surprised: so the reading peer keeps what it knew.
        let surprised = mine > usual + p.worse;
        if let Some(tried) = trying
            && surprised
            && tried <= mine
            && tried <= others
            && self.trying.as_ref().is_some_and(|peer| peer.age > warm)
        {
            let mut peer = self.trying.take().expect("a newborn");
            peer.age = 0;
            let index = self.peers.len();
            peer.neighbours = self.neighbours_at_birth(now, index);
            peer.helps = vec![1.0; peer.neighbours.len()];
            self.hands(peer);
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
            let known = self.peers[now].neighbours.contains(&i);
            self.openings[if known { 2 } else { 3 }] += 1.0;
            if self.gave == Some(i) {
                self.openings[7] += 1.0;
            }
            self.trying = None;
            self.met(now, i);
            self.gives_to(i);
            return true;
        }
        if self.would_bear(mine, usual, learns) {
            // Asking every peer first, no peer is born while one not asked might know the text.
            assert!(
                !p.floods
                    || p.neighbours == 0
                    || (0..self.peers.len()).all(|i| i == now || self.asked.contains(&i)),
                "every peer asked before a birth"
            );
            if p.copies {
                // From the least surprised peer, which may be the one reading.
                let from = match best {
                    Some((i, tasted)) if tasted < mine => i,
                    _ => now,
                };
                let at = if from == now {
                    4
                } else if self.peers[now].neighbours.contains(&from) {
                    5
                } else {
                    6
                };
                self.openings[at] += 1.0;
                self.recalls(from);
                let mut born = self.peers[from].copy();
                born.age = 0;
                let index = self.peers.len();
                born.neighbours = self.neighbours_at_birth(now, index);
                born.helps = vec![1.0; born.neighbours.len()];
                if p.delay > 0 {
                    // Moved to a machine of its own.
                    self.moved += 4 * born.reader.holds() as u64;
                }
                self.hands(born);
            } else {
                // The newborn is sent the last letters, then learns beside the reading peer.
                let letters = self.latest(p.taste);
                self.messages += letters.len() as u64;
                self.send(Message::Born { letters });
                self.coming = true;
                self.deliver();
            }
            return true;
        }
        if let Some((i, tasted)) = best
            && tasted < mine
        {
            self.openings[0] += 1.0;
            self.openings[1] += f64::from(mine - tasted);
            // In its own field, if it chooses; what several know, if it learns only that.
            let field = !p.chooses || self.peers[now].age <= p.trial || mine <= usual + p.worse;
            let shared = !p.shared || self.beaten >= 2;
            if learns && (p.teaches || p.rehearses) && field && shared {
                self.learns_again(i);
            }
        }
        if p.deliberates > 0 {
            if p.widely {
                let asked = self.asked.clone();
                self.convenes(&asked);
            } else if let Some((i, tasted)) = best
                && tasted < mine
            {
                let with = if p.blank {
                    BLANK
                } else if p.blindly {
                    self.draws_one()
                } else {
                    i
                };
                self.convenes(&[with]);
            }
        }
        false
    }

    /// The reading peer and these peers expect the next letters together, all with the same voice.
    fn convenes(&mut self, with: &[usize]) {
        self.adjourns();
        let now = self.now;
        let mut members = vec![now];
        for &i in with {
            if (i < self.peers.len() || i == BLANK) && !members.contains(&i) {
                members.push(i);
            }
        }
        let n = members.len() as f32;
        self.council = if members.len() > 1 {
            members.into_iter().map(|i| (i, 1.0 / n)).collect()
        } else {
            Vec::new()
        };
        self.left = self.p.deliberates;
    }

    /// Peers stop deliberating, and go back to their places.
    fn adjourns(&mut self) {
        let others: Vec<usize> = self.council.iter().skip(1).map(|c| c.0).collect();
        for i in others {
            self.recalls(i);
        }
        self.council.clear();
        self.heard = None;
    }

    /// A peer that read on beside the reading peer goes back to the place it marked.
    fn recalls(&mut self, i: usize) {
        if let Some(peer) = self.peers.get_mut(i)
            && peer.marked
        {
            peer.reader.returns();
            peer.marked = false;
        }
    }

    /// With `always`, the reading peer and its neighbours, as they are now, deliberate; voices start again equal when
    /// they change.
    fn sits(&mut self) {
        if !self.p.always {
            return;
        }
        let now = self.now;
        let members: Vec<usize> = if self.p.blank {
            vec![now, BLANK]
        } else {
            std::iter::once(now)
                .chain(
                    self.peers[now]
                        .neighbours
                        .iter()
                        .copied()
                        .filter(|&i| i != now && i < self.peers.len()),
                )
                .collect()
        };
        let same = self.council.len() == members.len()
            && self.council.iter().zip(&members).all(|(c, &m)| c.0 == m);
        if !same {
            self.convenes(&members[1..]);
            self.left = u64::MAX;
        }
    }

    /// A peer other than the reading one, drawn at random.
    fn draws_one(&mut self) -> usize {
        let others: Vec<usize> = (0..self.peers.len()).filter(|&i| i != self.now).collect();
        let at = (crate::texts::words::drawn(&mut self.blind) * others.len() as f64) as usize;
        others[at.min(others.len() - 1)]
    }

    /// What the peers in council other than the reading one expect of the coming letter.
    fn hears(&mut self) -> Vec<Odds> {
        let others: Vec<usize> = self.council.iter().skip(1).map(|c| c.0).collect();
        others
            .into_iter()
            .map(|i| match i {
                BLANK => [1.0 / LETTERS as f32; LETTERS],
                _ => self.peers[i].reader.expects(),
            })
            .collect()
    }

    /// The odds the council gives: what each said, weighed by its voice.
    fn mixes(&self, own: &Odds, heard: &[Odds]) -> Odds {
        std::array::from_fn(|l| {
            self.council[0].1 * own[l]
                + self.council[1..]
                    .iter()
                    .zip(heard)
                    .map(|(c, o)| c.1 * o[l])
                    .sum::<f32>()
        })
    }

    /// Once the letter is known, each voice follows the odds its peer gave it, and the other peers read it, learning
    /// nothing.
    fn listens(&mut self, own: &Odds, letter: u8) {
        let heard = match self.heard.take() {
            Some(heard) => heard,
            None => self.hears(),
        };
        let l = letter as usize;
        let n = self.council.len();
        self.council[0].1 *= own[l].max(f32::MIN_POSITIVE);
        for (c, o) in self.council[1..].iter_mut().zip(&heard) {
            c.1 *= o[l].max(f32::MIN_POSITIVE);
        }
        let all: f32 = self.council.iter().map(|c| c.1).sum();
        let spread = self.p.voice;
        for c in &mut self.council {
            c.1 = (1.0 - spread) * c.1 / all + spread / n as f32;
        }
        // A blank is no peer: it reads nothing and sends nothing.
        let others: Vec<usize> = self.council[1..]
            .iter()
            .map(|c| c.0)
            .filter(|&i| i != BLANK)
            .collect();
        let speakers = others.len();
        let mut work = 0;
        for i in others {
            let peer = &mut self.peers[i];
            if !peer.marked {
                peer.reader.marks();
                peer.marked = true;
            }
            work += peer.reader.tastes();
            peer.reader.reads(letter);
        }
        self.owes(work);
        // Each other peer is sent the letter, and answers what it expects of the next: two messages each.
        self.messages += 2 * speakers as u64;
        self.together.0 += 1;
        self.together.1 += (speakers * LETTERS) as u64;
        self.left = self.left.saturating_sub(1);
        if self.left == 0 {
            self.adjourns();
        }
    }

    /// The reading peer learns the letters it compared again: aiming at what this peer expected of each, mixed with
    /// the letter, if it `teaches`; at the letters alone, if it `rehearses`. Both go back to where the letters begin
    /// and read them to the end, so that they are where they were after.
    fn learns_again(&mut self, from: usize) {
        let p = self.p;
        let now = self.now;
        let letters = self.latest(p.taste);
        let mut work = 0;
        self.peers[now].reader.rewinds();
        if p.teaches {
            self.peers[from].reader.rewinds();
        }
        for &letter in &letters {
            if p.teaches {
                let teacher = &mut self.peers[from].reader;
                work += teacher.tastes();
                let expected = teacher.expects();
                teacher.reads(letter);
                let aim: Odds = std::array::from_fn(|l| {
                    p.mixes * expected[l] + (1.0 - p.mixes) * f32::from(l == letter as usize)
                });
                let pupil = &mut self.peers[now].reader;
                work += pupil.work();
                pupil.learns_towards(letter, &aim);
            } else if p.softly {
                let pupil = &mut self.peers[now].reader;
                work += pupil.tastes() + pupil.work();
                let expected = pupil.expects();
                let aim: Odds = std::array::from_fn(|l| {
                    p.mixes * expected[l] + (1.0 - p.mixes) * f32::from(l == letter as usize)
                });
                pupil.learns_towards(letter, &aim);
            } else {
                let pupil = &mut self.peers[now].reader;
                work += pupil.work();
                pupil.learns(letter);
            }
        }
        if p.teaches {
            // What it expected of each letter, sent back.
            self.messages += letters.len() as u64;
            self.lessons += (letters.len() * LETTERS) as u64;
        }
        self.taught += 1;
        self.owes(work);
    }

    /// If the letters should go on, where to, and whether that is a hop: with scored neighbours, first to the
    /// reading peer's other neighbours; then to the neighbours of those asked last (from `ring` in `asked`), not
    /// asked yet; then, before a birth, to every peer not asked yet.
    fn relay(
        &mut self,
        mine: f32,
        usual: f32,
        learns: bool,
        best: Option<(usize, f32)>,
        hopped: usize,
        ring: usize,
    ) -> Option<(Vec<usize>, bool)> {
        let p = self.p;
        let (_, tasted) = best?;
        let better = if self.peers[self.now].age > p.trial {
            p.better
        } else {
            p.born
        };
        if p.neighbours == 0 || tasted < mine - better {
            return None;
        }
        if p.scored {
            // The reading peer's other neighbours, before any hop.
            let rest: Vec<usize> = self.peers[self.now]
                .neighbours
                .iter()
                .copied()
                .filter(|n| !self.asked.contains(n))
                .collect();
            if !rest.is_empty() {
                return Some((rest, false));
            }
        }
        let mut next: Vec<usize> = Vec::new();
        if hopped < p.hops {
            for &asked in &self.asked[ring..] {
                for &n in &self.peers[asked].neighbours {
                    if n != self.now
                        && n < self.peers.len()
                        && !self.asked.contains(&n)
                        && !next.contains(&n)
                    {
                        next.push(n);
                    }
                }
            }
        }
        if next.is_empty() && p.floods && !self.flooded && self.would_bear(mine, usual, learns) {
            next = (0..self.peers.len())
                .filter(|&n| n != self.now && !self.asked.contains(&n))
                .collect();
            self.flooded = true;
        }
        assert!(
            next.iter().all(|n| !self.asked.contains(n)),
            "no peer asked twice"
        );
        (!next.is_empty()).then_some((next, true))
    }

    /// Whether a new peer is born now, if no peer did better.
    fn would_bear(&self, mine: f32, usual: f32, learns: bool) -> bool {
        let p = self.p;
        let reading = &self.peers[self.now];
        learns
            && self.peers.len() < p.peers
            && self.trying.is_none()
            && !self.coming
            && reading.age > p.trial
            && reading.known
            && mine > usual + p.born
    }

    /// Gives the text to a peer that is not yet among them, on its way to a machine of its own.
    fn hands(&mut self, peer: Peer) {
        self.arriving = Some(peer);
        self.gives_to(self.peers.len());
    }

    /// Sends the text to a peer, with the letters it has not seen.
    fn gives_to(&mut self, to: usize) {
        let seen = match self.peers.get(to) {
            Some(peer) => peer.seen,
            None => self.arriving.as_ref().expect("a peer on its way").seen,
        };
        let letters = self.after(seen);
        self.pending = Some(Pending::Handing);
        self.send(Message::Text { to, letters });
        self.deliver();
    }

    fn gives(&mut self, to: usize) {
        self.messages += 1;
        if to != self.now {
            self.gave = Some(self.now);
            // Peers deliberate around the reading peer: a new one starts alone.
            self.adjourns();
        }
        self.now = to;
        self.strange = 0;
        let taste = self.p.taste;
        let reading = &mut self.peers[to];
        if reading.known {
            reading.lately = reading.window(taste);
        }
    }
}

impl Reader for Peers {
    fn expects(&mut self) -> Odds {
        let odds = self.peers[self.now].reader.expects();
        self.given = Some(odds);
        self.sits();
        if self.council.len() > 1 {
            let heard = self.hears();
            let mixed = self.mixes(&odds, &heard);
            self.heard = Some(heard);
            return mixed;
        }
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
        let more = |peer: &Option<Peer>| peer.as_ref().map_or(0, |peer| peer.reader.holds() + 2);
        more(&self.trying)
            + more(&self.arriving)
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
            coming: self.coming,
            arriving: self.arriving.as_ref().map(Peer::copy),
            last: self.last.clone(),
            clock: self.clock,
            given: self.given,
            strange: self.strange,
            wait: self.wait,
            since: self.since,
            newborn: self.newborn.copy(),
            messages: self.messages,
            owed: self.owed,
            spent: self.spent,
            wire: self.wire.copy(),
            pending: self.pending,
            moved: self.moved,
            learning: self.learning,
            asked: self.asked.clone(),
            draws: self.draws,
            compared: self.compared,
            tasters: self.tasters,
            flooded: self.flooded,
            replaced: self.replaced,
            unchanged: self.unchanged,
            openings: self.openings,
            gave: self.gave,
            taught: self.taught,
            lessons: self.lessons,
            beaten: self.beaten,
            council: self.council.clone(),
            left: self.left,
            heard: self.heard.clone(),
            together: self.together,
            blind: self.blind,
            dwelt: self.dwelt,
            dwells_next: self.dwells_next,
            relearns_next: self.relearns_next,
            dwelt_surprising: self.dwelt_surprising,
            shuffled: self.shuffled,
        })
    }

    fn work(&self) -> usize {
        // The reading peer, and what the others (and a second step of learning) spent on the last letter.
        self.peers[self.now].reader.work() + self.spent
    }

    fn sorted(&self) -> usize {
        self.peers.len()
    }

    fn first(&self) -> Option<Box<dyn Reader + Send>> {
        Some(self.peers[0].reader.copy())
    }

    fn messages(&self) -> u64 {
        self.messages
    }

    fn speaking(&self) -> usize {
        self.now
    }

    fn traffic(&self) -> [u64; 3] {
        let (notes, bytes, moved) = Peers::traffic(self);
        [notes, bytes, moved]
    }

    /// The words the reading peer attends to.
    fn attended(&self) -> Vec<(Vec<u8>, f32)> {
        self.peers[self.now].reader.attended()
    }

    /// Signs after which the reading peer cuts its words.
    fn cuts_after(&self) -> Vec<u8> {
        self.peers[self.now].reader.cuts_after()
    }

    /// The words the reading peer foresees.
    fn foreseen(&self) -> Vec<(Vec<u8>, f32)> {
        self.peers[self.now].reader.foreseen()
    }

    /// The placed words of the reading peer.
    fn neighbours(&self) -> Vec<(Vec<u8>, Vec<Vec<u8>>)> {
        self.peers[self.now].reader.neighbours()
    }

    /// How the reading peer placed its words.
    fn placing(&self) -> (u32, f64) {
        self.peers[self.now].reader.placing()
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
    fn peers_whose_messages_go_through_tcp_read_as_peers_with_a_queue() {
        use crate::texts::wire::Tcp;
        for (copies, everyone, delay) in [(true, false, 30), (false, false, 300), (false, true, 30)]
        {
            let p = Asking {
                copies,
                everyone,
                delay,
                ..ASKING
            };
            let mut queue = Peers::new(p, counts());
            let mut tcp = Peers::on(p, counts(), Box::new(Tcp::new().unwrap()));
            let text: Vec<u8> = [french(40_000), english(40_000), french(10_000)].concat();
            for (i, &letter) in text.iter().enumerate() {
                assert_eq!(
                    queue.expects().map(f32::to_bits),
                    tcp.expects().map(f32::to_bits),
                    "letter {i}"
                );
                queue.learns(letter);
                tcp.learns(letter);
            }
            assert_eq!(queue.peers(), tcp.peers());
            assert_eq!(queue.messages(), tcp.messages());
            assert_eq!(queue.traffic(), tcp.traffic());
            assert!(queue.traffic().0 > 0);
        }
    }

    #[test]
    fn with_a_delay_the_text_goes_later_and_the_letters_missed_are_sent_with_it() {
        let mut turns = Vec::new();
        for delay in [0, 300] {
            let p = Asking { delay, ..ASKING };
            let mut peers = Peers::new(p, counts());
            read(&mut peers, &french(40_000), true);
            let mut turn = None;
            for (i, &letter) in english(40_000).iter().enumerate() {
                peers.expects();
                peers.learns(letter);
                if turn.is_none() && peers.peers().1 != 0 {
                    turn = Some(i);
                }
            }
            assert_eq!(peers.peers(), (2, 1), "delay {delay}");
            turns.push((
                turn.expect("a new peer reads"),
                peers.messages(),
                peers.traffic(),
            ));
        }
        let ((t0, m0, w0), (t1, m1, w1)) = (turns[0], turns[1]);
        // Alone, the reading peer asks no one: the copy is born at once, and the text reaches it a delay later.
        assert_eq!(t1, t0 + 300);
        // Messages differ, as peers compare less often while one comparison is on its way.
        assert_ne!(m0, m1);
        assert_eq!(w0.2, 0);
        assert!(w1.2 > 0, "a body moved");
    }

    #[test]
    fn with_a_long_delay_no_peer_is_compared_before_its_answers_are_known() {
        // Every peer tasting every letter: the reading peer's window, as known two delays ago, is empty for a while.
        let p = Asking {
            delay: 3_000,
            everyone: true,
            ..ASKING
        };
        let mut peers = Peers::new(p, counts());
        read(&mut peers, &french(40_000), true);
        assert_eq!(peers.peers(), (1, 0), "no peer born on one kind of text");
        // A newborn whose answers are not back yet is not given the text.
        let p = Asking {
            delay: 3_000,
            copies: false,
            ..ASKING
        };
        let mut peers = Peers::new(p, counts());
        read(&mut peers, &french(40_000), true);
        for &letter in english(40_000).iter() {
            peers.expects();
            peers.learns(letter);
            if let Some(trying) = &peers.trying {
                assert!(trying.bits.len() >= p.taste, "a newborn with a window");
            }
            if peers.peers().0 > 1 {
                let born = &peers.peers[1];
                assert!(born.known_by(peers.clock - p.delay) >= p.taste || peers.peers().1 == 0);
            }
        }
    }

    /// Five kinds of text over the same eight letters, each mostly following its own order of them: a peer that
    /// learned one is misled by the others.
    fn kinds() -> Vec<Vec<u8>> {
        let among = letters("abcdefgh");
        (0..5u64)
            .map(|k| {
                let mut state = 99 + k;
                let mut next = || {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    (state >> 33) as usize
                };
                let mut order: Vec<usize> = (0..8).collect();
                for i in (1..8).rev() {
                    order.swap(i, next() % (i + 1));
                }
                let mut at = 0;
                (0..20_000)
                    .map(|_| {
                        at = if next() % 10 == 0 {
                            next() % 8
                        } else {
                            order[at]
                        };
                        among[at]
                    })
                    .collect()
            })
            .collect()
    }

    fn near(hops: usize, floods: bool, drawn: bool) -> Asking {
        Asking {
            neighbours: 2,
            hops,
            floods,
            drawn,
            trial: 2_000,
            confirm: 1_000,
            patience: 100,
            born: 1.0,
            ..ASKING
        }
    }

    #[test]
    fn peers_that_ask_only_neighbours_ask_no_more_than_them_and_know_only_a_few() {
        for drawn in [false, true] {
            let mut peers = Peers::new(near(0, false, drawn), counts());
            for text in kinds().iter().chain(kinds().iter()) {
                read(&mut peers, text, true);
            }
            let (compared, asked) = peers.asking();
            assert!(
                compared > 0 && asked <= 2 * compared,
                "drawn {drawn}: {asked} in {compared}"
            );
            assert!(
                peers.peers().0 >= 3,
                "drawn {drawn}: {} peers",
                peers.peers().0
            );
            for (i, hood) in peers.neighbourhoods().iter().enumerate() {
                assert!(
                    hood.len() <= 2 && !hood.contains(&i),
                    "drawn {drawn}: {i} {hood:?}"
                );
                assert!(hood.iter().all(|&n| n < peers.peers().0));
            }
        }
    }

    #[test]
    fn scored_neighbours_stay_few_sorted_by_help_and_never_the_peer_itself() {
        for (hops, floods) in [(0, false), (2, true)] {
            let p = Asking {
                scored: true,
                ..near(hops, floods, false)
            };
            let mut peers = Peers::new(p, counts());
            for text in kinds().iter().chain(kinds().iter()) {
                read(&mut peers, text, true);
            }
            assert!(peers.peers().0 >= 3);
            let (compared, asked) = peers.asking();
            assert!(peers.unchanged() <= compared);
            if hops == 0 && !floods {
                assert!(
                    compared > 0 && asked <= 2 * compared,
                    "{asked} in {compared}"
                );
            }
            for (i, peer) in peers.peers.iter().enumerate() {
                assert_eq!(peer.neighbours.len(), peer.helps.len());
                let mut seen = peer.neighbours.clone();
                seen.sort_unstable();
                seen.dedup();
                assert_eq!(seen.len(), peer.neighbours.len(), "{:?}", peer.neighbours);
                assert!(
                    peer.neighbours.len() <= 2 && !peer.neighbours.contains(&i),
                    "{i} {:?}",
                    peer.neighbours
                );
                assert!(
                    peer.helps.windows(2).all(|w| w[0] >= w[1]),
                    "{:?}",
                    peer.helps
                );
                assert!(peer.helps.iter().all(|&h| h > 0.0));
            }
        }
    }

    #[test]
    fn a_peer_learns_again_from_the_peer_that_did_better_or_from_the_letters_alone() {
        use crate::texts::reading::{READING, Reads};
        let texts: Vec<Vec<u8>> = kinds().into_iter().map(|t| t[..8_000].to_vec()).collect();
        let mut done = Vec::new();
        for (teaches, rehearses, chooses, shared, softly) in [
            (false, false, false, false, false),
            (true, false, false, false, false),
            (false, true, false, false, false),
            (true, false, true, false, false),
            (true, false, false, true, false),
            (false, true, false, false, true),
        ] {
            let p = Asking {
                teaches,
                rehearses,
                chooses,
                shared,
                softly,
                ..near(0, false, false)
            };
            let mut peers = Peers::new(p, Box::new(Reads::new(READING)));
            for text in texts.iter().chain(texts.iter()) {
                read(&mut peers, text, true);
            }
            let (taught, lessons) = peers.taught();
            let near_misses = peers.openings()[0] as u64;
            if chooses || shared {
                // Some lessons may be refused; never more given than near misses.
                assert!(taught <= near_misses, "{taught} {near_misses}");
            } else if teaches || rehearses {
                assert_eq!(taught, near_misses);
            } else {
                assert_eq!(taught, 0);
            }
            assert_eq!(
                lessons,
                if teaches {
                    taught * 500 * LETTERS as u64
                } else {
                    0
                }
            );
            done.push((taught, near_misses));
        }
        assert!(done[1].0 > 0 && done[2].0 > 0, "{done:?}");
    }

    #[test]
    fn the_peer_that_teaches_is_left_as_it_was_and_the_one_taught_learns() {
        use crate::texts::reading::{READING, Reads};
        let texts: Vec<Vec<u8>> = kinds().into_iter().map(|t| t[..6_000].to_vec()).collect();
        for (teaches, rehearses, softly) in [
            (true, false, false),
            (false, true, false),
            (false, true, true),
        ] {
            let p = Asking {
                teaches,
                rehearses,
                softly,
                ..near(0, false, false)
            };
            let mut peers = Peers::new(p, Box::new(Reads::new(READING)));
            for text in &texts {
                read(&mut peers, text, true);
            }
            assert!(peers.peers().0 >= 2);
            let now = peers.now;
            let from = (0..peers.peers.len())
                .find(|&i| i != now)
                .expect("another peer");
            // The other peer tastes the last letters, as when it is asked.
            let letters = peers.latest(500);
            let room = peers.room();
            peers.peers[from].tastes(0, &letters, 500, room);
            let (teacher, holds) = (
                peers.peers[from].reader.expects(),
                peers.peers[from].reader.holds(),
            );
            let mut pupil = peers.peers[now].reader.copy();
            let owed = peers.owed;
            peers.learns_again(from);
            assert_eq!(peers.peers[from].reader.expects(), teacher);
            assert_eq!(peers.peers[from].reader.holds(), holds);
            assert!(peers.owed > owed);
            // It learned: it expects otherwise than before.
            assert_ne!(peers.peers[now].reader.expects(), pupil.expects());
        }
    }

    #[test]
    fn word_of_mouth_and_asking_all_before_a_birth_ask_more_but_no_peer_twice() {
        let mut asked = Vec::new();
        for (hops, floods) in [(0, false), (2, false), (0, true), (2, true)] {
            // Asserts in `relay` and `weighs`: no peer asked twice, and every peer asked before a birth.
            let mut peers = Peers::new(near(hops, floods, false), counts());
            for text in kinds().iter().chain(kinds().iter()) {
                read(&mut peers, text, true);
            }
            let (compared, all) = peers.asking();
            assert!(
                all <= compared * (peers.peers().0 as u64 - 1),
                "hops {hops}, floods {floods}"
            );
            asked.push(all as f64 / compared as f64);
        }
        assert!(asked[1] >= asked[0] && asked[2] >= asked[0], "{asked:?}");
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

    #[test]
    fn peers_that_deliberate_decide_as_peers_alone_and_only_give_other_odds() {
        use crate::texts::reading::{READING, Reads};
        let texts: Vec<Vec<u8>> = kinds().into_iter().map(|t| t[..8_000].to_vec()).collect();
        let base = near(0, false, false);
        let deliberating = Asking {
            deliberates: 300,
            ..base
        };
        for p in [
            deliberating,
            Asking {
                widely: true,
                ..deliberating
            },
            Asking {
                blindly: true,
                ..deliberating
            },
            Asking {
                voice: 1.0,
                ..deliberating
            },
            Asking {
                blank: true,
                ..deliberating
            },
            Asking {
                always: true,
                ..base
            },
            Asking {
                always: true,
                blank: true,
                ..base
            },
        ] {
            let mut alone = Peers::new(base, Box::new(Reads::new(READING)));
            let mut together = Peers::new(p, Box::new(Reads::new(READING)));
            let (mut with, mut differ) = (0, 0);
            for &letter in texts.iter().chain(texts.iter()).flatten() {
                let own = alone.expects();
                let given = together.expects();
                let sum: f32 = given.iter().sum();
                assert!((sum - 1.0).abs() < 1e-3, "{sum}");
                // The reading peer expects as alone, in a council or not.
                assert_eq!(together.given, Some(own));
                if together.deliberating() {
                    with += 1;
                    if (bits(&given, letter) - bits(&own, letter)).abs() > 1e-6 {
                        differ += 1;
                    }
                } else {
                    assert_eq!(given, own);
                }
                alone.learns(letter);
                together.learns(letter);
                // The same peer reads, the same peers are asked and born, as alone.
                assert_eq!(alone.peers(), together.peers());
                assert_eq!(alone.asking(), together.asking());
                assert_eq!(alone.unchanged(), together.unchanged());
                assert_eq!(alone.openings(), together.openings());
            }
            let (letters, numbers) = together.deliberated();
            assert_eq!(letters, with);
            assert!(with > 0 && differ > 0, "{p:?}: {with} {differ}");
            if p.blank {
                // A blank sends nothing.
                assert_eq!(numbers, 0);
                assert_eq!(together.messages(), alone.messages());
            } else {
                assert!(numbers >= letters * LETTERS as u64 && numbers % LETTERS as u64 == 0);
                // Each other peer is sent each letter and answers: two messages.
                assert_eq!(
                    together.messages(),
                    alone.messages() + 2 * numbers / LETTERS as u64
                );
            }
        }
    }

    #[test]
    fn peers_that_learn_from_their_council_learn_otherwise_only_when_they_should() {
        use crate::texts::reading::{READING, Reads};
        let texts: Vec<Vec<u8>> = kinds().into_iter().map(|t| t[..8_000].to_vec()).collect();
        let always = Asking {
            always: true,
            ..near(0, false, false)
        };
        let run = |p: Asking, with: &Asking| {
            let mut alone = Peers::new(*with, Box::new(Reads::new(READING)));
            let mut learning = Peers::new(p, Box::new(Reads::new(READING)));
            let mut same = true;
            for &letter in texts.iter().flatten() {
                let given = learning.expects();
                let sum: f32 = given.iter().sum();
                assert!((sum - 1.0).abs() < 1e-3, "{sum}");
                same &= given == alone.expects();
                alone.learns(letter);
                learning.learns(letter);
            }
            (same, learning.dwelt())
        };
        // A council that never knew better by so much: as the council alone.
        let never = Asking {
            dwells: 1_000.0,
            ..always
        };
        assert_eq!(run(never, &always), (true, 0));
        assert_eq!(
            run(
                Asking {
                    late: true,
                    ..never
                },
                &always
            ),
            (true, 0)
        );
        // Otherwise they learn some letters twice, and read otherwise.
        for p in [
            Asking {
                dwells: 0.1,
                ..always
            },
            Asking {
                dwells: 0.1,
                late: true,
                ..always
            },
            Asking {
                dwells: 6.0,
                surprised: true,
                ..always
            },
        ] {
            let (same, dwelt) = run(p, &always);
            assert!(!same && dwelt > 0, "{p:?}: {dwelt}");
        }
        for p in [
            Asking {
                heeds: 0.25,
                ..always
            },
            Asking {
                heeds: 0.25,
                echoes: true,
                ..always
            },
        ] {
            assert_eq!(run(p, &always), (false, 0));
        }
    }

    #[test]
    fn a_peer_alone_learns_its_surprising_letters_twice_only_when_it_should() {
        use crate::texts::reading::{READING, Reads};
        let texts: Vec<Vec<u8>> = kinds().into_iter().map(|t| t[..8_000].to_vec()).collect();
        let letters = texts.iter().map(Vec::len).sum::<usize>() as u64;
        let alone = near(0, false, false);
        let run = |p: Asking| {
            let mut plain = Peers::new(alone, Box::new(Reads::new(READING)));
            let mut relearning = Peers::new(p, Box::new(Reads::new(READING)));
            let mut same = true;
            for &letter in texts.iter().flatten() {
                let given = relearning.expects();
                let sum: f32 = given.iter().sum();
                assert!((sum - 1.0).abs() < 1e-3, "{sum}");
                same &= given == plain.expects();
                plain.learns(letter);
                relearning.learns(letter);
            }
            if p.relearns_drawn == 0.0 && !p.relearns_late {
                // Each letter learned twice had surprised it by the threshold.
                assert_eq!(relearning.dwelt_surprising(), relearning.dwelt());
            }
            assert!(relearning.dwelt_surprising() <= relearning.dwelt());
            (same, relearning.dwelt())
        };
        // Never so surprised: as alone, with no council and no message more.
        let never = Asking {
            relearns: 1_000.0,
            ..alone
        };
        assert_eq!(run(never), (true, 0));
        assert_eq!(
            run(Asking {
                relearns_late: true,
                ..never
            }),
            (true, 0)
        );
        // Otherwise, with no council, it learns some letters twice and reads otherwise.
        for p in [
            Asking {
                relearns: 6.0,
                ..alone
            },
            Asking {
                relearns: 6.0,
                relearns_late: true,
                ..alone
            },
            Asking {
                relearns_drawn: 0.05,
                ..alone
            },
        ] {
            let (same, dwelt) = run(p);
            assert!(!same && dwelt > 0 && dwelt < letters, "{p:?}: {dwelt}");
        }
        // Drawn letters come at about the chance asked.
        let (_, dwelt) = run(Asking {
            relearns_drawn: 0.05,
            ..alone
        });
        let share = dwelt as f64 / letters as f64;
        assert!((share - 0.05).abs() < 0.01, "{share}");
        // With a chance of 1, every letter.
        assert_eq!(
            run(Asking {
                relearns_drawn: 1.0,
                ..alone
            }),
            (false, letters)
        );
    }

    #[test]
    fn a_voice_follows_the_odds_its_peer_gave_and_never_falls_to_nothing() {
        use crate::texts::reading::{READING, Reads};
        let p = Asking {
            deliberates: 201,
            voice: 0.01,
            ..ASKING
        };
        let mut peers = Peers::new(p, Box::new(Reads::new(READING)));
        // A peer that read the text before joins the reading peer, which never did.
        let text = french(3_000);
        let mut knows = Peer::new(Box::new(Reads::new(READING)));
        for &letter in &text {
            knows.reader.expects();
            knows.reader.learns(letter);
        }
        let before = knows.reader.expects();
        peers.peers.push(knows);
        peers.convenes(&[1, 0, 1]);
        assert_eq!(peers.council, vec![(0, 0.5), (1, 0.5)]);
        for &letter in &text[..200] {
            let own = peers.peers[0].reader.expects();
            peers.heard = Some(peers.hears());
            peers.listens(&own, letter);
            peers.peers[0].reader.reads(letter);
        }
        let voices: Vec<f32> = peers.council.iter().map(|c| c.1).collect();
        assert!(voices[1] > 0.9 && voices[0] >= 0.005 - 1e-6, "{voices:?}");
        assert!((voices.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        assert_eq!(peers.deliberated(), (200, 200 * LETTERS as u64));
        let own = peers.peers[0].reader.expects();
        peers.listens(&own, text[200]);
        assert!(!peers.deliberating(), "the council ends after its letters");
        // The peer that read on beside the reading one is back where it was.
        assert_eq!(peers.peers[1].reader.expects(), before);
        assert!(!peers.peers[1].marked);
    }
}
