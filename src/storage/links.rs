//! Where a reader keeps the links of its memories: in RAM, in a file mapped in memory, or on disk (a plain file or
//! SQLite) behind a cache of a few records. Every record has the same size, and is found by its number.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::path::Path;
use std::time::{Duration, Instant};

use memmap2::MmapMut;
use rusqlite::{Connection, OptionalExtension, params};

/// Records of `size` numbers each, found by their number.
pub trait Links {
    /// Numbers in each record.
    fn size(&self) -> usize;
    /// Adds a record: a copy of another one, or zeros. Returns its number.
    fn add(&mut self, from: Option<usize>) -> usize;
    fn get(&mut self, id: usize) -> &[f32];
    fn get_mut(&mut self, id: usize) -> &mut [f32];
    /// Writes what is only in memory where it is kept.
    fn flush(&mut self);
    /// What it read from disk and wrote to it, since it began; none if it does not count it.
    fn disk(&self) -> Option<DiskUse> {
        None
    }
}

/// Records read from disk and written to it, and the time spent on each.
#[derive(Debug, Clone, Copy, Default)]
pub struct DiskUse {
    pub reads: u64,
    pub writes: u64,
    pub reading: Duration,
    pub writing: Duration,
    /// Segments of a journal read to free them, and the time spent on it.
    pub cleanings: u64,
    pub cleaning: Duration,
}

/// All in RAM, as the reader keeps them today.
pub struct Ram {
    size: usize,
    all: Vec<f32>,
}

impl Ram {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            all: Vec::new(),
        }
    }
}

impl Links for Ram {
    fn size(&self) -> usize {
        self.size
    }

    fn add(&mut self, from: Option<usize>) -> usize {
        let id = self.all.len() / self.size;
        match from {
            Some(from) => self
                .all
                .extend_from_within(from * self.size..(from + 1) * self.size),
            None => self.all.resize(self.all.len() + self.size, 0.0),
        }
        id
    }

    fn get(&mut self, id: usize) -> &[f32] {
        &self.all[id * self.size..(id + 1) * self.size]
    }

    fn get_mut(&mut self, id: usize) -> &mut [f32] {
        &mut self.all[id * self.size..(id + 1) * self.size]
    }

    fn flush(&mut self) {}
}

/// A file mapped in memory: the system reads a page of it when it is touched, and may let it go when memory is short.
pub struct Mapped {
    size: usize,
    count: usize,
    file: File,
    map: MmapMut,
}

impl Mapped {
    /// A new file with room for `room` records, or an existing one with `count` records in it.
    pub fn open(path: &Path, size: usize, room: usize, count: usize) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        let bytes = (room * size * 4) as u64;
        if file.metadata()?.len() < bytes {
            file.set_len(bytes)?;
        }
        // Safety: the file is ours alone while it is mapped.
        let map = unsafe { MmapMut::map_mut(&file)? };
        Ok(Self {
            size,
            count,
            file,
            map,
        })
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// The bytes of its records, as they are now.
    pub fn bytes(&self) -> &[u8] {
        &self.map[..self.count * self.size * 4]
    }

    fn numbers(&mut self) -> &mut [f32] {
        bytemuck::cast_slice_mut(&mut self.map[..])
    }
}

impl Links for Mapped {
    fn size(&self) -> usize {
        self.size
    }

    fn add(&mut self, from: Option<usize>) -> usize {
        let id = self.count;
        assert!(
            (id + 1) * self.size * 4 <= self.map.len(),
            "no room left in the file"
        );
        self.count += 1;
        let size = self.size;
        let numbers = self.numbers();
        match from {
            Some(from) => numbers.copy_within(from * size..(from + 1) * size, id * size),
            None => numbers[id * size..(id + 1) * size].fill(0.0),
        }
        id
    }

    fn get(&mut self, id: usize) -> &[f32] {
        let size = self.size;
        &self.numbers()[id * size..(id + 1) * size]
    }

    fn get_mut(&mut self, id: usize) -> &mut [f32] {
        let size = self.size;
        &mut self.numbers()[id * size..(id + 1) * size]
    }

