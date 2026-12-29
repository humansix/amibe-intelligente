//! SQLite storage. A single thread owns the connection: rusqlite is blocking,
//! and grouping writes in one transaction avoids one disk access per compound.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use tokio::sync::oneshot;

use crate::life::body::Body;
use crate::life::organism::Life;
use crate::speech::signals::CompoundId;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
/// Kind and name.
type Key = (&'static str, String);
type Reply<T> = oneshot::Sender<Result<T, Error>>;

const SCHEMA_VERSION: i64 = 3;
const MAX_BATCH: usize = 10_000;

/// What can be kept under a name, then woken up.
pub trait Keep: Serialize + DeserializeOwned {
    /// Two of different kinds may have the same name.
    const KIND: &'static str;
    fn age(&self) -> u64;
}

enum Command {
    Save {
        amibe: String,
        body: Box<Body>,
    },
    Load {
        amibe: String,
        reply: Reply<Vec<Body>>,
    },
    SaveLife {
        name: String,
        life: Box<Life>,
    },
    LoadLife {
        name: String,
        reply: Reply<Option<Life>>,
    },
    Keep {
        key: Key,
        age: u64,
        state: String,
    },
    Wake {
        key: Key,
        reply: Reply<Option<String>>,
    },
    ReserveIds {
        count: u64,
        reply: Reply<u64>,
    },
    Flush {
        reply: Reply<()>,
    },
}

/// Database handle. Clone it freely; the thread stops with the last clone.
#[derive(Clone)]
pub struct Store {
    tx: mpsc::Sender<Command>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let conn = Connection::open(path)?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        // Earlier versions only lack tables, created below: `organisms` for 1, `kept` for 1 and 2.
        if !(0..=SCHEMA_VERSION).contains(&version) {
            return Err(
                format!("database is at version {version}, expected {SCHEMA_VERSION}").into(),
            );
        }
        conn.execute_batch(&format!(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             BEGIN;
             CREATE TABLE IF NOT EXISTS compounds (
                 id       INTEGER PRIMARY KEY,
                 amibe    TEXT NOT NULL,
                 energy   REAL NOT NULL,
                 clock    INTEGER NOT NULL,
                 state    TEXT NOT NULL,
                 saved_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
             );
             CREATE INDEX IF NOT EXISTS compounds_amibe ON compounds (amibe);
             CREATE TABLE IF NOT EXISTS organisms (
                 name     TEXT PRIMARY KEY,
                 age      INTEGER NOT NULL,
                 died     INTEGER NOT NULL,
                 state    TEXT NOT NULL,
                 saved_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
             );
             CREATE TABLE IF NOT EXISTS kept (
                 kind     TEXT NOT NULL,
                 name     TEXT NOT NULL,
                 age      INTEGER NOT NULL,
                 state    TEXT NOT NULL,
                 saved_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                 PRIMARY KEY (kind, name)
             );
             CREATE TABLE IF NOT EXISTS id_counter (
                 only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
                 next     INTEGER NOT NULL
             );
             INSERT OR IGNORE INTO id_counter VALUES (1, 1);
             PRAGMA user_version = {SCHEMA_VERSION};
             COMMIT;"
        ))?;
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("sqlite".into())
            .spawn(move || run(conn, rx))?;
        Ok(Self { tx })
    }

    /// Requests a save without waiting. Any error is returned by the next `flush` or
    /// `load_life`.
    pub fn save(&self, amibe: &str, body: Body) -> Result<(), Error> {
        self.send(Command::Save {
            amibe: amibe.into(),
            body: Box::new(body),
        })
    }

    pub async fn load(&self, amibe: &str) -> Result<Vec<Body>, Error> {
        self.ask(|reply| Command::Load {
            amibe: amibe.into(),
            reply,
        })
        .await
    }

    /// Requests a save without waiting, like [`Store::save`].
    pub fn save_life(&self, name: &str, life: Life) -> Result<(), Error> {
        self.send(Command::SaveLife {
            name: name.into(),
            life: Box::new(life),
        })
    }

    /// Fails if an earlier save did: the organism would wake up younger than it fell asleep.
    pub async fn load_life(&self, name: &str) -> Result<Option<Life>, Error> {
        self.ask(|reply| Command::LoadLife {
            name: name.into(),
            reply,
        })
        .await
    }

    /// Requests a save without waiting, like [`Store::save`]. It replaces what had the same kind and name.
    /// Fails at once, and replaces nothing, if it could not be read again: JSON has no infinite numbers.
    pub fn keep<T: Keep>(&self, name: &str, one: &T) -> Result<(), Error> {
        let state = serde_json::to_string(one)?;
        serde_json::from_str::<T>(&state)?;
        self.send(Command::Keep {
            key: (T::KIND, name.into()),
            age: one.age(),
            state,
        })
    }

    /// Fails if the last save of this one did, as long as this store stays open: what is on disk is older.
    pub async fn wake<T: Keep>(&self, name: &str) -> Result<Option<T>, Error> {
        let key = (T::KIND, name.into());
        let state = self.ask(|reply| Command::Wake { key, reply }).await?;
        Ok(state
            .map(|state| serde_json::from_str(&state))
            .transpose()?)
    }

    /// Reserves `count` consecutive ids and returns the first one.
    pub async fn reserve_ids(&self, count: u64) -> Result<u64, Error> {
        self.ask(|reply| Command::ReserveIds { count, reply }).await
    }

    /// Waits until everything requested so far is written.
    pub async fn flush(&self) -> Result<(), Error> {
        self.ask(|reply| Command::Flush { reply }).await
    }

    fn send(&self, command: Command) -> Result<(), Error> {
        self.tx
            .send(command)
            .map_err(|_| "the SQLite thread has stopped".into())
    }

    async fn ask<T>(&self, command: impl FnOnce(Reply<T>) -> Command) -> Result<T, Error> {
        let (reply, answer) = oneshot::channel();
        self.send(command(reply))?;
        answer.await?
    }
}

