//! The numeric engine: the rules of [`Body`](crate::life::body::Body) for a whole amibe, on flat arrays.
//!
//! Every rule stays local, as in `Body`; only the representation changes. Kinds are small integers,
//! memory and links are arrays of `f32`, and a signal its receiver would refuse as a duplicate is not
//! sent at all. Lives are identical to those of `Body` bit for bit: see the tests. One exception: with
//! `food_gain` or `danger_loss` at 0, `Body` takes food or danger for a scent, and the engine does not.

use serde::{Deserialize, Serialize};

use crate::life::body::Physiology;

/// Compounds per amibe.
pub const SIZE: usize = 12;
/// Scents a world can have at most.
pub const MAX_SCENTS: usize = 32;
/// One presence per scent. Scents the world does not have stay at 0.
pub type Presence = [f32; MAX_SCENTS];
const NEIGHBOURS: [[usize; 2]; SIZE] = neighbours();

/// The two ring neighbours of each compound, in ascending order.
const fn neighbours() -> [[usize; 2]; SIZE] {
    let mut all = [[0; 2]; SIZE];
    let mut i = 0;
    while i < SIZE {
        let (a, b) = ((i + SIZE - 1) % SIZE, (i + 1) % SIZE);
        all[i] = if a < b { [a, b] } else { [b, a] };
        i += 1;
    }
    all
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    Scent(usize),
    Food,
    Danger,
}

/// What one compound senses during a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sense {
    pub place: usize,
    pub what: What,
    pub intensity: f32,
}

/// What an amibe releases when it touches something: what happened, and the scents present then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lesson {
    pub outcome: f32,
    /// Without it, a receiver ties the outcome to whatever it smells itself.
    pub scents: Option<Presence>,
}