    fn flush(&mut self) {
        self.map.flush().expect("file written");
        self.file.sync_data().ok();
    }
}

/// Where records are kept on disk, read and written one at a time.
pub trait Disk {
    fn read(&mut self, id: usize, into: &mut [f32]);
    fn write(&mut self, id: usize, from: &[f32]);
    fn sync(&mut self);
}

/// A plain file, read and written past the system's cache, so that nearly each read is a read from the disk: a read
/// of a page the system still holds, as records share pages at their edges, is served from memory.
pub struct Plain {
    file: File,
}

impl Plain {
    pub fn create(path: &Path) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;
        #[cfg(target_os = "macos")]
        {
            use std::os::fd::AsRawFd;
            // Safety: a flag on a file we own.
            let done = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_NOCACHE, 1) };
            assert_ne!(done, -1, "the file must be read past the system's cache");
        }
        Ok(Self { file })
    }
}

impl Disk for Plain {
    fn read(&mut self, id: usize, into: &mut [f32]) {
        use std::os::unix::fs::FileExt;
        let bytes = into.len() * 4;
        let into: &mut [u8] = bytemuck::cast_slice_mut(into);
        let mut got = 0;
        while got < bytes {
            let more = self
                .file
                .read_at(&mut into[got..], (id * bytes + got) as u64)
                .expect("record read");
            if more == 0 {
                break;
            }
            got += more;
        }
        // Past the end of the file: a record never written yet reads as zeros.
        into[got..].fill(0);
    }

    fn write(&mut self, id: usize, from: &[f32]) {
        use std::os::unix::fs::FileExt;
        let bytes = from.len() * 4;
        self.file
            .write_all_at(bytemuck::cast_slice(from), (id * bytes) as u64)
            .expect("record written");
    }

    fn sync(&mut self) {
        self.file.sync_data().ok();
    }
}

/// SQLite: one row per record, its numbers as a blob. Writes are grouped in transactions.
pub struct Sqlite {
    conn: Connection,
    pending: usize,
}

impl Sqlite {
    pub fn create(path: &Path) -> rusqlite::Result<Self> {
        for end in ["", "-wal", "-shm"] {
            let mut name = path.as_os_str().to_owned();
            name.push(end);
            let _ = std::fs::remove_file(name);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE links (id INTEGER PRIMARY KEY, numbers BLOB NOT NULL);
             BEGIN;",
        )?;
        Ok(Self { conn, pending: 0 })
    }
}

impl Disk for Sqlite {
    fn read(&mut self, id: usize, into: &mut [f32]) {
        let mut statement = self
            .conn
            .prepare_cached("SELECT numbers FROM links WHERE id = ?1")
            .expect("query");
        let blob: Option<Vec<u8>> = statement
            .query_row(params![id as i64], |row| row.get(0))
            .optional()
            .expect("record read");
        match blob {
            Some(blob) => bytemuck::cast_slice_mut::<f32, u8>(into).copy_from_slice(&blob),
            None => into.fill(0.0),
        }
    }

    fn write(&mut self, id: usize, from: &[f32]) {
        self.conn
            .prepare_cached("INSERT OR REPLACE INTO links (id, numbers) VALUES (?1, ?2)")
            .expect("query")
            .execute(params![id as i64, bytemuck::cast_slice::<f32, u8>(from)])
            .expect("record written");
        self.pending += 1;
        if self.pending >= 1_000 {
            self.sync();
        }
    }

    fn sync(&mut self) {
        self.conn.execute_batch("COMMIT; BEGIN;").expect("commit");
        self.pending = 0;
    }
}

/// Records on a disk, with the most recently used ones kept in RAM, at most `room` of them. A record pushed out is
/// written back if it changed. What is only in RAM is lost unless `flush` is called.
pub struct Cached<D: Disk> {
    size: usize,
    count: usize,
    disk: D,
    room: usize,
    slots: Vec<f32>,
    /// For each slot: the record in it, whether it changed, when it was last used.
    held: Vec<(usize, bool, u64)>,
    at: HashMap<usize, usize>,
    clock: u64,
    used: DiskUse,
}

