//! A mini chat to watch SPIN read and babble. It is not an assistant: SPIN only foresees the next letter. The page
//! shows how surprised it is by each letter you type and which peer reads it; it can also draw letters from its own
//! odds. The same server answers in the chat completion format, so a chat client can talk to it.
//!
//!     python3 examples/reading/texts.py 4791 1874
//!     cargo run --release --example chat -- [--port 8037] [--texts target/texts] [--books 4791,1874]
//!                                            [--letters 150000] [--reader body | counts] [--seed 1]
//!
//! Then open http://127.0.0.1:8037. It listens on this machine only. What it learns is lost when it stops.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use amibe_intelligente::texts::peers::{ASKING, Asking, Peers};
use amibe_intelligente::texts::reading::{
    ALPHABET, Counts, LETTERS, Odds, READING, Reader, Reads, bits, floored, letters,
};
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
    if warmth <= 0.0 {
        return (0..LETTERS)
            .max_by(|&a, &b| odds[a].total_cmp(&odds[b]))
            .expect("letters") as u8;
    }
    let weights: Vec<f64> = odds
        .iter()
        .map(|&p| (p as f64).powf(1.0 / warmth as f64))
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

struct Spin {
    peers: Peers,
    learned: u64,
    read: u64,
    /// The last letter read, to put a space between texts.
    last: Option<u8>,
    rng: StdRng,
    reader: &'static str,
    books: Vec<String>,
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
            "knows_nothing": (LETTERS as f32).log2(),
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
                detailed.push(json!({
                    "c": letter(l).to_string(), "bits": b, "peer": reading,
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

    /// Letters drawn from its own odds, on a copy that reads them without learning, then is dropped: speaking
    /// teaches it nothing and leaves it as it was.
    fn speak(
        &mut self,
        count: usize,
        warmth: f32,
        mut each: impl FnMut(char, f32, usize),
    ) -> String {
        let mut copy = self.peers.copy();
        let mut said = String::new();
        for _ in 0..count.min(SAYS) {
            let odds = copy.expects();
            let l = draw(&odds, warmth, &mut self.rng);
            let reading = copy.speaking();
            copy.reads(l);
            each(letter(l), bits(&odds, l), reading);
            said.push(letter(l));
        }
        said
    }
}

struct Request {
    method: String,
    path: String,
    body: Vec<u8>,
}

fn request(stream: &mut TcpStream) -> Result<Request, String> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let mut parts = line.split_whitespace();
    let method = parts.next().ok_or("no method")?.to_string();
    let path = parts.next().ok_or("no path")?.to_string();
    let mut length = 0usize;
    let mut head = 0usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        head += n;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if head > 64 << 10 {
            return Err("headers too long".into());
        }
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().map_err(|_| "bad length")?;
        }
    }
    if length > BODY {
        return Err("body too long".into());
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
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
    let mut spin = spin.lock().unwrap();
    if let Some(seed) = asked["seed"].as_u64() {
        spin.rng = StdRng::seed_from_u64(seed);
    }
    let heard = spin.read(&words, true);
    let id = format!("spin-{}", spin.learned);
    let created = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let model = "spin";
    let heard_letters = heard["count"].as_u64().unwrap_or(0);
    let what =
        json!({ "mean_bits": heard["mean"], "changes": heard["changes"], "state": heard["state"] });
    let finish = if count == 0 { "stop" } else { "length" };
    if !streamed {
        let said = spin.speak(count, warmth, |_, _, _| {});
        let n = said.chars().count();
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
    let mut out = stream.try_clone().expect("a stream");
    spin.speak(count, warmth, |c, b, peer| {
        let more = json!({ "bits": b, "peer": peer });
        let _ = out.write_all(
            chunk(
                json!({ "content": c.to_string() }),
                Value::Null,
                Some(&more),
            )
            .as_bytes(),
        );
    });
    let _ = stream.write_all(chunk(json!({}), json!(finish), None).as_bytes());
    let _ = stream.write_all(b"data: [DONE]\n\n");
}

fn serve(spin: &Mutex<Spin>, mut stream: TcpStream) {
    let r = match request(&mut stream) {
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
        ("GET", "/state") => send(&mut stream, &spin.lock().unwrap().state()),
        ("POST", "/read") => {
            let text = asked["text"].as_str().unwrap_or("");
            let learn = asked["learn"].as_bool().unwrap_or(true);
            let value = spin.lock().unwrap().read(text, learn);
            send(&mut stream, &value)
        }
        ("POST", "/speak") => {
            let count = asked["letters"].as_u64().unwrap_or(200) as usize;
            let warmth = asked["warmth"].as_f64().unwrap_or(1.0) as f32;
            let mut spin = spin.lock().unwrap();
            if let Some(seed) = asked["seed"].as_u64() {
                spin.rng = StdRng::seed_from_u64(seed);
            }
            let mut said = Vec::new();
            let text = spin.speak(count, warmth, |c, b, peer| {
                said.push(json!({ "c": c.to_string(), "bits": b, "peer": peer }))
            });
            send(
                &mut stream,
                &json!({ "text": text, "letters": said, "state": spin.state() }),
            )
        }
        ("GET", "/v1/models") => send(
            &mut stream,
            &json!({ "object": "list", "data": [{ "id": "spin", "object": "model", "created": 0, "owned_by": "amibe-intelligente" }] }),
        ),
        ("POST", "/v1/chat/completions") => completion(spin, &mut stream, &asked),
        _ => refuse(&mut stream, "404 Not Found", "unknown path"),
    }
}

fn main() {
    let mut port = 8037u16;
    let mut folder = "target/texts".to_string();
    let mut books = "4791,1874".to_string();
    let mut most = 150_000usize;
    let mut kind = "body".to_string();
    let mut seed = 1u64;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().expect("a value after each option");
        match arg.as_str() {
            "--port" => port = value().parse().expect("a port"),
            "--texts" => folder = value(),
            "--books" => books = value(),
            "--letters" => most = value().parse().expect("a number"),
            "--reader" => kind = value(),
            "--seed" => seed = value().parse().expect("a number"),
            _ => panic!("unknown option {arg}"),
        }
    }
    let (reader, p, name): (Box<dyn Reader + Send>, Asking, &'static str) = match kind.as_str() {
        "body" => (Box::new(Reads::new(READING)), ASKING, "body"),
        // Counts peers are born from a newborn: see docs/spin.md.
        "counts" => (
            Box::new(Counts::new(5, 0.8, None, None)),
            Asking {
                copies: false,
                ..ASKING
            },
            "counts",
        ),
        _ => panic!("body or counts"),
    };
    let mut spin = Spin {
        peers: Peers::new(p, reader),
        learned: 0,
        read: 0,
        last: None,
        rng: StdRng::seed_from_u64(seed),
        reader: name,
        books: Vec::new(),
    };
    for book in books.split(',').filter(|b| !b.is_empty()) {
        let path = format!("{folder}/{book}.txt");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{path}: run python3 examples/reading/texts.py {book}"));
        let text: String = text.chars().take(most).collect();
        let start = Instant::now();
        let done = spin.read(&text, true);
        println!(
            "read book {book}: {} letters in {:.1} s, {:.2} bits per letter, {} peers",
            done["count"],
            start.elapsed().as_secs_f32(),
            done["mean"].as_f64().unwrap_or(0.0),
            done["state"]["peers"]
        );
        spin.books.push(book.to_string());
    }
    let start = Instant::now();
    drop(spin.peers.copy());
    println!(
        "a copy to speak from takes {} ms",
        start.elapsed().as_millis()
    );
    let spin = Arc::new(Mutex::new(spin));
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("a free port");
    println!("open http://127.0.0.1:{port}  (chat completions at http://127.0.0.1:{port}/v1)");
    for stream in listener.incoming().flatten() {
        let spin = Arc::clone(&spin);
        std::thread::spawn(move || serve(&spin, stream));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            learned: 0,
            read: 0,
            last: None,
            rng: StdRng::seed_from_u64(1),
            reader: "counts",
            books: Vec::new(),
        }
    }

    #[test]
    fn speaking_teaches_nothing_and_drawing_is_seeded() {
        let mut a = spin();
        a.read(&"le chat dort sur le mur. ".repeat(40), true);
        let before = a.peers.expects();
        let said = a.speak(300, 1.0, |_, _, _| {});
        assert_eq!(said.chars().count(), 300);
        assert_eq!(
            a.peers.expects().map(f32::to_bits),
            before.map(f32::to_bits)
        );
        let mut b = spin();
        b.read(&"le chat dort sur le mur. ".repeat(40), true);
        assert_eq!(b.speak(300, 1.0, |_, _, _| {}), said);
        // Cold, it says what it expects most: pieces of the text it learned.
        let cold: Vec<char> = b.speak(25, 0.0, |_, _, _| {}).chars().collect();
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