#[derive(Default)]
struct Pending {
    bodies: HashMap<CompoundId, (String, Box<Body>)>,
    lives: HashMap<String, Box<Life>>,
    kept: HashMap<Key, (u64, String)>,
}

fn run(mut conn: Connection, rx: mpsc::Receiver<Command>) {
    let mut failure: Option<Error> = None;
    let mut not_kept: HashMap<Key, String> = HashMap::new();
    while let Ok(first) = rx.recv() {
        // Takes everything already waiting; only the latest state of each compound matters.
        let mut pending = Pending::default();
        let batch = std::iter::once(first).chain(std::iter::from_fn(|| rx.try_recv().ok()));
        for command in batch.take(MAX_BATCH) {
            match command {
                Command::Save { amibe, body } => {
                    pending.bodies.insert(body.id, (amibe, body));
                    continue;
                }
                Command::SaveLife { name, life } => {
                    pending.lives.insert(name, life);
                    continue;
                }
                Command::Keep { key, age, state } => {
                    pending.kept.insert(key, (age, state));
                    continue;
                }
                // Any other command must see the saves requested before it.
                _ => write(&mut conn, &mut pending, &mut failure, &mut not_kept),
            }
            match command {
                Command::Save { .. } | Command::SaveLife { .. } | Command::Keep { .. } => {
                    unreachable!()
                }
                Command::Wake { key, reply } => {
                    let state = match not_kept.get(&key) {
                        Some(error) => Err(error.clone().into()),
                        None => wake(&conn, &key),
                    };
                    drop(reply.send(state));
                }
                Command::Load { amibe, reply } => drop(reply.send(load(&conn, &amibe))),
                Command::LoadLife { name, reply } => {
                    let life = failure.take().map_or_else(|| load_life(&conn, &name), Err);
                    drop(reply.send(life));
                }
                Command::ReserveIds { count, reply } => drop(reply.send(reserve(&conn, count))),
                Command::Flush { reply } => drop(reply.send(failure.take().map_or(Ok(()), Err))),
            }
        }
        write(&mut conn, &mut pending, &mut failure, &mut not_kept);
    }
}

