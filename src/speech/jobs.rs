//! A body whose cells have different jobs. Legs push it, mouths hold what it reaches, and other cells sense:
//! noses smell where things are, tongues taste how to hold them. A leg and a mouth need to listen to different
//! cells, but nothing tells them so: they learn it, all by the same rule. How fast each job learns its acts is
//! given.
//!
//! What a cell heard louder than usual just before a good outcome is listened to more. So is, after a good
//! surprise, what pushed the cell to do what it did. After a bad surprise, both are listened to less.

use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

use crate::base::dice::Dice;
use crate::base::engine::SIZE;
use crate::life::attention::mixed;
use crate::life::listening::by_moment;
use crate::life::nerves::{FADING, Memory, Nerves, PLASTICITY, Plasticity};
use crate::speech::gestures::{INERTIA, REACH, SPEED, Shore};
use crate::storage::persistence::Keep;
use crate::worlds::situations::{Air, Finds, Situations};
use crate::worlds::versions::{Turns, Versions};

/// Each smells one kind of thing. One kind only feeds at a time.
pub const NOSES: usize = 8;
/// Each tastes one thing about whatever is the nearest. One only tells at a time how to hold it.
pub const TONGUES: usize = 4;
/// Cells that sense, noses first.
pub const SENSES: usize = NOSES + TONGUES;
pub const MOMENTS: usize = 4;
/// Once others have come. Each has a food of its own, but not a tongue of its own.
pub const MORE_MOMENTS: usize = 6;
const THINGS: usize = 4;
/// How long a moment lasts.
const LASTS: usize = 500;
/// How loud a tongue is when it touches, and how far it tastes.
const TASTE: f32 = 0.2;
const TASTES_AT: f32 = 3.0;
/// Weight of the last outcome in the usual one.
const USUAL: f32 = 0.05;

/// How a cell learns whom to listen to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Heed {
    /// How much a reward changes the links to those that were louder than usual. A reward is a meal, plus how
    /// surprising it is: it is below 0 when food is spilled.
    pub loud: f32,
    /// How much a surprise changes the links to those that swayed the cell.
    pub swayed: f32,
    /// If so, those that swayed it learn from rewards, as the others do, instead of surprises alone.
    pub rewards: bool,
    /// Share of the memory of who was loud, and of who swayed, kept at each step.
    pub traces: [f32; 2],
    /// Share of the links to the loud, and to those that swayed, lost at each step by a starving body.
    pub forgetting: [f32; 2],
    /// What is let through at least of each cell.
    pub least: f32,
    /// Bodies saved before it existed never doubt.
    #[serde(default)]
    pub doubt: Doubt,
}

/// When what a moment brings falls far below the usual, a cell forgets whom it listened to in that moment.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Doubt {
    /// Share of the links lost at each step of full doubt. Nothing is doubted if 0.
    pub forgets: f32,
    /// Weight of a step in what happens lately, and in what is usual.
    pub lately: f32,
    pub usual: f32,
    /// It doubts under this share of the usual.
    pub under: f32,
    /// All moments are doubted together.
    pub all: bool,
}

/// The best of those tried on practice seeds.
pub const DOUBTS: Doubt = Doubt {
    forgets: 0.01,
    lately: 0.004,
    usual: 0.0001,
    under: 0.5,
    all: false,
};
/// The best of those tried for all moments together: each comes one step in four.
pub const DOUBTS_ALL: Doubt = Doubt {
    forgets: 0.01,
    lately: 0.001,
    usual: 0.000025,
    under: 0.5,
    all: true,
};
/// Never doubts.
pub const SURE: Doubt = Doubt {
    forgets: 0.0,
    ..DOUBTS
};

impl Default for Doubt {
    fn default() -> Self {
        SURE
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Hears {
    All,
    /// Each cell learns whom to listen to, moment by moment.
    Own(Heed),
    /// The same, but one choice for the whole body, which all cells teach.
    Shared(Heed),
    /// Those that its job needs, given by hand. The others are let through this much.
    Told(f32),
    /// Those that the body needs, whatever the job.
    ToldAll(f32),
    /// All, each through links of its own for each moment.
    ByRote,
}

/// What happens at half-life.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Event {
    Nothing,
    /// Each moment gets another food, that never fed, and another tongue.
    Change,
    /// Kinds of moments never met come among the others.
    Arrivals,
    /// All mouths die, and the second half of the legs become mouths. They keep all they have learned, but
    /// learn as fast as mouths do from now on.
    Retrained,
    /// The same, but newborn cells take the place of that half of the legs.
    Newborns,
    /// They keep whom they listen to, but not what they learned to do.
    NewActs,
    /// The reverse.
    NewChoice,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub legs: usize,
    pub mouths: usize,
    pub hears: Hears,
    pub acts: [Plasticity; 2],
    pub event: Event,
    /// If so, it is not told which moment it is: it finds situations by itself, from the air.
    #[serde(default)]
    pub finds: Option<Finds>,
    /// If so, it keeps several versions of whom to listen to in one situation.
    #[serde(default)]
    pub turns: Option<Turns>,
    /// If so, it is told when what a moment means has changed or comes back.
    #[serde(default)]
    pub warned: bool,
    /// Choices put aside with their meaning neither learn nor fade.
    #[serde(default)]
    pub shelves: bool,
}

/// The best of those tried on practice seeds.
pub const HEEDS: Heed = Heed {
    loud: 0.3,
    swayed: 0.8,
    rewards: false,
    traces: [0.8, 0.5],
    forgetting: [0.001, 0.0003],
    least: 0.1,
    doubt: SURE,
};

const LASTING: Memory = Memory {
    forgetting: 0.0001,
    ..FADING
};
pub const LEGS: Plasticity = Plasticity {
    rate: 3.0,
    trace: 0.8,
    memory: LASTING,
    ..PLASTICITY
};
/// What was done just before a meal matters more to a mouth than to a leg.
pub const MOUTHS: Plasticity = Plasticity {
    rate: 1.0,
    trace: 0.5,
    ..LEGS
};

pub fn body() -> Body {
    Body {
        legs: 4,
        mouths: 4,
        hears: Hears::Own(HEEDS),
        acts: [LEGS, MOUTHS],
        event: Event::Nothing,
        finds: None,
        turns: None,
        warned: false,
        shelves: false,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// For each period, foods reached, then those held well.
    pub reached: Vec<u32>,
    pub held: Vec<u32>,
    /// For each period and each cell, legs first, how much of what it lets through comes from the nose of what
    /// feeds, then from the tongue that tells how to hold it.
    pub heeded: Vec<Vec<[f32; 2]>>,
    pub links: usize,
}

/// What can be seen at one step.
pub struct Scene<'a> {
    pub at: (f32, f32),
    /// By kind, with the ways to hold them that the tongues tell.
    pub things: &'a [Vec<Thing>],
    pub feeds: usize,
    pub tells: usize,
    pub moment: usize,
    /// Which one the body takes it for: the same number if it is told.
    pub taken: usize,
    /// `[cell][sense]`, from 0 to 1, legs first.
    pub open: &'a [Vec<f32>],
    pub mouths: &'a [bool],
    pub alive: &'a [bool],
    /// How the mouths hold what comes. Nothing at a tie.
    pub grip: Option<bool>,
    pub reached: u32,
    pub held: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub at: (f32, f32),
    pub tastes: [bool; TONGUES],
}

/// Links from moments to senses, and what they remember.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Attention {
    p: Heed,
    loud: Links,
    swayed: Links,
    usual: [f32; SENSES],
    /// How much voices usually sway this cell.
    size: f32,
    satiety: f32,
    /// What each moment brings by step, lately and usually.
    #[serde(default = "nothing_yet")]
    lately: Vec<f32>,
    #[serde(default = "nothing_yet")]
    often: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Links {
    links: Vec<[f32; SENSES]>,
    traces: Vec<[f32; SENSES]>,
}

const STRONGEST: f32 = 8.0;

impl Links {
    fn new() -> Self {
        Self {
            links: vec![[0.0; SENSES]; MOMENTS],
            traces: vec![[0.0; SENSES]; MOMENTS],
        }
    }

    /// All moments but those `aside`, whose traces fade all the same.
    fn learn(&mut self, taught: f32, kept: f32, trace: f32, aside: &[bool]) {
        for (moment, links) in self.links.iter_mut().enumerate() {
            let learns = !aside.get(moment).copied().unwrap_or(false);
            for (link, remembered) in links.iter_mut().zip(&mut self.traces[moment]) {
                if learns {
                    *link = (*link * kept + taught * *remembered).clamp(-STRONGEST, STRONGEST);
                }
                *remembered *= trace;
            }
        }
    }
}

impl Attention {
    fn new(p: Heed) -> Self {
        Self {
            p,
            loud: Links::new(),
            swayed: Links::new(),
            usual: [0.0; SENSES],
            size: 0.1,
            satiety: 0.0,
            lately: vec![0.0; MOMENTS],
            often: vec![0.0; MOMENTS],
        }
    }

