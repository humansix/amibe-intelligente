//! A body that reads and sleeps in files: the links of its memories in a file mapped in memory, as `stored::Stored`
//! keeps them, and, while it sleeps, what it kept in RAM too, in a second file. Asleep, it holds no mapping and no open
//! file: only its name and three numbers that cannot change while it sleeps. It wakes when it is asked to expect or
//! read a letter, and falls asleep when told to. It reads and learns exactly as `reading::Reads`, number for number.
//!
//! Its pages, once unmapped, may stay in the system's file cache: they no longer count in the program's memory, but
//! the machine may still hold them until it needs the room.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use crate::storage::links::Mapped;
use crate::texts::reading::{INPUTS, LETTERS, Odds, Reader, Reading};
use crate::texts::stored::{Head, Stored};

/// Wakes and sleeps in this program, and the nanoseconds they took, since it began.
pub static WAKES: AtomicU64 = AtomicU64::new(0);
pub static WAKING: AtomicU64 = AtomicU64::new(0);
pub static SLEEPS: AtomicU64 = AtomicU64::new(0);
pub static SLEEPING: AtomicU64 = AtomicU64::new(0);
/// Bodies made, to name their files.
static MADE: AtomicU64 = AtomicU64::new(0);

pub struct Sleeps {
    p: Reading,
    /// Its links; what it keeps in RAM is written beside them while it sleeps.
    path: PathBuf,
    awake: Option<Stored<Mapped>>,
    /// While it sleeps: its records, the numbers it holds, and products to expect then learn, or only expect.
    count: usize,
    costs: (usize, usize, usize),
    /// Whether it sleeps when told to: one that never does is the control.
    naps: bool,
}

impl Sleeps {
    /// A newborn, awake, with its files in this folder.
    pub fn new(p: Reading, folder: &Path) -> std::io::Result<Self> {
        let path = Self::named(folder);
        let links = Mapped::open(&path, LETTERS * INPUTS, Self::room(p), 0)?;
        Ok(Self {
            p,
            path,
            awake: Some(Stored::new(p, links)),
            count: 0,
            costs: (0, 0, 0),
            naps: true,
        })
    }

    /// The same body, which stays awake when told to sleep, its file always mapped: the control.
    pub fn never_sleeping(mut self) -> Self {
        self.naps = false;
        self
    }

    fn named(folder: &Path) -> PathBuf {
        let n = MADE.fetch_add(1, Ordering::Relaxed);
        folder.join(format!("body-{}-{n}", std::process::id()))
    }

    fn room(p: Reading) -> usize {
        p.most * LETTERS
    }

    fn head_path(path: &Path) -> PathBuf {
        path.with_extension("head")
    }

    pub fn asleep(&self) -> bool {
        self.awake.is_none()
    }