fn write(
    conn: &mut Connection,
    pending: &mut Pending,
    failure: &mut Option<Error>,
    not_kept: &mut HashMap<Key, String>,
) {
    if pending.bodies.is_empty() && pending.lives.is_empty() && pending.kept.is_empty() {
        return;
    }
    if let Err(error) = try_write(conn, pending) {
        eprintln!("save failed: {error}");
        for key in pending.kept.keys() {
            not_kept.insert(key.clone(), format!("last save failed: {error}"));
        }
        *failure = Some(error);
    } else {
        not_kept.retain(|key, _| !pending.kept.contains_key(key));
    }
    *pending = Pending::default();
}

fn try_write(conn: &mut Connection, pending: &Pending) -> Result<(), Error> {
    let tx = conn.transaction()?;
    {
        let mut statement = tx.prepare_cached(
            "INSERT INTO compounds (id, amibe, energy, clock, state) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (id) DO UPDATE SET amibe = excluded.amibe, energy = excluded.energy,
                 clock = excluded.clock, state = excluded.state, saved_at = CURRENT_TIMESTAMP",
        )?;
        for (amibe, body) in pending.bodies.values() {
            statement.execute(params![
                body.id.0 as i64,
                amibe,
                body.energy,
                body.clock as i64,
                serde_json::to_string(body)?
            ])?;
        }
    }
    {
        let mut statement = tx.prepare_cached(
            "INSERT INTO organisms (name, age, died, state) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (name) DO UPDATE SET age = excluded.age, died = excluded.died,
                 state = excluded.state, saved_at = CURRENT_TIMESTAMP",
        )?;
        for (name, life) in &pending.lives {
            let state = serde_json::to_string(life)?;
            statement.execute(params![name, life.age as i64, life.died, state])?;
        }
    }
    {
        let mut statement = tx.prepare_cached(
            "INSERT INTO kept (kind, name, age, state) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (kind, name) DO UPDATE SET age = excluded.age, state = excluded.state,
                 saved_at = CURRENT_TIMESTAMP",
        )?;
        for ((kind, name), (age, state)) in &pending.kept {
            statement.execute(params![kind, name, *age as i64, state])?;
        }
    }
    Ok(tx.commit()?)
}

fn wake(conn: &Connection, (kind, name): &Key) -> Result<Option<String>, Error> {
    let query = "SELECT state FROM kept WHERE kind = ?1 AND name = ?2";
    let state = conn.query_row(query, params![kind, name], |row| row.get(0));
    Ok(state.optional()?)
}

fn load(conn: &Connection, amibe: &str) -> Result<Vec<Body>, Error> {
    let mut statement = conn.prepare("SELECT state FROM compounds WHERE amibe = ?1 ORDER BY id")?;
    let states = statement.query_map([amibe], |row| row.get::<_, String>(0))?;
    states
        .map(|state| Ok(serde_json::from_str(&state?)?))
        .collect()
}

fn load_life(conn: &Connection, name: &str) -> Result<Option<Life>, Error> {
    let mut statement = conn.prepare("SELECT state FROM organisms WHERE name = ?1")?;
    let mut states = statement.query_map([name], |row| row.get::<_, String>(0))?;
    let Some(state) = states.next() else {
        return Ok(None);
    };
    let life: Life = serde_json::from_str(&state?)?;
    let (known, around) = (life.engine.scent_count(), life.world.scent_count());
    if known != around {
        return Err(format!("{name} knows {known} scents and its world has {around}").into());
    }
    Ok(Some(life))
}

fn reserve(conn: &Connection, count: u64) -> Result<u64, Error> {
    let next: i64 = conn.query_row(
        "UPDATE id_counter SET next = next + ?1 RETURNING next",
        [count as i64],
        |row| row.get(0),
    )?;
    Ok(next as u64 - count)
}