    /// Room for one moment only: the others come as they are found.
    fn keeps_one(&mut self) {
        for links in [&mut self.loud, &mut self.swayed] {
            links.links.truncate(1);
            links.traces.truncate(1);
        }
        self.lately.truncate(1);
        self.often.truncate(1);
    }

    /// Makes room for that many moments.
    fn grows(&mut self, moments: usize) {
        for links in [&mut self.loud, &mut self.swayed] {
            for links in [&mut links.links, &mut links.traces] {
                links.resize(links.len().max(moments), [0.0; SENSES]);
            }
        }
        for one in [&mut self.lately, &mut self.often] {
            one.resize(self.loud.links.len(), 0.0);
        }
    }

    fn links(&self) -> usize {
        2 * self.loud.links.len() * SENSES
    }

    fn open(&self, moment: usize) -> Vec<f32> {
        let links = self.loud.links[moment]
            .iter()
            .zip(&self.swayed.links[moment]);
        let links: Vec<f32> = links.map(|(a, b)| a + b).collect();
        let most = links.iter().copied().fold(f32::MIN, f32::max);
        let open = |link: &f32| (link - most).exp().max(self.p.least);
        links.iter().map(open).collect()
    }

    fn remember(&mut self, moment: usize, said: &[[f32; SIZE]], sway: &[f32]) {
        let size = sway.iter().map(|sway| sway.abs()).sum::<f32>() / SENSES as f32;
        self.size += 0.001 * (size - self.size);
        for sense in 0..SENSES {
            let loud = said[sense].iter().sum::<f32>() / SIZE as f32;
            self.loud.traces[moment][sense] += loud - self.usual[sense];
            self.usual[sense] += 0.01 * (loud - self.usual[sense]);
            // About as strong for all cells, whatever the strength of their links.
            self.swayed.traces[moment][sense] += 0.1 * sway[sense] / self.size.max(1e-3);
        }
    }

    /// Compares what this moment brings lately to what it usually does, and forgets if it falls far below.
    fn doubt(&mut self, moment: usize, meal: f32) {
        let p = self.p.doubt;
        if p.forgets == 0.0 {
            return;
        }
        let of = if p.all { 0 } else { moment };
        self.lately[of] += p.lately * (meal - self.lately[of]);
        let expected = p.under * self.often[of];
        if self.lately[of] >= expected {
            self.often[of] += p.usual * (self.lately[of] - self.often[of]);
            return;
        }
        let doubt = 1.0 - self.lately[of] / expected;
        // It soon expects little more than what it gets, and stops doubting. If it gets nothing at all, it goes on.
        self.often[of] += p.lately * (self.lately[of] - self.often[of]);
        let doubted = if p.all {
            0..self.often.len()
        } else {
            moment..moment + 1
        };
        for links in [&mut self.loud, &mut self.swayed] {
            for link in links.links[doubted.clone()].iter_mut().flatten() {
                *link *= 1.0 - p.forgets * doubt;
            }
        }
    }

    fn reward(&mut self, meal: f32, surprise: f32, aside: &[bool]) {
        let reward = meal + surprise;
        self.satiety *= PLASTICITY.satiety;
        if reward > 0.0 {
            self.satiety = 1.0;
        }
        let kept = self
            .p
            .forgetting
            .map(|lost| 1.0 - lost * (1.0 - self.satiety));
        self.loud
            .learn(self.p.loud * reward, kept[0], self.p.traces[0], aside);
        let taught = if self.p.rewards { reward } else { surprise };
        self.swayed
            .learn(self.p.swayed * taught, kept[1], self.p.traces[1], aside);
    }
}

impl Keep for Living {
    const KIND: &'static str = "body";

    fn age(&self) -> u64 {
        self.age
    }
}

/// What feeds in each moment, and which tongue tells how to hold it.
#[derive(Debug, Clone, PartialEq)]
pub struct Meanings(Vec<usize>, Vec<usize>);

/// What a body takes with it to another land.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keeps {
    /// What its cells have learned to do.
    pub acts: bool,
    /// Whom they have learned to listen to.
    pub choices: bool,
    /// The same kinds feed in the same moments there, and the same tongues tell how to hold them. Otherwise both
    /// are drawn again.
    pub meanings: bool,
}

/// A body and its land. As saved, it is all it takes to go on as if it had never stopped, whatever the step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Living {
    body: Body,
    land: Shore,
    age: u64,
    /// Draws what comes, what cells do, and moments.
    world: Dice,
    dice: Dice,
    calendar: Dice,
    foods: Vec<usize>,
    signs: Vec<usize>,
    /// Foods and tongues are no longer those of birth.
    changed: bool,
    things: Vec<Vec<Thing>>,
    mouths: Vec<bool>,
    alive: Vec<bool>,
    acts: Vec<Nerves>,
    attentions: Vec<Attention>,
    open: Vec<Vec<f32>>,
    at: (f32, f32),
    moving: (f32, f32),
    grip: Option<bool>,
    /// What foods usually bring.
    usual: f32,
    moment: usize,
    #[serde(default = "few")]
    kinds: usize,
    #[serde(default)]
    air: Option<Air>,
    #[serde(default)]
    situations: Option<Situations>,
    #[serde(default)]
    versions: Option<Versions>,
    /// Which of its two meanings each moment has.
    #[serde(default)]
    turned: [bool; MOMENTS],
}

fn nothing_yet() -> Vec<f32> {
    vec![0.0; MOMENTS]
}

fn few() -> usize {
    MOMENTS
}

impl Body {
    /// `event` happens at half-life.
    pub fn live(
        &self,
        land: &Shore,
        seed: u64,
        (periods, period): (usize, usize),
        watch: impl FnMut(Scene),
    ) -> Told {
        assert!((periods * period).is_multiple_of(2));
        let mut living = self.born(land, seed);
        living.live((periods, period), Some(periods * period / 2), watch)
    }

    pub fn born(&self, land: &Shore, seed: u64) -> Living {
        let one_room = self.finds.is_none() && self.turns.is_none() && !self.warned;
        assert!(one_room || self.hears != Hears::ByRote);
        assert!(!self.warned || self.finds.is_none(), "told all, or finds");
        let mut world = Dice::seed_from_u64(seed);
        let mut dice = Dice::seed_from_u64(world.random());
        let calendar = Dice::seed_from_u64(world.random());
        let (foods, signs) = meanings(&mut world);
        let things = scattered(land, &mut world);
        let cells = self.legs + self.mouths;
        let mouths: Vec<bool> = (0..cells).map(|cell| cell >= self.legs).collect();
        let acts = mouths
            .iter()
            .map(|&mouth| self.newborn(mouth, &mut dice))
            .collect();
        Living {
            body: *self,
            land: *land,
            age: 0,
            world,
            dice,
            calendar,
            foods,
            signs,
            changed: false,
            things,
            mouths,
            alive: vec![true; cells],
            acts,
            attentions: self.attentions(),
            open: vec![vec![1.0; SENSES]; cells],
            at: (land.side / 2.0, land.side / 2.0),
            moving: (0.0, 0.0),
            grip: None,
            usual: 0.0,
            moment: 0,
            kinds: MOMENTS,
            air: (self.finds).map(|p| Air::new(MORE_MOMENTS, p.noise, seed ^ 0xa14)),
            versions: self.turns.map(Versions::new),
            turned: [false; MOMENTS],
            situations: (self.finds)
                .map(|p| Situations::new(p, &mut Dice::seed_from_u64(seed ^ 0x517))),
        }
    }

    fn newborn(&self, mouth: bool, dice: &mut Dice) -> Nerves {
        let rows = match self.hears {
            Hears::ByRote => SENSES * MOMENTS,
            _ => 1,
        };
        Nerves::new(self.acts[usize::from(mouth)], rows, dice)
    }

    fn attentions(&self) -> Vec<Attention> {
        let mut all = self.unled();
        if self.finds.is_some() {
            all.iter_mut().for_each(|one| one.keeps_one());
        }
        all
    }

    fn unled(&self) -> Vec<Attention> {
        match self.hears {
            Hears::Own(p) => vec![Attention::new(p); self.legs + self.mouths],
            Hears::Shared(p) => vec![Attention::new(p)],
            _ => Vec::new(),
        }
    }
}

