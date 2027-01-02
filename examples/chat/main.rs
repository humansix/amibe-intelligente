//! A mini chat to watch SPIN read and babble. It is not an assistant: SPIN only foresees the next letter. The page
//! shows how surprised it is by each letter you type and which peer reads it; it can also draw letters from its own
//! odds. The same server answers in the chat completion format, so a chat client can talk to it.
//!
//! The page can start SPIN again with the ways of the experiments: asking only neighbours (experiment 39), a council
//! at every letter (42), the reading peer learning twice the letters where the council knew better (43), or the
//! letters that surprised it most (44). Starting again reads the books again, and forgets what it learned here.
//! By default it asks all peers and learns twice the letters that surprised it by 5 bits or more, as experiment 44
//! found helps a peer alone (with the body reader; `--relearns 0` to learn each letter once). By default too, each
//! peer has a stage of words, cut where its surprise usually rises, and peers are born new, as in experiment 45
//! (with the body reader and no council; `--words off` for letters alone). With words, what follows is counted after
//! the three words before, as experiment 46 found makes what it says hold together (`--before 1` for the word before).
//!
//!     python3 examples/reading/texts.py 4791 1874
//!     cargo run --release --example chat -- [--port 8037] [--texts target/texts] [--books 4791,1874]
//!                                            [--letters 150000] [--reader body | counts] [--seed 1]
//!                                            [--peers all | neighbours] [--council] [--dwells 0.2] [--relearns 5]
//!                                            [--words on | off] [--before 1 | 3] [--phrases on | off]
//!                                            [--dialogues on | off] [--attention on | off] [--senses on | off]
//!                                            [--world on | off]
//!
//! Then open http://127.0.0.1:8037. It listens on this machine only. What it learns is lost when it stops.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ludri::texts::attention::{ATTENDING, SEEING};
use ludri::texts::peers::{ASKING, Asking, Peers};
use ludri::texts::reading::{
    ALPHABET, Counts, LETTERS, Odds, READING, Reader, Reads, bits, floored, letters,
};
use ludri::texts::senses::SENSING;
use ludri::texts::words::{Chunking, Phrasing, STACKING, TELLS, USUALLY, Wording, Words};
use ludri::worlds::shapes::{COLOURS, PLACES, Retina, SHAPES, TEMPLATES, World, said};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use serde_json::{Value, json};

const PAGE: &str = include_str!("page.html");
/// Letters whose details are sent back for one text; a longer one is summed up by blocks.
const DETAILED: usize = 2_000;
const BLOCK: usize = 1_000;
/// Bytes of a request body, at most.
const BODY: usize = 4 << 20;
/// Letters it may say at once, at most.
const SAYS: usize = 5_000;
/// Bytes of a request line or of all headers, at most; and how long a client may keep a connection idle.
const HEAD: u64 = 64 << 10;
const IDLE: Duration = Duration::from_secs(30);
/// How long a streamed answer may take, at most: a few milliseconds are enough for a client that reads.
const STREAM: Duration = Duration::from_secs(60);

/// The text in the alphabet SPIN reads, by the rules `examples/reading/texts.py` uses for books. Never fails.
fn clean(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        let pieces: &str = match c {
            '’' | '‘' => "'",
            'æ' => "ae",
            '«' | '»' => " ",
            '!' | '?' | ';' | ':' => ".",
            '-' | '—' | '–' | '_' => " ",
            c if c.is_whitespace() => " ",
            c if ALPHABET.contains(c) => {
                out.push(c);
                continue;
            }
            _ => "",
        };
        out.push_str(pieces);
    }
    // One space at a time, and one full stop where there were several.
    let mut tidy = String::new();
    for c in out.chars() {
        let last = tidy.chars().last();
        if c == ' ' && last == Some(' ') {
            continue;
        }
        if c == '.' {
            let trimmed = tidy.trim_end_matches(' ');
            if trimmed.ends_with('.') {
                tidy.truncate(trimmed.len());
                continue;
            }
        }
        tidy.push(c);
    }
    tidy
}

fn letter(n: u8) -> char {
    ALPHABET.chars().nth(n as usize).expect("a letter")
}

/// The likeliest letters, with their odds.
fn guesses(odds: &Odds, how_many: usize) -> Vec<(char, f32)> {
    let mut all: Vec<(u8, f32)> = (0..LETTERS as u8).map(|n| (n, odds[n as usize])).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.into_iter()
        .take(how_many)
        .map(|(n, p)| (letter(n), p))
        .collect()
}

/// A letter drawn from these odds, warmer or colder: at 0, always the likeliest.
fn draw(odds: &Odds, warmth: f32, rng: &mut StdRng) -> u8 {
    let odds = floored(odds);
    let best = (0..LETTERS)
        .max_by(|&a, &b| odds[a].total_cmp(&odds[b]))
        .expect("letters");
    if warmth <= 0.0 {
        return best as u8;
    }
    // Against the likeliest, so that a cold draw does not round every weight to 0.
    let weights: Vec<f64> = odds
        .iter()
        .map(|&p| (p as f64 / odds[best] as f64).powf(1.0 / warmth as f64))
        .collect();
    let mut left = rng.random::<f64>() * weights.iter().sum::<f64>();
    for (n, w) in weights.iter().enumerate() {
        left -= w;
        if left <= 0.0 {
            return n as u8;
        }
    }
    LETTERS as u8 - 1
}

/// Neighbours each peer asks, when it asks only neighbours: as in experiments 39 to 44.
const NEIGHBOURS: usize = 3;
/// In dialogues, the mark that begins each turn, as the plays are cleaned (examples/reading/plays.py), and the
/// French plays read.
const TURN: &str = "qq ";
const PLAYS: &str = "6318,5130";
/// In dialogues, the parts of Claire-Dialogue-French read too, if they were cleaned.
const CLAIRE: [&str; 2] = ["ESLO_interview", "TheatreClassique"];
/// In dialogues with attention and the small world, the scenes it reads, each with a sentence, and the seed of its
/// world.
const SCENES: usize = 3_000;
const WORLD: u64 = 51;

/// How SPIN is set up: the ways of the experiments, off or on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Setup {
    /// Each peer asks only a few neighbours, not all.
    neighbours: bool,
    /// A council with its neighbours foresees each letter.
    council: bool,
    /// With a council, the reading peer learns twice the letters where it gave this many bits less surprise (0: off).
    dwells: f32,
    /// The reading peer learns twice the letters that surprised it by this many bits or more (0: off).
    relearns: f32,
    /// Each peer has a stage of words, cut where its surprise usually rises, and peers are born new.
    words: bool,
    /// With words, what follows is counted after this many words before: 1, or 3 (experiment 46).
    before: usize,
    /// With words, phrases end after the last signs that tell most of the next word, and the first word of a
    /// phrase is foreseen as first words are (experiment 47).
    phrases: bool,
    /// It reads French plays whose turns begin with a mark, hears each message as a turn, and answers with a turn
    /// that ends when it says the mark (experiment 48).
    dialogues: bool,
    /// In dialogues, it attends to the line before its turn: the words of the line lead to the words that usually
    /// answer them, and may be said again (experiment 49).
    attends: bool,
    /// In dialogues, it places its words by their neighbours: families of words in what follows the word before,
    /// and nearest words in attention's links (experiment 50).
    senses: bool,
    /// In dialogues with attention, it also reads a small world of shapes and colours, each scene followed by a
    /// French sentence naming one of its things, and attends as chosen for it: odds multiplied, no word of the line
    /// said again (experiment 51).
    world: bool,
}

