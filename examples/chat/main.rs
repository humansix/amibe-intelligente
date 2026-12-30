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
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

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

    /// A copy to speak from, with its own draws: from this seed, or from the next of its own. Speaking then needs
    /// no lock, and a client that reads slowly holds up no one.
    fn voice(&mut self, seed: Option<u64>) -> Voice {
        let seed = seed.unwrap_or_else(|| self.rng.random());
        Voice {
            copy: self.peers.copy(),
            rng: StdRng::seed_from_u64(seed),
        }
    }
}

struct Voice {
    copy: Box<dyn Reader + Send>,
    rng: StdRng,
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
    for _ in 0..count.min(SAYS) {
        let odds = voice.copy.expects();
        let l = draw(&odds, warmth, &mut voice.rng);
        let reading = voice.copy.speaking();
        voice.copy.reads(l);
        if !each(letter(l), bits(&odds, l), reading) {
            break;
        }
        said.push(letter(l));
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
        let heard = spin.read(&words, true);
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

fn serve(spin: &Mutex<Spin>, mut stream: TcpStream) {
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
        ("POST", "/read") => {
            let text = asked["text"].as_str().unwrap_or("");
            let learn = asked["learn"].as_bool().unwrap_or(true);
            let value = lock(spin).read(text, learn);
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
