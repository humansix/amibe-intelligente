//! The commons: a world that amibes really share, where they can leave signals for each other.
//!
//! Food and poison grow in patches that do not last, and smell of nothing: only touching finds them. An amibe that touches something may leave a signal there. A signal is a scent like any other,
//! with no meaning of its own: the engine learns what it announces, as it does for every scent.

use std::f32::consts::TAU;

use rand::prelude::*;

use crate::base::engine::{Engine, MAX_SCENTS, SIZE, Sense, What};
use crate::lab::{Life, free_living};
use crate::life::body::Physiology;

const RADIUS: f32 = 3.0;
const REACH: f32 = 4.0;
const SPEED: f32 = 1.0;
const STEERING: f32 = 0.1;
const WANDER: f32 = 0.3;
const FAINTEST: f32 = 0.05;

/// How an amibe chooses the signal it leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speech {
    Silent,
    /// Any signal: it only says that someone touched something.
    Random,
    /// Each amibe is born with its own code and keeps it.
    Private,
    /// Everyone is born using signal 0 for food and signal 1 for poison. They still have to learn what it
    /// means.
    Given,
    /// The signal that, to itself, best announces what it touched. Any of them when several do.
    Invented,
}

/// When an amibe keeps silent although it touched something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Restraint {
    Never,
    /// Before this age, when no signal announces to it what it touched. For invented signals only.
    Patient(u64),
    /// Always before this age.
    Mute(u64),
    /// At any age, with this probability.
    Quiet(f64),
}

#[derive(Debug, Clone, Copy)]
pub struct Commons {
    /// Amibes in the colony.
    pub size: usize,
    pub physiology: Physiology,
    pub speech: Speech,
    /// Different signals that can be left.
    pub signals: usize,
    /// Energy each compound spends to leave a signal.
    pub cost: f32,
    pub limit: u64,
    /// One amibe is replaced by a newborn at this interval, each in turn. The dead are then replaced too.
    pub turnover: Option<u64>,
    pub restraint: Restraint,
    pub land: Land,
}

/// What does not depend on the amibes.
#[derive(Debug, Clone, Copy)]
pub struct Land {
    pub side: f32,
    /// Patches at any time. Each new one is food or poison with equal chance.
    pub patches: usize,
    pub items: usize,
    pub patch_radius: f32,
    /// Steps a patch lasts before another grows elsewhere. Until then, what is eaten grows back in it: food is
    /// never short, only hard to find, so whoever shares a patch loses nothing.
    pub lasts: u64,
    /// Distance over which a signal loses about two thirds of its intensity.
    pub signal_range: f32,
    /// Steps over which a signal loses about two thirds of its intensity.
    pub signal_lasts: f32,
}

/// One amibe, from its birth to its death or to the end.
#[derive(Debug, Clone, PartialEq)]
pub struct Speaker {
    /// Order of birth in the colony, from 0.
    pub number: usize,
    /// Its rank in the colony. A newborn takes the rank of the one it replaces.
    pub rank: usize,
    /// Last step before its birth.
    pub born: u64,
    /// Steps are counted from its birth. `eaten_scents` is empty: nothing smells.
    pub life: Life,
    /// Each signal left: step, whether it touched food, and which signal.
    pub said: Vec<(u64, bool, usize)>,
    /// What each signal announced to it at the end, on average over its compounds.
    pub meanings: Vec<f32>,
}

struct Patch {
    food: bool,
    centre: (f32, f32),
    items: Vec<(f32, f32)>,
}

struct Mark {
    at: (f32, f32),
    signal: usize,
    /// Number of the amibe that left it, unique in the colony's history.
    by: usize,
    left: u64,
}

struct Amibe {
    number: usize,
    engine: Engine,
    rng: StdRng,
    /// Signal for food and for poison, when they are fixed.
    code: Option<[usize; 2]>,
    at: (f32, f32),
    heading: f32,
    speaker: Speaker,
}