impl<D: Disk> Cached<D> {
    pub fn new(disk: D, size: usize, room: usize) -> Self {
        assert!(room > 0);
        Self {
            size,
            count: 0,
            disk,
            room,
            slots: Vec::new(),
            held: Vec::new(),
            at: HashMap::new(),
            clock: 0,
            used: DiskUse::default(),
        }
    }

    /// The slot holding this record, read from the disk if it is not in RAM; the record that was used longest ago
    /// makes room for it.
    fn slot(&mut self, id: usize, read: bool) -> usize {
        self.clock += 1;
        if let Some(&slot) = self.at.get(&id) {
            self.held[slot].2 = self.clock;
            return slot;
        }
        let slot = if self.held.len() < self.room {
            self.slots.resize(self.slots.len() + self.size, 0.0);
            self.held.push((id, false, 0));
            self.held.len() - 1
        } else {
            let slot = (0..self.held.len())
                .min_by_key(|&slot| self.held[slot].2)
                .expect("a slot");
            let (old, changed, _) = self.held[slot];
            if changed {
                let at = Instant::now();
                self.disk
                    .write(old, &self.slots[slot * self.size..(slot + 1) * self.size]);
                self.used.writing += at.elapsed();
                self.used.writes += 1;
            }
            self.at.remove(&old);
            slot
        };
        let place = slot * self.size..(slot + 1) * self.size;
        if read {
            let at = Instant::now();
            self.disk.read(id, &mut self.slots[place]);
            self.used.reading += at.elapsed();
            self.used.reads += 1;
        } else {
            self.slots[place].fill(0.0);
        }
        self.held[slot] = (id, false, self.clock);
        self.at.insert(id, slot);
        slot
    }
}

impl<D: Disk> Links for Cached<D> {
    fn size(&self) -> usize {
        self.size
    }

    fn add(&mut self, from: Option<usize>) -> usize {
        let id = self.count;
        self.count += 1;
        let copy = from.map(|from| self.get(from).to_vec());
        let slot = self.slot(id, false);
        if let Some(copy) = copy {
            self.slots[slot * self.size..(slot + 1) * self.size].copy_from_slice(&copy);
        }
        self.held[slot].1 = true;
        id
    }

    fn get(&mut self, id: usize) -> &[f32] {
        let slot = self.slot(id, true);
        &self.slots[slot * self.size..(slot + 1) * self.size]
    }

    fn get_mut(&mut self, id: usize) -> &mut [f32] {
        let slot = self.slot(id, true);
        self.held[slot].1 = true;
        &mut self.slots[slot * self.size..(slot + 1) * self.size]
    }

    fn flush(&mut self) {
        for slot in 0..self.held.len() {
            let (id, changed, _) = self.held[slot];
            if changed {
                let at = Instant::now();
                self.disk
                    .write(id, &self.slots[slot * self.size..(slot + 1) * self.size]);
                self.used.writing += at.elapsed();
                self.used.writes += 1;
                self.held[slot].1 = false;
            }
        }
        self.disk.sync();
    }

    fn disk(&self) -> Option<DiskUse> {
        Some(self.used)
    }
}

/// How many times larger than the records alive a journal's file may grow before segments are freed: so the
/// emptiest segment is at most about half full.
const SPARE: usize = 2;

/// Records in a journal on disk, read past the system's cache. The most recently used are kept in RAM; one that is
/// pushed out and changed waits with others, and they are written together, one after the other, in a free segment
/// of the file, instead of each at its place. The file grows until it holds twice the records alive (and two
/// segments more); then, when no segment is free, the one with fewest records still alive is read, and those are
/// written again with the others. Where each record is, is kept in RAM only: the file cannot be opened again by
/// another process.
pub struct Logged {
    size: usize,
    count: usize,
    file: File,
    /// Records kept in RAM, the waiting ones counted.
    room: usize,
    /// Records written together.
    batch: usize,
    slots: Vec<f32>,
    held: Vec<(usize, bool, u64)>,
    at: HashMap<usize, usize>,
    clock: u64,
    /// Records pushed out and changed, waiting to be written.
    waiting: Vec<(usize, Vec<f32>)>,
    /// Where each record is on disk, in records from the start, if it is there.
    place: Vec<Option<usize>>,
    /// Which record each place on disk holds, if it is alive.
    owner: Vec<Option<usize>>,
    free: Vec<usize>,
    used: DiskUse,
    /// Records still alive in the segments read to free them, segments read for it, and the time spent reading them.
    pub cleaned: u64,
    pub cleanings: u64,
    pub cleaning: Duration,
    /// While flushing, a record in RAM whose segment is freed waits to be written with the flush, instead of being marked as
    /// changed: else the flush could find it changed again, and not end.
    flushing: bool,
}

