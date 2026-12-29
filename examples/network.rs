//! Experiment: does the soup still work between two programs linked by TCP?
//!
//!     cargo run --release --example network -- [first seed]
//!
//! The program starts a second copy of itself. Each holds half of every colony, and both live at full
//! speed without waiting for each other. Everything stays on this machine (127.0.0.1).
//! Protocol and results: `docs/experiments.md`.

use std::time::Duration;

use amibe_intelligente::base::link::{self, Frame};
use amibe_intelligente::lab::{free_living, in_parallel};
use amibe_intelligente::life::body::Physiology;
use amibe_intelligente::life::organism::{Birth, Organism, OrganismMsg, live};
use amibe_intelligente::storage::persistence::{Error, Store};
use amibe_intelligente::worlds::soup::{Circles, Colony, Soup};
use amibe_intelligente::worlds::tank::{Tank, TankMsg, Tanks};
use amibe_intelligente::worlds::world::{Scents, World};
use ractor::Actor;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

const COLONIES: u64 = 100;
const HALF: u64 = 4;
const LIMIT: u64 = 5_000;

// Notes between the two programs.
const PREPARE: u8 = 0;
const READY: u8 = 1;
const GO: u8 = 2;
const RESULTS: u8 = 3;

#[derive(Clone, Copy, PartialEq)]
enum Reach {
    Silent,
    /// Lessons stay inside each program.
    Program,
    Network,
}

const REACHES: [(Reach, &str); 3] = [
    (Reach::Silent, "silent"),
    (Reach::Program, "soup inside each program"),
    (Reach::Network, "soup across the network"),
];

/// Age, death, food, poison, then lessons, total and maximum delay, for near and far lessons.
const NUMBERS: usize = 10;
type Row = [u64; NUMBERS];

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [role, address] = args.as_slice()
        && role == "second"
    {
        return second(address).await;
    }
    let first_seed: u64 = args.first().map_or(Ok(40_000), |s| s.parse())?;
    // An experiment of a few seconds: if it hangs, the two programs must not stay behind.
    tokio::time::timeout(Duration::from_secs(100), first(first_seed)).await?
}

fn physiology() -> Physiology {
    Physiology {
        surprise: 1.0,
        ..free_living()
    }
}

struct Machine {
    store: Store,
    tanks: Tanks,
    link: UnboundedSender<Frame>,
    notes: UnboundedReceiver<(u8, Vec<u64>)>,
}

