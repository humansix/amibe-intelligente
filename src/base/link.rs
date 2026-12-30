//! The link between two machines: small binary frames over TCP.
//!
//! There is no authentication or encryption: use it on this machine or on a trusted private network.

use std::io::{Error, ErrorKind, Result};
use std::ops::RangeInclusive;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader, BufWriter};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::base::engine::{Lesson, MAX_SCENTS};
use crate::life::organism::LateLesson;

// First byte of each frame. A frame whose layout changes takes a new number, so that a program of another
// version refuses it instead of misreading it. 0 was the first layout of lessons.
const NOTE: u8 = 1;
const LESSONS: u8 = 2;

/// Refuses absurd sizes before reserving memory for them.
const MAX_ITEMS: u32 = 65_536;
/// Far above what food gives or poison takes.
const MAX_OUTCOME: f32 = 1_000.0;
/// Limit on the sum of the squares of a lesson's scents. Real ones stay below 2. From about 4, learning can
/// overshoot a little more at each lesson, without end.
const MAX_SMELL: f32 = 3.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    Lessons {
        colony: u32,
        lessons: Vec<LateLesson>,
    },
    /// Free use by the programs at both ends: a tag and numbers.
    Note { tag: u8, numbers: Vec<u64> },
}

/// Starts sending frames on a stream. Returns where to post them, and the other half to read from.
///
/// Posting never waits. What is posted while a write is in progress leaves together in the next one.
pub fn open(stream: TcpStream) -> Result<(UnboundedSender<Frame>, BufReader<OwnedReadHalf>)> {
    stream.set_nodelay(true)?;
    let (read, write) = stream.into_split();
    let (sender, frames) = unbounded_channel();
    tokio::spawn(async move {
        if let Err(error) = send_all(frames, write).await {
            eprintln!("link closed: {error}");
        }
    });
    Ok((sender, BufReader::new(read)))
}

async fn send_all(mut frames: UnboundedReceiver<Frame>, stream: OwnedWriteHalf) -> Result<()> {
    let mut stream = BufWriter::new(stream);
    while let Some(frame) = frames.recv().await {
        write_frame(&mut stream, &frame).await?;
        while let Ok(frame) = frames.try_recv() {
            write_frame(&mut stream, &frame).await?;
        }
        stream.flush().await?;
    }
    Ok(())
}

pub async fn write_frame(to: &mut (impl AsyncWrite + Unpin), frame: &Frame) -> Result<()> {
    match frame {
        Frame::Lessons { colony, lessons } => {
            to.write_u8(LESSONS).await?;
            to.write_u32(*colony).await?;
            to.write_u32(lessons.len() as u32).await?;
            for LateLesson { sent_at, lesson } in lessons {
                to.write_u64(*sent_at).await?;
                to.write_f32(lesson.outcome).await?;
                // 0 without scents, otherwise 1 more than the number of scents that follow. The last ones
                // are left out when absent.
                let scents = lesson.scents.unwrap_or_default();
                let count = scents
                    .iter()
                    .rposition(|&s| s != 0.0)
                    .map_or(0, |last| last + 1);
                let some = usize::from(lesson.scents.is_some());
                to.write_u8((count + some) as u8).await?;
                for scent in &scents[..count] {
                    to.write_f32(*scent).await?;
                }
            }
        }
        Frame::Note { tag, numbers } => {
            to.write_u8(NOTE).await?;
            to.write_u8(*tag).await?;
            to.write_u32(numbers.len() as u32).await?;
            for number in numbers {
                to.write_u64(*number).await?;
            }
        }
    }
    Ok(())
}

pub async fn read_frame(from: &mut (impl AsyncRead + Unpin)) -> Result<Frame> {
    match from.read_u8().await? {
        LESSONS => {
            let colony = from.read_u32().await?;
            let mut lessons = Vec::new();
            for _ in 0..read_count(from).await? {
                let sent_at = from.read_u64().await?;
                let outcome = read_number(from, -MAX_OUTCOME..=MAX_OUTCOME).await?;
                let scents = match usize::from(from.read_u8().await?) {
                    0 => None,
                    more if more <= MAX_SCENTS + 1 => {
                        let mut scents = [0.0; MAX_SCENTS];
                        for scent in &mut scents[..more - 1] {
                            *scent = read_number(from, 0.0..=1.0).await?;
                        }
                        let smell: f32 = scents.iter().map(|s| s * s).sum();
                        if smell > MAX_SMELL {
                            return Err(invalid(format!("smell of {smell}")));
                        }
                        Some(scents)
                    }
                    more => return Err(invalid(format!("{} scents", more - 1))),
                };
                let lesson = Lesson { outcome, scents };
                lessons.push(LateLesson { sent_at, lesson });
            }
            Ok(Frame::Lessons { colony, lessons })
        }
        NOTE => {
            let tag = from.read_u8().await?;
            let mut numbers = Vec::new();
            for _ in 0..read_count(from).await? {
                numbers.push(from.read_u64().await?);
            }
            Ok(Frame::Note { tag, numbers })
        }
        other => Err(invalid(format!("unknown frame {other}"))),
    }
}

/// A note as `write_frame` writes it, for programs that write without waiting.
pub fn note_bytes(tag: u8, numbers: &[u64]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(6 + 8 * numbers.len());
    bytes.push(NOTE);
    bytes.push(tag);
    bytes.extend((numbers.len() as u32).to_be_bytes());
    for number in numbers {
        bytes.extend(number.to_be_bytes());
    }
    bytes
}