/// A wave started by one compound. It reaches each compound once.
#[derive(Debug, Clone, PartialEq)]
struct Cascade {
    origin: usize,
    what: What,
    /// Bit `i` is set once compound `i` has been sent this cascade.
    reached: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Message {
    to: u8,
    ttl: u8,
    cascade: u32,
    strength: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Engine {
    p: Physiology,
    step: u64,
    pub energy: [f32; SIZE],
    // Memory of scents: `[scent][compound]`.
    meaning: Vec<[f32; SIZE]>,
    habituation: Vec<[f32; SIZE]>,
    intensity: Vec<[f32; SIZE]>,
    sensed_at: Vec<[u64; SIZE]>,
    last_seen: Vec<[u64; SIZE]>,
    /// `weight[from][to]`: 1 for ring links, 0 where there is no link.
    weight: [[f32; SIZE]; SIZE],
    /// Compounds that fired during this step.
    active: u16,
    pub pushes: [f32; SIZE],
    // Reused from one step to the next, so that a step allocates nothing.
    /// Lessons released during the last step.
    #[serde(skip)]
    pub lessons: Vec<Lesson>,
    #[serde(skip)]
    cascades: Vec<Cascade>,
    #[serde(skip)]
    queue: Vec<Message>,
}

impl Engine {
    /// `scents` is the number of scents in the world it will live in.
    pub fn new(p: Physiology, scents: usize) -> Self {
        assert!(scents <= MAX_SCENTS, "{scents} scents is too many");
        let mut weight = [[0.0; SIZE]; SIZE];
        for (from, near) in NEIGHBOURS.iter().enumerate() {
            for &to in near {
                weight[from][to] = 1.0;
            }
        }
        Self {
            p,
            step: 0,
            energy: [p.initial_energy; SIZE],
            meaning: vec![[0.0; SIZE]; scents],
            habituation: vec![[0.0; SIZE]; scents],
            intensity: vec![[0.0; SIZE]; scents],
            sensed_at: vec![[0; SIZE]; scents],
            last_seen: vec![[0; SIZE]; scents],
            weight,
            active: 0,
            pushes: [0.0; SIZE],
            lessons: Vec::new(),
            cascades: Vec::new(),
            queue: Vec::new(),
        }
    }

    /// Gives every compound the same innate expectation of a scent.
    pub fn teach(&mut self, scent: usize, meaning: f32) {
        self.meaning[scent] = [meaning; SIZE];
    }

    /// Every compound keeps only this share of what it expects from scents.
    pub fn fade(&mut self, kept: f32) {
        for meaning in self.meaning.iter_mut().flatten() {
            *meaning *= kept;
        }
    }

    pub fn scent_count(&self) -> usize {
        self.meaning.len()
    }

    /// What each compound expects from a scent.
    pub fn meaning(&self, scent: usize) -> &[f32; SIZE] {
        &self.meaning[scent]
    }

    /// Did this compound fire during the last step?
    pub fn is_active(&self, compound: usize) -> bool {
        self.active & (1 << compound) != 0
    }

    /// How strongly each compound smelled a scent during the last step.
    pub fn smelled(&self, scent: usize) -> [f32; SIZE] {
        std::array::from_fn(|i| {
            let now = self.step > 0 && self.sensed_at[scent][i] == self.step;
            if now { self.intensity[scent][i] } else { 0.0 }
        })
    }

    /// Lives as long as its total energy is positive.
    pub fn is_alive(&self) -> bool {
        self.energy.iter().sum::<f32>() > 0.0
    }

    /// One time step: metabolism, then what is sensed, then the messages it causes.
    pub fn step(&mut self, senses: &[Sense]) {
        self.step += 1;
        self.active = 0;
        self.pushes = [0.0; SIZE];
        self.lessons.clear();
        self.cascades.clear();
        self.queue.clear();
        self.metabolism();
        for sense in senses {
            self.sense(*sense);
        }
        let mut next = 0;
        while let Some(&message) = self.queue.get(next) {
            next += 1;
            self.hear(message);
        }
    }

    /// Learns from another amibe's lesson. Every compound that is not exhausted receives it.
    pub fn listen(&mut self, lesson: Lesson, strength: f32) {
        for i in 0..SIZE {
            if self.energy[i] > 0.0 {
                let presence = lesson.scents.unwrap_or_else(|| self.presence(i));
                self.learn(i, lesson.outcome, strength, presence);
            }
        }
    }

    fn metabolism(&mut self) {
        let p = &self.p;
        let mut given = [0.0; SIZE];
        for (i, given) in given.iter_mut().enumerate() {
            let energy = (self.energy[i] - p.basal_cost).max(-p.max_energy);
            let amount = energy * p.diffusion;
            if amount > 0.0 {
                *given = amount;
                self.energy[i] = energy - amount - amount;
            } else {
                self.energy[i] = energy;
            }
        }
        for (i, &amount) in given.iter().enumerate() {
            if amount > 0.0 {
                for to in NEIGHBOURS[i] {
                    self.energy[to] = (self.energy[to] + amount).min(p.max_energy);
                }
            }
        }
        for (from, row) in self.weight.iter_mut().enumerate() {
            for (to, weight) in row.iter_mut().enumerate() {
                if !NEIGHBOURS[from].contains(&to) {
                    *weight *= p.link_retention;
                    if *weight < p.link_prune {
                        *weight = 0.0;
                    }
                }
            }
        }
    }

    fn valence(&self, what: What) -> f32 {
        match what {
            What::Food => self.p.food_gain,
            What::Danger => -self.p.danger_loss,
            What::Scent(_) => 0.0,
        }
    }

    fn sense(&mut self, sense: Sense) {
        let Sense {
            place: i,
            what,
            intensity,
        } = sense;
        let max = self.p.max_energy;
        let valence = self.valence(what) * intensity;
        self.energy[i] = (self.energy[i] + valence).clamp(-max, max);
        let mut ignored = false;
        if let What::Scent(scent) = what {
            self.intensity[scent][i] = intensity;
            self.sensed_at[scent][i] = self.step;
            ignored = self.expose(i, scent);
        }
        if self.energy[i] <= 0.0 {
            return;
        }
        self.associate(i, valence, 1.0);
        // A compound that the touch exhausts returned above: it learns nothing and tells nothing.
        if valence != 0.0 {
            self.lessons.push(Lesson {
                outcome: valence,
                scents: Some(self.presence(i)),
            });
        }
        if let What::Scent(scent) = what {
            self.pushes[i] += self.p.drive * self.meaning[scent][i] * intensity;
        }
        if ignored || intensity < self.p.threshold {
            return;
        }
        self.active |= 1 << i;
        let cascade = self.cascades.len() as u32;
        self.cascades.push(Cascade {
            origin: i,
            what,
            reached: 1 << i,
        });
        self.emit(i, cascade, intensity, self.p.ttl);
    }

    fn hear(&mut self, message: Message) {
        let i = message.to as usize;
        let Cascade { origin, what, .. } = self.cascades[message.cascade as usize];
        if self.energy[i] <= 0.0 {
            return;
        }
        self.associate(i, self.valence(what), message.strength);
        if let What::Scent(scent) = what
            && self.expose(i, scent)
        {
            return;
        }
        if self.active & (1 << i) != 0 {
            self.strengthen(i, origin);
        }
        if message.ttl > 1 {
            self.emit(i, message.cascade, message.strength, message.ttl - 1);
        }
    }

    /// Returns `true` if the scent must be ignored (habituation).
    fn expose(&mut self, i: usize, scent: usize) -> bool {
        let p = &self.p;
        let elapsed = self.step - self.last_seen[scent][i];
        self.last_seen[scent][i] = self.step;
        if self.meaning[scent][i].abs() > p.meaning {
            return false;
        }
        let level = &mut self.habituation[scent][i];
        *level *= power(p.habituation_retention, elapsed);
        let ignored = *level > p.habituation_limit;
        *level += p.habituation_rate * (1.0 - *level);
        ignored
    }

    /// How present each scent still is to a compound.
    fn presence(&self, i: usize) -> Presence {
        let mut presence = [0.0; MAX_SCENTS];
        for (scent, presence) in presence.iter_mut().enumerate().take(self.meaning.len()) {
            let intensity = self.intensity[scent][i];
            // Most scents of a rich world are not around.
            if intensity != 0.0 {
                let elapsed = self.step - self.sensed_at[scent][i];
                *presence = intensity * power(self.p.scent_retention, elapsed);
            }
        }
        presence
    }

    fn associate(&mut self, i: usize, outcome: f32, strength: f32) {
        if outcome != 0.0 {
            self.learn(i, outcome, strength, self.presence(i));
        }
    }

    fn learn(&mut self, i: usize, outcome: f32, strength: f32, presence: Presence) {
        let p = &self.p;
        if p.association_rate == 0.0 {
            return;
        }
        let mut announced = 0.0;
        for (meaning, presence) in self.meaning.iter().zip(presence) {
            announced += presence * meaning[i];
        }
        for (meaning, presence) in self.meaning.iter_mut().zip(presence) {
            let meaning = &mut meaning[i];
            let expected = p.surprise * announced + (1.0 - p.surprise) * *meaning;
            *meaning += p.association_rate * strength * presence * (outcome - expected);
        }
    }

    fn strengthen(&mut self, i: usize, with: usize) {
        if NEIGHBOURS[i].contains(&with) {
            return;
        }
        let rate = self.p.hebbian_rate;
        let row = &mut self.weight[i];
        if row[with] > 0.0 {
            row[with] += rate * (1.0 - row[with]);
            return;
        }
        let learned = || (0..SIZE).filter(|to| !NEIGHBOURS[i].contains(to) && row[*to] > 0.0);
        if learned().count() >= self.p.max_learned_links {
            let weakest = learned()
                .filter(|&to| row[to] < rate)
                .min_by(|&a, &b| row[a].total_cmp(&row[b]));
            let Some(weakest) = weakest else { return };
            row[weakest] = 0.0;
        }
        row[with] = rate;
    }

    fn emit(&mut self, i: usize, cascade: u32, strength: f32, ttl: u8) {
        let p = &self.p;
        self.energy[i] = (self.energy[i] - p.fire_cost * strength).max(-p.max_energy);
        let reached = &mut self.cascades[cascade as usize].reached;
        for (to, weight) in self.weight[i].iter().enumerate() {
            let strength = strength * weight * p.attenuation;
            // Messages are handled in the order they are sent: the first one sent to a compound is the
            // one it would perceive, and it would refuse all the others.
            if *weight > 0.0 && strength >= p.threshold && *reached & (1 << to) == 0 {
                *reached |= 1 << to;
                self.queue.push(Message {
                    to: to as u8,
                    ttl,
                    cascade,
                    strength,
                });
            }
        }
    }
}

/// Compares what lasts, not the work buffers of the last step.
impl PartialEq for Engine {
    fn eq(&self, other: &Self) -> bool {
        (self.p, self.step, self.energy, self.active, self.pushes)
            == (
                other.p,
                other.step,
                other.energy,
                other.active,
                other.pushes,
            )
            && (&self.meaning, &self.habituation, &self.intensity)
                == (&other.meaning, &other.habituation, &other.intensity)
            && (&self.sensed_at, &self.last_seen, self.weight)
                == (&other.sensed_at, &other.last_seen, other.weight)
    }
}

fn power(base: f32, exponent: u64) -> f32 {
    match exponent {
        0 => 1.0,
        1 => base,
        _ => base.powf(exponent as f32),
    }
}
