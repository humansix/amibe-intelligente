//! Two things to say, where to go and what to do on arrival, with few substances to say them.
//!
//! The nose smells and tastes. The mover pushes and holds, and knows only the substances that reach it.
//! There are two foods, which smell the same but taste different: one is eaten with an open grip, the
//! other with a closed one.

use std::cmp::Ordering;
use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

use crate::base::engine::SIZE;
use crate::life::nerves::{FADING, Memory, Nerves, PLASTICITY, Plasticity, Senses};
use crate::speech::gestures::{Change, INERTIA, Item, KINDS, REACH, SPEED, Shore};
use crate::speech::talk::{LINGERS, TOGETHER};

/// The scent of food, the scent of poison, and the taste.
const ROWS: usize = 3;
/// Part of a meal left when the grip is wrong.
const SPILLED: f32 = 0.3;
/// A stronger taste drowns the scents.
const TASTE: f32 = 0.4;
/// What was done just before a meal matters more to the grip than to the pushes.
pub const GRIP: Plasticity = Plasticity {
    trace: 0.5,
    ..PLASTICITY
};

/// What a part of the body goes by.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum By {
    /// The substances released by the nose.
    Substances,
    /// Its own senses: no need to talk.
    Senses,
    /// Nothing: it is always right. For the grip only.
    Nature,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Voice {
    /// Any number of substances at once.
    Free,
    /// One substance at a time, drawn among those the nose would release.
    OneAtATime,
    /// Nothing passes.
    Mute,
}

/// What happens at half-life.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Upset {
    Nothing,
    /// Each push goes the opposite way.
    Turned,
    /// Each food now needs the grip of the other.
    Swapped,
    /// There is no food for this many periods.
    Famine(usize),
    /// Several things at once.
    Changed(Changed),
}

/// What differs from the usual world.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Changed {
    /// Each food needs the grip of the other.
    pub grips: bool,
    /// Food smells as poison does, and poison as food.
    pub scents: bool,
    pub pushes: Pushes,
}

/// Where the pushes go.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Pushes {
    /// All turned by this many places out of 12.
    Turned(usize),
    /// Each goes the way of another, drawn from this seed.
    Scrambled(u64),
}