impl Logged {
    pub fn create(path: &Path, size: usize, room: usize, batch: usize) -> std::io::Result<Self> {
        assert!(
            room > 2 * batch,
            "room for the records in RAM and those waiting"
        );
        let Plain { file } = Plain::create(path)?;
        Ok(Self {
            size,
            count: 0,
            file,
            room,
            batch,
            slots: Vec::new(),
            held: Vec::new(),
            at: HashMap::new(),
            clock: 0,
            waiting: Vec::new(),
            place: Vec::new(),
            owner: Vec::new(),
            free: Vec::new(),
            used: DiskUse::default(),
            cleaned: 0,
            cleanings: 0,
            cleaning: Duration::ZERO,
            flushing: false,
        })
    }

    /// Records the cache may hold: the room, less a batch for those waiting.
    fn cache(&self) -> usize {
        self.room - self.batch
    }

    fn segments(&self) -> usize {
        self.owner.len() / self.batch
    }

    /// Puts a record in the cache, pushing out the one used longest ago; returns its slot.
    fn insert(&mut self, id: usize, numbers: Option<&[f32]>, changed: bool) -> usize {
        self.clock += 1;
        let slot = if self.held.len() < self.cache() {
            self.slots.resize(self.slots.len() + self.size, 0.0);
            self.held.push((id, false, 0));
            self.held.len() - 1
        } else {
            let slot = (0..self.held.len())
                .min_by_key(|&slot| self.held[slot].2)
                .expect("a slot");
            let (old, dirty, _) = self.held[slot];
            self.at.remove(&old);
            if dirty {
                let copy = self.slots[slot * self.size..(slot + 1) * self.size].to_vec();
                self.waiting.push((old, copy));
            }
            slot
        };
        let place = slot * self.size..(slot + 1) * self.size;
        match numbers {
            Some(numbers) => self.slots[place].copy_from_slice(numbers),
            None => self.slots[place].fill(0.0),
        }
        self.held[slot] = (id, changed, self.clock);
        self.at.insert(id, slot);
        if self.waiting.len() >= self.batch {
            self.write_batch();
        }
        slot
    }

    /// The slot of a record, from the cache, from those waiting, or read from the disk.
    fn slot(&mut self, id: usize) -> usize {
        if let Some(&slot) = self.at.get(&id) {
            self.clock += 1;
            self.held[slot].2 = self.clock;
            return slot;
        }
        if let Some(k) = self.waiting.iter().position(|(w, _)| *w == id) {
            let (_, numbers) = self.waiting.swap_remove(k);
            return self.insert(id, Some(&numbers), true);
        }
        let mut numbers = vec![0.0; self.size];
        let at = Instant::now();
        self.read_at(self.place[id].expect("a record on disk"), &mut numbers);
        self.used.reading += at.elapsed();
        self.used.reads += 1;
        self.insert(id, Some(&numbers), false)
    }

    fn read_at(&self, place: usize, into: &mut [f32]) {
        use std::os::unix::fs::FileExt;
        let bytes = self.size * 4;
        self.file
            .read_exact_at(bytemuck::cast_slice_mut(into), (place * bytes) as u64)
            .expect("record read");
    }

    fn alive(&self, segment: usize) -> usize {
        self.owner[segment * self.batch..(segment + 1) * self.batch]
            .iter()
            .filter(|o| o.is_some())
            .count()
    }

