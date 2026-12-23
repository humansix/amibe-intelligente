//! Sauvegarde SQLite. Un seul thread possède la connexion : rusqlite est bloquant,
//! et regrouper les écritures dans une transaction évite un accès disque par composé.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc;

use rusqlite::{Connection, params};
use tokio::sync::oneshot;

use crate::body::Body;
use crate::signals::CompoundId;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
type Reply<T> = oneshot::Sender<Result<T, Error>>;

const SCHEMA_VERSION: i64 = 1;
const MAX_BATCH: usize = 10_000;

enum Command {
    Save {
        amibe: String,
        body: Box<Body>,
    },
    Load {
        amibe: String,
        reply: Reply<Vec<Body>>,
    },
    ReserveIds {
        count: u64,
        reply: Reply<u64>,
    },
    Flush {
        reply: Reply<()>,
    },
}

/// Accès à la base. Se clone librement ; le thread s'arrête avec le dernier clone.
#[derive(Clone)]
pub struct Store {
    tx: mpsc::Sender<Command>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let conn = Connection::open(path)?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version != 0 && version != SCHEMA_VERSION {
            return Err(format!("base en version {version}, attendue : {SCHEMA_VERSION}").into());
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

    /// Demande une sauvegarde, sans attendre. Une erreur éventuelle ressort au prochain `flush`.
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

    /// Réserve `count` identifiants consécutifs et renvoie le premier.
    pub async fn reserve_ids(&self, count: u64) -> Result<u64, Error> {
        self.ask(|reply| Command::ReserveIds { count, reply }).await
    }

    /// Attend que tout ce qui a été demandé soit écrit.
    pub async fn flush(&self) -> Result<(), Error> {
        self.ask(|reply| Command::Flush { reply }).await
    }

    fn send(&self, command: Command) -> Result<(), Error> {
        self.tx
            .send(command)
            .map_err(|_| "le thread SQLite est arrêté".into())
    }

    async fn ask<T>(&self, command: impl FnOnce(Reply<T>) -> Command) -> Result<T, Error> {
        let (reply, answer) = oneshot::channel();
        self.send(command(reply))?;
        answer.await?
    }
}

type Pending = HashMap<CompoundId, (String, Box<Body>)>;

fn run(mut conn: Connection, rx: mpsc::Receiver<Command>) {
    let mut failure: Option<Error> = None;
    while let Ok(first) = rx.recv() {
        // Prend tout ce qui attend déjà ; seul le dernier état de chaque composé compte.
        let mut pending = Pending::new();
        let batch = std::iter::once(first).chain(std::iter::from_fn(|| rx.try_recv().ok()));
        for command in batch.take(MAX_BATCH) {
            match command {
                Command::Save { amibe, body } => {
                    pending.insert(body.id, (amibe, body));
                    continue;
                }
                // Toute autre commande doit voir les sauvegardes demandées avant elle.
                _ => write(&mut conn, &mut pending, &mut failure),
            }
            match command {
                Command::Save { .. } => unreachable!(),
                Command::Load { amibe, reply } => drop(reply.send(load(&conn, &amibe))),
                Command::ReserveIds { count, reply } => drop(reply.send(reserve(&conn, count))),
                Command::Flush { reply } => drop(reply.send(failure.take().map_or(Ok(()), Err))),
            }
        }
        write(&mut conn, &mut pending, &mut failure);
    }
}

fn write(conn: &mut Connection, pending: &mut Pending, failure: &mut Option<Error>) {
    if pending.is_empty() {
        return;
    }
    if let Err(error) = try_write(conn, pending) {
        eprintln!("sauvegarde impossible : {error}");
        *failure = Some(error);
    }
    pending.clear();
}

fn try_write(conn: &mut Connection, pending: &Pending) -> Result<(), Error> {
    let tx = conn.transaction()?;
    {
        let mut statement = tx.prepare_cached(
            "INSERT INTO compounds (id, amibe, energy, clock, state) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (id) DO UPDATE SET amibe = excluded.amibe, energy = excluded.energy,
                 clock = excluded.clock, state = excluded.state, saved_at = CURRENT_TIMESTAMP",
        )?;
        for (amibe, body) in pending.values() {
            statement.execute(params![
                body.id.0 as i64,
                amibe,
                body.energy,
                body.clock as i64,
                serde_json::to_string(body)?
            ])?;
        }
    }
    Ok(tx.commit()?)
}

fn load(conn: &Connection, amibe: &str) -> Result<Vec<Body>, Error> {
    let mut statement = conn.prepare("SELECT state FROM compounds WHERE amibe = ?1 ORDER BY id")?;
    let states = statement.query_map([amibe], |row| row.get::<_, String>(0))?;
    states
        .map(|state| Ok(serde_json::from_str(&state?)?))
        .collect()
}

fn reserve(conn: &Connection, count: u64) -> Result<u64, Error> {
    let next: i64 = conn.query_row(
        "UPDATE id_counter SET next = next + ?1 RETURNING next",
        [count as i64],
        |row| row.get(0),
    )?;
    Ok(next as u64 - count)
}