/// Which kind feeds and which tongue tells, moment by moment. The next kinds feed if foods change.
fn meanings(world: &mut Dice) -> (Vec<usize>, Vec<usize>) {
    let mut foods: Vec<usize> = (0..NOSES).collect();
    foods.shuffle(world);
    let mut signs: Vec<usize> = (0..TONGUES).collect();
    signs.shuffle(world);
    (foods, signs)
}

fn thing(land: &Shore, world: &mut Dice) -> Thing {
    Thing {
        at: land.somewhere(world),
        tastes: world.random(),
    }
}

fn scattered(land: &Shore, world: &mut Dice) -> Vec<Vec<Thing>> {
    (0..NOSES)
        .map(|_| (0..THINGS).map(|_| thing(land, world)).collect())
        .collect()
}

impl Living {
    pub fn body(&self) -> Body {
        self.body
    }

    /// Goes on for `periods` of `period` steps. The event of its body happens at step `half` of these, if any.
    pub fn live(
        &mut self,
        (periods, period): (usize, usize),
        half: Option<usize>,
        mut watch: impl FnMut(Scene),
    ) -> Told {
        let cells = self.acts.len();
        let links = self
            .acts
            .iter()
            .map(|acts| acts.links().len())
            .sum::<usize>();
        let mut told = Told {
            reached: vec![0; periods],
            held: vec![0; periods],
            heeded: vec![vec![[0.0; 2]; cells]; periods],
            links: links * SIZE * SIZE
                + self.attentions.iter().map(Attention::links).sum::<usize>(),
        };
        for step in 0..periods * period {
            if half == Some(step) {
                self.happens(self.body.event);
            }
            let now = step / period;
            self.step(|scene| {
                told.reached[now] += scene.reached;
                told.held[now] += scene.held;
                for (cell, open) in scene.open.iter().enumerate() {
                    if scene.alive[cell] {
                        let share = 1.0 / (open.iter().sum::<f32>() * period as f32);
                        let heeded = &mut told.heeded[now][cell];
                        heeded[0] += open[scene.feeds] * share;
                        heeded[1] += open[NOSES + scene.tells] * share;
                    }
                }
                watch(scene);
            });
        }
        told
    }

    /// This many moments, drawn at random, get a food that fed in none, and another tongue. Returns which.
    /// Not to be used after [`Event::Change`].
    pub fn upset(&mut self, moments: usize, dice: &mut Dice) -> Vec<usize> {
        assert!(
            !self.changed && self.kinds == MOMENTS,
            "foods have already changed"
        );
        let mut which: Vec<usize> = (0..MOMENTS).collect();
        which.shuffle(dice);
        which.truncate(moments);
        // Drawn first, so that none gets the food that another one had.
        let mut others: Vec<usize> = (MOMENTS..NOSES).collect();
        others.shuffle(dice);
        for (&moment, other) in which.iter().zip(others) {
            self.foods.swap(moment, other);
            let further = dice.random_range(1..TONGUES);
            self.signs[moment] = (self.signs[moment] + further) % TONGUES;
            self.turned[moment] = !self.turned[moment];
        }
        which
    }

    /// Foods and tongues of now, by moment.
    pub fn meanings(&self) -> Meanings {
        Meanings(self.foods.clone(), self.signs.clone())
    }

    /// These moments have their other meaning from now on: the one that [`Living::upset`] took away.
    pub fn turns(&mut self, moments: &[usize], other: &mut Meanings) {
        for &moment in moments {
            std::mem::swap(&mut self.foods[moment], &mut other.0[moment]);
            std::mem::swap(&mut self.signs[moment], &mut other.1[moment]);
            self.turned[moment] = !self.turned[moment];
        }
    }

    /// Forgets whom to listen to in these moments. Only for a body that is told which one it is.
    pub fn forget(&mut self, moments: &[usize]) {
        assert!(self.situations.is_none(), "it knows memories, not moments");
        assert!(self.versions.is_none() && !self.body.warned);
        for one in &mut self.attentions {
            for links in [&mut one.loud, &mut one.swayed] {
                for &moment in moments {
                    links.links[moment] = [0.0; SENSES];
                    links.traces[moment] = [0.0; SENSES];
                }
            }
        }
    }

    /// Newborn cells take the place of all, with the same jobs.
    pub fn starts_over(&mut self) {
        for (acts, &mouth) in self.acts.iter_mut().zip(&self.mouths) {
            *acts = self.body.newborn(mouth, &mut self.dice);
        }
        self.attentions = self.body.attentions();
        self.situations = (self.body.finds).map(|p| Situations::new(p, &mut self.dice));
        self.versions = self.body.turns.map(Versions::new);
        self.usual = 0.0;
    }

    pub fn happens(&mut self, event: Event) {
        match event {
            Event::Nothing => return,
            Event::Change => {
                assert!(self.kinds == MOMENTS, "no foods left");
                self.changed = true;
                return;
            }
            Event::Arrivals => {
                assert!(!self.changed, "no foods left");
                assert!(self.body.hears != Hears::ByRote, "no links for them");
                self.kinds = MORE_MOMENTS;
                return;
            }
            _ => {}
        }
        let legs = self.body.legs;
        self.alive[legs..].fill(false);
        for cell in legs / 2..legs {
            self.mouths[cell] = true;
            self.acts[cell].learns_as(self.body.acts[1]);
            if matches!(event, Event::Newborns | Event::NewActs) {
                self.acts[cell] = self.body.newborn(true, &mut self.dice);
            }
            if matches!(event, Event::Newborns | Event::NewChoice)
                && let (Hears::Own(p), Some(one)) = (self.body.hears, self.attentions.get_mut(cell))
            {
                *one = Attention::new(p);
            }
        }
    }

    /// Another land, the one where a body born from this seed would live. What it does not keep is as in a newborn.
    /// What it expects of a food goes with its acts. Panics if its cells no longer have the jobs they were born with.
    pub fn settles(self, land: &Shore, seed: u64, keeps: Keeps) -> Self {
        assert_eq!(self.mouths, self.body.born(land, seed).mouths, "same jobs");
        let mut settled = self.body.born(land, seed);
        settled.age = self.age;
        if keeps.meanings {
            settled.kinds = self.kinds;
        }
        if !self.age.is_multiple_of(LASTS as u64) {
            settled.moment = settled.calendar.random_range(0..settled.kinds);
        }
        if keeps.acts {
            settled.acts = self.acts;
            settled.usual = self.usual;
        }
        if keeps.choices {
            settled.attentions = self.attentions;
            settled.situations = self.situations;
            settled.versions = self.versions;
        }
        if keeps.meanings {
            settled.foods = self.foods;
            settled.signs = self.signs;
            settled.changed = self.changed;
            settled.turned = self.turned;
            if let (Some(air), Some(old)) = (&mut settled.air, self.air) {
                air.kinds = old.kinds;
            }
        }
        settled
    }