impl Machine {
    fn new(stream: TcpStream) -> Result<Self, Error> {
        let (link, mut incoming) = link::open(stream)?;
        let (forward, notes) = unbounded_channel();
        let tanks = Tanks::default();
        let arrivals = tanks.clone();
        tokio::spawn(async move {
            // Ends when the other program closes the link.
            while let Ok(frame) = link::read_frame(&mut incoming).await {
                match frame {
                    Frame::Lessons { colony, lessons } => arrivals.arrive(colony, lessons),
                    Frame::Note { tag, numbers } => {
                        if forward.send((tag, numbers)).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Ok(Self {
            store: Store::open(":memory:")?,
            tanks,
            link,
            notes,
        })
    }

    fn note(&self, tag: u8, numbers: Vec<u64>) -> Result<(), Error> {
        Ok(self.link.send(Frame::Note { tag, numbers })?)
    }

    async fn expect(&mut self, wanted: u8) -> Result<Vec<u64>, Error> {
        match self.notes.recv().await {
            Some((tag, numbers)) if tag == wanted => Ok(numbers),
            other => Err(format!("expected note {wanted}, got {other:?}").into()),
        }
    }

    /// Creates the members `from..from + HALF` of a colony. `run` is a number never used before.
    async fn prepare(&self, run: u32, seed: u64, reach: Reach, from: u64) -> Result<Half, Error> {
        let links = match reach {
            Reach::Network => vec![self.link.clone()],
            _ => vec![],
        };
        let (tank, _) = Actor::spawn(None, Tank, (run, links)).await?;
        let world = |i| World::new(seed * 1_000 + i, Scents::Informative);
        let answer = world(0).answer_index();
        let mut members = Vec::new();
        for i in from..from + HALF {
            let birth = Birth {
                seed: seed * 1_000 + i,
                scents: Scents::Informative,
                physiology: physiology(),
                swapped: world(i).answer_index() != answer,
            };
            let name = format!("{run} {i}");
            let (organism, _) = Organism::awaken(&name, self.store.clone(), birth).await?;
            if reach != Reach::Silent {
                let organism = organism.clone();
                ractor::call!(tank, |done| TankMsg::Join { organism, done })?;
            }
            members.push(organism);
        }
        self.tanks.insert(run, tank.clone());
        Ok(Half { run, tank, members })
    }

    async fn live(&self, half: Half) -> Result<Vec<Row>, Error> {
        let lives: Vec<_> = half
            .members
            .iter()
            .cloned()
            .map(|member| {
                tokio::spawn(async move {
                    let life = live(&member, LIMIT).await?;
                    let [near, far] = ractor::call!(member, OrganismMsg::Delays)?;
                    member.stop(None);
                    let mut row = [0; NUMBERS];
                    row[..4].copy_from_slice(&[life.age, life.died.into(), life.food, life.poison]);
                    row[4..7].copy_from_slice(&[near.lessons, near.total_delay, near.max_delay]);
                    row[7..].copy_from_slice(&[far.lessons, far.total_delay, far.max_delay]);
                    Ok::<Row, Error>(row)
                })
            })
            .collect();
        let mut rows = Vec::new();
        for life in lives {
            rows.push(life.await??);
        }
        self.tanks.remove(half.run);
        half.tank.stop(None);
        Ok(rows)
    }
}

struct Half {
    run: u32,
    tank: ractor::ActorRef<TankMsg>,
    members: Vec<ractor::ActorRef<OrganismMsg>>,
}

async fn second(address: &str) -> Result<(), Error> {
    let mut machine = Machine::new(TcpStream::connect(address).await?)?;
    while let Some((tag, numbers)) = machine.notes.recv().await {
        let (PREPARE, [run, seed, reach]) = (tag, numbers.as_slice()) else {
            return Err(format!("unexpected note {tag}").into());
        };
        let reach = REACHES[*reach as usize].0;
        let half = machine.prepare(*run as u32, *seed, reach, HALF).await?;
        machine.note(READY, vec![])?;
        machine.expect(GO).await?;
        let rows = machine.live(half).await?;
        machine.note(RESULTS, rows.into_iter().flatten().collect())?;
    }
    Ok(())
}

async fn first(first_seed: u64) -> Result<(), Error> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let mut other = tokio::process::Command::new(std::env::current_exe()?)
        .args(["second", &listener.local_addr()?.to_string()])
        .kill_on_drop(true)
        .spawn()?;
    let mut machine = Machine::new(listener.accept().await?.0)?;

    let mut results: [Vec<Row>; 3] = Default::default();
    let mut run = 0;
    for seed in first_seed..first_seed + COLONIES {
        for (index, (reach, _)) in REACHES.into_iter().enumerate() {
            machine.note(PREPARE, vec![run.into(), seed, index as u64])?;
            let half = machine.prepare(run, seed, reach, 0).await?;
            machine.expect(READY).await?;
            machine.note(GO, vec![])?;
            results[index].extend(machine.live(half).await?);
            let numbers = machine.expect(RESULTS).await?;
            results[index].extend(numbers.as_chunks::<NUMBERS>().0);
            run += 1;
        }
    }
    other.kill().await?;

    println!("{COLONIES} colonies of 4 + 4 amibes in two programs (seeds from {first_seed})");
    println!(
        "{:<28}{:>8}{:>14}{:>7}{:>26}{:>26}",
        "", "alive", "dead by 1000", "food", "near delay mean / max", "far delay mean / max"
    );
    for ((_, name), rows) in REACHES.iter().zip(&results) {
        report(name, rows);
    }

    // The same colonies in the lab, one step at a time.
    let lab = |soup| {
        let colony = Colony {
            size: 2 * HALF as usize,
            physiology: physiology(),
            soup,
            delay: 50,
            strength: 0.5,
            same_meanings: true,
            scents: Scents::Informative,
            circles: Circles::Everyone,
            trip: None,
            volume: None,
            rumination: 0,
            caution: None,
            scrambled: false,
            limit: LIMIT,
        };
        let seeds: Vec<u64> = (first_seed..first_seed + COLONIES).collect();
        let lives = in_parallel(&seeds, |&seed| colony.live(seed));
        let row = |life: amibe_intelligente::lab::Life| {
            let food = life.eaten.iter().filter(|&&food| food).count() as u64;
            let mut row = [0; NUMBERS];
            row[..4].copy_from_slice(&[
                life.age,
                life.died.into(),
                food,
                life.eaten.len() as u64 - food,
            ]);
            row
        };
        lives.into_iter().flatten().map(row).collect::<Vec<Row>>()
    };
    let silent = lab(Soup::Silent);
    report("lab: silent", &silent);
    report("lab: soup, delay 50", &lab(Soup::WithScents));
    let same = silent == results[0];
    println!(
        "\nsilent colonies identical to the lab: {}",
        if same { "yes" } else { "NO" }
    );
    duel("across the network / silent", &results[2], &results[0]);
    duel(
        "across the network / inside each program",
        &results[2],
        &results[1],
    );
    Ok(())
}

fn report(name: &str, rows: &[Row]) {
    let percent = |n: usize| format!("{:.1}%", 100.0 * n as f64 / rows.len() as f64);
    let sum = |column: usize| rows.iter().map(|r| r[column]).sum::<u64>();
    let delay = |first: usize| {
        let max = rows.iter().map(|r| r[first + 2]).max().unwrap_or(0);
        match sum(first) {
            0 => "-".into(),
            lessons => format!("{:.0} / {max}", sum(first + 1) as f64 / lessons as f64),
        }
    };
    println!(
        "{name:<28}{:>8}{:>14}{:>6.0}%{:>26}{:>26}",
        percent(rows.iter().filter(|r| r[1] == 0).count()),
        percent(rows.iter().filter(|r| r[1] == 1 && r[0] <= 1_000).count()),
        100.0 * sum(2) as f64 / (sum(2) + sum(3)).max(1) as f64,
        delay(4),
        delay(7),
    );
}

fn duel(name: &str, a: &[Row], b: &[Row]) {
    let wins = a.iter().zip(b).filter(|(a, b)| a[0] > b[0]).count();
    let losses = a.iter().zip(b).filter(|(a, b)| a[0] < b[0]).count();
    println!("{name}: {wins} amibes live longer, {losses} shorter");
}