impl Default for Land {
    /// Chosen on practice seeds so that a warning can be worth something: see `docs/experiments.md`.
    fn default() -> Self {
        Self {
            side: 120.0,
            patches: 10,
            items: 6,
            patch_radius: 10.0,
            lasts: 1_000,
            signal_range: 15.0,
            signal_lasts: 50.0,
        }
    }
}

/// Physiology for the commons. Finding food takes longer than in the other worlds, so living costs less, and
/// a patch of poison must not kill at once.
pub fn sociable() -> Physiology {
    Physiology {
        surprise: 1.0,
        basal_cost: 0.03,
        fire_cost: 0.0003,
        danger_loss: 20.0,
        ..free_living()
    }
}

impl Land {
    fn toward(&self, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
        let side = self.side;
        let wrap = |d: f32| (d + side / 2.0).rem_euclid(side) - side / 2.0;
        (wrap(b.0 - a.0), wrap(b.1 - a.1))
    }

    fn grow(&self, rng: &mut StdRng) -> Patch {
        let food = rng.random_bool(0.5);
        let centre = (
            rng.random_range(0.0..self.side),
            rng.random_range(0.0..self.side),
        );
        let items = (0..self.items).map(|_| self.sprout(centre, rng)).collect();
        Patch {
            food,
            centre,
            items,
        }
    }

    /// Somewhere in the patch.
    fn sprout(&self, centre: (f32, f32), rng: &mut StdRng) -> (f32, f32) {
        let (sin, cos) = rng.random_range(0.0..TAU).sin_cos();
        let far = self.patch_radius * rng.random_range(0.0f32..1.0).sqrt();
        let wrap = |x: f32| x.rem_euclid(self.side);
        (wrap(centre.0 + far * cos), wrap(centre.1 + far * sin))
    }
}

impl Amibe {
    fn new(colony: &Commons, seed: u64, number: usize, rank: usize, born: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed * 10_000 + 1 + number as u64);
        let code = match colony.speech {
            Speech::Given => Some([0, 1]),
            Speech::Private => {
                let food = rng.random_range(0..colony.signals);
                let other = rng.random_range(1..colony.signals);
                Some([food, (food + other) % colony.signals])
            }
            _ => None,
        };
        let side = colony.land.side;
        Self {
            number,
            engine: Engine::new(colony.physiology, colony.signals),
            code,
            at: (rng.random_range(0.0..side), rng.random_range(0.0..side)),
            heading: rng.random_range(0.0..TAU),
            rng,
            speaker: Speaker {
                number,
                rank,
                born,
                life: Life {
                    age: 0,
                    died: false,
                    eaten: Vec::new(),
                    eaten_at: Vec::new(),
                    eaten_scents: Vec::new(),
                },
                said: Vec::new(),
                meanings: Vec::new(),
            },
        }
    }

    fn meaning(&self, signal: usize) -> f32 {
        self.engine.meaning(signal).iter().sum::<f32>() / SIZE as f32
    }

    /// The signal it leaves on touching food or poison.
    fn choose(&mut self, colony: &Commons, food: bool) -> Option<usize> {
        let signals = colony.signals;
        let age = self.speaker.life.age;
        let (patience, silent) = match colony.restraint {
            Restraint::Never => (0, false),
            Restraint::Patient(until) => (until, false),
            Restraint::Mute(until) => (0, age < until),
            Restraint::Quiet(chance) => (0, self.rng.random_bool(chance)),
        };
        if silent {
            return None;
        }
        match colony.speech {
            Speech::Silent => None,
            Speech::Random => Some(self.rng.random_range(0..signals)),
            Speech::Private | Speech::Given => self.code.map(|code| code[usize::from(!food)]),
            Speech::Invented => {
                let fit = |signal| match food {
                    true => self.meaning(signal),
                    false => -self.meaning(signal),
                };
                let best = (0..signals).map(fit).fold(f32::MIN, f32::max);
                if best <= 0.0 && age < patience {
                    return None;
                }
                let equals: Vec<_> = (0..signals).filter(|&s| fit(s) == best).collect();
                equals.choose(&mut self.rng).copied()
            }
        }
    }

    fn walk(&mut self, side: f32) {
        let wander = self.rng.random_range(-WANDER..WANDER);
        let (mut y, mut x) = (self.heading + wander).sin_cos();
        for (place, force) in self.engine.pushes.iter().enumerate() {
            let (sin, cos) = angle(place).sin_cos();
            x += STEERING * force * cos;
            y += STEERING * force * sin;
        }
        self.heading = y.atan2(x);
        self.at.0 = (self.at.0 + SPEED * self.heading.cos()).rem_euclid(side);
        self.at.1 = (self.at.1 + SPEED * self.heading.sin()).rem_euclid(side);
    }

    fn end(mut self, signals: usize) -> Speaker {
        self.speaker.meanings = (0..signals).map(|s| self.meaning(s)).collect();
        self.speaker
    }
}