/// Reads a note as `read_frame` does, waiting on a plain stream: its tag and numbers.
pub fn read_note(from: &mut impl std::io::Read) -> Result<(u8, Vec<u64>)> {
    let mut head = [0u8; 6];
    from.read_exact(&mut head)?;
    if head[0] != NOTE {
        return Err(invalid(format!("not a note: {}", head[0])));
    }
    let count = u32::from_be_bytes([head[2], head[3], head[4], head[5]]);
    if count > MAX_ITEMS {
        return Err(invalid(format!("frame of {count} items")));
    }
    let mut numbers = Vec::with_capacity(count as usize);
    let mut word = [0u8; 8];
    for _ in 0..count {
        from.read_exact(&mut word)?;
        numbers.push(u64::from_be_bytes(word));
    }
    Ok((head[1], numbers))
}

async fn read_count(from: &mut (impl AsyncRead + Unpin)) -> Result<u32> {
    let count = from.read_u32().await?;
    if count > MAX_ITEMS {
        return Err(invalid(format!("frame of {count} items")));
    }
    Ok(count)
}

/// Numbers no amibe could have sent are refused: they would grow in the memory of every amibe that
/// hears them, until its position is undefined and its world never finds where to grow food.
async fn read_number(
    from: &mut (impl AsyncRead + Unpin),
    allowed: RangeInclusive<f32>,
) -> Result<f32> {
    let number = from.read_f32().await?;
    // An undefined number is in no range.
    if !allowed.contains(&number) {
        return Err(invalid(format!("number {number}")));
    }
    Ok(number)
}

fn invalid(what: String) -> Error {
    Error::new(ErrorKind::InvalidData, what)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn smell(first: f32, last: f32) -> [f32; MAX_SCENTS] {
        let mut scents = [0.0; MAX_SCENTS];
        scents[0] = first;
        scents[MAX_SCENTS - 1] = last;
        scents
    }

    fn lessons(outcome: f32) -> Frame {
        let lesson = |scents| LateLesson {
            sent_at: 1 << 40,
            lesson: Lesson { outcome, scents },
        };
        Frame::Lessons {
            colony: 7,
            lessons: vec![
                lesson(None),
                lesson(Some(smell(0.0, 0.0))),
                lesson(Some(smell(0.25, 0.0))),
                lesson(Some(smell(0.25, 0.5))),
            ],
        }
    }

    #[tokio::test]
    async fn frames_arrive_as_they_were_sent() {
        let note = Frame::Note {
            tag: 3,
            numbers: vec![0, u64::MAX],
        };
        let mut bytes = Vec::new();
        write_frame(&mut bytes, &lessons(-30.0)).await.unwrap();
        write_frame(&mut bytes, &note).await.unwrap();
        let mut from = bytes.as_slice();
        assert_eq!(read_frame(&mut from).await.unwrap(), lessons(-30.0));
        assert_eq!(read_frame(&mut from).await.unwrap(), note);
        assert!(read_frame(&mut from).await.is_err(), "nothing is left");
    }

    #[tokio::test]
    async fn notes_written_without_waiting_read_as_frames() {
        let numbers = vec![0, 7, u64::MAX];
        let bytes = note_bytes(5, &numbers);
        let frame = read_frame(&mut bytes.as_slice()).await.unwrap();
        assert_eq!(
            frame,
            Frame::Note {
                tag: 5,
                numbers: numbers.clone()
            }
        );
        let mut written = Vec::new();
        write_frame(&mut written, &frame).await.unwrap();
        assert_eq!(written, bytes);
        assert_eq!(read_note(&mut bytes.as_slice()).unwrap(), (5, numbers));
    }

    #[tokio::test]
    async fn bad_frames_are_refused() {
        let smells = |scent| Frame::Lessons {
            colony: 7,
            lessons: vec![LateLesson {
                sent_at: 0,
                lesson: Lesson {
                    outcome: 30.0,
                    scents: Some(smell(0.5, scent)),
                },
            }],
        };
        let absurd = [f32::NAN, f32::INFINITY, 1e30, -1e30];
        let frames = absurd.map(lessons).into_iter().chain(absurd.map(smells));
        for frame in frames {
            let mut bytes = Vec::new();
            write_frame(&mut bytes, &frame).await.unwrap();
            assert!(
                read_frame(&mut bytes.as_slice()).await.is_err(),
                "{frame:?}"
            );
        }
        let huge = [LESSONS, 0, 0, 0, 7, 255, 255, 255, 255];
        assert!(read_frame(&mut huge.as_slice()).await.is_err());
        assert!(read_frame(&mut [9u8].as_slice()).await.is_err());
        // One lesson that announces more scents than exist, followed by enough bytes.
        let mut crowded = vec![LESSONS, 0, 0, 0, 7, 0, 0, 0, 1];
        crowded.extend([0; 12]);
        crowded.push(MAX_SCENTS as u8 + 2);
        crowded.extend([0; 400]);
        assert!(read_frame(&mut crowded.as_slice()).await.is_err());

        // Every number is possible, but not all together.
        let mut bytes = Vec::new();
        let everything = LateLesson {
            sent_at: 0,
            lesson: Lesson {
                outcome: 30.0,
                scents: Some([1.0; MAX_SCENTS]),
            },
        };
        let frame = Frame::Lessons {
            colony: 7,
            lessons: vec![everything],
        };
        write_frame(&mut bytes, &frame).await.unwrap();
        assert!(read_frame(&mut bytes.as_slice()).await.is_err());
    }
}