impl Setup {
    /// From a page's or a client's JSON, starting from this one.
    fn from(&self, asked: &Value) -> Setup {
        let number = |k: &str, or: f32| asked[k].as_f64().map_or(or, |v| v as f32);
        Setup {
            neighbours: asked["neighbours"].as_bool().unwrap_or(self.neighbours),
            council: asked["council"].as_bool().unwrap_or(self.council),
            words: asked["words"].as_bool().unwrap_or(self.words),
            before: asked["before"].as_u64().map_or(self.before, |b| b as usize),
            phrases: asked["phrases"].as_bool().unwrap_or(self.phrases),
            dialogues: asked["dialogues"].as_bool().unwrap_or(self.dialogues),
            attends: asked["attends"].as_bool().unwrap_or(self.attends),
            senses: asked["senses"].as_bool().unwrap_or(self.senses),
            world: asked["world"].as_bool().unwrap_or(self.world),
            dwells: number("dwells", self.dwells),
            // One way to learn a letter twice at a time: asking to dwell turns relearning off, unless asked too.
            relearns: number(
                "relearns",
                if number("dwells", self.dwells) > 0.0 {
                    0.0
                } else {
                    self.relearns
                },
            ),
        }
    }

    /// The settings of the peers, or why these cannot be.
    fn asking(&self, reader: &str) -> Result<Asking, String> {
        if !(0.0..=100.0).contains(&self.dwells) || !(0.0..=100.0).contains(&self.relearns) {
            return Err("bits between 0 and 100".into());
        }
        if self.council && !self.neighbours {
            return Err("a council needs neighbours".into());
        }
        if self.dwells > 0.0 && !self.council {
            return Err("learning where the council knew better needs a council".into());
        }
        if self.dwells > 0.0 && self.relearns > 0.0 {
            return Err("one way to learn a letter twice at a time".into());
        }
        if reader != "body"
            && (self.council || self.dwells > 0.0 || self.relearns > 0.0 || self.words)
        {
            return Err("councils, learning twice and words need the body reader".into());
        }
        if self.words && self.council {
            return Err("words and a council, not yet together".into());
        }
        if self.before != 1 && self.before != 3 {
            return Err("the word before, or the three words before".into());
        }
        if self.phrases && !self.words {
            return Err("phrases need words".into());
        }
        let base = match reader {
            "body" => ASKING,
            // Counts peers are born from a newborn: see docs/spin.md.
            _ => Asking {
                copies: false,
                ..ASKING
            },
        };
        Ok(Asking {
            neighbours: if self.neighbours { NEIGHBOURS } else { 0 },
            always: self.council,
            dwells: self.dwells,
            relearns: self.relearns,
            // Peers born new, so that each keeps its own words.
            copies: base.copies && !self.words,
            ..base
        })
    }

    fn json(&self) -> Value {
        // As typed, not as stored in 32 bits.
        let bits = |b: f32| (f64::from(b) * 1_000.0).round() / 1_000.0;
        json!({
            "neighbours": self.neighbours, "council": self.council,
            "dwells": bits(self.dwells), "relearns": bits(self.relearns), "words": self.words,
            "before": self.before, "phrases": self.phrases, "dialogues": self.dialogues, "attends": self.attends,
            "senses": self.senses, "world": self.world,
        })
    }
}

/// What SPIN reads before it listens, to start again from.
struct Start {
    folder: String,
    books: String,
    most: usize,
    kind: String,
    seed: u64,
}

struct Spin {
    peers: Peers,
    setup: Setup,
    learned: u64,
    read: u64,
    /// The last letter read, to put a space between texts.
    last: Option<u8>,
    rng: StdRng,
    reader: &'static str,
    books: Vec<String>,
    /// In dialogues with attention, the words of the last message it attends to, as it would answer it.
    attended: Vec<String>,
    /// In dialogues with senses, words of the last message with their nearest words.
    near: Vec<String>,
    /// With the small world, the world it draws scenes from and its eyes.
    world: Option<(World, Retina)>,
}

impl Spin {
    fn state(&self) -> Value {
        let (peers, now) = self.peers.peers();
        let (lately, usual, known, strange, wait) = self.peers.mood();
        json!({
            "reader": self.reader, "books": self.books, "peers": peers, "reading": now,
            "lately": lately, "usual": usual, "knows_usual": known, "surprised_in_a_row": strange,
            "patience": wait, "learned": self.learned, "read": self.read,
            "messages": self.peers.messages(), "holds": self.peers.holds(),
            "knows_nothing": (LETTERS as f32).log2(), "setup": self.setup.json(), "twice": self.peers.dwelt(),
            "words": self.words(),
        })
    }

    /// The words of the reading peer, the most met first, and the signs after which it cuts, if peers have words.
    fn words(&self) -> Value {
        if !self.setup.words {
            return Value::Null;
        }
        let reader = self.peers.reader();
        let words = reader.words();
        let spelled = |w: &[u8]| -> String { w.iter().map(|&l| letter(l)).collect() };
        json!({
            "known": words.len(),
            "most": words.iter().take(12).map(|(w, _)| spelled(w)).collect::<Vec<_>>(),
            "after": reader.cuts_after().iter().map(|&l| letter(l).to_string()).collect::<Vec<_>>(),
            "attended": self.attended,
            "near": self.near,
            "phrases": if self.setup.phrases {
                reader.ends_phrases().iter().map(|w| w.iter().map(|&l| letter(l)).collect::<String>()).collect::<Vec<_>>()
            } else {
                Vec::new()
            },
        })
    }

    /// Reads a text letter by letter, learning it or not. Each letter: how surprised it was, which peer read it,
    /// what it expected.
    fn read(&mut self, text: &str, learn: bool) -> Value {
        let mut text = clean(text).trim().to_string();
        if text.is_empty() {
            return json!({ "letters": [], "blocks": [], "changes": [], "state": self.state() });
        }
        if self.last.is_some_and(|l| letter(l) != ' ') {
            text.insert(0, ' ');
        }
        let text = letters(&text);
        let mut detailed = Vec::new();
        let mut blocks = Vec::new();
        let mut block = (0.0f32, 0usize);
        let mut changes = Vec::new();
        let first = text.len().saturating_sub(DETAILED);
        let mut total = 0.0f32;
        for (i, &l) in text.iter().enumerate() {
            let (before, reading) = self.peers.peers();
            let odds = self.peers.expects();
            let b = bits(&odds, l);
            if i >= first {
                // With a council, what the reading peer expected itself, before the others.
                let own = self
                    .peers
                    .own()
                    .filter(|_| self.peers.deliberating())
                    .map(|own| bits(&own, l));
                detailed.push(json!({
                    "c": letter(l).to_string(), "bits": b, "peer": reading, "own": own,
                    "guesses": guesses(&floored(&odds), 3),
                }));
            }
            if learn {
                self.peers.learns(l);
                self.learned += 1;
            } else {
                self.peers.reads(l);
                self.read += 1;
            }
            let (after, now) = self.peers.peers();
            if after != before || now != reading {
                changes.push(json!({ "at": i, "from": reading, "to": now, "peers": after, "born": after > before }));
            }
            total += b;
            block.0 += b;
            block.1 += 1;
            if block.1 == BLOCK {
                blocks.push(json!({ "bits": block.0 / BLOCK as f32, "peer": now }));
                block = (0.0, 0);
            }
            self.last = Some(l);
        }
        json!({
            "letters": detailed, "skipped": first, "count": text.len(), "mean": total / text.len() as f32,
            "blocks": blocks, "changes": changes, "state": self.state(),
        })
    }

