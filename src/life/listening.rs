//! A body of several cells. Each smells a part of the world, says something about it to the others, listens to
//! some of them, and pushes. What to say, whom to listen to, and where to push are all learned.
//!
//! A cell hears all the others through the same links, as if they were one: they are understood only if they
//! speak alike.

use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::base::engine::SIZE;
use crate::life::attention::{Choice, Gate, HEED, mixed};
use crate::life::nerves::{FADING, Memory, Nerves, PLASTICITY, Plasticity};
use crate::speech::gestures::{INERTIA, REACH, SPEED, Shore};

/// Whom a cell listens to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hears {
    All,
    Itself,
    /// Each cell learns whom to listen to, moment by moment.
    Learned(Gate),
    /// Those that smell what feeds, given by hand. The others are let through this much.
    Told(f32),
}

/// What a cell says. It speaks as loud as what it smells is strong.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Says {
    /// Which of its compounds release a packet is learned.
    Learned(Plasticity),
    /// What it smells, as it is.
    Smells,
}

/// What happens at half-life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Nothing,
    /// No moment keeps its food.
    Change,
    /// The first cell to smell each kind dies: it says nothing and does not push.
    Death,
    /// The same cells say anything, as loud as they can.
    Sickness,
    /// The first cells to smell what feeds at some moment exchange their voices: each speaks as another did. The
    /// second ones, in a body of 16, keep theirs.
    Swap,
    /// The second ones do the same.
    SwapAll,
    /// The same cells speak as those of another body, as old and as skilled.
    Strangers,
    /// The same, and all cells push as those of the other body.
    Migrants,
}

/// What is no longer learned after half-life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stops {
    Nothing,
    /// Whom to listen to.
    Listening,
    Everything,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub cells: usize,
    pub hears: Hears,
    pub says: Says,
    pub pushes: Plasticity,
    pub event: Event,
    /// If so, each cell hears each other through links of their own: they need not speak alike.
    pub apart: bool,
    /// If so, cells speak and hear through links of their own for each moment.
    pub rote: bool,
    /// Cells that push: the first ones.
    pub pushers: usize,
    /// If so, a cell learns to speak only as much as it is listened to.
    pub echo: bool,
    pub stops: Stops,
}

/// The best of those tried on practice seeds, for a body of 8 cells.
pub const VOICES: Plasticity = Plasticity {
    rate: 12.0,
    trace: 0.8,
    memory: LASTING,
    ..PLASTICITY
};
pub const EARS: Plasticity = Plasticity {
    rate: 1.0,
    newborn: 1.0,
    ..VOICES
};
pub const LISTENS: Gate = Gate {
    rate: 0.15,
    least: 0.1,
    ..HEED
};
/// Ten times slower to fade than in a body that learns only to walk.
const LASTING: Memory = Memory {
    forgetting: 0.0001,
    ..FADING
};

pub fn body(cells: usize) -> Body {
    Body {
        cells,
        hears: Hears::Learned(LISTENS),
        says: Says::Learned(VOICES),
        pushes: EARS,
        event: Event::Nothing,
        stops: Stops::Nothing,
        apart: false,
        rote: false,
        pushers: cells,
        echo: true,
    }
}

/// Kinds of things. One only feeds at a time.
pub const KINDS: usize = 8;
const THINGS: usize = 4;
pub const MOMENTS: usize = 4;
/// How long a moment lasts.
const LASTS: usize = 500;
/// How loud a voice is beside the mean of what the cell smells. At most 1.
const LOUD: f32 = 8.0;
/// How loud a sick cell may be. Its mean is about that of a cell close to a thing.
const LOUDEST: f32 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// For each period.
    pub meals: Vec<u32>,
    /// For each period, the mean share of the cells that smell what feeds in what cells let through.
    pub heeded: Vec<f32>,
    /// How alike the cells below speak, from -1 to 1. 0 if they have nothing in common.
    pub alike: f32,
    /// How the first cell to smell the food of each moment, before any change, speaks at the end.
    pub voices: Vec<Nerves>,
    /// The same as `alike` for what these voices make the body do: from the side of a thing to that of the push.
    /// It adds up all ears, so it means little if they are apart or change with the moment.
    pub understood: f32,
    pub movers: Vec<Nerves>,
    pub links: usize,
}