    /// A segment with no record alive, freeing one if none is.
    fn free_segment(&mut self) -> usize {
        if let Some(segment) = self.free.pop() {
            return segment;
        }
        // The file may hold twice the records alive, and a little more, before segments are cleaned.
        if self.segments() * self.batch < SPARE * self.count + 2 * self.batch {
            self.owner.resize(self.owner.len() + self.batch, None);
            // The whole segment is in the file, even if a short batch is written in it.
            self.file
                .set_len((self.owner.len() * self.size * 4) as u64)
                .expect("the file grows");
            return self.segments() - 1;
        }
        let segment = (0..self.segments())
            .min_by_key(|&segment| self.alive(segment))
            .expect("a segment");
        // Reads it whole, and keeps those still alive to write them again.
        let mut numbers = vec![0.0f32; self.batch * self.size];
        let at = Instant::now();
        {
            use std::os::unix::fs::FileExt;
            self.file
                .read_exact_at(
                    bytemuck::cast_slice_mut(&mut numbers),
                    (segment * self.batch * self.size * 4) as u64,
                )
                .expect("segment read");
        }
        self.cleaning += at.elapsed();
        self.cleanings += 1;
        for k in 0..self.batch {
            if let Some(id) = self.owner[segment * self.batch + k].take() {
                self.place[id] = None;
                self.cleaned += 1;
                if self.waiting.iter().any(|(w, _)| *w == id) {
                    // A copy as new is already waiting to be written.
                } else if let Some(&slot) = self.at.get(&id) {
                    if self.flushing {
                        // Written again with the flush, from RAM, which may be newer than the disk.
                        let copy = self.slots[slot * self.size..(slot + 1) * self.size].to_vec();
                        self.waiting.push((id, copy));
                        self.held[slot].1 = false;
                    } else {
                        // Its copy in RAM is now the only one: it must be written when it is pushed out.
                        self.held[slot].1 = true;
                    }
                } else {
                    self.waiting
                        .push((id, numbers[k * self.size..(k + 1) * self.size].to_vec()));
                }
            }
        }
        segment
    }

    /// Writes a batch of waiting records, one after the other, in a free segment.
    fn write_batch(&mut self) {
        use std::os::unix::fs::FileExt;
        let segment = self.free_segment();
        let take = self.waiting.len().min(self.batch);
        let batch: Vec<(usize, Vec<f32>)> = self.waiting.drain(..take).collect();
        let mut numbers = vec![0.0f32; take * self.size];
        for (k, (id, record)) in batch.iter().enumerate() {
            numbers[k * self.size..(k + 1) * self.size].copy_from_slice(record);
            if let Some(old) = self.place[*id] {
                self.owner[old] = None;
                let segment_of_old = old / self.batch;
                if segment_of_old != segment && self.alive(segment_of_old) == 0 {
                    self.free.push(segment_of_old);
                }
            }
            let place = segment * self.batch + k;
            self.place[*id] = Some(place);
            self.owner[place] = Some(*id);
        }
        let at = Instant::now();
        self.file
            .write_all_at(
                bytemuck::cast_slice(&numbers),
                (segment * self.batch * self.size * 4) as u64,
            )
            .expect("batch written");
        self.used.writing += at.elapsed();
        self.used.writes += take as u64;
    }
}

impl Links for Logged {
    fn size(&self) -> usize {
        self.size
    }

    fn add(&mut self, from: Option<usize>) -> usize {
        let id = self.count;
        self.count += 1;
        self.place.push(None);
        let copy = from.map(|from| self.get(from).to_vec());
        self.insert(id, copy.as_deref(), true);
        id
    }

    fn get(&mut self, id: usize) -> &[f32] {
        let slot = self.slot(id);
        &self.slots[slot * self.size..(slot + 1) * self.size]
    }

    fn get_mut(&mut self, id: usize) -> &mut [f32] {
        let slot = self.slot(id);
        self.held[slot].1 = true;
        &mut self.slots[slot * self.size..(slot + 1) * self.size]
    }