    /// A copy to speak from, with its own draws: from this seed, or from the next of its own. Speaking then needs
    /// no lock, and a client that reads slowly holds up no one.
    fn voice(&mut self, seed: Option<u64>) -> Voice {
        let seed = seed.unwrap_or_else(|| self.rng.random());
        let mut copy = self.peers.copy();
        if self.setup.dialogues {
            // Its turn begins, after a space, as turns do in the plays.
            for l in letters(&format!(" {TURN}")) {
                copy.expects();
                copy.reads(l);
            }
        }
        Voice {
            copy,
            rng: StdRng::seed_from_u64(seed),
            turn: self.setup.dialogues,
            ended: false,
        }
    }

    /// Up to 4 words of a message that it placed, each with its 5 nearest words.
    fn nearest(&self, said: &str) -> Vec<String> {
        let spelled = |w: &[u8]| -> String { w.iter().map(|&l| letter(l)).collect() };
        let placed = self.peers.neighbours();
        let mut near: Vec<String> = Vec::new();
        for w in said.split_whitespace() {
            let w = w.trim_matches(|c: char| !c.is_alphanumeric());
            let key = format!("{w} ");
            if near.len() == 4 || w.is_empty() || near.iter().any(|e| e.starts_with(&key)) {
                continue;
            }
            if let Some((_, n)) = placed.iter().find(|(x, _)| spelled(x) == key) {
                let n: Vec<String> = n
                    .iter()
                    .take(5)
                    .map(|v| spelled(v).trim().to_string())
                    .collect();
                if !n.is_empty() {
                    near.push(format!("{w} → {}", n.join(", ")));
                }
            }
        }
        near
    }

    /// A scene of the small world drawn, heard as a turn without learning from it, and answered: the cells, the
    /// marks heard, for each thing the colour, shape and quarter SPIN finds most likely by a choice among four, and
    /// what it says.
    fn scene(&mut self, warmth: f32, seed: Option<u64>) -> Result<Value, String> {
        let Some((world, retina)) = &mut self.world else {
            return Err("the small world needs dialogues with attention and the world on".into());
        };
        let count = 1 + world.below(3);
        let scene = world.scene(count);
        let marks = retina.sees(&scene);
        self.hear(&marks, false);
        let mut state = self.peers.copy();
        for l in letters(&format!(" {TURN}")) {
            state.expects();
            state.reads(l);
        }
        let cost = |sentence: &str| -> f32 {
            let mut copy = state.copy();
            letters(sentence)
                .iter()
                .map(|&l| {
                    let b = bits(&copy.expects(), l);
                    copy.reads(l);
                    b
                })
                .sum()
        };
        // The one of four it finds cheapest, none when several tie (the scene changed nothing).
        let best = |f: &dyn Fn(usize) -> String| -> Option<usize> {
            let costs: Vec<f32> = (0..4).map(|k| cost(&f(k))).collect();
            let least = costs.iter().copied().fold(f32::INFINITY, f32::min);
            let all: Vec<usize> = (0..4).filter(|&k| costs[k] == least).collect();
            (all.len() == 1).then(|| all[0])
        };
        let things: Vec<Value> = scene
            .things
            .iter()
            .map(|t| {
                let colour = best(&|c| said(t.shape, c, t.place, 0));
                let shape = best(&|s| said(s, t.colour, t.place, 0));
                let place = best(&|p| said(t.shape, t.colour, p, 0));
                let feminine = SHAPES[t.shape].1;
                let hue = |c: usize| if feminine { COLOURS[c].1 } else { COLOURS[c].0 };
                json!({
                    "said": t.said(0), "shape": SHAPES[t.shape].0, "colour": hue(t.colour), "place": PLACES[t.place],
                    "named": {
                        "shape": shape.map(|s| SHAPES[s].0), "colour": colour.map(hue), "place": place.map(|p| PLACES[p]),
                    },
                })
            })
            .collect();
        let grid: Vec<Vec<i64>> = scene
            .grid()
            .iter()
            .map(|row| row.iter().map(|c| c.map_or(-1, |c| c as i64)).collect())
            .collect();
        let mut voice = self.voice(seed);
        let answer = speak(&mut voice, 120, warmth, |_, _, _| true);
        Ok(
            json!({ "grid": grid, "marks": marks, "things": things, "said": answer, "state": self.state() }),
        )
    }

    /// A message heard: in dialogues, a turn, after the mark.
    fn hear(&mut self, text: &str, learn: bool) -> Value {
        if self.setup.dialogues {
            // "qq" written for "quelques" is not heard as a mark.
            let text: Vec<String> = clean(text)
                .split(' ')
                .map(|w| {
                    if w == TURN.trim() {
                        "quelques".to_string()
                    } else {
                        w.to_string()
                    }
                })
                .collect();
            let text = text.join(" ");
            if text.trim().is_empty() {
                return self.read("", learn);
            }
            let mut heard = self.read(&format!(" {TURN}{}", text.trim()), learn);
            if self.setup.attends && self.setup.words {
                // The message enters the notebook when the mark of the answer is read: on a copy, as when it answers.
                let mut copy = self.peers.copy();
                for l in letters(&format!(" {TURN}")) {
                    copy.expects();
                    copy.reads(l);
                }
                self.attended = copy
                    .attended()
                    .iter()
                    .take(8)
                    .map(|(w, _)| w.iter().map(|&l| letter(l)).collect())
                    .collect();
            }
            if self.setup.senses && self.setup.words {
                self.near = self.nearest(&text);
            }
            if self.setup.words && (self.setup.attends || self.setup.senses) {
                heard["state"] = self.state();
            }
            heard
        } else {
            self.read(text, learn)
        }
    }
}

struct Voice {
    copy: Box<dyn Reader + Send>,
    rng: StdRng,
    /// It speaks a turn: it stops when it says the mark, which is not said.
    turn: bool,
    /// Its last turn ended by saying the mark.
    ended: bool,
}

/// Letters drawn from its own odds, on a copy that reads them without learning, then is dropped: speaking teaches
/// it nothing and leaves it as it was. It stops early when `each` says no one listens any more.
fn speak(
    voice: &mut Voice,
    count: usize,
    warmth: f32,
    mut each: impl FnMut(char, f32, usize) -> bool,
) -> String {
    let mut said = String::new();
    voice.ended = false;
    // The mark without its space: "qq".
    let mark: Vec<char> = TURN.trim().chars().collect();
    // In a turn, the last letters wait until it is known whether they are the mark, with the space before it.
    let mut waiting: std::collections::VecDeque<(char, f32, usize)> =
        std::collections::VecDeque::new();
    for _ in 0..count.min(SAYS) {
        let odds = voice.copy.expects();
        let l = draw(&odds, warmth, &mut voice.rng);
        let reading = voice.copy.speaking();
        voice.copy.reads(l);
        if !voice.turn {
            if !each(letter(l), bits(&odds, l), reading) {
                return said;
            }
            said.push(letter(l));
            continue;
        }
        // A turn begins with a letter: signs and spaces before it are not said.
        if said.is_empty() && waiting.is_empty() && matches!(letter(l), ' ' | '.' | ',') {
            continue;
        }
        waiting.push_back((letter(l), bits(&odds, l), reading));
        let tail: Vec<char> = waiting.iter().map(|w| w.0).collect();
        // The mark, as a word of its own followed by a space: its turn ends.
        if tail.len() > mark.len() && tail.ends_with(&[mark.as_slice(), &[' ']].concat()) {
            let at = tail.len() - mark.len() - 1;
            let alone = if at == 0 {
                said.chars().last().is_none_or(|c| c == ' ')
            } else {
                tail[at - 1] == ' '
            };
            if alone {
                waiting.truncate(at);
                // Nor the space before it.
                while waiting.back().is_some_and(|w| w.0 == ' ') {
                    waiting.pop_back();
                }
                voice.ended = true;
                break;
            }
        }
        while waiting.len() > mark.len() + 2 {
            let (c, b, r) = waiting.pop_front().expect("a letter");
            if !each(c, b, r) {
                return said;
            }
            said.push(c);
        }
    }
    if !voice.ended {
        // Cut before the end: what may begin the mark is not said.
        let tail: Vec<char> = waiting.iter().map(|w| w.0).collect();
        let start = (0..tail.len()).find(|&k| {
            let rest = &tail[k..];
            let word = rest
                .iter()
                .position(|&c| c == ' ')
                .map_or(rest, |n| &rest[..n]);
            (k == 0 || tail[k - 1] == ' ')
                && !word.is_empty()
                && mark.starts_with(word)
                && word.len() == rest.len()
        });
        if let Some(k) = start {
            waiting.truncate(k);
        }
    }
    for (c, b, r) in waiting {
        if !each(c, b, r) {
            break;
        }
        said.push(c);
    }
    said
}