/// What can be seen at one step.
pub struct Scene<'a> {
    pub at: (f32, f32),
    pub things: &'a [Vec<(f32, f32)>],
    pub feeds: usize,
    /// `[listener][speaker]`, from 0 to 1.
    pub open: &'a [Vec<f32>],
    /// `[speaker]`: what it says to all.
    pub said: &'a [[f32; SIZE]],
    pub fed: u32,
}

/// The kinds that each cell smells.
pub fn noses(cells: usize) -> Vec<Vec<usize>> {
    match cells < KINDS {
        true => (0..cells)
            .map(|cell| (cell..KINDS).step_by(cells).collect())
            .collect(),
        false => (0..cells).map(|cell| vec![cell % KINDS]).collect(),
    }
}

/// What the side of a thing changes in each packet, for each kind that this cell smells: a thing on one side is
/// smelled as a wave around the cell.
fn codes(voice: &Nerves) -> impl Iterator<Item = [[f32; 2]; SIZE]> {
    voice.links().iter().map(|links| {
        std::array::from_fn(|to| {
            let mut code = [0.0; 2];
            for (from, row) in links.iter().enumerate() {
                let (sin, cos) = (TAU * from as f32 / SIZE as f32).sin_cos();
                code[0] += sin * row[to];
                code[1] += cos * row[to];
            }
            code
        })
    })
}

/// Mean cosine of all pairs.
fn alike(codes: Vec<Vec<f32>>) -> f32 {
    let cosine = |a: &[f32], b: &[f32]| {
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        dot(a, b) / (dot(a, a) * dot(b, b)).sqrt().max(1e-6)
    };
    let (mut sum, mut pairs) = (0.0, 0);
    for (i, a) in codes.iter().enumerate() {
        for b in &codes[..i] {
            sum += cosine(a, b);
            pairs += 1;
        }
    }
    sum / pairs.max(1) as f32
}

/// How alike voices are, packet by packet.
fn said_alike(voices: &[Nerves]) -> f32 {
    let codes = voices.iter().flat_map(codes);
    alike(codes.map(|code| code.concat()).collect())
}

/// How alike voices are once heard by all ears: from the side of a thing to the side where the body is pushed.
fn understood(voices: &[Nerves], movers: &[Nerves]) -> f32 {
    let mut ways = [[0.0f32; 2]; SIZE];
    for links in movers.iter().flat_map(|mover| mover.links()) {
        for (way, row) in ways.iter_mut().zip(links) {
            for (to, link) in row.iter().enumerate() {
                let (sin, cos) = (TAU * to as f32 / SIZE as f32).sin_cos();
                way[0] += sin * link;
                way[1] += cos * link;
            }
        }
    }
    let heard = voices.iter().flat_map(codes).map(|code| {
        let mut heard = vec![0.0; 4];
        for (code, way) in code.iter().zip(&ways) {
            for i in 0..4 {
                heard[i] += code[i / 2] * way[i % 2];
            }
        }
        heard
    });
    alike(heard.collect())
}

/// Nothing for the moments that are not now.
pub(crate) fn by_moment(felt: &[[f32; SIZE]], moment: usize) -> Vec<[f32; SIZE]> {
    (0..MOMENTS)
        .flat_map(|one| {
            let now = f32::from(one == moment);
            felt.iter().map(move |felt| felt.map(|felt| now * felt))
        })
        .collect()
}

fn unseen(_: Scene) {}