    /// Awake, waking it if it sleeps.
    fn body(&mut self) -> &mut Stored<Mapped> {
        if self.awake.is_none() {
            let start = Instant::now();
            let head = Head::load(self.p, &Self::head_path(&self.path)).expect("its head");
            let links = Mapped::open(&self.path, LETTERS * INPUTS, Self::room(self.p), self.count)
                .expect("its links");
            self.awake = Some(Stored::wake(head, links));
            WAKES.fetch_add(1, Ordering::Relaxed);
            WAKING.fetch_add(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
        self.awake.as_mut().expect("awake")
    }

    /// Writes its links and what it kept in RAM to their files, and lets go of both.
    pub fn sleep(&mut self) {
        if let Some(mut body) = self.awake.take() {
            let start = Instant::now();
            body.sleep();
            self.count = body.memories();
            self.costs = body.head().costs();
            let (head, links) = body.parts();
            head.save(&Self::head_path(&self.path))
                .expect("its head written");
            drop(links);
            SLEEPS.fetch_add(1, Ordering::Relaxed);
            SLEEPING.fetch_add(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
    }

    fn costs(&self) -> (usize, usize, usize) {
        match &self.awake {
            Some(body) => body.head().costs(),
            None => self.costs,
        }
    }

    /// A copy, asleep, in files of its own beside these.
    fn copied(&self) -> std::io::Result<Self> {
        let folder = self.path.parent().expect("a folder");
        let path = Self::named(folder);
        let (count, costs) = match &self.awake {
            Some(body) => {
                std::fs::write(&path, body.links().bytes())?;
                body.head().save(&Self::head_path(&path))?;
                (body.memories(), body.head().costs())
            }
            None => {
                std::fs::copy(&self.path, &path)?;
                std::fs::copy(Self::head_path(&self.path), Self::head_path(&path))?;
                (self.count, self.costs)
            }
        };
        Ok(Self {
            p: self.p,
            path,
            awake: None,
            count,
            costs,
            naps: self.naps,
        })
    }
}

impl Drop for Sleeps {
    fn drop(&mut self) {
        self.awake = None;
        std::fs::remove_file(&self.path).ok();
        std::fs::remove_file(Self::head_path(&self.path)).ok();
    }
}

impl Reader for Sleeps {
    fn expects(&mut self) -> Odds {
        self.body().expects()
    }

    fn learns(&mut self, letter: u8) {
        self.body().learns(letter);
    }

    fn reads(&mut self, letter: u8) {
        self.body().reads(letter);
    }

    fn holds(&self) -> usize {
        self.costs().0
    }

    fn copy(&self) -> Box<dyn Reader + Send> {
        Box::new(self.copied().expect("a copy in files"))
    }

    fn work(&self) -> usize {
        self.costs().1
    }

    fn tastes(&self) -> usize {
        self.costs().2
    }

    fn sleeps(&mut self) {
        if self.naps {
            self.sleep();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::reading::{READING, Reads, bits, letters};

    fn text() -> Vec<u8> {
        letters(&"le petit chat dort sur le mur, the cat sleeps on the wall. ".repeat(60))
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sleeping-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn it_reads_as_the_body_though_it_sleeps_and_is_copied() {
        let dir = folder("same");
        let mut plain: Box<dyn Reader + Send> = Box::new(Reads::new(READING));
        let mut sleeper: Box<dyn Reader + Send> = Box::new(Sleeps::new(READING, &dir).unwrap());
        for (i, &letter) in text().iter().enumerate() {
            assert_eq!(plain.work(), sleeper.work());
            assert_eq!(plain.tastes(), sleeper.tastes());
            assert_eq!(plain.holds(), sleeper.holds());
            let (a, b) = (plain.expects(), sleeper.expects());
            assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits));
            if i % 7 == 3 {
                plain.reads(letter);
                sleeper.reads(letter);
            } else {
                plain.learns(letter);
                sleeper.learns(letter);
            }
            if i % 97 == 0 {
                sleeper.sleeps();
                assert_eq!(plain.holds(), sleeper.holds());
                assert_eq!(plain.work(), sleeper.work());
            }
            if i % 499 == 0 {
                // A copy, of one awake or asleep, goes on as the body would.
                let mut a = plain.copy();
                let mut b = sleeper.copy();
                for &letter in &text()[..200] {
                    assert_eq!(
                        bits(&a.expects(), letter).to_bits(),
                        bits(&b.expects(), letter).to_bits()
                    );
                    a.learns(letter);
                    b.learns(letter);
                }
            }
        }
        drop(sleeper);
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            0,
            "no file left behind"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn asleep_it_holds_no_mapping_and_wakes_when_asked() {
        let dir = folder("wake");
        let mut sleeper = Sleeps::new(READING, &dir).unwrap();
        for &letter in &text()[..500] {
            sleeper.expects();
            sleeper.learns(letter);
        }
        let wakes = WAKES.load(Ordering::Relaxed);
        sleeper.sleep();
        assert!(sleeper.asleep());
        assert!(sleeper.holds() > 0);
        sleeper.expects();
        assert!(!sleeper.asleep());
        assert!(WAKES.load(Ordering::Relaxed) > wakes);
        drop(sleeper);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