/// A lock that a panicking thread does not leave closed for good.
fn lock(spin: &Mutex<Spin>) -> MutexGuard<'_, Spin> {
    spin.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
}

/// A request from this machine only. Web pages from elsewhere cannot write to SPIN: a POST must say its body is
/// JSON, which a browser does not send to another site without asking first, and the host must be this one, which
/// a name pointed at this machine by another site does not pass.
fn request(stream: &TcpStream) -> Result<Request, String> {
    let mut reader = BufReader::new(stream).take(HEAD);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    if !line.ends_with('\n') {
        return Err("request line too long or cut".into());
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().ok_or("no method")?.to_string();
    let path = parts.next().ok_or("no path")?.to_string();
    let mut length = 0usize;
    let (mut json, mut local) = (false, false);
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 || !line.ends_with('\n') {
            return Err("headers too long or cut".into());
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let (name, value) = (name.trim().to_ascii_lowercase(), value.trim());
        match name.as_str() {
            "content-length" => length = value.parse().map_err(|_| "bad length")?,
            "transfer-encoding" => return Err("send a Content-Length, not chunks".into()),
            "content-type" => json = value.to_ascii_lowercase().starts_with("application/json"),
            "host" => {
                let host = value.rsplit_once(':').map_or(value, |(host, _)| host);
                local = ["127.0.0.1", "localhost"].contains(&host.to_ascii_lowercase().as_str());
            }
            _ => {}
        }
    }
    if !local {
        return Err("only requests to 127.0.0.1 or localhost".into());
    }
    if method == "POST" && !json {
        return Err("a POST must have Content-Type: application/json".into());
    }
    if length > BODY {
        return Err("body too long".into());
    }
    let mut body = vec![0; length];
    reader
        .into_inner()
        .read_exact(&mut body)
        .map_err(|e| e.to_string())?;
    Ok(Request { method, path, body })
}

fn answer(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn send(stream: &mut TcpStream, value: &Value) {
    answer(
        stream,
        "200 OK",
        "application/json",
        value.to_string().as_bytes(),
    );
}

fn refuse(stream: &mut TcpStream, status: &str, message: &str) {
    let value = json!({ "error": { "message": message, "type": "invalid_request_error" } });
    answer(
        stream,
        status,
        "application/json",
        value.to_string().as_bytes(),
    );
}

/// The text of the last message of the user. Chat clients send the whole conversation each time: SPIN learns only
/// what is new, never the system's words or its own.
fn last_words(messages: &Value) -> Option<String> {
    let last = messages
        .as_array()?
        .iter()
        .rev()
        .find(|m| m["role"] == "user")?;
    match &last["content"] {
        Value::String(text) => Some(text.clone()),
        Value::Array(parts) => Some(
            parts
                .iter()
                .filter(|p| p["type"] == "text")
                .filter_map(|p| p["text"].as_str())
                .collect::<Vec<_>>()
                .join(" "),
        ),
        _ => None,
    }
}

/// Writes these bytes before the deadline, or says it could not. A write that times out may still have sent a few
/// bytes, so the deadline is checked between writes, not left to the timeout alone.
fn written(stream: &mut TcpStream, mut bytes: &[u8], deadline: Instant) -> bool {
    while !bytes.is_empty() {
        if Instant::now() > deadline {
            return false;
        }
        match stream.write(bytes) {
            Ok(0) => return false,
            Ok(n) => bytes = &bytes[n..],
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
    true
}

fn completion(spin: &Mutex<Spin>, stream: &mut TcpStream, asked: &Value) {
    let Some(words) = last_words(&asked["messages"]) else {
        return refuse(
            stream,
            "400 Bad Request",
            "messages must hold a user message",
        );
    };
    let count = asked["max_completion_tokens"]
        .as_u64()
        .or(asked["max_tokens"].as_u64())
        .unwrap_or(200) as usize;
    let warmth = asked["temperature"].as_f64().unwrap_or(1.0) as f32;
    let streamed = asked["stream"].as_bool().unwrap_or(false);
    let usage = asked["stream_options"]["include_usage"]
        .as_bool()
        .unwrap_or(false);
    let (heard, id, mut voice) = {
        let mut spin = lock(spin);
        let heard = spin.hear(&words, true);
        let id = format!("spin-{}", spin.learned);
        (heard, id, spin.voice(asked["seed"].as_u64()))
    };
    let created = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let model = "spin";
    let heard_letters = heard["count"].as_u64().unwrap_or(0);
    let what =
        json!({ "mean_bits": heard["mean"], "changes": heard["changes"], "state": heard["state"] });
    let finish = if count == 0 { "stop" } else { "length" };
    if !streamed {
        let said = speak(&mut voice, count, warmth, |_, _, _| true);
        let n = said.chars().count();
        // A turn that ended by saying the mark stopped, as a model stops; otherwise it was cut at its length.
        let finish = if voice.ended { "stop" } else { finish };
        return send(
            stream,
            &json!({
                "id": id, "object": "chat.completion", "created": created, "model": model,
                "choices": [{ "index": 0, "message": { "role": "assistant", "content": said }, "finish_reason": finish }],
                "usage": { "prompt_tokens": heard_letters, "completion_tokens": n, "total_tokens": heard_letters + n as u64 },
                "spin": what,
            }),
        );
    }
    let _ = stream.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
    );
    let chunk = |delta: Value, finish: Value, more: Option<&Value>| {
        let mut c = json!({
            "id": id, "object": "chat.completion.chunk", "created": created, "model": model,
            "choices": [{ "index": 0, "delta": delta, "finish_reason": finish }],
        });
        if let Some(more) = more {
            c["spin"] = more.clone();
        }
        format!("data: {c}\n\n")
    };
    let _ = stream.write_all(
        chunk(
            json!({ "role": "assistant", "content": "" }),
            Value::Null,
            Some(&what),
        )
        .as_bytes(),
    );
    let deadline = Instant::now() + STREAM;
    let mut gone = false;
    let said = speak(&mut voice, count, warmth, |c, b, peer| {
        let more = json!({ "bits": b, "peer": peer });
        let chunk = chunk(
            json!({ "content": c.to_string() }),
            Value::Null,
            Some(&more),
        );
        // A client that stops reading is dropped: stop speaking to it.
        gone = !written(stream, chunk.as_bytes(), deadline);
        !gone
    });
    if gone {
        return;
    }
    let finish = if voice.ended { "stop" } else { finish };
    let _ = stream.write_all(chunk(json!({}), json!(finish), None).as_bytes());
    if usage {
        let n = said.chars().count() as u64;
        let last = json!({
            "id": id, "object": "chat.completion.chunk", "created": created, "model": model, "choices": [],
            "usage": { "prompt_tokens": heard_letters, "completion_tokens": n, "total_tokens": heard_letters + n },
        });
        let _ = stream.write_all(format!("data: {last}\n\n").as_bytes());
    }
    let _ = stream.write_all(b"data: [DONE]\n\n");
}

fn serve(spin: &Mutex<Spin>, from: &Start, mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(IDLE));
    let _ = stream.set_write_timeout(Some(IDLE));
    let r = match request(&stream) {
        Ok(r) => r,
        Err(e) => return refuse(&mut stream, "400 Bad Request", &e),
    };
    let asked: Value = if r.body.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice(&r.body) {
            Ok(v) => v,
            Err(e) => return refuse(&mut stream, "400 Bad Request", &format!("bad JSON: {e}")),
        }
    };
    match (r.method.as_str(), r.path.split('?').next().unwrap_or("")) {
        ("GET", "/") => answer(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            PAGE.as_bytes(),
        ),
        ("GET", "/state") => send(&mut stream, &lock(spin).state()),
        // Starts again with other ways, reading the books again: what it learned here is forgotten.
        ("POST", "/setup") => {
            let mut spin = lock(spin);
            let setup = spin.setup.from(&asked);
            match setup.asking(&from.kind).and_then(|_| start(from, setup)) {
                Ok(again) => {
                    *spin = again;
                    send(&mut stream, &spin.state())
                }
                Err(e) => refuse(&mut stream, "400 Bad Request", &e),
            }
        }
        ("POST", "/read") => {
            let text = asked["text"].as_str().unwrap_or("");
            let learn = asked["learn"].as_bool().unwrap_or(true);
            let value = lock(spin).hear(text, learn);
            send(&mut stream, &value)
        }
        ("POST", "/speak") => {
            let count = asked["letters"].as_u64().unwrap_or(200) as usize;
            let warmth = asked["warmth"].as_f64().unwrap_or(1.0) as f32;
            let (mut voice, state) = {
                let mut spin = lock(spin);
                (spin.voice(asked["seed"].as_u64()), spin.state())
            };
            let mut said = Vec::new();
            let text = speak(&mut voice, count, warmth, |c, b, peer| {
                said.push(json!({ "c": c.to_string(), "bits": b, "peer": peer }));
                true
            });
            send(
                &mut stream,
                &json!({ "text": text, "letters": said, "state": state }),
            )
        }
        ("POST", "/scene") => {
            let warmth = asked["warmth"].as_f64().unwrap_or(0.7) as f32;
            let value = lock(spin).scene(warmth, asked["seed"].as_u64());
            match value {
                Ok(v) => send(&mut stream, &v),
                Err(e) => refuse(&mut stream, "400 Bad Request", &e),
            }
        }
        ("GET", "/v1/models") => send(
            &mut stream,
            &json!({ "object": "list", "data": [{ "id": "spin", "object": "model", "created": 0, "owned_by": "ludri" }] }),
        ),
        ("POST", "/v1/chat/completions") => completion(spin, &mut stream, &asked),
        _ => refuse(&mut stream, "404 Not Found", "unknown path"),
    }
}

/// SPIN set up so, having read its books.
fn start(from: &Start, setup: Setup) -> Result<Spin, String> {
    let p = setup.asking(&from.kind)?;
    let (reader, name): (Box<dyn Reader + Send>, &'static str) = match from.kind.as_str() {
        "body" if setup.words => {
            let stage = Words::new(
                Wording {
                    further: setup.before - 1,
                    ..STACKING
                },
                Reads::new(READING),
                Chunking::Usual(USUALLY),
            );
            let stage = if setup.phrases {
                stage.phrased(Phrasing::Signs(TELLS)).starting()
            } else {
                stage
            };
            let stage = if setup.dialogues && setup.attends {
                let p = if setup.world { SEEING } else { ATTENDING };
                stage.attending(p, &letters(TURN))
            } else {
                stage
            };
            let stage = if setup.dialogues && setup.senses {
                stage.sensing(SENSING)
            } else {
                stage
            };
            (Box::new(stage), "body")
        }
        "body" => (Box::new(Reads::new(READING)), "body"),
        "counts" => (Box::new(Counts::new(5, 0.8, None, None)), "counts"),
        _ => return Err("body or counts".into()),
    };
    let mut spin = Spin {
        peers: Peers::new(p, reader),
        setup,
        learned: 0,
        read: 0,
        last: None,
        rng: StdRng::seed_from_u64(from.seed),
        reader: name,
        books: Vec::new(),
        attended: Vec::new(),
        near: Vec::new(),
        world: None,
    };
    let (folder, books, how) = if setup.dialogues {
        ("target/plays/clean", PLAYS, "plays.py")
    } else {
        (from.folder.as_str(), from.books.as_str(), "texts.py")
    };
    let mut books: Vec<String> = books
        .split(',')
        .filter(|b| !b.is_empty())
        .map(String::from)
        .collect();
    if setup.dialogues {
        // Conversations of Claire, if they were cleaned (examples/reading/claire.py): interviews and theatre.
        for part in CLAIRE {
            if std::path::Path::new(&format!("target/data/claire/clean/{part}.txt")).exists() {
                books.push(format!("claire/{part}"));
            }
        }
    }
    for book in &books {
        let text = if let Some(part) = book.strip_prefix("claire/") {
            let path = format!("target/data/claire/clean/{part}.txt");
            let all = std::fs::read_to_string(&path)
                .map_err(|_| format!("{path}: run python3 examples/reading/claire.py"))?;
            // Whole conversations, up to the letters it reads of a book; a first one longer than that is cut at a turn.
            let mut text = String::new();
            let mut count = 0;
            for line in all.lines() {
                let n = line.chars().count();
                if count + n > from.most {
                    if count == 0 {
                        let head: String = line.chars().take(from.most).collect();
                        let cut = head.rfind(&format!(" {TURN}")).unwrap_or(head.len());
                        text.push_str(&head[..cut]);
                    }
                    break;
                }
                text.push_str(line);
                text.push(' ');
                count += n + 1;
            }
            text
        } else {
            let path = format!("{folder}/{book}.txt");
            std::fs::read_to_string(&path)
                .map_err(|_| format!("{path}: run python3 examples/reading/{how} {book}"))?
        };
        let text: String = text.chars().take(from.most).collect();
        let began = Instant::now();
        let done = spin.read(&text, true);
        println!(
            "read book {book}: {} letters in {:.1} s, {:.2} bits per letter, {} peers ({:?})",
            done["count"],
            began.elapsed().as_secs_f32(),
            done["mean"].as_f64().unwrap_or(0.0),
            done["state"]["peers"],
            setup
        );
        spin.books.push(book.clone());
    }
    if setup.dialogues && setup.attends && setup.words && setup.world {
        // The small world: each scene as the retina hands it over, a sentence naming one of its things, a silence.
        let mut world = World::new(WORLD);
        let retina = Retina::drawn(WORLD ^ 0x5151);
        let mut text = String::new();
        for _ in 0..SCENES {
            let count = 1 + world.below(3);
            let scene = world.scene(count);
            let named = world.below(count);
            let template = world.below(TEMPLATES);
            text += &format!(
                "{TURN}{} {TURN}{} {TURN}",
                retina.sees(&scene),
                scene.things[named].said(template)
            );
        }
        // The last silence ends where the next message begins with its mark, so that it stays empty.
        text.pop();
        let began = Instant::now();
        let done = spin.read(&text, true);
        println!(
            "read a small world: {SCENES} scenes, {} letters in {:.1} s, {:.2} bits per letter, {} peers",
            done["count"],
            began.elapsed().as_secs_f32(),
            done["mean"].as_f64().unwrap_or(0.0),
            done["state"]["peers"]
        );
        spin.books.push("a small world".into());
        spin.world = Some((world, retina));
    }
    Ok(spin)
}

fn main() {
    let mut port = 8037u16;
    let mut from = Start {
        folder: "target/texts".to_string(),
        books: "4791,1874".to_string(),
        most: 150_000,
        kind: "body".to_string(),
        seed: 1,
    };
    let mut setup = Setup {
        neighbours: false,
        council: false,
        dwells: 0.0,
        relearns: 0.0,
        words: false,
        before: 3,
        phrases: false,
        dialogues: false,
        attends: true,
        senses: true,
        world: true,
    };
    let mut relearns = None;
    let mut words = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().expect("a value after each option");
        match arg.as_str() {
            "--port" => port = value().parse().expect("a port"),
            "--texts" => from.folder = value(),
            "--books" => from.books = value(),
            "--letters" => from.most = value().parse().expect("a number"),
            "--reader" => from.kind = value(),
            "--seed" => from.seed = value().parse().expect("a number"),
            "--peers" => {
                setup.neighbours = match value().as_str() {
                    "all" => false,
                    "neighbours" => true,
                    _ => panic!("all or neighbours"),
                }
            }
            "--council" => setup.council = true,
            "--dwells" => setup.dwells = value().parse().expect("bits"),
            "--before" => setup.before = value().parse().expect("1 or 3"),
            "--attention" => {
                setup.attends = match value().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => panic!("on or off"),
                }
            }
            "--senses" => {
                setup.senses = match value().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => panic!("on or off"),
                }
            }
            "--world" => {
                setup.world = match value().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => panic!("on or off"),
                }
            }
            "--dialogues" => {
                setup.dialogues = match value().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => panic!("on or off"),
                }
            }
            "--phrases" => {
                setup.phrases = match value().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => panic!("on or off"),
                }
            }
            "--words" => {
                words = Some(match value().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => panic!("on or off"),
                })
            }
            "--relearns" => relearns = Some(value().parse().expect("bits")),
            _ => panic!("unknown option {arg}"),
        }
    }
    setup.relearns = relearning(&from.kind, setup.dwells, relearns);
    // Words by default with the body reader, when there is no council.
    setup.words = words.unwrap_or(from.kind == "body" && !setup.council);
    let spin = start(&from, setup).unwrap_or_else(|e| panic!("{e}"));
    let began = Instant::now();
    drop(spin.peers.copy());
    println!(
        "a copy to speak from takes {} ms",
        began.elapsed().as_millis()
    );
    let spin = Arc::new(Mutex::new(spin));
    let from = Arc::new(from);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("a free port");
    println!("open http://127.0.0.1:{port}  (chat completions at http://127.0.0.1:{port}/v1)");
    for stream in listener.incoming().flatten() {
        let spin = Arc::clone(&spin);
        let from = Arc::clone(&from);
        std::thread::spawn(move || serve(&spin, &from, stream));
    }
}