impl Body {
    pub fn live(
        &self,
        land: &Shore,
        seed: u64,
        (periods, period): (usize, usize),
        mut watch: impl FnMut(Scene),
    ) -> Told {
        assert!((periods * period).is_multiple_of(2));
        let cells = self.cells;
        let sets = if self.rote { MOMENTS } else { 1 };
        let mut world = StdRng::seed_from_u64(seed);
        let mut rng = StdRng::seed_from_u64(world.random());
        let mut calendar = StdRng::seed_from_u64(world.random());
        let mut foods: Vec<usize> = (0..KINDS).collect();
        foods.shuffle(&mut world);
        let mut things: Vec<Vec<(f32, f32)>> = (0..KINDS)
            .map(|_| (0..THINGS).map(|_| land.somewhere(&mut world)).collect())
            .collect();
        let noses = noses(cells);
        let mut voices: Vec<Nerves> = match self.says {
            Says::Learned(p) => noses
                .iter()
                .map(|nose| Nerves::new(p, nose.len() * sets, &mut rng))
                .collect(),
            Says::Smells => Vec::new(),
        };
        let ears = if self.apart { cells } else { 1 };
        let mut movers: Vec<Nerves> = (0..cells)
            .map(|_| Nerves::new(self.pushes, ears * sets, &mut rng))
            .collect();
        let mut gates: Vec<Choice> = match self.hears {
            Hears::Learned(p) => (0..cells).map(|_| Choice::new(p, MOMENTS, cells)).collect(),
            _ => Vec::new(),
        };
        let mut open: Vec<Vec<f32>> = (0..cells)
            .map(|cell| match self.hears {
                Hears::Itself => (0..cells).map(|c| f32::from(c == cell)).collect(),
                _ => vec![1.0; cells],
            })
            .collect();
        let speaks: usize = noses.iter().map(Vec::len).sum();
        let mut told = Told {
            meals: vec![0; periods],
            heeded: vec![0.0; periods],
            alike: 0.0,
            voices: Vec::new(),
            understood: 0.0,
            movers: Vec::new(),
            links: (cells * ears + if voices.is_empty() { 0 } else { speaks }) * sets * SIZE * SIZE
                + gates.len() * MOMENTS * cells,
        };
        let mut at = (land.side / 2.0, land.side / 2.0);
        let mut moving = (0.0f32, 0.0f32);
        let mut moment = 0;
        for step in 0..periods * period {
            let now = step / period;
            let late = 2 * step >= periods * period;
            if step % LASTS == 0 {
                moment = calendar.random_range(0..MOMENTS);
            }
            if 2 * step == periods * period && !voices.is_empty() {
                // The first cell to smell each food.
                let first = |food: usize| food % cells.min(KINDS);
                match self.event {
                    Event::Swap | Event::SwapAll => {
                        let twins = cells >= 2 * KINDS && self.event == Event::SwapAll;
                        for pair in foods[..MOMENTS].windows(2) {
                            let (a, b) = (first(pair[0]), first(pair[1]));
                            voices.swap(a, b);
                            if twins {
                                voices.swap(KINDS + a, KINDS + b);
                            }
                        }
                    }
                    Event::Strangers | Event::Migrants => {
                        assert!(periods.is_multiple_of(2), "as old");
                        let alone = Body {
                            event: Event::Nothing,
                            stops: Stops::Nothing,
                            ..*self
                        };
                        let other = alone.live(land, !seed, (periods / 2, period), unseen);
                        for (&food, voice) in foods.iter().zip(other.voices) {
                            voices[first(food)] = voice;
                        }
                        if self.event == Event::Migrants {
                            movers = other.movers;
                        }
                    }
                    _ => {}
                }
            }
            let feeds = match late && self.event == Event::Change {
                // The other half of the kinds.
                true => foods[MOMENTS + moment],
                false => foods[moment],
            };
            let hurt = |cell: usize| late && cell < KINDS.min(cells);
            let dead = |cell: usize| self.event == Event::Death && hurt(cell);
            let sick = |cell: usize| self.event == Event::Sickness && hurt(cell);
            let mut fed = 0;
            for (kind, things) in things.iter_mut().enumerate() {
                for thing in things {
                    let (x, y) = land.toward(at, *thing);
                    if x.hypot(y) <= REACH {
                        *thing = land.somewhere(&mut world);
                        fed += u32::from(kind == feeds);
                    }
                }
            }
            told.meals[now] += fed;
            // All cells share what the body eats, and nothing else about it.
            let reward = fed as f32;
            if !(late && self.stops == Stops::Everything) {
                for (cell, voice) in voices.iter_mut().enumerate() {
                    let heard = open.iter().map(|open| open[cell]).sum::<f32>() / cells as f32;
                    voice.reward(if self.echo { reward * heard } else { reward });
                }
                movers.iter_mut().for_each(|mover| mover.reward(reward));
            }
            if !late || self.stops == Stops::Nothing {
                let satiety = self.pushes.satiety;
                gates.iter_mut().for_each(|g| g.reward(reward, satiety));
            }

            let smells: Vec<[f32; SIZE]> =
                things.iter().map(|things| land.smell(at, things)).collect();
            let said: Vec<[f32; SIZE]> = (0..cells)
                .map(|cell| {
                    let felt: Vec<[f32; SIZE]> =
                        noses[cell].iter().map(|&kind| smells[kind]).collect();
                    let all = mixed(&felt);
                    let loud = (LOUD * all.iter().sum::<f32>() / SIZE as f32).min(1.0);
                    let sensed = match self.rote {
                        true => by_moment(&felt, moment),
                        false => felt,
                    };
                    let mut packets = |loud: f32| {
                        voices[cell]
                            .act(&sensed, &mut rng)
                            .map(|out| loud * f32::from(out))
                    };
                    let says = match self.says {
                        Says::Learned(_) => packets(loud),
                        Says::Smells => all,
                    };
                    if dead(cell) {
                        [0.0; SIZE]
                    } else if sick(cell) {
                        std::array::from_fn(|_| rng.random_range(0.0..LOUDEST))
                    } else {
                        says
                    }
                })
                .collect();

            match self.hears {
                Hears::Learned(_) => {
                    for (gate, open) in gates.iter_mut().zip(&mut open) {
                        open.copy_from_slice(gate.choose(moment, &said, &mut rng));
                    }
                }
                Hears::Told(others) => {
                    let one = noses
                        .iter()
                        .map(|nose| if nose.contains(&feeds) { 1.0 } else { others })
                        .collect();
                    open.fill(one);
                }
                _ => {}
            }
            watch(Scene {
                at,
                things: &things,
                feeds,
                open: &open,
                said: &said,
                fed,
            });
            let mut push = (0.0, 0.0);
            let alive = (0..cells).filter(|&cell| !dead(cell)).count();
            for cell in 0..cells {
                let open = &open[cell];
                let right: f32 = (0..cells)
                    .filter(|&c| noses[c].contains(&feeds))
                    .map(|c| open[c])
                    .sum();
                if dead(cell) {
                    continue;
                }
                told.heeded[now] += right / open.iter().sum::<f32>().max(1e-6) / alive as f32;
                let each = said.iter().zip(open);
                let mut heard: Vec<[f32; SIZE]> = each
                    .map(|(said, open)| said.map(|said| open * said))
                    .collect();
                if !self.apart {
                    heard = vec![mixed(&heard)];
                }
                if self.rote {
                    heard = by_moment(&heard, moment);
                }
                if cell >= self.pushers {
                    continue;
                }
                let pushes = movers[cell].act(&heard, &mut rng);
                for place in (0..SIZE).filter(|&place| pushes[place]) {
                    let (sin, cos) = (TAU * place as f32 / SIZE as f32).sin_cos();
                    push = (push.0 + cos, push.1 + sin);
                }
            }
            let kept = |old: f32, new: f32| INERTIA * old + (1.0 - INERTIA) * new;
            moving = (kept(moving.0, push.0), kept(moving.1, push.1));
            let slowed = SPEED / moving.0.hypot(moving.1).max(SPEED);
            at.0 = (at.0 + slowed * moving.0).rem_euclid(land.side);
            at.1 = (at.1 + slowed * moving.1).rem_euclid(land.side);
        }
        if !voices.is_empty() {
            told.voices = foods[..MOMENTS]
                .iter()
                .map(|food| voices[food % cells.min(KINDS)].clone())
                .collect();
            told.alike = said_alike(&told.voices);
            told.understood = understood(&told.voices, &movers);
        }
        told.movers = movers;
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::in_parallel;
    use crate::speech::gestures::shore;

    const LIFE: (usize, usize) = (4, 10_000);

    /// Meals of each period, over a few lives.
    fn meals(body: Body, life: (usize, usize)) -> Vec<u32> {
        let seeds: Vec<u64> = (796_000..796_006).collect();
        let lives = in_parallel(&seeds, |&seed| body.live(&shore(), seed, life, |_| {}));
        (0..life.0)
            .map(|period| lives.iter().map(|told| told.meals[period]).sum())
            .collect()
    }

    #[test]
    fn cells_share_out_the_world() {
        assert_eq!(noses(4)[1], [1, 5]);
        assert_eq!(noses(8)[7], [7]);
        assert_eq!(noses(16)[9], [1]);
        for cells in [1, 4, 8, 16] {
            let mut smelled: Vec<usize> = noses(cells).concat();
            smelled.sort();
            smelled.dedup();
            assert_eq!(smelled.len(), KINDS);
        }
    }

    #[test]
    fn cells_learn_to_speak_and_whom_to_listen_to() {
        let last = |body: Body| meals(body, LIFE)[3];
        let learned = last(body(8));
        let with = |hears| last(Body { hears, ..body(8) });
        assert!(learned > 2 * with(Hears::All));
        assert!(learned > 4 * with(Hears::Itself));
    }

    #[test]
    fn cells_that_hear_alike_choose_alike() {
        let mut heeds = false;
        body(8).live(&shore(), 1, (2, 5_000), |scene| {
            assert!(scene.open.iter().all(|open| *open == scene.open[0]));
            heeds |= scene.open[0].contains(&0.1);
        });
        assert!(heeds);
    }

    #[test]
    fn the_dead_are_silent_and_the_sick_are_loud() {
        for (event, loud) in [(Event::Death, false), (Event::Sickness, true)] {
            let hurt = Body { event, ..body(16) };
            let mut step = 0;
            let mut changed = false;
            hurt.live(&shore(), 1, (2, 1_000), |scene| {
                if step >= 1_000 {
                    let of = |said: &[f32; SIZE]| said.iter().sum::<f32>();
                    for said in &scene.said[..KINDS] {
                        assert_eq!(of(said) > 1.0, loud);
                    }
                    changed = true;
                }
                step += 1;
            });
            assert!(changed);
            let long = |body: Body| body.live(&shore(), 1, (2, 1_000), |_| {}).meals[0];
            assert_eq!(long(hurt), long(body(16)));
        }
    }

    #[test]
    fn those_who_are_heard_by_the_same_ears_speak_the_same_language() {
        let after = |apart, event| {
            let stops = Stops::Everything;
            let body = Body {
                apart,
                event,
                stops,
                ..body(8)
            };
            let meals = meals(body, (4, 15_000));
            meals[2] + meals[3]
        };
        assert!(4 * after(false, Event::Swap) > 3 * after(false, Event::Nothing));
        assert!(2 * after(true, Event::Swap) < after(true, Event::Nothing));
    }

    #[test]
    fn who_no_longer_learns_whom_to_listen_to_is_lost_when_foods_change() {
        let event = Event::Change;
        let learns = Body { event, ..body(8) };
        let stops = Body {
            stops: Stops::Listening,
            ..learns
        };
        let life = (4, 15_000);
        assert!(meals(learns, life)[3] > 2 * meals(stops, life)[3]);
    }

    #[test]
    fn likeness_goes_from_one_to_minus_one() {
        let links = |sign: f32| {
            let row = |from| std::array::from_fn(|to| if from == to { sign } else { 0.0 });
            Nerves::inborn(VOICES, vec![std::array::from_fn(row)])
        };
        assert!((said_alike(&[links(1.0), links(2.0)]) - 1.0).abs() < 1e-5);
        assert!((said_alike(&[links(1.0), links(-1.0)]) + 1.0).abs() < 1e-5);
    }

    #[test]
    fn ears_that_ignore_a_difference_understand_the_same() {
        // Both voices tell the side, one in the first half of the packets and one in the second.
        let voice = |half: usize| {
            let row = |from: usize| {
                std::array::from_fn(|to| {
                    let way = TAU * (from as f32 / SIZE as f32 - (to % 6) as f32 / 6.0);
                    if to / 6 == half { way.cos() } else { 0.0 }
                })
            };
            Nerves::inborn(VOICES, vec![std::array::from_fn(row)])
        };
        let ears = |from: usize| {
            std::array::from_fn(|to| (TAU * ((from % 6) as f32 / 6.0 - to as f32 / 12.0)).cos())
        };
        let mover = Nerves::inborn(EARS, vec![std::array::from_fn(ears)]);
        let voices = [voice(0), voice(1)];
        assert!(said_alike(&voices).abs() < 1e-3);
        assert!(understood(&voices, &[mover]) > 0.99);
    }

    #[test]
    fn nothing_is_learned_once_all_stops() {
        let links = |nerves: &[Nerves]| -> Vec<Vec<_>> {
            nerves.iter().map(|one| one.links().to_vec()).collect()
        };
        let until = body(8).live(&shore(), 1, (1, 6_000), |_| {});
        for (stops, same) in [(Stops::Everything, true), (Stops::Listening, false)] {
            let body = Body { stops, ..body(8) };
            // For each food, what is let through after half-life.
            let mut open: Vec<Option<Vec<f32>>> = vec![None; KINDS];
            let mut step = 0;
            let after = body.live(&shore(), 1, (2, 6_000), |scene| {
                if step >= 6_000 {
                    let before = open[scene.feeds].get_or_insert(scene.open[0].clone());
                    assert_eq!(*before, scene.open[0]);
                }
                step += 1;
            });
            assert_eq!(links(&after.voices) == links(&until.voices), same);
            assert_eq!(links(&after.movers) == links(&until.movers), same);
        }
    }

    #[test]
    fn strangers_are_not_understood_unless_they_come_with_their_ears() {
        let after = |event| {
            let stops = Stops::Everything;
            let body = Body {
                event,
                stops,
                ..body(8)
            };
            let meals = meals(body, (4, 15_000));
            meals[2] + meals[3]
        };
        let usual = after(Event::Nothing);
        assert!(2 * after(Event::Strangers) < usual);
        assert!(3 * after(Event::Migrants) > 2 * usual);
    }

    #[test]
    fn the_dead_do_not_push() {
        // All 8 die.
        let dead = Body {
            event: Event::Death,
            ..body(8)
        };
        let mut places = Vec::new();
        dead.live(&shore(), 1, (2, 1_000), |scene| places.push(scene.at));
        assert_ne!(places[900], places[999]);
        assert_eq!(places[1_900], places[1_999]);
    }

    #[test]
    fn those_told_listen_to_the_right_cells() {
        let told = Body {
            hears: Hears::Told(0.1),
            event: Event::Death,
            ..body(16)
        };
        let lives = told.live(&shore(), 1, (2, 1_000), |scene| {
            for (cell, open) in scene.open[0].iter().enumerate() {
                let right = cell % KINDS == scene.feeds;
                assert_eq!(*open, if right { 1.0 } else { 0.1 });
            }
        });
        for heeded in lives.heeded {
            assert!((heeded / 1_000.0 - 2.0 / 3.4).abs() < 1e-3);
        }
    }

    #[test]
    fn foods_that_change_never_fed_before() {
        let body = Body {
            event: Event::Change,
            ..body(8)
        };
        let mut fed = [[false; KINDS]; 2];
        let mut step = 0;
        body.live(&shore(), 1, (2, 10_000), |scene| {
            fed[step / 10_000][scene.feeds] = true;
            step += 1;
        });
        assert!((0..KINDS).all(|kind| !(fed[0][kind] && fed[1][kind])));
    }

    #[test]
    fn smells_may_be_passed_on_as_they_are() {
        let body = Body {
            says: Says::Smells,
            ..body(8)
        };
        body.live(&shore(), 1, (2, 100), |scene| {
            for (said, things) in scene.said.iter().zip(scene.things) {
                assert_eq!(*said, shore().smell(scene.at, things));
            }
        });
    }

    #[test]
    fn cells_that_may_not_push_leave_the_body_still() {
        let still = Body {
            pushers: 0,
            ..body(8)
        };
        let start = shore().side / 2.0;
        still.live(&shore(), 1, (2, 100), |scene| {
            assert_eq!(scene.at, (start, start))
        });
    }

    #[test]
    fn one_cell_of_each_pair_or_both_exchange_their_voices() {
        let mut said = Vec::new();
        for event in [Event::Nothing, Event::Swap, Event::SwapAll] {
            let stops = Stops::Everything;
            let body = Body {
                event,
                stops,
                ..body(16)
            };
            let mut last = Vec::new();
            let mut step = 0;
            body.live(&shore(), 1, (2, 20_000), |scene| {
                // The first words after the exchange: the smells are still the same.
                if step == 20_000 {
                    last = scene.said.to_vec();
                }
                step += 1;
            });
            said.push(last);
        }
        let differ = |a: usize, b: usize, cells: std::ops::Range<usize>| {
            said[a][cells.clone()] != said[b][cells]
        };
        assert!(differ(0, 1, 0..KINDS) && !differ(0, 1, KINDS..16));
        assert!(!differ(1, 2, 0..KINDS) && differ(1, 2, KINDS..16));
    }

    #[test]
    fn links_are_counted() {
        let links = |body: Body| body.live(&shore(), 1, (2, 10), |_| {}).links;
        assert_eq!(links(body(8)), 16 * SIZE * SIZE + 8 * 4 * 8);
        assert_eq!(links(body(4)), 12 * SIZE * SIZE + 4 * 4 * 4);
        let apart = Body {
            apart: true,
            ..body(8)
        };
        let rote = Body {
            rote: true,
            ..apart
        };
        assert_eq!(links(rote), 4 * 72 * SIZE * SIZE + 8 * 4 * 8);
        assert_eq!(links(apart), 72 * SIZE * SIZE + 8 * 4 * 8);
    }

    #[test]
    fn learning_to_speak_only_as_much_as_one_is_heard_helps() {
        let of = |echo| Body { echo, ..body(8) };
        let life = (2, 15_000);
        assert!(meals(of(true), life)[1] > meals(of(false), life)[1]);
    }
}
