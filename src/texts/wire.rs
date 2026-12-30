//! How the messages of peers travel. Each arrives a given number of letters after it was sent: while it travels, the
//! reading peer goes on reading. Delays are counted in letters, not in time, so that a run gives the same numbers on
//! any machine and under any load.
//!
//! Two wires: a queue in memory, and the same queue whose messages also go through a TCP connection on this machine,
//! as the notes of `base::link`, and are read back from it when they are due. The second shows that every message
//! fits on a wire and counts its bytes; it is not a network between machines.

use std::collections::VecDeque;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};

use crate::base::link::{note_bytes, read_note};

/// The newborn learning beside the reading peer, as a peer to send to.
pub const TRYING: usize = usize::MAX;

/// The most bits a letter can cost: the floor of `reading::smoothed` is 0.001 / 43.
const MOST_BITS: f32 = 16.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// The last letters, sent by the reading peer for a peer to taste.
    Taste { to: usize, letters: Vec<u8> },
    /// How surprised that peer was on them, in bits per letter.
    Tasted { from: usize, bits: f32 },
    /// One letter: for a peer to taste, when every peer tastes every letter; or for the newborn to learn from, or
    /// only read.
    Letter { to: usize, letter: u8, learns: bool },
    /// The last letters, for a newborn to taste as it is born.
    Born { letters: Vec<u8> },
    /// The text, given to a peer, with the letters it has not seen.
    Text { to: usize, letters: Vec<u8> },
}

impl Message {
    fn numbers(&self, due: u64) -> (u8, Vec<u64>) {
        let peer = |to: usize| if to == TRYING { u64::MAX } else { to as u64 };
        let with = |head: Vec<u64>, letters: &[u8]| -> Vec<u64> {
            head.into_iter()
                .chain(letters.iter().map(|&l| u64::from(l)))
                .collect()
        };
        match self {
            Message::Taste { to, letters } => (1, with(vec![due, peer(*to)], letters)),
            Message::Tasted { from, bits } => {
                (2, vec![due, peer(*from), u64::from(bits.to_bits())])
            }
            Message::Letter { to, letter, learns } => (
                3,
                vec![due, peer(*to), u64::from(*letter), u64::from(*learns)],
            ),
            Message::Born { letters } => (4, with(vec![due], letters)),
            Message::Text { to, letters } => (5, with(vec![due, peer(*to)], letters)),
        }
    }

    /// The bytes of the note that carries it, with when it is due.
    pub fn bytes(&self, due: u64) -> Vec<u8> {
        let (tag, numbers) = self.numbers(due);
        note_bytes(tag, &numbers)
    }

    /// The message a note carries, and when it is due; or why it is refused.
    pub fn read(tag: u8, numbers: &[u64]) -> Result<(u64, Message), String> {
        let peer = |n: u64| -> Result<usize, String> {
            match n {
                u64::MAX => Ok(TRYING),
                n if n < 1_000 => Ok(n as usize),
                n => Err(format!("peer {n}")),
            }
        };
        let letter = |n: u64| -> Result<u8, String> {
            u8::try_from(n)
                .ok()
                .filter(|&l| usize::from(l) < crate::texts::reading::LETTERS)
                .ok_or(format!("letter {n}"))
        };
        let letters = |numbers: &[u64]| -> Result<Vec<u8>, String> {
            numbers.iter().map(|&n| letter(n)).collect()
        };
        let short = || format!("note {tag} too short");
        let due = *numbers.first().ok_or_else(short)?;
        let message = match (tag, numbers.len()) {
            (1, 2..) => Message::Taste {
                to: peer(numbers[1])?,
                letters: letters(&numbers[2..])?,
            },
            (2, 3) => {
                let bits = u32::try_from(numbers[2])
                    .map(f32::from_bits)
                    .map_err(|_| "bits".to_string())?;
                // An undefined number is in no range.
                if !(0.0..=MOST_BITS).contains(&bits) {
                    return Err(format!("{bits} bits"));
                }
                Message::Tasted {
                    from: peer(numbers[1])?,
                    bits,
                }
            }
            (3, 4) => Message::Letter {
                to: peer(numbers[1])?,
                letter: letter(numbers[2])?,
                learns: match numbers[3] {
                    0 => false,
                    1 => true,
                    n => return Err(format!("learns {n}")),
                },
            },
            (4, 1..) => Message::Born {
                letters: letters(&numbers[1..])?,
            },
            (5, 2..) => Message::Text {
                to: peer(numbers[1])?,
                letters: letters(&numbers[2..])?,
            },
            _ => return Err(short()),
        };
        Ok((due, message))
    }
}

pub trait Wire {
    /// Sends a message, due at this letter.
    fn send(&mut self, due: u64, message: Message);
    /// The messages due by this letter, in the order they were sent.
    fn due(&mut self, now: u64) -> Vec<Message>;
    /// A copy in memory, with the same messages on their way.
    fn copy(&self) -> Box<dyn Wire + Send>;
    /// Notes sent, and their bytes.
    fn sent(&self) -> (u64, u64);
}