/// Bits of surprise from which the reading peer learns a letter twice by default, as in experiment 44.
const RELEARNS: f32 = 5.0;

/// The bits of surprise from which the reading peer learns a letter twice: those asked, or by default 5 with the body
/// reader when it does not dwell (learning twice needs the body reader, and cannot go with dwelling).
fn relearning(kind: &str, dwells: f32, asked: Option<f32>) -> f32 {
    asked.unwrap_or(if kind == "body" && dwells == 0.0 {
        RELEARNS
    } else {
        0.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_learns_twice_its_surprising_letters_by_default_only_where_it_can() {
        assert_eq!(relearning("body", 0.0, None), 5.0);
        assert_eq!(relearning("counts", 0.0, None), 0.0);
        assert_eq!(relearning("body", 0.2, None), 0.0);
        assert_eq!(relearning("body", 0.0, Some(0.0)), 0.0);
        assert_eq!(relearning("counts", 0.0, Some(6.0)), 6.0);
        // A client asking only to dwell is not refused for relearning as well.
        let now = Setup {
            neighbours: true,
            council: true,
            dwells: 0.0,
            relearns: 5.0,
            words: false,
            before: 1,
            phrases: false,
            dialogues: false,
            attends: true,
            senses: true,
            world: true,
        };
        let asked = now.from(&json!({"dwells": 0.2}));
        assert_eq!((asked.dwells, asked.relearns), (0.2, 0.0));
        assert!(asked.asking("body").is_ok());
        assert_eq!(now.from(&json!({"council": false})).relearns, 5.0);
    }

    #[test]
    fn every_setup_the_page_allows_makes_peers_and_others_are_refused() {
        let off = Setup {
            neighbours: false,
            council: false,
            dwells: 0.0,
            relearns: 0.0,
            words: false,
            before: 1,
            phrases: false,
            dialogues: false,
            attends: true,
            senses: true,
            world: true,
        };
        let mut allowed = 0;
        for (neighbours, council, dwells, relearns, words) in (0..32).map(|n| {
            (
                n & 1 > 0,
                n & 2 > 0,
                if n & 4 > 0 { 0.2 } else { 0.0 },
                if n & 8 > 0 { 6.4 } else { 0.0 },
                n & 16 > 0,
            )
        }) {
            let setup = Setup {
                neighbours,
                council,
                dwells,
                relearns,
                words,
                before: if words { 3 } else { 1 },
                phrases: false,
                dialogues: false,
                attends: true,
                senses: true,
                world: true,
            };
            let fits = (!council || neighbours)
                && (dwells == 0.0 || council)
                && (dwells == 0.0 || relearns == 0.0)
                && !(words && council);
            match setup.asking("body") {
                Ok(p) => {
                    assert!(fits, "{setup:?}");
                    // Peers with words are born new, so that each keeps its own.
                    assert_eq!(p.copies, !words);
                    // The peers accept it.
                    let reader: Box<dyn Reader + Send> = if words {
                        // As the chat builds it, counting after the three words before.
                        let mut peers = Peers::new(
                            p,
                            Box::new(Words::new(
                                Wording {
                                    further: setup.before - 1,
                                    ..STACKING
                                },
                                Reads::new(READING),
                                Chunking::Usual(USUALLY),
                            )),
                        );
                        for &l in &letters(&"le chat dort sur le mur. ".repeat(20)) {
                            peers.expects();
                            peers.learns(l);
                        }
                        Box::new(Words::new(
                            STACKING,
                            Reads::new(READING),
                            Chunking::Usual(USUALLY),
                        ))
                    } else {
                        Box::new(Reads::new(READING))
                    };
                    drop(Peers::new(p, reader));
                    allowed += 1;
                }
                Err(_) => assert!(!fits, "{setup:?}"),
            }
        }
        assert_eq!(allowed, 11);
        assert!(Setup { words: true, ..off }.asking("counts").is_err());
        // The word before, or the three words before; a page can ask for either.
        assert!(Setup { before: 2, ..off }.asking("body").is_err());
        assert_eq!(off.from(&json!({ "before": 3 })).before, 3);
        assert_eq!(off.from(&json!({})).before, off.before);
        // Phrases need words.
        assert!(
            Setup {
                phrases: true,
                dialogues: false,
                attends: true,
                senses: true,
                world: true,
                ..off
            }
            .asking("body")
            .is_err()
        );
        assert!(
            Setup {
                phrases: true,
                dialogues: false,
                attends: true,
                senses: true,
                world: true,
                words: true,
                before: 3,
                ..off
            }
            .asking("body")
            .is_ok()
        );
        assert!(off.from(&json!({ "phrases": true })).phrases);
        assert!(
            Setup {
                relearns: 6.4,
                words: false,
                before: 1,
                phrases: false,
                dialogues: false,
                attends: true,
                senses: true,
                world: true,
                ..off
            }
            .asking("counts")
            .is_err()
        );
        assert!(off.asking("counts").is_ok());
        assert!(
            Setup {
                relearns: -1.0,
                words: false,
                before: 1,
                phrases: false,
                dialogues: false,
                attends: true,
                senses: true,
                world: true,
                ..off
            }
            .asking("body")
            .is_err()
        );
        // A page that says nothing keeps the setup as it was.
        let on = Setup {
            neighbours: true,
            council: true,
            dwells: 0.2,
            relearns: 0.0,
            words: false,
            before: 1,
            phrases: false,
            dialogues: false,
            attends: true,
            senses: true,
            world: true,
        };
        assert_eq!(on.from(&json!({})), on);
        assert_eq!(
            on.from(&json!({ "council": false, "dwells": 0.0 })).council,
            false
        );
    }

    #[test]
    fn cleaning_never_fails_and_keeps_only_the_alphabet() {
        let wild = "Bonjour, LE Monde!! Ça va ? 42 €  — très « bien »…\n\tœuvre Æsop 😀 漢字 l’été";
        let cleaned = clean(wild);
        assert!(cleaned.chars().all(|c| ALPHABET.contains(c)), "{cleaned}");
        assert_eq!(letters(&cleaned).len(), cleaned.chars().count());
        assert_eq!(
            cleaned,
            "bonjour, le monde. ça va . très bien œuvre aesop l'été"
        );
        assert_eq!(clean(""), "");
        assert_eq!(clean("😀\u{0}\u{200b}"), "");
    }

    fn parsed(raw: &[u8]) -> Result<Request, String> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client.write_all(raw).unwrap();
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let (server, _) = listener.accept().unwrap();
        request(&server)
    }

    #[test]
    fn requests_from_elsewhere_or_too_long_are_refused() {
        let good = parsed(
            b"POST /read HTTP/1.1\r\nHost: 127.0.0.1:8037\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
        )
        .unwrap();
        assert_eq!(
            (good.method.as_str(), good.path.as_str(), &good.body[..]),
            ("POST", "/read", &b"{}"[..])
        );
        assert!(parsed(b"GET / HTTP/1.1\r\nHost: LocalHost\r\n\r\n").is_ok());
        // A page elsewhere posting plain text, or a name of another site pointed at this machine.
        assert!(parsed(b"POST /read HTTP/1.1\r\nHost: 127.0.0.1:8037\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\n{}").is_err());
        assert!(parsed(b"GET /state HTTP/1.1\r\nHost: evil.example:8037\r\n\r\n").is_err());
        assert!(parsed(b"GET /state HTTP/1.1\r\n\r\n").is_err());
        // A line that never ends is cut, not kept.
        let mut long = b"GET /".to_vec();
        long.extend(std::iter::repeat_n(b'a', 200_000));
        assert!(parsed(&long).is_err());
        assert!(parsed(b"POST /read HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n").is_err());
    }

    #[test]
    fn the_last_user_message_only() {
        let messages = json!([
            { "role": "system", "content": "be kind" },
            { "role": "user", "content": "first" },
            { "role": "assistant", "content": "babble" },
            { "role": "user", "content": [{ "type": "text", "text": "second" }, { "type": "image_url" }] },
        ]);
        assert_eq!(last_words(&messages).as_deref(), Some("second"));
        assert_eq!(
            last_words(&json!([{ "role": "system", "content": "x" }])),
            None
        );
    }

    fn spin() -> Spin {
        Spin {
            peers: Peers::new(ASKING, Box::new(Counts::new(3, 0.8, None, None))),
            setup: Setup {
                neighbours: false,
                council: false,
                dwells: 0.0,
                relearns: 0.0,
                words: false,
                before: 1,
                phrases: false,
                dialogues: false,
                attends: true,
                senses: true,
                world: true,
            },
            learned: 0,
            read: 0,
            last: None,
            rng: StdRng::seed_from_u64(1),
            reader: "counts",
            books: Vec::new(),
            attended: Vec::new(),
            near: Vec::new(),
            world: None,
        }
    }

    #[test]
    fn peers_with_words_learn_to_cut_after_the_space() {
        let mut a = spin();
        a.setup.words = true;
        a.peers = Peers::new(
            Asking {
                copies: false,
                ..ASKING
            },
            Box::new(Words::new(
                STACKING,
                Counts::new(3, 0.8, None, None),
                Chunking::Usual(USUALLY),
            )),
        );
        // Words drawn at random: what follows a space is hard to foresee, what follows a letter less.
        let vocabulary = [
            "le", "chat", "dort", "sur", "mur", "chien", "court", "dans", "pré", "petit",
        ];
        let mut rng = StdRng::seed_from_u64(3);
        let text: Vec<&str> = (0..3_000)
            .map(|_| vocabulary[rng.random_range(0..vocabulary.len())])
            .collect();
        a.read(&text.join(" "), true);
        let words = &a.state()["words"];
        assert_eq!(words["after"], json!([" "]), "{words}");
        assert!(words["known"].as_u64().unwrap_or(0) >= 10, "{words}");
        assert!(
            words["most"]
                .as_array()
                .is_some_and(|m| m.contains(&json!("le "))),
            "{words}"
        );
        // Letters alone show no words.
        assert!(spin().state()["words"].is_null());
        // With phrases, the state shows the last signs after which they end, once learned.
        let mut b = spin();
        b.setup.words = true;
        b.setup.phrases = true;
        b.peers = Peers::new(
            Asking {
                copies: false,
                ..ASKING
            },
            Box::new(
                Words::new(
                    STACKING,
                    Counts::new(3, 0.8, None, None),
                    Chunking::Usual(USUALLY),
                )
                .phrased(Phrasing::Signs(TELLS))
                .starting(),
            ),
        );
        let text: Vec<String> = (0..600)
            .map(|_| {
                let first = if rng.random::<bool>() { "il" } else { "elle" };
                let rest: Vec<&str> = (0..4)
                    .map(|_| vocabulary[rng.random_range(0..vocabulary.len())])
                    .collect();
                format!("{first} {}.", rest.join(" "))
            })
            .collect();
        b.read(&text.join(" "), true);
        let phrases = &b.state()["words"]["phrases"];
        assert!(
            phrases.as_array().is_some_and(|p| p.contains(&json!("."))),
            "{phrases}"
        );
    }

    #[test]
    fn with_attention_the_state_shows_the_words_of_the_message_it_answers() {
        let mut a = spin();
        a.setup.words = true;
        a.setup.dialogues = true;
        a.setup.attends = true;
        a.peers = Peers::new(
            Asking {
                copies: false,
                ..ASKING
            },
            Box::new(
                Words::new(
                    STACKING,
                    Counts::new(3, 0.8, None, None),
                    Chunking::After(vec![letters(" ")[0]]),
                )
                .attending(ATTENDING, &letters(TURN)),
            ),
        );
        let turns = [
            "bonjour monsieur.",
            "bonjour madame.",
            "comment allez vous.",
            "très bien merci.",
        ];
        let text: Vec<String> = (0..200)
            .map(|i| format!("{TURN}{}", turns[i % turns.len()]))
            .collect();
        a.read(&text.join(" "), true);
        let heard = a.hear("Où est mon argent ?", true);
        // The state given back with what it heard shows it already, as the page shows it.
        let attended = heard["state"]["words"]["attended"].clone();
        assert_eq!(attended, a.state()["words"]["attended"]);
        let words: Vec<&str> = attended
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| w.as_str())
            .collect();
        assert!(words.iter().any(|w| w.starts_with("argent")), "{attended}");
        assert!(words.iter().any(|w| w.starts_with("où")), "{attended}");
    }

    #[test]
    fn with_the_small_world_a_scene_is_heard_named_and_answered() {
        let mut a = spin();
        assert!(a.scene(0.7, Some(1)).is_err(), "no world yet");
        a.setup.words = true;
        a.setup.dialogues = true;
        a.peers = Peers::new(
            Asking {
                copies: false,
                ..ASKING
            },
            Box::new(
                Words::new(
                    STACKING,
                    Counts::new(3, 0.8, None, None),
                    Chunking::After(vec![letters(" ")[0]]),
                )
                .attending(SEEING, &letters(TURN)),
            ),
        );
        let mut world = World::new(WORLD);
        let retina = Retina::drawn(WORLD ^ 0x5151);
        let mut text = String::new();
        for _ in 0..600 {
            let scene = world.scene(1);
            text += &format!(
                "{TURN}{} {TURN}{} {TURN}",
                retina.sees(&scene),
                scene.things[0].said(0)
            );
        }
        a.read(&text, true);
        a.world = Some((world, retina));
        let (learned, read) = (a.learned, a.read);
        let scene = a.scene(0.7, Some(3)).expect("a scene");
        let grid = scene["grid"].as_array().expect("cells");
        assert_eq!(grid.len(), 6);
        let things = scene["things"].as_array().expect("things");
        assert!(!things.is_empty() && things.len() <= 3, "{scene}");
        for t in things {
            assert!(SHAPES.iter().any(|s| t["named"]["shape"] == s.0), "{t}");
            assert!(PLACES.iter().any(|p| t["named"]["place"] == *p), "{t}");
        }
        assert!(scene["said"].is_string() && scene["marks"].is_string());
        // The scene was heard without learning from it.
        assert_eq!(a.learned, learned);
        assert!(a.read > read);
    }

    #[test]
    fn with_senses_the_state_shows_the_nearest_words_of_the_message() {
        use ludri::texts::senses::Sensing;
        let mut a = spin();
        a.setup.words = true;
        a.setup.dialogues = true;
        a.setup.senses = true;
        a.peers = Peers::new(
            Asking {
                copies: false,
                ..ASKING
            },
            Box::new(
                Words::new(
                    STACKING,
                    Counts::new(3, 0.8, None, None),
                    Chunking::After(vec![letters(" ")[0]]),
                )
                .sensing(Sensing {
                    every: 2_000,
                    met: 3,
                    ..SENSING
                }),
            ),
        );
        let days = ["lundi", "mardi", "mercredi", "jeudi", "vendredi"];
        let things = ["pain", "vin", "lait", "sel", "riz"];
        let text: Vec<String> = (0..900)
            .map(|i| {
                format!(
                    "{TURN}je viens {} et je prends du {} .",
                    days[i % 5],
                    things[(i / 5 + i) % 5]
                )
            })
            .collect();
        a.read(&text.join(" "), true);
        let heard = a.hear("je viens mardi", true);
        let near = heard["state"]["words"]["near"].clone();
        assert_eq!(near, a.state()["words"]["near"]);
        let mardi = near
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| w.as_str())
            .find(|w| w.starts_with("mardi →"))
            .unwrap_or_else(|| panic!("{near}"))
            .to_string();
        let first: Vec<&str> = mardi["mardi → ".len()..].split(", ").take(3).collect();
        assert!(first.iter().all(|w| days.contains(w)), "{mardi}");
    }

    #[test]
    fn in_dialogues_it_answers_with_a_turn_and_never_says_the_mark() {
        let mut a = spin();
        a.setup.dialogues = true;
        // Turns, each begun by the mark.
        let turns = [
            "bonjour.",
            "oui, bonjour.",
            "comment vas tu.",
            "bien, merci.",
            "et toi.",
            "très bien.",
        ];
        let text: Vec<String> = (0..300)
            .map(|i| format!("{TURN}{}", turns[i % turns.len()]))
            .collect();
        a.read(&text.join(" "), true);
        let mut ended = 0;
        for seed in 0..20 {
            let said = speak(&mut a.voice(Some(seed)), 200, 1.0, |_, _, _| true);
            assert!(!said.contains("qq"), "{said}");
            ended += usize::from(said.chars().count() < 200);
        }
        // Most answers end as turns do, before 200 letters.
        assert!(ended >= 15, "{ended}");
        // A message is heard as a turn; "qq" for "quelques" is not a mark.
        let heard = a.hear("Bonjour !", true);
        assert!(heard["count"].as_u64().unwrap_or(0) >= 10);
        let heard = a.hear("J'ai qq questions.", true);
        assert_eq!(
            heard["count"].as_u64(),
            Some(" qq j'ai quelques questions.".chars().count() as u64)
        );
        // A turn that ends by the mark says so, and keeps no space at its end.
        let mut voice = a.voice(Some(3));
        let said = speak(&mut voice, 200, 1.0, |_, _, _| true);
        if voice.ended {
            assert!(!said.ends_with(' '), "{said:?}");
        }
        // Cut at its length, it never ends with the start of the mark.
        for seed in 0..50 {
            let said = speak(&mut a.voice(Some(seed)), 12, 1.0, |_, _, _| true);
            assert!(
                !said.ends_with(" q") && !said.ends_with(" qq") && said != "q" && said != "qq",
                "{said:?}"
            );
        }
    }

    #[test]
    fn speaking_teaches_nothing_and_drawing_is_seeded() {
        let mut a = spin();
        a.read(&"le chat dort sur le mur. ".repeat(40), true);
        let before = a.peers.expects();
        let said = speak(&mut a.voice(None), 300, 1.0, |_, _, _| true);
        let mut heard = 0;
        let cut = speak(&mut a.voice(None), 300, 1.0, |_, _, _| {
            heard += 1;
            heard < 10
        });
        // The letter no one heard is not counted as said.
        assert_eq!((cut.chars().count(), heard), (9, 10));
        assert_eq!(said.chars().count(), 300);
        assert_eq!(
            a.peers.expects().map(f32::to_bits),
            before.map(f32::to_bits)
        );
        let mut b = spin();
        b.read(&"le chat dort sur le mur. ".repeat(40), true);
        assert_eq!(speak(&mut b.voice(None), 300, 1.0, |_, _, _| true), said);
        assert_eq!(
            speak(&mut a.voice(Some(7)), 50, 1.0, |_, _, _| true),
            speak(&mut b.voice(Some(7)), 50, 1.0, |_, _, _| true)
        );
        // Very cold, it still draws the likeliest letters, not the first of the alphabet.
        let odds = b.peers.expects();
        let best = guesses(&floored(&odds), 1)[0].0;
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(letter(draw(&odds, 0.0005, &mut rng)), best);
        // Cold, it says what it expects most: pieces of the text it learned.
        let cold: Vec<char> = speak(&mut b.voice(None), 25, 0.0, |_, _, _| true)
            .chars()
            .collect();
        let learned = "le chat dort sur le mur. ".repeat(3);
        for piece in cold.windows(4) {
            let piece: String = piece.iter().collect();
            assert!(learned.contains(&piece), "{piece}");
        }
    }

    #[test]
    fn reading_scores_each_letter_before_learning_it() {
        let mut a = spin();
        let first = a.read("abab", true);
        assert_eq!(first["count"], 4);
        // Before learning anything, every letter is as likely as any other.
        let b = first["letters"][0]["bits"].as_f64().unwrap();
        assert!((b - (LETTERS as f64).log2()).abs() < 0.01, "{b}");
        assert_eq!(a.learned, 4);
        // A second text starts after a space.
        let second = a.read("ab", false);
        assert_eq!(second["count"], 3);
        assert_eq!(second["letters"][0]["c"], " ");
        assert_eq!(a.read, 3);
    }
}