impl Pushes {
    fn routes(self) -> [usize; SIZE] {
        match self {
            Self::Turned(by) => std::array::from_fn(|place| (place + by) % SIZE),
            Self::Scrambled(seed) => {
                let mut routes = std::array::from_fn(|place| place);
                routes.shuffle(&mut StdRng::seed_from_u64(seed));
                routes
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Phrase {
    pub pushes: By,
    pub grip: By,
    /// How many there are, a divisor of 12. Each is released by one compound of the nose, and felt by
    /// as many compounds of the mover as the others.
    pub substances: usize,
    pub voice: Voice,
    /// Share of a substance still there one step later.
    pub lingers: f32,
    pub memory: Memory,
    pub upset: Upset,
}

/// What can be seen at one step, before anything is reached: what is held then is what counts.
pub struct Scene<'a> {
    pub at: (f32, f32),
    /// How the grip is held. Nothing at a tie.
    pub open: Option<bool>,
    /// `food` tells the two foods apart.
    pub foods: &'a [Item],
    pub poisons: &'a [Item],
}

/// Counts for each period.
#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// Foods reached, whatever the grip.
    pub arrivals: Vec<u32>,
    /// Foods reached with the right grip.
    pub right: Vec<u32>,
    pub poisons: Vec<u32>,
    /// The nose at the end.
    pub nose: Nerves,
    /// What pushes, then what holds, at the end.
    pub mover: [Nerves; 2],
    /// Links that exist at the end, those of the nose that release nothing left out.
    pub links: usize,
}

/// Two things to say, with this many substances.
pub fn both(substances: usize) -> Phrase {
    Phrase {
        pushes: By::Substances,
        grip: By::Substances,
        substances,
        voice: Voice::Free,
        lingers: LINGERS,
        memory: FADING,
        upset: Upset::Nothing,
    }
}

/// `foods` holds the two foods, told apart by the mark `food`, and `poisons` only poisons.
fn senses(land: &Shore, at: (f32, f32), foods: &[Item], poisons: &[Item]) -> Senses {
    let each = land.smells(at, foods, Change::Nothing);
    let raw = |smell: f32| smell / (1.0 - smell);
    let food = std::array::from_fn(|i| {
        let sum = raw(each[0][i]) + raw(each[1][i]);
        sum / (1.0 + sum)
    });
    // Half of the compounds taste one food, the others the other, wherever it is.
    let near = each.map(|smells| smells.iter().sum::<f32>() / SIZE as f32);
    let taste = std::array::from_fn(|i| TASTE * near[i % KINDS]);
    let [_, poison] = land.smells(at, poisons, Change::Nothing);
    vec![food, poison, taste]
}

/// The compounds pull the grip open or closed. As many on each side do neither.
fn pull(holds: &[bool; SIZE]) -> Option<bool> {
    match holds.iter().filter(|&&held| held).count().cmp(&(SIZE / 2)) {
        Ordering::Greater => Some(true),
        Ordering::Less => Some(false),
        Ordering::Equal => None,
    }
}

impl Phrase {
    /// Which substances the nose releases.
    fn say(&self, mut released: [bool; SIZE], rng: &mut StdRng) -> [bool; SIZE] {
        released[self.substances..].fill(false);
        match self.voice {
            Voice::Free => released,
            Voice::Mute => [false; SIZE],
            Voice::OneAtATime => {
                let said: Vec<usize> = (0..SIZE).filter(|&i| released[i]).collect();
                let kept = (!said.is_empty()).then(|| said[rng.random_range(0..said.len())]);
                std::array::from_fn(|i| kept == Some(i))
            }
        }
    }

    /// What was said a step ago fades, and what is said now joins it.
    fn reach(&self, between: &mut [f32; SIZE], said: &[bool; SIZE]) {
        for (i, between) in between.iter_mut().enumerate() {
            let new = f32::from(said[i % self.substances]);
            *between = self.lingers * *between + (1.0 - self.lingers) * new;
        }
    }

    /// Kinds of things sensed by the nose, by what pushes and by what holds.
    pub fn kinds(&self) -> [usize; 3] {
        let rows = |by| if by == By::Senses { ROWS } else { 1 };
        [ROWS, rows(self.pushes), rows(self.grip)]
    }

    /// Nobody dies. The upset comes at half-life.
    pub fn live(&self, land: &Shore, seed: u64, periods: usize, period: usize) -> Told {
        let born = |rng: &mut StdRng| {
            let kinds = self.kinds();
            let plasticities = [TOGETHER, TOGETHER, GRIP];
            std::array::from_fn(|i| {
                let p = Plasticity {
                    memory: self.memory,
                    ..plasticities[i]
                };
                Nerves::new(p, kinds[i], rng)
            })
        };
        self.live_from(land, seed, [periods, period, periods / 2], born, |_| {})
    }

    /// `long` is the number of periods, their length, and the period when the upset comes. `born` gives the
    /// nose, what pushes and what holds. `watch` is shown each step.
    pub fn live_from(
        &self,
        land: &Shore,
        seed: u64,
        long: [usize; 3],
        born: impl FnOnce(&mut StdRng) -> [Nerves; 3],
        mut watch: impl FnMut(Scene),
    ) -> Told {
        let [periods, period, upset] = long;
        assert!(self.pushes != By::Nature && SIZE.is_multiple_of(self.substances));
        let mut world = StdRng::seed_from_u64(seed);
        let mut rng = StdRng::seed_from_u64(world.random());
        let mut some = |alike: bool| -> Vec<Item> {
            let item = |i| Item {
                at: land.somewhere(&mut world),
                food: !alike && i % 2 == 0,
            };
            (0..land.items).map(item).collect()
        };
        let (mut foods, mut poisons) = (some(false), some(true));
        let [mut nose, mut pusher, mut holder] = born(&mut rng);
        let mut between = [0.0f32; SIZE];
        let mut at = (land.side / 2.0, land.side / 2.0);
        let mut moving = (0.0f32, 0.0f32);
        let mut open = None;
        // Otherwise nobody hears the nose, and it stays as it was born.
        let talks = [self.pushes, self.grip].contains(&By::Substances);
        let changed = match self.upset {
            Upset::Changed(changed) => Some(changed),
            _ => None,
        };
        let routes = changed
            .map_or(Pushes::Turned(0), |changed| changed.pushes)
            .routes();
        let mut arrivals = vec![0; periods];
        let (mut right, mut poisoned) = (arrivals.clone(), arrivals.clone());
        for step in 0..periods * period {
            let now = step / period;
            let since = now.checked_sub(upset);
            let famine =
                matches!((self.upset, since), (Upset::Famine(long), Some(since)) if since < long);
            let swapped = self.upset == Upset::Swapped && since.is_some();
            let turned = self.upset == Upset::Turned && since.is_some();
            let changed = changed.filter(|_| since.is_some());
            let swapped = swapped || changed.is_some_and(|changed| changed.grips);
            let near: &[Item] = if famine { &[] } else { &foods };
            watch(Scene {
                at,
                open,
                foods: near,
                poisons: &poisons,
            });
            let mut felt = senses(land, at, near, &poisons);
            if changed.is_some_and(|changed| changed.scents) {
                felt.swap(0, 1);
            }
            let mut reward = 0.0;
            let reached = |item: &Item| {
                let (x, y) = land.toward(at, item.at);
                x.hypot(y) <= REACH
            };
            for item in foods.iter_mut().filter(|item| !famine && reached(item)) {
                let fits = self.grip == By::Nature || open == Some(item.food != swapped);
                arrivals[now] += 1;
                right[now] += u32::from(fits);
                reward += if fits { 1.0 } else { SPILLED };
                item.at = land.somewhere(&mut world);
            }
            for item in poisons.iter_mut().filter(|item| reached(item)) {
                poisoned[now] += 1;
                reward -= 1.0;
                item.at = land.somewhere(&mut world);
            }
            let learners = [&mut nose, &mut pusher, &mut holder];
            for nerves in learners.into_iter().skip(usize::from(!talks)) {
                let hunger = nerves.hunger();
                nerves.reward(reward);
                if reward != 0.0 {
                    nerves.rewire(hunger, &mut rng);
                }
            }
            if talks {
                let released = nose.act(&felt, &mut rng);
                let said = self.say(released, &mut rng);
                self.reach(&mut between, &said);
            } else {
                // As many draws as if it spoke, for the same life.
                (0..SIZE).for_each(|_| _ = rng.random::<f32>());
            }
            let heard = vec![between];
            let known = |by| if by == By::Senses { &felt } else { &heard };
            let pushes = pusher.act(known(self.pushes), &mut rng);
            let holds = holder.act(known(self.grip), &mut rng);
            open = pull(&holds);
            let mut push = (0.0, 0.0);
            for place in (0..SIZE).filter(|&place| pushes[place]) {
                let way = if changed.is_some() {
                    routes[place]
                } else {
                    place
                };
                let (sin, cos) = (TAU * way as f32 / SIZE as f32).sin_cos();
                push = (push.0 + cos, push.1 + sin);
            }
            if turned {
                push = (-push.0, -push.1);
            }
            let kept = |old: f32, new: f32| INERTIA * old + (1.0 - INERTIA) * new;
            moving = (kept(moving.0, push.0), kept(moving.1, push.1));
            let slowed = SPEED / moving.0.hypot(moving.1).max(SPEED);
            at.0 = (at.0 + slowed * moving.0).rem_euclid(land.side);
            at.1 = (at.1 + slowed * moving.1).rem_euclid(land.side);
        }
        let count = |nerves: &Nerves, to: usize| {
            let rows = nerves.exist().iter().flatten();
            rows.map(|row| row[..to].iter().filter(|&&exists| exists).count())
                .sum::<usize>()
        };
        Told {
            arrivals,
            right,
            poisons: poisoned,
            links: count(&nose, self.substances) + count(&pusher, SIZE) + count(&holder, SIZE),
            nose,
            mover: [pusher, holder],
        }
    }
}

/// How often a nose releases a substance before one food alone: `[food][way]`, over `tries` steps.
pub fn odds(
    nose: &Nerves,
    land: &Shore,
    far: f32,
    substance: usize,
    tries: u32,
) -> [[f32; SIZE]; 2] {
    // It learns nothing: no reward comes.
    let mut nose = nose.clone();
    let mut rng = StdRng::seed_from_u64(1);
    let at = (land.side / 2.0, land.side / 2.0);
    [true, false].map(|food| {
        std::array::from_fn(|way| {
            let (sin, cos) = (TAU * way as f32 / SIZE as f32).sin_cos();
            let item = Item {
                at: (at.0 + far * cos, at.1 + far * sin),
                food,
            };
            let felt = senses(land, at, &[item], &[]);
            let times = (0..tries).filter(|_| nose.act(&felt, &mut rng)[substance]);
            times.count() as f32 / tries as f32
        })
    })
}

/// How much a substance says of where and of what: how far its odds stray from their mean, on average,
/// because of the way (whatever the food), then because of the food (whatever the way).
pub fn says(odds: &[[f32; SIZE]; 2]) -> (f32, f32) {
    let of = |food: usize| odds[food].iter().sum::<f32>() / SIZE as f32;
    let mean = (of(0) + of(1)) / 2.0;
    let wide = (0..SIZE).map(|way| ((odds[0][way] + odds[1][way]) / 2.0 - mean).powi(2));
    (
        (wide.sum::<f32>() / SIZE as f32).sqrt(),
        (of(0) - of(1)).abs() / 2.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::gestures::shore;

    /// Arrivals, right grips and poisons in the last quarter of four lives.
    fn end(phrase: Phrase, period: usize) -> [u32; 3] {
        (0..4).fold([0; 3], |sum, seed| {
            let told = phrase.live(&shore(), seed, 4, period);
            let last = [told.arrivals[3], told.right[3], told.poisons[3]];
            std::array::from_fn(|i| sum[i] + last[i])
        })
    }

    #[test]
    fn a_body_learns_to_say_where_and_what_if_substances_pass() {
        let [arrivals, right, poisons] = end(both(SIZE), 15_000);
        assert!(right * 10 > arrivals * 6, "{arrivals} {right}");
        assert!(arrivals > 4 * poisons, "{arrivals} {poisons}");
        let mute = Phrase {
            voice: Voice::Mute,
            ..both(SIZE)
        };
        let [few, lucky, poisons] = end(mute, 15_000);
        assert!(arrivals > 4 * few && lucky * 10 < few * 6, "{few} {lucky}");
        assert!(poisons * 2 > few, "it does not avoid them: {few} {poisons}");
    }

    #[test]
    fn both_things_need_one_more_substance_than_where_alone() {
        let [three, four] = [3, 4].map(|substances| end(both(substances), 50_000)[1]);
        assert!(four > 3 * three, "{three} {four}");
    }

    #[test]
    fn two_substances_are_enough_for_what_but_not_for_where() {
        let what = Phrase {
            pushes: By::Senses,
            ..both(2)
        };
        let [arrivals, right, _] = end(what, 15_000);
        assert!(right * 10 > arrivals * 6, "{arrivals} {right}");
        let place = |substances| Phrase {
            grip: By::Nature,
            ..both(substances)
        };
        let [reached, right, _] = end(place(4), 15_000);
        assert_eq!(reached, right);
        assert!(reached > 4 * end(place(2), 15_000)[0]);
    }

    #[test]
    fn an_upset_changes_nothing_before_half_life() {
        let live = |upset| {
            // One cell learns faster.
            let phrase = Phrase {
                pushes: By::Senses,
                grip: By::Senses,
                upset,
                ..both(SIZE)
            };
            phrase.live(&shore(), 1, 4, 10_000)
        };
        let calm = live(Upset::Nothing);
        let upsets = [Upset::Turned, Upset::Swapped, Upset::Famine(1)].map(live);
        for upset in &upsets {
            assert_eq!(upset.arrivals[..2], calm.arrivals[..2]);
            assert_eq!(upset.right[..2], calm.right[..2]);
        }
        let [turned, swapped, famine] = upsets;
        assert!(calm.arrivals[2] > 5 * turned.arrivals[2]);
        // It learns the new grips before the period ends.
        let grips = |told: &Told| 100 * told.right[2] / told.arrivals[2];
        let (calm, swapped) = (grips(&calm), grips(&swapped));
        assert!(calm > swapped + 10, "{calm} {swapped}");
        assert_eq!(famine.arrivals[2], 0);
        assert!(famine.arrivals[3] > 0);
    }

    #[test]
    fn each_part_has_its_senses_and_settings() {
        let phrase = Phrase {
            pushes: By::Senses,
            ..both(4)
        };
        assert_eq!(phrase.kinds(), [ROWS, ROWS, 1]);
        let told = phrase.live(&shore(), 1, 1, 10);
        assert_eq!(told.nose.plasticity(), TOGETHER);
        assert_eq!(told.mover.map(|n| n.plasticity()), [TOGETHER, GRIP]);
    }

    #[test]
    fn what_is_watched_is_what_is_counted() {
        let phrase = Phrase {
            pushes: By::Senses,
            grip: By::Senses,
            ..both(4)
        };
        let born = |rng: &mut StdRng| std::array::from_fn(|_| Nerves::new(GRIP, ROWS, rng));
        let (mut before, mut open) = (Vec::new(), None);
        let (mut arrivals, mut right) = (0, 0);
        let told = phrase.live_from(&shore(), 1, [1, 20_000, 1], born, |scene| {
            assert!(scene.poisons.iter().all(|item| !item.food));
            let now: Vec<_> = scene.foods.iter().map(|item| item.at).collect();
            for (i, _) in before.iter().enumerate().filter(|(i, at)| now[*i] != **at) {
                arrivals += 1;
                right += u32::from(open == Some(scene.foods[i].food));
            }
            (before, open) = (now, scene.open);
        });
        assert!(arrivals > 20);
        // What is reached at the very last step is not shown.
        assert!(told.arrivals[0] - arrivals <= 1 && told.right[0] - right <= 1);
    }

    #[test]
    fn several_things_can_change_at_once() {
        let live = |upset| {
            let phrase = Phrase {
                pushes: By::Senses,
                grip: By::Senses,
                upset,
                ..both(4)
            };
            phrase.live(&shore(), 3, 2, 8_000)
        };
        let changed = |grips, scents, by| {
            let pushes = Pushes::Turned(by);
            live(Upset::Changed(Changed {
                grips,
                scents,
                pushes,
            }))
        };
        let usual = live(Upset::Nothing);
        assert_eq!(changed(false, false, 0), usual);
        assert_eq!(changed(true, false, 0), live(Upset::Swapped));
        let (scents, pushes) = (changed(false, true, 0), changed(false, false, 6));
        for told in [&scents, &pushes] {
            assert_eq!(told.arrivals[0], usual.arrivals[0]);
            assert!(told.arrivals[1] * 2 < usual.arrivals[1]);
        }
        let share = |told: &Told| told.poisons[1] as f32 / told.arrivals[1] as f32;
        assert!(share(&scents) > 2.0 * share(&usual), "{scents:?} {usual:?}");
        let routes = Pushes::Scrambled(1).routes();
        assert_ne!(routes, Pushes::Scrambled(2).routes());
        assert!((0..SIZE).all(|place| routes.contains(&place)));
        assert_eq!(Pushes::Turned(3).routes()[10], 1);
    }

    #[test]
    fn links_follow_the_memory_of_the_body() {
        let live = |memory| {
            let phrase = Phrase { memory, ..both(4) };
            phrase.live(&shore(), 1, 2, 2_000)
        };
        // The nose: 3 rows of 12 to 4 substances. The mover: twice 12 to 12.
        let all = 3 * SIZE * 4 + 2 * SIZE * SIZE;
        assert_eq!(live(FADING).links, all);
        let few = Memory {
            born: 0.125,
            ..FADING
        };
        let born = live(few).links;
        assert!((30..90).contains(&born), "{born}");
        let grown = live(Memory {
            sprouts: 30.0,
            ..few
        });
        assert!(grown.links > 2 * born, "{born} {}", grown.links);
    }

    #[test]
    fn a_voice_passes_only_what_it_can() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut said = |voice| {
            let phrase = Phrase { voice, ..both(4) };
            let mut sum = [0; SIZE];
            for _ in 0..300 {
                let once = phrase.say([true; SIZE], &mut rng).map(usize::from);
                if voice == Voice::OneAtATime {
                    assert_eq!(once.iter().sum::<usize>(), 1);
                }
                sum = std::array::from_fn(|i| sum[i] + once[i]);
            }
            sum
        };
        assert_eq!(said(Voice::Free)[..5], [300, 300, 300, 300, 0]);
        assert_eq!(said(Voice::Mute), [0; SIZE]);
        let one = said(Voice::OneAtATime);
        assert!(one[..4].iter().all(|&n| n > 40) && one[4..] == [0; 8]);
    }

    #[test]
    fn a_grip_follows_most_compounds_and_a_tie_does_nothing() {
        let holds = |held| std::array::from_fn(|i| i < held);
        assert_eq!(
            [5, 6, 7].map(|n| pull(&holds(n))),
            [Some(false), None, Some(true)]
        );
    }

    #[test]
    fn a_substance_reaches_its_compounds_and_lingers() {
        let phrase = both(4);
        let mut between = [0.0; SIZE];
        phrase.reach(&mut between, &std::array::from_fn(|i| i == 1));
        let felt = |level: f32| std::array::from_fn(|i| if i % 4 == 1 { level } else { 0.0 });
        assert_eq!(between, felt(0.5));
        phrase.reach(&mut between, &[false; SIZE]);
        assert_eq!(between, felt(0.25));
    }

    #[test]
    fn odds_are_those_of_the_substance_and_of_the_food() {
        let what = Phrase {
            pushes: By::Senses,
            ..both(2)
        };
        let nose = what.live(&shore(), 0, 1, 60_000).nose;
        let odds = [0, 1].map(|substance| odds(&nose, &shore(), 5.0, substance, 400));
        assert_ne!(odds[0], odds[1]);
        assert!(odds.iter().any(|odds| says(odds).1 > 0.1), "{odds:?}");
    }

    #[test]
    fn senses_tell_where_and_what_apart() {
        let land = shore();
        let felt = |x: f32, food| {
            let item = Item {
                at: (x, 40.0),
                food,
            };
            senses(&land, (40.0, 40.0), &[item], &[])
        };
        let (east, west, other) = (felt(46.0, true), felt(34.0, true), felt(46.0, false));
        assert!(east[0][0] > east[0][6] && west[0][6] > west[0][0]);
        assert_eq!(east[0], other[0]);
        assert!(east[2][0] > 0.0 && east[2][1] == 0.0);
        assert!((west[2][0] - east[2][0]).abs() < 1e-5);
        assert_eq!([other[2][0], other[2][1]], [0.0, east[2][0]]);
        assert_eq!(east[1], [0.0; SIZE]);
    }

    #[test]
    fn what_a_substance_says_is_split_between_where_and_what() {
        let half = |i| if i < SIZE / 2 { 0.9 } else { 0.1 };
        let near =
            |(a, b): (f32, f32), c: f32, d: f32| (a - c).abs() < 1e-5 && (b - d).abs() < 1e-5;
        assert!(near(says(&[std::array::from_fn(half); 2]), 0.4, 0.0));
        assert!(near(says(&[[0.8; SIZE], [0.2; SIZE]]), 0.0, 0.3));
    }
}