    fn step(&mut self, watch: impl FnOnce(Scene)) {
        let Self {
            body,
            land,
            world,
            dice,
            things,
            mouths,
            alive,
            acts,
            attentions,
            open,
            ..
        } = self;
        let at = self.at;
        if self.age.is_multiple_of(LASTS as u64) {
            self.moment = self.calendar.random_range(0..self.kinds);
        }
        let moment = self.moment;
        let (feeds, tells) = match self.changed {
            true => (
                self.foods[MOMENTS + moment],
                self.signs[(moment + 1) % TONGUES],
            ),
            false => (self.foods[moment], self.signs[moment % TONGUES]),
        };
        // From here on, only what the body takes the moment for.
        let truth = moment;
        let moment = match (&mut self.air, &mut self.situations) {
            (Some(air), Some(situations)) => situations.feels(&air.blows(truth)),
            _ => truth,
        };
        let situation = moment;
        let moment = match &mut self.versions {
            Some(versions) => versions.place(situation),
            None if body.warned && self.turned[truth % MOMENTS] => situation + MORE_MOMENTS,
            None => situation,
        };
        attentions.iter_mut().for_each(|one| one.grows(moment + 1));
        let (mut reached, mut held) = (0, 0);
        for (kind, things) in things.iter_mut().enumerate() {
            for one in things {
                let (x, y) = land.toward(at, one.at);
                if x.hypot(y) > REACH {
                    continue;
                }
                if kind == feeds {
                    reached += 1;
                    held += u32::from(self.grip == Some(one.tastes[tells]));
                }
                *one = thing(land, world);
            }
        }
        // All cells know what the body eats, and that it spilled what it held badly.
        let meal = held as f32;
        let mut surprise = 0.0;
        if reached > 0 {
            surprise = meal - self.usual;
            self.usual += USUAL * surprise;
        }
        acts.iter_mut()
            .for_each(|acts| acts.reward(meal + surprise));
        if let Some(versions) = &mut self.versions {
            versions.brings(situation, meal);
        }
        let aside = match &self.versions {
            _ if !body.shelves => Vec::new(),
            Some(versions) => versions.aside(),
            // One that is told all: the meaning that does not hold.
            None => (0..MORE_MOMENTS + MOMENTS)
                .map(|place| {
                    body.warned
                        && self.turned[place % MORE_MOMENTS % MOMENTS] != (place >= MORE_MOMENTS)
                })
                .collect(),
        };
        let learners = attentions.iter_mut();
        learners.for_each(|one| {
            one.doubt(moment, meal);
            one.reward(meal, surprise, &aside);
        });

        let mut said: Vec<[f32; SIZE]> = things
            .iter()
            .map(|things| {
                let places: Vec<(f32, f32)> = things.iter().map(|thing| thing.at).collect();
                land.smell(at, &places)
            })
            .collect();
        let far = |thing: &Thing| {
            let (x, y) = land.toward(at, thing.at);
            x.hypot(y)
        };
        let near = things
            .iter()
            .flatten()
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        let near = near.expect("things");
        let strong = TASTE * (-(far(near) - REACH).max(0.0) / TASTES_AT).exp();
        // One half of the tongue tastes one way to hold, the other half the other.
        said.extend(near.tastes.map(|taste| {
            std::array::from_fn(|place| {
                if (place < SIZE / 2) == taste {
                    strong
                } else {
                    0.0
                }
            })
        }));

        let (mut push, mut votes) = ((0.0, 0.0), 0);
        let mut all_sway = vec![0.0; SENSES];
        for cell in (0..acts.len()).filter(|&cell| alive[cell]) {
            let mouth = mouths[cell];
            open[cell] = match body.hears {
                Hears::All | Hears::ByRote => vec![1.0; SENSES],
                Hears::Own(_) => attentions[cell].open(moment),
                Hears::Shared(_) => attentions[0].open(moment),
                Hears::Told(others) | Hears::ToldAll(others) => {
                    let all = matches!(body.hears, Hears::ToldAll(_));
                    let needs = |sense| match sense {
                        _ if sense == feeds => all || !mouth,
                        _ if sense == NOSES + tells => all || mouth,
                        _ => false,
                    };
                    (0..SENSES)
                        .map(|sense| if needs(sense) { 1.0 } else { others })
                        .collect()
                }
            };
            let open = &open[cell];
            let heard: Vec<[f32; SIZE]> = said
                .iter()
                .zip(open)
                .map(|(said, open)| said.map(|said| open * said))
                .collect();
            let heard = match body.hears {
                Hears::ByRote => by_moment(&heard, moment),
                _ => vec![mixed(&heard)],
            };
            let released = acts[cell].act(&heard, dice);
            match body.hears {
                Hears::Own(_) => {
                    let sway = acts[cell].swayed(&said, open, &released);
                    attentions[cell].remember(moment, &said, &sway);
                }
                Hears::Shared(_) => {
                    let sway = acts[cell].swayed(&said, open, &released);
                    all_sway
                        .iter_mut()
                        .zip(sway)
                        .for_each(|(all, one)| *all += one);
                }
                _ => {}
            }
            for place in (0..SIZE).filter(|&place| released[place]) {
                if mouth {
                    votes += if place < SIZE / 2 { 1 } else { -1 };
                } else {
                    let (sin, cos) = (TAU * place as f32 / SIZE as f32).sin_cos();
                    push = (push.0 + cos, push.1 + sin);
                }
            }
        }
        if let Hears::Shared(_) = body.hears {
            attentions[0].remember(moment, &said, &all_sway);
        }
        watch(Scene {
            at,
            things,
            feeds,
            tells,
            moment: truth,
            taken: moment,
            open,
            mouths,
            alive,
            grip: self.grip,
            reached,
            held,
        });
        self.age += 1;
        self.grip = (votes != 0).then_some(votes > 0);
        let kept = |old: f32, new: f32| INERTIA * old + (1.0 - INERTIA) * new;
        let moving = (kept(self.moving.0, push.0), kept(self.moving.1, push.1));
        self.moving = moving;
        let slowed = SPEED / moving.0.hypot(moving.1).max(SPEED);
        self.at.0 = (at.0 + slowed * moving.0).rem_euclid(land.side);
        self.at.1 = (at.1 + slowed * moving.1).rem_euclid(land.side);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::in_parallel;
    use crate::speech::gestures::shore;
    use crate::worlds::situations::FINDS;
    use crate::worlds::versions::TURNS;

    const LIFE: (usize, usize) = (4, 24_000);

    fn lives(body: Body, life: (usize, usize)) -> Vec<Told> {
        let seeds: Vec<u64> = (807_000..807_006).collect();
        in_parallel(&seeds, |&seed| body.live(&shore(), seed, life, |_| {}))
    }

    fn held(body: Body, life: (usize, usize), period: usize) -> u32 {
        lives(body, life).iter().map(|told| told.held[period]).sum()
    }

    fn hearing(hears: Hears) -> Body {
        Body { hears, ..body() }
    }

    #[test]
    fn each_job_learns_to_listen_to_its_own_cells() {
        let last = |told: &Told| told.heeded[3].clone();
        let (mut legs, mut mouths) = ([0.0; 2], [0.0; 2]);
        for heeded in lives(body(), LIFE).iter().map(last) {
            for (cell, [nose, tongue]) in heeded.into_iter().enumerate() {
                let job = if cell < 4 { &mut legs } else { &mut mouths };
                job[0] += nose;
                job[1] += tongue;
            }
        }
        assert!(legs[0] > 3.0 * legs[1]);
        assert!(mouths[1] > legs[1] * 2.0 && mouths[0] < legs[0]);
    }

    #[test]
    fn a_choice_of_ones_own_is_better_than_a_shared_one() {
        let life = (6, 24_000);
        let own = held(body(), life, 5);
        let shared = Heed {
            swayed: 0.05,
            ..HEEDS
        };
        assert!(2 * own > 3 * held(hearing(Hears::Shared(shared)), life, 5));
        assert!(own > 4 * held(hearing(Hears::All), life, 5));
    }

    #[test]
    fn a_shared_choice_is_the_same_for_all() {
        let mut heeds = false;
        hearing(Hears::Shared(HEEDS)).live(&shore(), 1, (2, 5_000), |scene| {
            assert!(scene.open.iter().all(|open| *open == scene.open[0]));
            heeds |= scene.open[0].iter().any(|open| *open < 1.0);
        });
        assert!(heeds);
        let mut differ = false;
        body().live(&shore(), 1, (2, 5_000), |scene| {
            differ |= scene.open.iter().any(|open| *open != scene.open[0]);
        });
        assert!(differ);
    }

    #[test]
    fn those_told_listen_to_what_their_job_needs() {
        for (hears, all) in [(Hears::Told(0.1), false), (Hears::ToldAll(0.1), true)] {
            hearing(hears).live(&shore(), 1, (2, 1_000), |scene| {
                for (cell, open) in scene.open.iter().enumerate() {
                    let mouth = cell >= 4;
                    for (sense, open) in open.iter().enumerate() {
                        let nose = sense == scene.feeds && (all || !mouth);
                        let tongue = sense == NOSES + scene.tells && (all || mouth);
                        assert_eq!(*open, if nose || tongue { 1.0 } else { 0.1 });
                    }
                }
            });
        }
    }

    #[test]
    fn only_what_is_held_well_feeds() {
        // Without mouths nothing is held, whatever is reached.
        let still = Body {
            mouths: 0,
            ..hearing(Hears::Told(0.1))
        };
        let told = still.live(&shore(), 1, (2, 5_000), |scene| {
            assert_eq!(scene.grip, None)
        });
        assert!(told.reached.iter().sum::<u32>() > 0);
        assert_eq!(told.held, [0, 0]);
        let body = hearing(Hears::Told(0.1));
        let (mut well, mut badly) = (0, 0);
        body.live(&shore(), 1, (2, 5_000), |scene| {
            assert!(scene.held <= scene.reached);
            well += scene.held;
            badly += scene.reached - scene.held;
        });
        assert!(well > 0 && badly > 0);
    }

    #[test]
    fn without_legs_a_body_stays_still() {
        let start = shore().side / 2.0;
        Body { legs: 0, ..body() }.live(&shore(), 1, (2, 100), |scene| {
            assert_eq!(scene.at, (start, start));
        });
    }

    #[test]
    fn foods_that_change_never_fed_and_have_another_tongue() {
        let changes = Body {
            event: Event::Change,
            ..body()
        };
        let mut pairs = [Vec::new(), Vec::new()];
        let mut step = 0;
        changes.live(&shore(), 1, (2, 20_000), |scene| {
            pairs[step / 20_000].push((scene.feeds, scene.tells));
            step += 1;
        });
        for pairs in &mut pairs {
            pairs.sort();
            pairs.dedup();
            assert_eq!(pairs.len(), MOMENTS);
        }
        for (food, _) in &pairs[0] {
            assert!(pairs[1].iter().all(|(other, _)| other != food));
        }
        // Moments follow the same calendar without the change: each one had another tongue.
        let mut before = Vec::new();
        body().live(&shore(), 1, (2, 20_000), |scene| before.push(scene.tells));
        let mut step = 0;
        changes.live(&shore(), 1, (2, 20_000), |scene| {
            assert_eq!(scene.tells == before[step], step < 20_000);
            step += 1;
        });
    }

    #[test]
    fn half_the_legs_replace_dead_mouths() {
        for event in [Event::Retrained, Event::Newborns] {
            let changes = Body { event, ..body() };
            let mut before = Vec::new();
            let mut step = 0;
            changes.live(&shore(), 1, (2, 8_000), |scene| {
                let late = step >= 8_000;
                for cell in 0..8 {
                    let mouth = if late { cell >= 2 } else { cell >= 4 };
                    assert_eq!(scene.mouths[cell], mouth);
                    assert_eq!(scene.alive[cell], !late || cell < 4);
                }
                if step == 7_999 {
                    before = scene.open.to_vec();
                }
                // The moment is the same just after half-life.
                if step == 8_000 {
                    let new = event == Event::Newborns;
                    assert_eq!(scene.open[2].iter().all(|open| *open == 1.0), new);
                    assert!(before[2].iter().any(|open| *open < 1.0));
                }
                step += 1;
            });
        }
    }

    #[test]
    fn a_leg_can_become_a_mouth() {
        let retrained = Body {
            event: Event::Retrained,
            ..body()
        };
        let life = (6, 24_000);
        let lives = lives(retrained, life);
        let of = |period: usize| lives.iter().map(|told| told.held[period]).sum::<u32>();
        assert!(of(3) < of(2) && 3 * of(5) > 2 * of(2));
    }

    #[test]
    fn links_are_counted() {
        let links = |hears| hearing(hears).live(&shore(), 1, (2, 10), |_| {}).links;
        let acts = 8 * SIZE * SIZE;
        let choice = 2 * MOMENTS * SENSES;
        assert_eq!(links(Hears::All), acts);
        assert_eq!(links(Hears::Own(HEEDS)), acts + 8 * choice);
        assert_eq!(links(Hears::Shared(HEEDS)), acts + choice);
        assert_eq!(links(Hears::ByRote), acts * SENSES * MOMENTS);
    }

    #[test]
    fn what_swayed_a_cell_is_strengthened_by_good_surprises_and_weakened_by_bad_ones() {
        let mut one = Attention::new(HEEDS);
        let mut sway = [0.0; SENSES];
        sway[3] = 1.0;
        for surprise in [1.0, -1.0] {
            one.remember(2, &[[0.0; SIZE]; SENSES], &sway);
            one.reward(0.0, surprise, &[]);
            assert!(one.swayed.links[2][3] * surprise > 0.0);
            one = Attention::new(HEEDS);
        }
        one.remember(2, &[[0.0; SIZE]; SENSES], &sway);
        one.reward(1.0, 1.0, &[]);
        assert_eq!(one.open(2)[3], 1.0);
        assert!(one.open(2)[4] < 1.0);
        assert_eq!(one.open(1), [1.0; SENSES]);
    }

    /// Steps just after half-life at which the body is not where it is after the other event.
    fn differs(a: Body, b: Body) -> bool {
        let path = |body: Body| {
            let mut path = Vec::new();
            body.live(&shore(), 1, (2, 8_000), |scene| {
                path.push((scene.at, scene.grip))
            });
            path
        };
        let (a, b) = (path(a), path(b));
        assert_eq!(a[..8_000], b[..8_000]);
        a != b
    }

    #[test]
    fn what_a_new_mouth_keeps_is_what_the_event_says() {
        let of = |event| Body { event, ..body() };
        // Newborns forget both, the others one of them.
        for event in [Event::NewActs, Event::NewChoice, Event::Newborns] {
            assert!(differs(of(Event::Retrained), of(event)));
        }
        assert!(differs(of(Event::Newborns), of(Event::NewChoice)));
        let mut open = Vec::new();
        for event in [Event::Retrained, Event::NewActs, Event::NewChoice] {
            let mut step = 0;
            of(event).live(&shore(), 1, (2, 8_000), |scene| {
                if step == 8_000 {
                    open.push(scene.open[2].clone());
                }
                step += 1;
            });
        }
        assert_eq!(open[0], open[1]);
        assert_eq!(open[2], [1.0; SENSES]);
        // When told whom to listen to, only acts can be forgotten.
        let told = |event| Body {
            hears: Hears::Told(0.1),
            ..of(event)
        };
        assert!(differs(told(Event::Retrained), told(Event::NewActs)));
        assert!(!differs(told(Event::Retrained), told(Event::NewChoice)));
    }

    #[test]
    fn a_leg_that_becomes_a_mouth_learns_as_fast_as_a_mouth() {
        // Mouths that never change what they do cannot learn to hold.
        let still = Plasticity {
            rate: 0.0,
            newborn: 0.0,
            ..MOUTHS
        };
        for event in [Event::Retrained, Event::NewActs] {
            let told = Body {
                event,
                ..hearing(Hears::Told(0.1))
            };
            let slow = Body {
                acts: [LEGS, still],
                ..told
            };
            let last = |body| held(body, (6, 16_000), 5);
            assert!(4 * last(told) > 5 * last(slow));
        }
    }

    #[test]
    fn what_was_loud_before_spilling_is_listened_to_less() {
        let mut one = Attention::new(HEEDS);
        let mut said = [[0.0; SIZE]; SENSES];
        said[3] = [1.0; SIZE];
        one.remember(2, &said, &[0.0; SENSES]);
        one.reward(0.0, -0.5, &[]);
        assert!(one.loud.links[2][3] < 0.0);
    }

    #[test]
    fn by_rote_each_moment_has_its_own_links() {
        let rote = |forgetting: f32| {
            let lasts = |p: Plasticity, rate: f32| Plasticity {
                rate,
                memory: Memory {
                    forgetting,
                    ..p.memory
                },
                ..p
            };
            Body {
                acts: [lasts(LEGS, 2.0), lasts(MOUTHS, 12.0)],
                ..hearing(Hears::ByRote)
            }
        };
        assert!(held(rote(0.00001), LIFE, 3) > 3 * held(hearing(Hears::All), LIFE, 3));
    }

    #[test]
    fn influence_may_learn_from_rewards_or_from_surprises_alone() {
        let mut sway = [0.0; SENSES];
        sway[3] = 1.0;
        // What is taught by a meal of 1 with a surprise of 0.5.
        for (rewards, taught) in [(true, 1.5), (false, 0.5)] {
            let mut one = Attention::new(Heed { rewards, ..HEEDS });
            one.remember(2, &[[0.0; SIZE]; SENSES], &sway);
            let remembered = one.swayed.traces[2][3];
            one.reward(1.0, 0.5, &[]);
            let expected = HEEDS.swayed * taught * remembered;
            assert!((one.swayed.links[2][3] - expected).abs() < 1e-5);
        }
    }

    #[test]
    fn legs_and_mouths_teach_the_shared_choice() {
        // Cells without links are swayed by nothing: without loudness, only the others can teach.
        let lost = Plasticity {
            rate: 0.0,
            newborn: 0.0,
            ..LEGS
        };
        for (acts, teaches) in [
            ([lost, MOUTHS], true),
            ([LEGS, lost], true),
            ([lost; 2], false),
        ] {
            let shared = Body {
                acts,
                ..hearing(Hears::Shared(Heed { loud: 0.0, ..HEEDS }))
            };
            let mut taught = false;
            shared.live(&shore(), 1, (2, 5_000), |scene| {
                taught |= scene.open[0].iter().any(|open| *open < 1.0);
            });
            assert_eq!(taught, teaches);
        }
    }

    fn saved(living: &Living) -> Living {
        serde_json::from_str(&serde_json::to_string(living).unwrap()).unwrap()
    }

    #[test]
    fn a_life_cut_anywhere_goes_on_as_if_it_never_stopped() {
        let heeds = [
            Hears::Own(HEEDS),
            Hears::Shared(HEEDS),
            Hears::Told(0.1),
            Hears::ByRote,
        ];
        for hears in heeds {
            let mut whole = hearing(hears).born(&shore(), 3);
            let mut cut = whole.clone();
            whole.live((1, 3_000), None, |_| {});
            // Not at the beginning of a moment.
            for steps in [1, 777, 1_000, 1_222] {
                cut.live((1, steps), None, |_| {});
                cut = saved(&cut);
            }
            assert_eq!(cut, whole);
        }
    }

    #[test]
    fn what_happened_to_a_body_is_kept() {
        for event in [Event::Change, Event::Retrained] {
            let mut whole = body().born(&shore(), 3);
            whole.live((1, 1_300), None, |_| {});
            whole.happens(event);
            let mut woken = saved(&whole);
            let mut path = [Vec::new(), Vec::new()];
            for (one, path) in [&mut whole, &mut woken].into_iter().zip(&mut path) {
                one.live((1, 1_300), None, |scene| {
                    path.push((scene.at, scene.feeds, scene.tells, scene.alive.to_vec()));
                });
            }
            assert_eq!(path[0], path[1]);
            assert_eq!(whole, woken);
        }
    }

    #[test]
    fn on_another_land_a_body_keeps_what_it_is_told_to() {
        let mut old = body().born(&shore(), 3);
        old.live((1, 6_200), None, |_| {});
        old.happens(Event::Change);
        let newborn = body().born(&shore(), 4);
        for (acts, choices, meanings) in [
            (true, true, true),
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let keeps = Keeps {
                acts,
                choices,
                meanings,
            };
            let moved = old.clone().settles(&shore(), 4, keeps);
            let from = |kept| if kept { &old } else { &newborn };
            assert_eq!(moved.acts, from(acts).acts);
            assert_eq!(moved.attentions, from(choices).attentions);
            assert_eq!(moved.foods, from(meanings).foods);
            assert_eq!(moved.signs, from(meanings).signs);
            assert_eq!(moved.things, newborn.things);
            assert_ne!(old.foods, newborn.foods);
            assert_eq!(moved.usual, from(acts).usual);
            assert_ne!(old.usual, newborn.usual);
            assert_eq!(moved.changed, meanings);
            assert_eq!(moved.age, 6_200);
        }
    }

    #[test]
    fn a_moment_that_fails_is_doubted_and_the_others_are_not() {
        for all in [false, true] {
            let doubt = Doubt { all, ..DOUBTS };
            let mut one = Attention::new(Heed { doubt, ..HEEDS });
            one.loud.links = vec![[4.0; SENSES]; MOMENTS];
            // Both moments feed well for long: nothing is forgotten.
            for step in 0..40_000 {
                one.doubt(step / 500 % 2, if step % 30 == 0 { 1.0 } else { 0.0 });
            }
            assert_eq!(one.loud.links[1], [4.0; SENSES]);
            // Then one brings nothing.
            for _ in 0..2_000 {
                one.doubt(1, 0.0);
            }
            assert!(one.loud.links[1][0] < 0.5);
            assert_eq!(one.loud.links[0][0] < 0.5, all);
            // It gets used to little, then what it learns stays.
            let little = |one: &mut Attention| {
                for step in 0..4_000 {
                    one.doubt(1, if step % 200 == 0 { 1.0 } else { 0.0 });
                }
            };
            little(&mut one);
            one.loud.links[1] = [4.0; SENSES];
            little(&mut one);
            assert!(one.loud.links[1][0] > 2.0);
        }
    }

    #[test]
    fn choices_fade_as_much_as_a_moment_falls_short() {
        for (lately, faded) in [(0.06, 0.0), (0.04, 0.2032), (0.0, 1.0)] {
            let mut one = Attention::new(Heed {
                doubt: DOUBTS,
                ..HEEDS
            });
            one.loud.links = vec![[4.0; SENSES]; MOMENTS];
            one.swayed.links = vec![[2.0; SENSES]; MOMENTS];
            (one.lately[2], one.often[2]) = (lately, 0.1);
            one.doubt(2, 0.0);
            let kept = 1.0 - 0.01 * faded;
            assert!((one.loud.links[2][0] - 4.0 * kept).abs() < 1e-5);
            assert!((one.swayed.links[2][0] - 2.0 * kept).abs() < 1e-5);
            assert_eq!(one.swayed.links[1], [2.0; SENSES]);
        }
    }

    #[test]
    fn a_cell_follows_what_each_moment_brings() {
        let hears = Hears::Own(Heed {
            doubt: DOUBTS,
            ..HEEDS
        });
        let mut living = hearing(hears).born(&shore(), 3);
        let (mut lately, mut spilled) = ([0.0; MOMENTS], 0);
        for _ in 0..8_000 {
            let mut meal = 0.0;
            living.live((1, 1), None, |scene| {
                meal = scene.held as f32;
                spilled += scene.reached - scene.held;
            });
            let now: &mut f32 = &mut lately[living.moment];
            *now += 0.004 * (meal - *now);
        }
        assert!(spilled > 0);
        assert!(lately.iter().filter(|lately| **lately > 0.0).count() > 1);
        assert_eq!(living.attentions[5].lately, lately);
    }

    #[test]
    fn a_body_that_doubts_goes_on_once_saved() {
        for doubt in [DOUBTS, DOUBTS_ALL] {
            let hears = Hears::Own(Heed { doubt, ..HEEDS });
            let mut whole = hearing(hears).born(&shore(), 3);
            whole.live((1, 30_000), None, |_| {});
            whole.upset(4, &mut Dice::seed_from_u64(1));
            whole.live((1, 1_300), None, |_| {});
            let mut woken = saved(&whole);
            assert_eq!(whole, woken);
            whole.live((1, 5_000), None, |_| {});
            woken.live((1, 5_000), None, |_| {});
            assert_eq!(whole, woken);
        }
    }

    #[test]
    fn bodies_saved_before_doubt_existed_wake_up_sure() {
        fn forget(value: &mut serde_json::Value) {
            if let Some(fields) = value.as_object_mut() {
                // Links have a doubt of their own, a number, which is older.
                fields.retain(|name, field| match name.as_str() {
                    "lately" | "often" | "finds" | "kinds" | "air" | "situations" | "turns"
                    | "warned" | "versions" | "turned" | "shelves" => false,
                    "doubt" => field.is_number(),
                    _ => true,
                });
                fields.values_mut().for_each(forget);
            } else if let Some(values) = value.as_array_mut() {
                values.iter_mut().for_each(forget);
            }
        }
        let mut living = body().born(&shore(), 3);
        living.live((1, 2_000), None, |_| {});
        let mut old = serde_json::to_value(&living).unwrap();
        forget(&mut old);
        assert!(!old.to_string().contains("often"));
        assert!(!old.to_string().contains("under"));
        assert_eq!(serde_json::from_value::<Living>(old).unwrap(), living);
    }

    #[test]
    #[should_panic(expected = "already changed")]
    fn foods_that_changed_once_for_all_cannot_be_upset() {
        let mut living = body().born(&shore(), 3);
        living.happens(Event::Change);
        living.upset(1, &mut Dice::seed_from_u64(1));
    }

    #[test]
    fn who_is_sure_forgets_nothing() {
        let mut one = Attention::new(HEEDS);
        let before = one.clone();
        for step in 0..5_000 {
            one.doubt(0, if step < 2_500 { 1.0 } else { 0.0 });
        }
        assert_eq!(one, before);
    }

    #[test]
    fn upset_moments_get_foods_that_fed_in_none_and_other_tongues() {
        for moments in [0, 1, 4] {
            let mut living = body().born(&shore(), 3);
            let mut dice = Dice::seed_from_u64(1);
            for _ in 0..20 {
                let (foods, signs) = (living.foods.clone(), living.signs.clone());
                let upset = living.upset(moments, &mut dice);
                assert_eq!(upset.len(), moments);
                for moment in 0..MOMENTS {
                    let changed = upset.contains(&moment);
                    assert_eq!(living.foods[moment] != foods[moment], changed);
                    assert_eq!(living.signs[moment] != signs[moment], changed);
                    assert!(!changed || !foods[..MOMENTS].contains(&living.foods[moment]));
                }
            }
        }
    }

    #[test]
    fn a_body_forgets_the_moments_it_is_told_to_or_all() {
        let mut living = body().born(&shore(), 3);
        living.live((1, 20_000), None, |_| {});
        let old = living.clone();
        living.forget(&[1]);
        let none = [0.0; SENSES];
        for (new, old) in living.attentions.iter().zip(&old.attentions) {
            for (new, old) in [(&new.loud, &old.loud), (&new.swayed, &old.swayed)] {
                assert!(old.links[1] != none && old.links[3] != none);
                assert_eq!((new.links[1], new.traces[1]), (none, none));
                assert_eq!((new.links[3], new.traces[3]), (old.links[3], old.traces[3]));
            }
        }
        // The last steps leave traces in the moment they belong to.
        let now = old.moment;
        assert_ne!(old.attentions[0].loud.traces[now], none);
        living.forget(&[now]);
        assert_eq!(living.attentions[0].loud.traces[now], none);
        assert_eq!(living.attentions[0].swayed.traces[now], none);
        assert_eq!(living.acts, old.acts);
        living.starts_over();
        assert_eq!(living.attentions, body().attentions());
        assert_eq!(living.usual, body().born(&shore(), 3).usual);
        assert_ne!(old.usual, living.usual);
        assert!(
            living
                .acts
                .iter()
                .zip(&old.acts)
                .all(|(new, old)| new != old)
        );
    }

    #[test]
    fn a_body_that_doubts_recovers_sooner() {
        let after = |doubt| {
            let seeds: Vec<u64> = (808_000..808_012).collect();
            let hears = Hears::Own(Heed { doubt, ..HEEDS });
            let held = in_parallel(&seeds, |&seed| {
                let mut living = hearing(hears).born(&shore(), seed);
                living.live((1, 100_000), None, |_| {});
                living.upset(4, &mut Dice::seed_from_u64(seed));
                living.live((1, 30_000), None, |_| {}).held[0]
            });
            held.iter().sum::<u32>()
        };
        assert!(after(DOUBTS) > after(SURE));
    }

    #[test]
    fn a_body_that_settles_in_the_middle_of_a_moment_may_meet_any() {
        let mut old = body().born(&shore(), 3);
        old.live((1, LASTS / 2), None, |_| {});
        let keeps = Keeps {
            acts: true,
            choices: true,
            meanings: true,
        };
        let met: std::collections::HashSet<usize> = (0..60)
            .map(|seed| old.clone().settles(&shore(), seed, keeps).moment)
            .collect();
        assert_eq!(met.len(), MOMENTS);
    }

    fn finder(p: Finds) -> Body {
        Body {
            finds: Some(p),
            ..body()
        }
    }

    #[test]
    fn a_body_that_finds_situations_is_not_told_which_moment_it_is() {
        let mut living = finder(FINDS).born(&shore(), 3);
        // All moments smell the same: nothing tells them apart.
        let air = living.air.as_mut().unwrap();
        air.kinds = vec![air.kinds[0]; MORE_MOMENTS];
        let (mut moments, mut taken) = (Vec::new(), Vec::new());
        living.live((1, 20_000), None, |scene| {
            moments.push(scene.moment);
            taken.push(scene.taken);
        });
        assert!((0..MOMENTS).all(|moment| moments.contains(&moment)));
        assert!(taken.iter().all(|taken| *taken == 0));
        assert_eq!(living.attentions[0].loud.links.len(), 1);
    }

    #[test]
    fn a_body_that_finds_situations_goes_on_once_saved() {
        let mut whole = finder(FINDS).born(&shore(), 3);
        whole.live((1, 5_300), None, |_| {});
        whole.happens(Event::Arrivals);
        whole.live((1, 5_300), None, |_| {});
        let mut woken = saved(&whole);
        assert_eq!(whole, woken);
        whole.live((1, 5_000), None, |_| {});
        woken.live((1, 5_000), None, |_| {});
        assert_eq!(whole, woken);
        assert!(whole.attentions[0].loud.links.len() > MOMENTS);
    }

    #[test]
    fn moments_never_met_come_with_foods_of_their_own() {
        let mut living = body().born(&shore(), 3);
        let mut foods = [None; MORE_MOMENTS];
        let signs = living.signs.clone();
        for (kinds, event) in [(MOMENTS, Event::Nothing), (MORE_MOMENTS, Event::Arrivals)] {
            living.happens(event);
            living.live((1, 30_000), None, |scene| {
                assert!(scene.moment < kinds && scene.taken == scene.moment);
                let food = foods[scene.moment].get_or_insert(scene.feeds);
                assert_eq!(*food, scene.feeds);
                assert_eq!(scene.tells, signs[scene.moment % TONGUES]);
            });
            let met: std::collections::HashSet<_> = foods.iter().flatten().collect();
            assert_eq!(met.len(), kinds);
        }
    }

    #[test]
    fn on_another_land_situations_go_with_choices_and_airs_with_meanings() {
        let mut old = finder(FINDS).born(&shore(), 3);
        old.live((1, 6_000), None, |_| {});
        old.happens(Event::Arrivals);
        let newborn = finder(FINDS).born(&shore(), 4);
        for (choices, meanings) in [(true, false), (false, true)] {
            let keeps = Keeps {
                acts: true,
                choices,
                meanings,
            };
            let moved = old.clone().settles(&shore(), 4, keeps);
            let from = |kept| if kept { &old } else { &newborn };
            assert_eq!(moved.situations, from(choices).situations);
            assert_eq!(moved.kinds, from(meanings).kinds);
            let airs = |one: &Living| one.air.as_ref().unwrap().kinds.clone();
            assert_eq!(airs(&moved), airs(from(meanings)));
            assert_ne!(airs(&old), airs(&newborn));
            assert_ne!(old.situations, newborn.situations);
        }
    }

    #[test]
    fn finding_situations_feeds_far_better_than_taking_all_for_one() {
        let one = Finds { most: 1, ..FINDS };
        let life = (1, 60_000);
        assert!(held(finder(FINDS), life, 0) > 2 * held(finder(one), life, 0));
    }

    #[test]
    fn nothing_of_the_calendar_reaches_a_body_that_finds_situations() {
        // Where all moments are alike, only the calendar tells them apart.
        let alike = |body: Body, doubt, calendar: u64, kinds| {
            let hears = Hears::Own(Heed { doubt, ..HEEDS });
            let mut living = Body { hears, ..body }.born(&shore(), 3);
            living.foods = vec![living.foods[0]; NOSES];
            living.signs = vec![living.signs[0]; TONGUES];
            if let Some(air) = &mut living.air {
                air.kinds = vec![air.kinds[0]; MORE_MOMENTS];
            }
            living.calendar = Dice::seed_from_u64(calendar);
            // Moments do not end at the same steps either.
            living.age = 250 * (calendar - 1);
            living.kinds = kinds;
            let mut path = Vec::new();
            living.live((1, 12_000), None, |scene| {
                path.push((scene.at, scene.grip, scene.held, scene.taken));
            });
            path
        };
        // So blurred that it makes several memories of one air.
        let many = Finds {
            noise: 2.0,
            near: 0.1,
            ..FINDS
        };
        let versions = Body {
            turns: Some(TURNS),
            ..finder(many)
        };
        let path = alike(versions, SURE, 1, MOMENTS);
        assert_eq!(path, alike(versions, SURE, 2, MOMENTS));
        for doubt in [SURE, DOUBTS, DOUBTS_ALL] {
            let path = alike(finder(many), doubt, 1, MOMENTS);
            assert!(path.iter().any(|(_, _, _, taken)| *taken > 2));
            assert_eq!(path, alike(finder(many), doubt, 2, MOMENTS));
            assert_eq!(path, alike(finder(many), doubt, 1, MORE_MOMENTS));
            // One that is told does not live the same.
            assert_ne!(
                alike(body(), doubt, 1, MOMENTS),
                alike(body(), doubt, 2, MOMENTS)
            );
        }
    }

    #[test]
    fn a_body_that_settles_among_more_moments_may_wake_up_in_any() {
        let mut old = body().born(&shore(), 3);
        old.live((1, LASTS / 2), None, |_| {});
        old.happens(Event::Arrivals);
        let keeps = Keeps {
            acts: true,
            choices: true,
            meanings: true,
        };
        let met: std::collections::HashSet<usize> = (0..80)
            .map(|seed| old.clone().settles(&shore(), seed, keeps).moment)
            .collect();
        assert_eq!(met.len(), MORE_MOMENTS);
    }

    #[test]
    #[should_panic(expected = "no foods left")]
    fn foods_cannot_change_once_more_moments_came() {
        let mut living = body().born(&shore(), 3);
        living.happens(Event::Arrivals);
        living.happens(Event::Change);
    }

    #[test]
    #[should_panic(expected = "memories, not moments")]
    fn a_body_that_finds_situations_cannot_be_told_which_moment_to_forget() {
        finder(FINDS).born(&shore(), 3).forget(&[1]);
    }

    #[test]
    fn starting_over_forgets_situations_too() {
        let mut living = finder(FINDS).born(&shore(), 3);
        living.live((1, 5_000), None, |_| {});
        assert!(!living.situations.as_ref().unwrap().known.is_empty());
        living.starts_over();
        assert!(living.situations.as_ref().unwrap().known.is_empty());
        assert_eq!(living.attentions[0].loud.links.len(), 1);
    }

    #[test]
    fn doubting_all_reaches_all_memories() {
        let heed = Heed {
            doubt: DOUBTS_ALL,
            ..HEEDS
        };
        let mut one = Attention::new(heed);
        one.grows(9);
        one.loud.links = vec![[4.0; SENSES]; 9];
        one.often[0] = 0.1;
        one.doubt(2, 0.0);
        assert!(one.loud.links.iter().flatten().all(|link| *link < 4.0));
    }

    #[test]
    fn meanings_turn_and_turn_back() {
        let mut living = body().born(&shore(), 3);
        let first = living.meanings();
        let mut other = living.meanings();
        let which = living.upset(2, &mut Dice::seed_from_u64(1));
        let second = living.meanings();
        for turn in 0..4 {
            living.turns(&which, &mut other);
            let (now, was) = if turn % 2 == 0 {
                (&first, &second)
            } else {
                (&second, &first)
            };
            for moment in 0..MOMENTS {
                assert_eq!(living.foods[moment], now.0[moment]);
                assert_eq!(living.signs[moment], now.1[moment]);
                let turned = turn % 2 == 1 && which.contains(&moment);
                assert_eq!(living.turned[moment], turned);
                assert_eq!(now.0[moment] != was.0[moment], which.contains(&moment));
            }
        }
    }

    #[test]
    fn a_body_that_keeps_versions_goes_on_once_saved() {
        let keeper = Body {
            turns: Some(TURNS),
            ..finder(FINDS)
        };
        let mut whole = keeper.born(&shore(), 3);
        whole.live((1, 60_000), None, |_| {});
        whole.upset(4, &mut Dice::seed_from_u64(1));
        whole.live((1, 7_300), None, |_| {});
        let mut woken = saved(&whole);
        assert_eq!(whole, woken);
        whole.live((1, 5_000), None, |_| {});
        woken.live((1, 5_000), None, |_| {});
        assert_eq!(whole, woken);
        assert!(whole.attentions[0].loud.links.len() > MOMENTS);
    }

    #[test]
    fn one_that_is_warned_has_choices_apart_for_the_other_meaning() {
        let warned = Body {
            warned: true,
            ..body()
        };
        let mut living = warned.born(&shore(), 3);
        living.live((1, 20_000), None, |_| {});
        let before = living.clone();
        let which = living.upset(4, &mut Dice::seed_from_u64(1));
        assert_eq!(which.len(), 4);
        let mut taken = std::collections::HashSet::new();
        living.live((1, 10_000), None, |scene| {
            assert_eq!(scene.taken, scene.moment + MORE_MOMENTS);
            taken.insert(scene.taken);
        });
        let rooms = |one: &Living| one.attentions[0].loud.links.len();
        assert!(taken.len() > 2 && rooms(&living) > rooms(&before));
    }

    /// One that keeps versions, and one that wipes out, as in experiment 29.
    fn keeper() -> Body {
        Body {
            turns: Some(TURNS),
            shelves: true,
            ..finder(FINDS)
        }
    }

    #[test]
    fn keeping_versions_brings_the_old_meaning_back_sooner_than_wiping_it_out() {
        let after = |body: Body| {
            let seeds: Vec<u64> = (809_000..809_016).collect();
            let held = in_parallel(&seeds, |&seed| {
                let mut living = body.born(&shore(), seed);
                living.live((1, 80_000), None, |_| {});
                let mut other = living.meanings();
                let which = living.upset(4, &mut Dice::seed_from_u64(seed));
                living.live((1, 40_000), None, |_| {});
                living.turns(&which, &mut other);
                living.live((1, 30_000), None, |_| {}).held[0]
            });
            held.iter().sum::<u32>()
        };
        let doubt = Doubt {
            forgets: 0.03,
            ..DOUBTS
        };
        let wipes = Body {
            hears: Hears::Own(Heed { doubt, ..HEEDS }),
            ..finder(FINDS)
        };
        assert!(after(keeper()) as f32 > 1.2 * after(wipes) as f32);
    }

    #[test]
    fn a_turn_reaches_the_body_by_what_feeds_only() {
        for (body, told) in [
            (keeper(), false),
            (
                Body {
                    warned: true,
                    ..body()
                },
                true,
            ),
        ] {
            let mut living = body.born(&shore(), 3);
            living.live((1, 60_000), None, |_| {});
            // Said to have turned, though the same things feed.
            let mut turned = living.clone();
            let mut same = living.meanings();
            turned.turns(&[0, 1, 2, 3], &mut same);
            assert_eq!(turned.meanings(), living.meanings());
            let path = |mut one: Living| {
                let mut path = Vec::new();
                one.live((1, 3_000), None, |scene| path.push((scene.at, scene.taken)));
                path
            };
            assert_eq!(path(turned) != path(living.clone()), told);
            // And nothing else of it changes at that step.
            let mut upset = living.clone();
            upset.upset(4, &mut Dice::seed_from_u64(1));
            upset.foods = living.foods.clone();
            upset.signs = living.signs.clone();
            upset.turned = living.turned;
            assert_eq!(upset, living);
        }
    }

    #[test]
    fn choices_put_aside_do_not_fade() {
        let links = |one: &Living| -> Vec<Vec<[f32; SENSES]>> {
            let cells = one.attentions.iter();
            let both = cells.flat_map(|one| [&one.loud, &one.swayed]);
            both.map(|one| one.links.clone()).collect()
        };
        for (shelves, body) in [(true, keeper()), (false, keeper())] {
            let mut living = Body { shelves, ..body }.born(&shore(), 3);
            living.live((1, 80_000), None, |_| {});
            living.upset(4, &mut Dice::seed_from_u64(1));
            living.live((1, 10_000), None, |_| {});
            let (before, mut aside) = (links(&living), living.versions.as_ref().unwrap().aside());
            assert!(aside.contains(&true) && aside.contains(&false));
            living.live((1, 200), None, |_| {});
            let still = living.versions.as_ref().unwrap().aside();
            aside
                .iter_mut()
                .zip(still)
                .for_each(|(one, still)| *one &= still);
            let after = links(&living);
            for place in (0..aside.len()).filter(|&place| aside[place]) {
                let same = before.iter().zip(&after).all(|(a, b)| a[place] == b[place]);
                assert_eq!(same, shelves);
            }
            assert_ne!(before, after);
            // Nothing late can be credited to them.
            let traces = living
                .attentions
                .iter()
                .flat_map(|one| [&one.loud, &one.swayed]);
            for traces in traces.map(|one| &one.traces) {
                for place in (0..aside.len()).filter(|&place| aside[place]) {
                    assert!(traces[place].iter().all(|trace| trace.abs() < 1e-3));
                }
            }
        }
    }

    #[test]
    fn one_told_all_puts_aside_the_meaning_that_does_not_hold() {
        let body = Body {
            warned: true,
            shelves: true,
            ..body()
        };
        let mut living = body.born(&shore(), 3);
        living.live((1, 60_000), None, |_| {});
        let which = living.upset(2, &mut Dice::seed_from_u64(1));
        let before = living.clone();
        living.live((1, 20_000), None, |_| {});
        for moment in 0..MOMENTS {
            let row = |one: &Living| one.attentions[0].loud.links[moment];
            assert_eq!(row(&before) == row(&living), which.contains(&moment));
        }
        // Back to the first one: the other is put aside in its turn.
        let mut other = before.meanings();
        living.turns(&which, &mut other);
        let before = living.clone();
        living.live((1, 20_000), None, |_| {});
        for &moment in &which {
            let row = |one: &Living, place: usize| one.attentions[0].loud.links[place];
            assert_ne!(row(&before, moment), row(&living, moment));
            let aside = moment + MORE_MOMENTS;
            assert_eq!(row(&before, aside), row(&living, aside));
        }
    }

    #[test]
    fn versions_go_with_choices_and_are_forgotten_with_them() {
        let mut living = keeper().born(&shore(), 3);
        living.live((1, 60_000), None, |_| {});
        living.upset(4, &mut Dice::seed_from_u64(1));
        living.live((1, 10_000), None, |_| {});
        let new = Some(Versions::new(TURNS));
        assert_ne!(living.versions, new);
        let settles = |choices, meanings| {
            let keeps = Keeps {
                acts: true,
                choices,
                meanings,
            };
            living.clone().settles(&shore(), 9, keeps)
        };
        assert_eq!(settles(true, true).versions, living.versions);
        assert_eq!(settles(true, true).turned, [true; MOMENTS]);
        assert_eq!(settles(false, false).versions, new);
        assert_eq!(settles(false, false).turned, [false; MOMENTS]);
        living.starts_over();
        assert_eq!(living.versions, new);
    }
}
