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