fn angle(place: usize) -> f32 {
    TAU * place as f32 / SIZE as f32
}

impl Commons {
    /// Every amibe that lived in the colony, by order of birth. Where, when and what patches grow depends
    /// only on `seed` and `land`; where an item grows back in its patch depends on who ate it.
    pub fn live(&self, seed: u64) -> Vec<Speaker> {
        assert!(self.signals >= 2 && self.signals <= MAX_SCENTS);
        let land = &self.land;
        let mut rng = StdRng::seed_from_u64(seed * 10_000);
        let mut patches: Vec<Patch> = (0..land.patches).map(|_| land.grow(&mut rng)).collect();
        let mut marks: Vec<Mark> = Vec::new();
        let mut births = self.size;
        let mut living: Vec<Option<Amibe>> = (0..self.size)
            .map(|i| Some(Amibe::new(self, seed, i, i, 0)))
            .collect();
        let mut gone: Vec<(usize, Speaker)> = Vec::new();
        let mut senses = Vec::new();

        for step in 1..=self.limit {
            for (i, patch) in patches.iter_mut().enumerate() {
                // Patches do not all end at once.
                let shift = i as u64 * land.lasts / land.patches as u64;
                if (step + shift).is_multiple_of(land.lasts) {
                    *patch = land.grow(&mut rng);
                }
            }
            let age = |mark: &Mark| (step - mark.left) as f32 / land.signal_lasts;
            marks.retain(|mark| age(mark) < 3.0);

            if let Some(every) = self.turnover {
                let oldest = (step.is_multiple_of(every)).then(|| (step / every - 1) as usize);
                for (rank, slot) in living.iter_mut().enumerate() {
                    if slot.is_none() || oldest.is_some_and(|n| n % self.size == rank) {
                        let newborn = Amibe::new(self, seed, births, rank, step - 1);
                        births += 1;
                        if let Some(old) = slot.replace(newborn) {
                            gone.push((old.number, old.end(self.signals)));
                        }
                    }
                }
            }

            for turn in 0..self.size {
                // Nobody is always first.
                let slot = &mut living[(turn + step as usize) % self.size];
                let Some(amibe) = slot else { continue };
                amibe.walk(land.side);
                self.sense(amibe, &marks, step, &mut senses);
                self.touch(amibe, &mut patches, &mut marks, step, &mut senses);
                amibe.engine.step(&senses);
                amibe.speaker.life.age += 1;
                if !amibe.engine.is_alive() {
                    amibe.speaker.life.died = true;
                    if let Some(dead) = slot.take() {
                        gone.push((dead.number, dead.end(self.signals)));
                    }
                }
            }
            if self.turnover.is_none() && living.iter().all(Option::is_none) {
                break;
            }
        }
        let last = living.into_iter().flatten();
        gone.extend(last.map(|a| (a.number, a.end(self.signals))));
        gone.sort_by_key(|(number, _)| *number);
        gone.into_iter().map(|(_, speaker)| speaker).collect()
    }