/// Messages in memory.
#[derive(Clone, Default)]
pub struct Queue {
    waiting: VecDeque<(u64, Message)>,
    notes: u64,
    bytes: u64,
}

impl Queue {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Wire for Queue {
    fn send(&mut self, due: u64, message: Message) {
        self.notes += 1;
        self.bytes += message.bytes(due).len() as u64;
        debug_assert!(self.waiting.back().is_none_or(|(d, _)| *d <= due));
        self.waiting.push_back((due, message));
    }

    fn due(&mut self, now: u64) -> Vec<Message> {
        let mut due = Vec::new();
        while self.waiting.front().is_some_and(|(d, _)| *d <= now) {
            due.push(self.waiting.pop_front().expect("a message").1);
        }
        due
    }

    fn copy(&self) -> Box<dyn Wire + Send> {
        Box::new(self.clone())
    }

    fn sent(&self) -> (u64, u64) {
        (self.notes, self.bytes)
    }
}

/// The queue, whose messages also go through a TCP connection on this machine: each is read back from it when it is
/// due, checked to be the one sent, and the one read is given.
pub struct Tcp {
    queue: Queue,
    out: TcpStream,
    back: Receiver<Result<(u64, Message), String>>,
}

impl Tcp {
    pub fn new() -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let out = TcpStream::connect(listener.local_addr()?)?;
        out.set_nodelay(true)?;
        let (inbound, _) = listener.accept()?;
        let (to, back) = channel();
        // Read as it comes, so that the sender never waits for room on the connection.
        std::thread::spawn(move || {
            let mut from = BufReader::new(inbound);
            while let Ok((tag, numbers)) = read_note(&mut from) {
                if to.send(Message::read(tag, &numbers)).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            queue: Queue::new(),
            out,
            back,
        })
    }
}

impl Wire for Tcp {
    fn send(&mut self, due: u64, message: Message) {
        self.out
            .write_all(&message.bytes(due))
            .expect("the connection on this machine");
        self.queue.send(due, message);
    }

    fn due(&mut self, now: u64) -> Vec<Message> {
        self.queue
            .due(now)
            .into_iter()
            .map(|sent| {
                let (due, read) = self
                    .back
                    .recv()
                    .expect("the connection on this machine")
                    .expect("a note as sent");
                assert!(due <= now && read == sent, "a note as sent");
                read
            })
            .collect()
    }

    fn copy(&self) -> Box<dyn Wire + Send> {
        Box::new(self.queue.clone())
    }

    fn sent(&self) -> (u64, u64) {
        self.queue.sent()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Message> {
        vec![
            Message::Taste {
                to: 2,
                letters: vec![0, 5, 42],
            },
            Message::Tasted {
                from: 1,
                bits: 3.25,
            },
            Message::Letter {
                to: TRYING,
                letter: 7,
                learns: true,
            },
            Message::Born {
                letters: vec![1, 2],
            },
            Message::Text {
                to: 3,
                letters: vec![],
            },
        ]
    }

    #[test]
    fn every_message_reads_back_as_sent() {
        for (due, message) in all().into_iter().enumerate() {
            let (tag, numbers) = read_note(&mut message.bytes(due as u64).as_slice()).unwrap();
            assert_eq!(Message::read(tag, &numbers), Ok((due as u64, message)));
        }
    }

    #[test]
    fn absurd_messages_are_refused() {
        let bits = |b: f32| vec![0, 1, u64::from(b.to_bits())];
        for b in [f32::NAN, -1.0, 17.0, f32::INFINITY] {
            assert!(Message::read(2, &bits(b)).is_err(), "{b}");
        }
        assert!(Message::read(3, &[0, 1, 43, 0]).is_err(), "no letter 43");
        assert!(Message::read(3, &[0, 1, 4, 2]).is_err());
        assert!(Message::read(1, &[0, 5_000]).is_err(), "no such peer");
        assert!(Message::read(9, &[0]).is_err());
        assert!(Message::read(2, &[]).is_err());
    }

    #[test]
    fn messages_arrive_when_due_in_the_order_sent_through_both_wires() {
        let mut queue = Queue::new();
        let mut tcp = Tcp::new().unwrap();
        for wire in [&mut queue as &mut dyn Wire, &mut tcp] {
            for (i, message) in all().into_iter().enumerate() {
                wire.send(10 + i as u64 / 2, message);
            }
            assert!(wire.due(9).is_empty());
            assert_eq!(wire.due(10), all()[..2].to_vec());
            assert_eq!(wire.due(12), all()[2..].to_vec());
            assert_eq!(wire.sent().0, 5);
        }
        assert_eq!(queue.sent(), tcp.sent());
    }
}