    fn flush(&mut self) {
        self.flushing = true;
        for slot in 0..self.held.len() {
            let (id, dirty, _) = self.held[slot];
            if dirty {
                let copy = self.slots[slot * self.size..(slot + 1) * self.size].to_vec();
                self.waiting.push((id, copy));
                self.held[slot].1 = false;
            }
            while self.waiting.len() >= self.batch {
                self.write_batch();
            }
        }
        while !self.waiting.is_empty() {
            self.write_batch();
        }
        self.flushing = false;
        self.file.sync_data().ok();
    }

    fn disk(&self) -> Option<DiskUse> {
        Some(DiskUse {
            cleanings: self.cleanings,
            cleaning: self.cleaning,
            ..self.used
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every store gives back what was written, after the cache let it go too.
    fn keeps(links: &mut dyn Links) {
        for id in 0..20 {
            let from = (id > 0).then_some(id - 1);
            assert_eq!(links.add(from), id);
            links.get_mut(id)[id % 7] += id as f32;
        }
        let mut expected = [0.0f32; 8];
        for id in 0..20 {
            expected[id % 7] += id as f32;
            assert_eq!(links.get(id), &expected[..], "record {id}");
        }
        links.flush();
        let mut expected = vec![0.0f32; 8];
        let wanted: Vec<Vec<f32>> = (0..20)
            .map(|id| {
                expected[id % 7] += id as f32;
                expected.clone()
            })
            .collect();
        for id in (0..20).rev() {
            assert_eq!(links.get(id), &wanted[id][..], "record {id} after a flush");
        }
    }

    #[test]
    fn every_store_keeps_its_records() {
        let dir = std::env::temp_dir().join(format!("links-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        keeps(&mut Ram::new(8));
        keeps(&mut Logged::create(&dir.join("logged"), 8, 7, 3).unwrap());
        keeps(&mut Mapped::open(&dir.join("mapped"), 8, 32, 0).unwrap());
        keeps(&mut Cached::new(
            Plain::create(&dir.join("plain")).unwrap(),
            8,
            3,
        ));
        keeps(&mut Cached::new(
            Sqlite::create(&dir.join("db")).unwrap(),
            8,
            3,
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_journal_cleans_its_segments_and_loses_nothing() {
        let path = std::env::temp_dir().join(format!("links-journal-{}", std::process::id()));
        let mut journal = Logged::create(&path, 4, 9, 3).unwrap();
        let mut ram = Ram::new(4);
        let mut x: u64 = 1;
        let mut next = || {
            x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (x >> 33) as usize
        };
        for _ in 0..40 {
            let from = (!ram.all.is_empty()).then(|| next() % (ram.all.len() / 4));
            assert_eq!(journal.add(from), ram.add(from));
        }
        for step in 0..20_000 {
            if step % 50 == 49 {
                // Flushing often, and writing on after it, must neither hang nor lose a record.
                journal.flush();
            }
            // Most changes go to a few records, so that segments keep a few cold ones alive.
            let id = if next() % 10 < 8 {
                next() % 6
            } else {
                next() % 40
            };
            let value = (next() % 1000) as f32;
            journal.get_mut(id)[step % 4] += value;
            ram.get_mut(id)[step % 4] += value;
        }
        assert!(journal.cleaned > 0, "segments were cleaned");
        assert!(
            journal.owner.len() <= SPARE * journal.count + 3 * 3,
            "the file stays within twice the records, flushed often: {} places",
            journal.owner.len()
        );
        journal.flush();
        assert!(journal.held.iter().all(|h| !h.1) && journal.waiting.is_empty());
        assert!(
            journal.place.iter().all(Option::is_some),
            "every record is on disk"
        );
        for id in 0..40 {
            assert_eq!(journal.get(id), ram.get(id), "record {id}");
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_mapped_file_wakes_with_its_records() {
        let path = std::env::temp_dir().join(format!("links-wake-{}", std::process::id()));
        {
            let mut links = Mapped::open(&path, 4, 8, 0).unwrap();
            links.add(None);
            links.get_mut(0).copy_from_slice(&[1.0, 2.0, 3.0, 4.0]);
            links.flush();
        }
        let mut links = Mapped::open(&path, 4, 8, 1).unwrap();
        assert_eq!(links.get(0), &[1.0, 2.0, 3.0, 4.0]);
        std::fs::remove_file(&path).unwrap();
    }
}