    /// What each compound smells: the signals of the others.
    fn sense(&self, amibe: &Amibe, marks: &[Mark], step: u64, senses: &mut Vec<Sense>) {
        senses.clear();
        let land = &self.land;
        let mut smell = [[0.0f32; MAX_SCENTS]; SIZE];
        let range = land.signal_range;
        for mark in marks.iter().filter(|mark| mark.by != amibe.number) {
            let (x, y) = land.toward(amibe.at, mark.at);
            // Beyond, it is too faint to matter.
            if x.hypot(y) > RADIUS + 4.0 * range {
                continue;
            }
            let faded = (-((step - mark.left) as f32) / land.signal_lasts).exp();
            for (place, smell) in smell.iter_mut().enumerate() {
                let (sin, cos) = angle(place).sin_cos();
                let far = (x - RADIUS * cos).hypot(y - RADIUS * sin);
                smell[mark.signal] += faded * (-far / range).exp();
            }
        }
        for (place, smell) in smell.iter().enumerate() {
            for (scent, &intensity) in smell[..self.signals].iter().enumerate() {
                if intensity >= FAINTEST {
                    senses.push(Sense {
                        place,
                        what: What::Scent(scent),
                        intensity: intensity / (1.0 + intensity),
                    });
                }
            }
        }
    }

    /// Absorbs what is within reach, and leaves a signal for each touch.
    fn touch(
        &self,
        amibe: &mut Amibe,
        patches: &mut [Patch],
        marks: &mut Vec<Mark>,
        step: u64,
        senses: &mut Vec<Sense>,
    ) {
        for patch in patches {
            let food = patch.food;
            for i in 0..patch.items.len() {
                let item = patch.items[i];
                let (x, y) = self.land.toward(amibe.at, item);
                if x.hypot(y) > REACH {
                    continue;
                }
                let place = (y.atan2(x) / TAU * SIZE as f32).round() as isize;
                senses.push(Sense {
                    place: place.rem_euclid(SIZE as isize) as usize,
                    what: if food { What::Food } else { What::Danger },
                    intensity: 1.0,
                });
                let life = &mut amibe.speaker.life;
                life.eaten.push(food);
                life.eaten_at.push(life.age + 1);
                if let Some(signal) = amibe.choose(self, food) {
                    for energy in &mut amibe.engine.energy {
                        *energy -= self.cost;
                    }
                    let age = amibe.speaker.life.age + 1;
                    amibe.speaker.said.push((age, food, signal));
                    marks.push(Mark {
                        at: item,
                        signal,
                        by: amibe.number,
                        left: step,
                    });
                }
                patch.items[i] = self.land.sprout(patch.centre, &mut amibe.rng);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colony(speech: Speech) -> Commons {
        Commons {
            size: 8,
            physiology: sociable(),
            speech,
            signals: 4,
            cost: 0.02,
            limit: 2_000,
            turnover: None,
            restraint: Restraint::Never,
            land: Land::default(),
        }
    }

    fn amibe(speech: Speech) -> Amibe {
        Amibe::new(&colony(speech), 3, 0, 0, 0)
    }

    #[test]
    fn the_same_seed_gives_the_same_colony() {
        let colony = colony(Speech::Invented);
        assert_eq!(colony.live(3), colony.live(3));
        assert_ne!(colony.live(3), colony.live(4));
    }

    #[test]
    fn a_new_signal_is_drawn_without_preference() {
        let mut amibe = amibe(Speech::Invented);
        let mut left = [0; 4];
        for i in 0..8_000 {
            let signal = amibe.choose(&colony(Speech::Invented), i % 2 == 0);
            left[signal.expect("it speaks")] += 1;
        }
        assert!(left.iter().all(|n| (1_850..2_150).contains(n)), "{left:?}");
    }

    #[test]
    fn it_leaves_the_signal_it_would_understand() {
        let mut amibe = amibe(Speech::Invented);
        amibe.engine.teach(2, 10.0);
        amibe.engine.teach(1, -5.0);
        amibe.engine.teach(3, 4.0);
        for _ in 0..50 {
            assert_eq!(amibe.choose(&colony(Speech::Invented), true), Some(2));
            assert_eq!(amibe.choose(&colony(Speech::Invented), false), Some(1));
        }
        assert_eq!(amibe.choose(&colony(Speech::Silent), true), None);
        let mut told = self::amibe(Speech::Given);
        told.engine.teach(2, 10.0);
        assert_eq!(told.choose(&colony(Speech::Given), true), Some(0));
        assert_eq!(told.choose(&colony(Speech::Given), false), Some(1));
    }

    #[test]
    fn it_listens_before_it_speaks() {
        let patient = Commons {
            restraint: Restraint::Patient(1_000),
            ..colony(Speech::Invented)
        };
        let mut amibe = amibe(Speech::Invented);
        assert_eq!(amibe.choose(&patient, true), None);
        amibe.engine.teach(2, 10.0);
        assert_eq!(amibe.choose(&patient, true), Some(2), "it understands");
        assert_eq!(amibe.choose(&patient, false), None, "not for poison yet");
        amibe.speaker.life.age = 1_000;
        assert!(amibe.choose(&patient, false).is_some(), "it waited enough");
    }

    #[test]
    fn the_young_can_be_mute_and_anyone_quiet() {
        let restrained = |restraint| Commons {
            restraint,
            ..colony(Speech::Invented)
        };
        let mut amibe = amibe(Speech::Invented);
        amibe.engine.teach(2, 10.0);
        let mute = restrained(Restraint::Mute(1_000));
        amibe.speaker.life.age = 999;
        assert_eq!(amibe.choose(&mute, true), None, "even if it understands");
        amibe.speaker.life.age = 1_000;
        assert_eq!(amibe.choose(&mute, true), Some(2));
        let quiet = restrained(Restraint::Quiet(0.25));
        let spoke = (0..4_000).filter(|_| amibe.choose(&quiet, true).is_some());
        assert!((2_850..3_150).contains(&spoke.count()));
    }

    #[test]
    fn private_codes_differ_but_never_confuse_food_and_poison() {
        let mut codes = Vec::new();
        for number in 0..200 {
            let amibe = Amibe::new(&colony(Speech::Private), 3, number, 0, 0);
            let [food, poison] = amibe.code.expect("a code");
            assert_ne!(food, poison);
            codes.push([food, poison]);
        }
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 12, "every code exists");
    }

    #[test]
    fn it_smells_the_signals_of_others_but_not_its_own() {
        let colony = colony(Speech::Invented);
        let amibe = amibe(Speech::Invented);
        let mark = |by, left| Mark {
            at: amibe.at,
            signal: 2,
            by,
            left,
        };
        let smells = |mark: Mark| {
            let mut senses = Vec::new();
            colony.sense(&amibe, &[mark], 100, &mut senses);
            senses
        };
        assert!(smells(mark(0, 100)).is_empty(), "its own");
        let fresh = smells(mark(1, 100));
        assert_eq!(fresh.len(), SIZE);
        assert!(fresh.iter().all(|sense| sense.what == What::Scent(2)));
        let old = smells(mark(1, 50));
        assert!(old[0].intensity < fresh[0].intensity, "it fades");
    }

    /// Food for all: what is eaten grows back in the same patch.
    #[test]
    fn a_patch_is_never_exhausted() {
        let colony = colony(Speech::Random);
        let mut amibe = amibe(Speech::Random);
        let mut patches = vec![colony.land.grow(&mut StdRng::seed_from_u64(1))];
        let (mut marks, mut senses) = (Vec::new(), Vec::new());
        amibe.at = patches[0].items[0];
        colony.touch(&mut amibe, &mut patches, &mut marks, 1, &mut senses);
        assert!(!senses.is_empty());
        assert_eq!(senses.len(), marks.len());
        assert_eq!(patches[0].items.len(), colony.land.items);
        assert_eq!(amibe.speaker.said.len(), amibe.speaker.life.eaten.len());
        let spent = sociable().initial_energy - amibe.engine.energy[0];
        let expected = colony.cost * marks.len() as f32;
        assert!((spent - expected).abs() < 1e-3, "each signal costs energy");
        for item in &patches[0].items {
            let (x, y) = colony.land.toward(patches[0].centre, *item);
            assert!(x.hypot(y) <= colony.land.patch_radius + 1e-3);
        }
    }

    #[test]
    fn it_smells_more_on_the_side_of_the_signal() {
        let colony = colony(Speech::Invented);
        let mut amibe = amibe(Speech::Invented);
        // At the edge of a world without edges: the signals are on the other side.
        amibe.at = (119.0, 119.0);
        for (at, near, far) in [((9.0, 119.0), 0, 6), ((119.0, 9.0), 3, 9)] {
            let mark = Mark {
                at,
                signal: 1,
                by: 1,
                left: 1,
            };
            let mut senses = Vec::new();
            colony.sense(&amibe, &[mark], 1, &mut senses);
            assert_eq!(senses.len(), SIZE);
            assert!(senses[near].intensity > 1.2 * senses[far].intensity);
        }
    }

    #[test]
    fn it_goes_where_it_is_pushed() {
        for (place, direction) in [(0, (1.0, 0.0)), (3, (0.0, 1.0)), (6, (-1.0, 0.0))] {
            let mut amibe = amibe(Speech::Silent);
            let start = amibe.at;
            amibe.engine.pushes[place] = 100.0;
            for _ in 0..10 {
                amibe.walk(120.0);
            }
            let (x, y) = Land::default().toward(start, amibe.at);
            assert!(x * direction.0 + y * direction.1 > 9.0, "{x} {y}");
        }
    }

    #[test]
    fn it_feels_what_it_touches_where_it_touches_it() {
        for (food, what) in [(true, What::Food), (false, What::Danger)] {
            let mut amibe = amibe(Speech::Silent);
            amibe.at = (60.0, 60.0);
            let mut patches = [Patch {
                food,
                centre: (60.0, 90.0),
                items: vec![(60.0, 63.0)],
            }];
            let (mut marks, mut senses) = (Vec::new(), Vec::new());
            let colony = colony(Speech::Silent);
            colony.touch(&mut amibe, &mut patches, &mut marks, 1, &mut senses);
            let expected = Sense {
                place: 3,
                what,
                intensity: 1.0,
            };
            assert_eq!(senses, [expected]);
            assert_eq!(amibe.speaker.life.eaten, [food]);
            assert!(marks.is_empty(), "silent");
        }
    }

    #[test]
    fn patches_do_not_last() {
        let lasting = |lasts| {
            let land = Land {
                lasts,
                ..Land::default()
            };
            let colony = Commons {
                land,
                ..colony(Speech::Silent)
            };
            colony.live(3)
        };
        assert_ne!(lasting(500), lasting(1_000_000));
    }

    /// The whole chain: signals are left, smelled, learned and followed.
    #[test]
    fn signals_help_to_choose() {
        let share = |speech| {
            let lives: Vec<_> = (0..12).flat_map(|seed| colony(speech).live(seed)).collect();
            let eaten = || lives.iter().flat_map(|s| &s.life.eaten);
            eaten().filter(|food| **food).count() as f32 / eaten().count() as f32
        };
        let (given, silent) = (share(Speech::Given), share(Speech::Silent));
        assert!(given > silent + 0.15, "{given} {silent}");
    }

    #[test]
    fn everyone_is_replaced_in_turn() {
        let turning = Commons {
            turnover: Some(100),
            limit: 1_000,
            ..colony(Speech::Invented)
        };
        let all = turning.live(3);
        for step in [1, 500, 999] {
            let there = |s: &&Speaker| s.born < step && step <= s.born + s.life.age;
            assert_eq!(all.iter().filter(there).count(), 8, "step {step}");
        }
        assert!(all.iter().all(|s| s.life.age <= 800));
        let founders = all.iter().filter(|s| s.born == 0);
        assert!(founders.clone().count() == 8);
        assert!(all.len() >= 18);
        for (order, speaker) in all.iter().enumerate() {
            assert_eq!(speaker.number, order, "nobody shares a number");
        }
    }
}
