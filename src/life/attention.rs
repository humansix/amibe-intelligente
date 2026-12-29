//! Many senses, of which one matters at a time. A gate learns which one to listen to: when a reward spreads
//! through the body, what smelled more than usual just before it is listened to more in such moments.
//!
//! Each sense smells one kind of thing. At any moment one kind only feeds, and the body feels which moment it
//! is, but nothing says what to smell then.

use std::f32::consts::TAU;

use rand::{RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::base::engine::SIZE;
use crate::life::nerves::{Nerves, PLASTICITY, Plasticity};
use crate::speech::gestures::{INERTIA, REACH, SPEED, Shore};

/// What the pushes listen to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Listens {
    /// All senses at once, as if they were one.
    Mixed,
    /// All senses at once, each through its own links.
    Each,
    /// All senses at once, each through links of its own for each moment.
    ByRote,
    /// All senses three times: as if they were one, each through its own links, and each through links of its
    /// own for each moment.
    Layers,
    /// The right sense, given by hand. The others are let through this much.
    Right(f32),
    /// The senses that a gate lets through, as if they were one.
    Gate(Gate),
    /// The senses that a gate lets through, each through its own links.
    GateEach(Gate),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Opens {
    /// To one sense drawn by chance. A reward keeps the choice made before it.
    One,
    /// To each sense or not, by chance. A reward keeps the choices made before it.
    Some,
    /// To all at first, then less to those whose link is weaker than the strongest. A reward keeps what smelled
    /// more than usual before it: nothing is tried by chance.
    Softly,
}

/// How a gate chooses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    /// How much a reward changes the links from moments to senses. Nothing is learned if 0.
    pub rate: f32,
    /// Share of the memory of what was chosen or smelled kept at each step.
    pub trace: f32,
    /// Steps between two choices by chance. A new moment makes it choose again at once.
    pub stays: usize,
    /// Share of a link lost at each step by a starving body.
    pub forgetting: f32,
    /// If not, all moments are the same to it.
    pub knows: bool,
    /// How fast it gets used to how strong each sense usually is. It compares them with each other if 0.
    pub habit: f32,
    pub opens: Opens,
    /// What is let through at least of each sense, when it opens softly.
    pub least: f32,
    /// Steps by which the rewards reach it later than they reach the links that push.
    pub late: usize,
}

/// The best of those tried on practice seeds, over five meadows.
pub const HEED: Gate = Gate {
    rate: 1.0,
    trace: 0.8,
    stays: 1,
    forgetting: 0.001,
    knows: true,
    habit: 0.01,
    opens: Opens::Softly,
    least: 0.0,
    late: 0,
};

/// Pushes that learn faster than those of a body with two senses.
pub const PUSHES: Plasticity = Plasticity {
    rate: 6.0,
    ..PLASTICITY
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meadow {
    /// Kinds of things, and as many senses.
    pub senses: usize,
    /// Things of each kind.
    pub things: usize,
    /// Kinds of moments, no more than senses. Each has its own food.
    pub moments: usize,
    /// How long a moment lasts.
    pub lasts: usize,
    /// What a thing that does not feed at this moment is worth.
    pub others: f32,
    /// Some senses are up to this many times stronger, others as many times weaker. All are alike if 1.
    pub uneven: f32,
    /// Steps between reaching a thing and its reward.
    pub late: usize,
}

pub fn meadow() -> Meadow {
    Meadow {
        senses: 8,
        things: 4,
        moments: 4,
        lasts: 500,
        others: 0.0,
        uneven: 1.0,
        late: 0,
    }
}

/// What can be seen at one step.
pub struct Scene<'a> {
    pub at: (f32, f32),
    /// By kind.
    pub things: &'a [Vec<(f32, f32)>],
    pub feeds: usize,
    /// How much each sense is let through, from 0 to 1.
    pub open: &'a [f32],
    /// Meals of this step.
    pub fed: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    /// For each period, things that fed and others reached.
    pub meals: Vec<u32>,
    pub others: Vec<u32>,
    /// For each period, the sum over its steps of the share that the sense of what feeds has in what is let through.
    pub heeded: Vec<f32>,
    /// Links that a body has, and those it uses at each step.
    pub links: usize,
    pub used: usize,
}

const STRONGEST: f32 = 8.0;

/// Links from moments to senses. Senses compete: what counts is how strong a link is beside the others.
pub(crate) struct Choice {
    p: Gate,
    links: Vec<Vec<f32>>,
    traces: Vec<Vec<f32>>,
    usual: Vec<f32>,
    satiety: f32,
    open: Vec<f32>,
    left: usize,
    moment: usize,
}

impl Choice {
    pub(crate) fn new(p: Gate, moments: usize, senses: usize) -> Self {
        Self {
            p,
            links: vec![vec![0.0; senses]; moments],
            traces: vec![vec![0.0; senses]; moments],
            usual: vec![0.0; senses],
            satiety: 0.0,
            open: vec![1.0; senses],
            left: 0,
            moment: 0,
        }
    }

    /// How much each sense is let through.
    pub(crate) fn choose(
        &mut self,
        moment: usize,
        smells: &[[f32; SIZE]],
        rng: &mut StdRng,
    ) -> &[f32] {
        let moment = if self.p.knows { moment } else { 0 };
        for trace in self.traces.iter_mut().flatten() {
            *trace *= self.p.trace;
        }
        let links = &self.links[moment];
        let traces = &mut self.traces[moment];
        if self.p.opens == Opens::Softly {
            // What smells more than the others just before a reward is what to listen to.
            let strong: Vec<f32> = smells
                .iter()
                .map(|smell| smell.iter().sum::<f32>() / SIZE as f32)
                .collect();
            let mean = strong.iter().sum::<f32>() / strong.len() as f32;
            let most = links.iter().copied().fold(f32::MIN, f32::max);
            for (sense, trace) in traces.iter_mut().enumerate() {
                let usual = &mut self.usual[sense];
                let expected = if self.p.habit > 0.0 { *usual } else { mean };
                *trace += strong[sense] - expected;
                *usual += self.p.habit * (strong[sense] - *usual);
                self.open[sense] = (links[sense] - most).exp().max(self.p.least);
            }
            return &self.open;
        }
        if self.left == 0 || moment != self.moment {
            if self.p.opens == Opens::Some {
                for (sense, trace) in traces.iter_mut().enumerate() {
                    let odds = 1.0 / (1.0 + (-links[sense]).exp());
                    self.open[sense] = f32::from(rng.random::<f32>() < odds);
                    *trace += self.open[sense] - odds;
                }
            } else {
                let pulls: Vec<f32> = links.iter().map(|link| link.exp()).collect();
                let total: f32 = pulls.iter().sum();
                let mut drawn = rng.random::<f32>() * total;
                let chosen = pulls
                    .iter()
                    .position(|pull| {
                        drawn -= pull;
                        drawn < 0.0
                    })
                    .unwrap_or(pulls.len() - 1);
                for (sense, trace) in traces.iter_mut().enumerate() {
                    self.open[sense] = f32::from(sense == chosen);
                    *trace += self.open[sense] - pulls[sense] / total;
                }
            }
            (self.left, self.moment) = (self.p.stays, moment);
        }
        self.left -= 1;
        &self.open
    }

    pub(crate) fn reward(&mut self, reward: f32, satiety: f32) {
        self.satiety *= satiety;
        if reward > 0.0 {
            self.satiety = 1.0;
        }
        let kept = 1.0 - self.p.forgetting * (1.0 - self.satiety);
        let traces = self.traces.iter().flatten();
        for (link, trace) in self.links.iter_mut().flatten().zip(traces) {
            *link = (*link * kept + self.p.rate * reward * trace).clamp(-STRONGEST, STRONGEST);
        }
    }
}

pub(crate) fn mixed(felt: &[[f32; SIZE]]) -> [f32; SIZE] {
    std::array::from_fn(|i| felt.iter().map(|felt| felt[i]).sum())
}

/// All senses as one, then each, then each in each moment: nothing for the moments that are not now.
fn layers(felt: &[[f32; SIZE]], moment: usize, moments: usize) -> Vec<[f32; SIZE]> {
    let mut all = vec![mixed(felt)];
    all.extend(felt);
    for one in 0..moments {
        let now = f32::from(one == moment);
        all.extend(felt.iter().map(|felt| felt.map(|felt| now * felt)));
    }
    all
}

impl Meadow {
    /// The sense of what feeds at each moment, before half-life and after: then no moment keeps its own.
    fn meanings(&self, rng: &mut StdRng) -> [Vec<usize>; 2] {
        let mut draw = || {
            let mut senses: Vec<usize> = (0..self.senses).collect();
            senses.shuffle(rng);
            senses.truncate(self.moments);
            senses
        };
        let before = draw();
        loop {
            let after = draw();
            if before.iter().zip(&after).all(|(a, b)| a != b) {
                return [before, after];
            }
        }
    }

    pub fn live(
        &self,
        land: &Shore,
        seed: u64,
        listens: Listens,
        plasticity: Plasticity,
        (periods, period): (usize, usize),
        mut watch: impl FnMut(Scene),
    ) -> Told {
        assert!(self.senses > 1 && self.moments <= self.senses);
        let mut world = StdRng::seed_from_u64(seed);
        let mut rng = StdRng::seed_from_u64(world.random());
        let mut calendar = StdRng::seed_from_u64(world.random());
        let volumes: Vec<f32> = (0..self.senses)
            .map(|_| self.uneven.powf(calendar.random_range(-1.0..=1.0)))
            .collect();
        let meanings = self.meanings(&mut world);
        let mut things: Vec<Vec<(f32, f32)>> = (0..self.senses)
            .map(|_| {
                (0..self.things)
                    .map(|_| land.somewhere(&mut world))
                    .collect()
            })
            .collect();
        let kinds = match listens {
            Listens::Each | Listens::ByRote | Listens::GateEach(_) => self.senses,
            Listens::Layers => 1 + self.senses * (1 + self.moments),
            _ => 1,
        };
        let sets = if listens == Listens::ByRote {
            self.moments
        } else {
            1
        };
        let mut nerves: Vec<Nerves> = (0..sets)
            .map(|_| Nerves::new(plasticity, kinds, &mut rng))
            .collect();
        let mut gate = match listens {
            Listens::Gate(p) | Listens::GateEach(p) => {
                Some(Choice::new(p, self.moments, self.senses))
            }
            _ => None,
        };
        let mut at = (land.side / 2.0, land.side / 2.0);
        let mut moving = (0.0f32, 0.0f32);
        let mut moment = 0;
        // Rewards on their way.
        let longest = self.late
            + match listens {
                Listens::Gate(gate) | Listens::GateEach(gate) => gate.late,
                _ => 0,
            };
        let mut coming = vec![0.0; longest + 1];
        let gates = if gate.is_some() { self.senses } else { 0 };
        // Those of other moments receive nothing.
        let heard = match listens {
            Listens::Layers => 1 + 2 * self.senses,
            _ => kinds,
        };
        let mut told = Told {
            meals: vec![0; periods],
            others: vec![0; periods],
            heeded: vec![0.0; periods],
            links: sets * kinds * SIZE * SIZE + gates * self.moments,
            used: heard * SIZE * SIZE + gates,
        };
        for step in 0..periods * period {
            let now = step / period;
            if step % self.lasts == 0 {
                moment = calendar.random_range(0..self.moments);
            }
            let feeds = meanings[usize::from(2 * step >= periods * period)][moment];
            let mut reward = 0.0;
            let before = told.meals[now];
            for (kind, things) in things.iter_mut().enumerate() {
                for thing in things {
                    let (x, y) = land.toward(at, *thing);
                    if x.hypot(y) > REACH {
                        continue;
                    }
                    *thing = land.somewhere(&mut world);
                    if kind == feeds {
                        told.meals[now] += 1;
                        reward += 1.0;
                    } else {
                        told.others[now] += 1;
                        reward += self.others;
                    }
                }
            }
            coming[step % (longest + 1)] = reward;
            let sent = |late: usize| match step >= late {
                true => coming[(step - late) % (longest + 1)],
                false => 0.0,
            };
            let reward = sent(self.late);
            let set = if sets > 1 { moment } else { 0 };
            nerves[set].reward(reward);
            let smell = |kind: usize| {
                land.smell(at, &things[kind])
                    .map(|smell| smell * volumes[kind])
            };
            let mut felt: Vec<[f32; SIZE]> = (0..self.senses).map(smell).collect();
            let open = match (&mut gate, listens) {
                (Some(gate), _) => {
                    gate.reward(sent(self.late + gate.p.late), plasticity.satiety);
                    gate.choose(moment, &felt, &mut rng).to_vec()
                }
                (_, Listens::Right(others)) => (0..self.senses)
                    .map(|sense| if sense == feeds { 1.0 } else { others })
                    .collect(),
                _ => vec![1.0; self.senses],
            };
            watch(Scene {
                at,
                things: &things,
                feeds,
                open: &open,
                fed: told.meals[now] - before,
            });
            told.heeded[now] += open[feeds] / open.iter().sum::<f32>().max(1e-6);
            for (felt, open) in felt.iter_mut().zip(&open) {
                felt.iter_mut().for_each(|one| *one *= open);
            }
            felt = match listens {
                Listens::Layers => layers(&felt, moment, self.moments),
                _ if kinds == 1 => vec![mixed(&felt)],
                _ => felt,
            };
            let pushes = nerves[set].act(&felt, &mut rng);
            let mut push = (0.0, 0.0);
            for place in (0..SIZE).filter(|&place| pushes[place]) {
                let (sin, cos) = (TAU * place as f32 / SIZE as f32).sin_cos();
                push = (push.0 + cos, push.1 + sin);
            }
            let kept = |old: f32, new: f32| INERTIA * old + (1.0 - INERTIA) * new;
            moving = (kept(moving.0, push.0), kept(moving.1, push.1));
            let slowed = SPEED / moving.0.hypot(moving.1).max(SPEED);
            at.0 = (at.0 + slowed * moving.0).rem_euclid(land.side);
            at.1 = (at.1 + slowed * moving.1).rem_euclid(land.side);
        }
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::gestures::shore;

    fn live(meadow: Meadow, listens: Listens, seed: u64, long: (usize, usize)) -> Told {
        meadow.live(&shore(), seed, listens, PUSHES, long, |_| {})
    }

    /// Meals of four lives, in each half.
    fn meals(meadow: Meadow, listens: Listens) -> [u32; 2] {
        (0..4).fold([0; 2], |sum, seed| {
            let told = live(meadow, listens, seed, (2, 15_000));
            [sum[0] + told.meals[0], sum[1] + told.meals[1]]
        })
    }

    fn gate(p: Gate) -> Choice {
        Choice::new(p, 2, 3)
    }

    const STILL: Plasticity = Plasticity {
        rate: 0.0,
        ..PUSHES
    };

    /// The second sense smells most.
    const SMELLS: [[f32; SIZE]; 3] = [[0.1; SIZE], [0.6; SIZE], [0.2; SIZE]];

    #[test]
    fn a_body_that_heeds_eats_almost_as_well_as_if_it_was_told_what_to_smell() {
        let heeds = meals(meadow(), Listens::Gate(HEED));
        let told = meals(meadow(), Listens::Right(0.0));
        let all = meals(meadow(), Listens::Mixed);
        for half in 0..2 {
            assert!(5 * heeds[half] > 3 * told[half], "{heeds:?} {told:?}");
            assert!(2 * heeds[half] > 3 * all[half], "{heeds:?} {all:?}");
        }
    }

    #[test]
    fn a_gate_that_ignores_the_moment_or_is_rewarded_late_helps_less() {
        let [_, heeds] = meals(meadow(), Listens::Gate(HEED));
        let blind = Gate {
            knows: false,
            ..HEED
        };
        let misled = Gate { late: 200, ..HEED };
        for other in [blind, misled] {
            let [_, other] = meals(meadow(), Listens::Gate(other));
            assert!(2 * heeds > 3 * other, "{heeds} {other}");
        }
    }

    #[test]
    fn a_gate_that_learns_nothing_lets_all_through() {
        let still = Gate { rate: 0.0, ..HEED };
        let long = (2, 3_000);
        let gated = live(meadow(), Listens::Gate(still), 1, long);
        let all = live(meadow(), Listens::Mixed, 1, long);
        assert_eq!((gated.meals, gated.others), (all.meals, all.others));
    }

    #[test]
    fn what_smells_before_a_reward_is_heeded_in_such_moments_only() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut gate = gate(HEED);
        gate.choose(1, &SMELLS, &mut rng);
        gate.reward(1.0, 0.999);
        let open = gate.choose(1, &SMELLS, &mut rng).to_vec();
        assert!(open[1] == 1.0 && open[0] < open[2] && open[2] < 1.0);
        assert_eq!(gate.choose(0, &SMELLS, &mut rng), [1.0; 3]);
        // A harm does the opposite.
        gate.links = vec![vec![0.0; 3]; 2];
        gate.satiety = 0.0;
        gate.reward(-1.0, 0.999);
        assert!(gate.links[1][1] < gate.links[1][0]);
        assert_eq!(gate.satiety, 0.0, "a harm does not sate");
        // It may keep all senses a little open.
        let mut ajar = self::gate(Gate { least: 0.1, ..HEED });
        ajar.links[0] = vec![STRONGEST, 0.0, STRONGEST - 1.0];
        let open = ajar.choose(0, &SMELLS, &mut rng);
        assert_eq!([open[0], open[1]], [1.0, 0.1]);
        assert!((open[2] - (-1.0f32).exp()).abs() < 1e-6);
        let mut blind = self::gate(Gate {
            knows: false,
            ..HEED
        });
        blind.choose(1, &SMELLS, &mut rng);
        blind.reward(1.0, 0.999);
        assert!(blind.choose(0, &SMELLS, &mut rng)[0] < 1.0);
    }

    #[test]
    fn a_gate_gets_used_to_a_strong_smell_and_forgets_when_hungry() {
        let mut rng = StdRng::seed_from_u64(2);
        let mut used = gate(HEED);
        (0..2_000).for_each(|_| _ = used.choose(0, &SMELLS, &mut rng));
        let mut louder = SMELLS;
        louder[0] = [0.3; SIZE];
        used.choose(0, &louder, &mut rng);
        used.reward(1.0, 0.999);
        assert!(used.links[0][0] > 5.0 * used.links[0][1].abs());
        let learned = used.links[0][0];
        used.reward(0.0, 0.999);
        assert!(used.links[0][0] > 0.9999 * learned);
        (0..5_000).for_each(|_| used.reward(0.0, 0.999));
        assert!(used.links[0][0] < 0.1 * learned);
    }

    #[test]
    fn chance_opens_one_sense_or_some_and_keeps_what_was_rewarded() {
        let mut rng = StdRng::seed_from_u64(3);
        for opens in [Opens::One, Opens::Some] {
            let mut gate = gate(Gate {
                opens,
                stays: 5,
                ..HEED
            });
            let first = gate.choose(0, &SMELLS, &mut rng).to_vec();
            assert!(first.iter().all(|open| [0.0, 1.0].contains(open)));
            if opens == Opens::One {
                assert_eq!(first.iter().sum::<f32>(), 1.0);
            }
            (0..4).for_each(|_| assert_eq!(gate.choose(0, &SMELLS, &mut rng), first));
            gate.reward(1.0, 0.999);
            for (link, open) in gate.links[0].iter().zip(&first) {
                assert_eq!(*link > 0.0, *open == 1.0);
                assert!(*link != 0.0, "what was not chosen loses");
            }
            // Strong links decide, and a new moment chooses again before the time is up.
            gate.links = vec![vec![STRONGEST, -STRONGEST, -STRONGEST]; 2];
            gate.links[1].rotate_right(1);
            for _ in 0..5 {
                assert_eq!(gate.choose(1, &SMELLS, &mut rng), [0.0, 1.0, 0.0]);
                assert_eq!(gate.choose(0, &SMELLS, &mut rng), [1.0, 0.0, 0.0]);
            }
        }
    }

    #[test]
    fn at_half_life_no_moment_keeps_its_food() {
        let mut feeds = vec![Vec::new(); 2];
        let mut step = 0;
        let watch = |scene: Scene| {
            feeds[step / 20_000].push(scene.feeds);
            assert_eq!(scene.things.len(), 8);
            step += 1;
        };
        let told = meadow().live(&shore(), 4, Listens::Right(0.0), PUSHES, (4, 10_000), watch);
        assert_eq!(told.heeded, [10_000.0; 4]);
        let kinds = |half: &[usize]| {
            let mut kinds = half.to_vec();
            kinds.sort();
            kinds.dedup();
            kinds.len()
        };
        assert_eq!([kinds(&feeds[0]), kinds(&feeds[1])], [4, 4]);
        // One kind of moment: its food is another in the second half.
        let one = Meadow {
            moments: 1,
            ..meadow()
        };
        let mut feeds = Vec::new();
        let watch = |scene: Scene| feeds.push(scene.feeds);
        one.live(&shore(), 5, Listens::Mixed, PUSHES, (2, 100), watch);
        assert!(feeds[..100].iter().all(|kind| *kind == feeds[0]));
        assert!(feeds[100..].iter().all(|kind| *kind == feeds[100]));
        assert_ne!(feeds[0], feeds[100]);
        for seed in 0..20 {
            let [before, after] = meadow().meanings(&mut StdRng::seed_from_u64(seed));
            assert!(before.iter().zip(&after).all(|(a, b)| a != b));
        }
    }

    #[test]
    fn rewards_come_late_and_others_harm_if_asked() {
        let late = Meadow {
            late: 40,
            ..meadow()
        };
        let [_, late] = meals(late, Listens::Right(0.0));
        let [_, usual] = meals(meadow(), Listens::Right(0.0));
        assert!(usual > 2 * late, "{usual} {late}");
        let harmful = Meadow {
            others: -0.3,
            ..meadow()
        };
        let reached = |meadow| live(meadow, Listens::Mixed, 1, (2, 15_000)).others[1];
        assert!(reached(meadow()) > 2 * reached(harmful));
    }

    #[test]
    fn a_gate_waits_for_late_rewards_as_the_rest_of_the_body_does() {
        // With no patience at all, what smells when a late reward comes has nothing to do with it.
        let short = Gate { trace: 0.0, ..HEED };
        let long = Gate {
            rate: 0.3,
            trace: 0.95,
            ..HEED
        };
        let late = Meadow {
            late: 10,
            ..meadow()
        };
        let [_, short] = meals(late, Listens::Gate(short));
        let [_, long] = meals(late, Listens::Gate(long));
        assert!(3 * long > 4 * short, "{long} {short}");
    }

    #[test]
    fn uneven_senses_change_lives_and_what_is_heeded_is_a_share() {
        let uneven = Meadow {
            uneven: 4.0,
            ..meadow()
        };
        let long = (2, 5_000);
        let [even, uneven] = [meadow(), uneven].map(|m| live(m, Listens::Mixed, 1, long));
        assert_ne!((&even.meals, &even.others), (&uneven.meals, &uneven.others));
        assert!(
            even.heeded
                .iter()
                .all(|sum| (sum / 5_000.0 - 0.125).abs() < 1e-3)
        );
        let leaks = live(meadow(), Listens::Right(0.5), 1, long);
        assert!((leaks.heeded[0] / 5_000.0 - 1.0 / 4.5).abs() < 1e-3);
    }

    #[test]
    fn by_rote_each_moment_learns_apart() {
        // With one kind of moment it is the body whose senses have their own links.
        let one = Meadow {
            moments: 1,
            ..meadow()
        };
        let long = (2, 5_000);
        let lives =
            |m| [Listens::ByRote, Listens::Each].map(|listens| live(m, listens, 1, long).meals);
        let [rote, each] = lives(one);
        assert_eq!(rote, each);
        let [rote, each] = lives(meadow());
        assert_ne!(rote, each);
        // Once it has learned, before half-life, knowing the moment pays.
        let quick = Plasticity {
            rate: 12.0,
            ..PUSHES
        };
        let learned = |listens| -> u32 {
            let live = |seed| {
                let told = meadow().live(&shore(), seed, listens, quick, (10, 6_000), |_| {});
                told.meals[3..5].iter().sum::<u32>()
            };
            (0..6).map(live).sum()
        };
        let [rote, each] = [Listens::ByRote, Listens::Each].map(learned);
        assert!(4 * rote > 5 * each, "{rote} {each}");
    }

    #[test]
    fn layers_hear_all_then_each_then_each_in_its_moment() {
        let heard = layers(&SMELLS, 1, 2);
        let first: Vec<f32> = heard.iter().map(|row| row[0]).collect();
        assert!((first[0] - 0.9).abs() < 1e-6);
        assert_eq!(first[1..], [0.1, 0.6, 0.2, 0.0, 0.0, 0.0, 0.1, 0.6, 0.2]);
    }

    #[test]
    fn layers_and_gates_with_own_links_learn_too() {
        let born = meadow().live(&shore(), 1, Listens::Layers, STILL, (2, 15_000), |_| {});
        for listens in [Listens::Layers, Listens::GateEach(HEED)] {
            let told = live(meadow(), listens, 1, (2, 15_000));
            assert!(told.meals[1] > 2 * born.meals[1], "{listens:?}");
        }
    }

    #[test]
    fn links_grow_with_senses_and_moments_only_if_learned_by_rote() {
        let count = |listens| {
            let told = live(meadow(), listens, 1, (1, 1));
            [told.links, told.used]
        };
        assert_eq!(count(Listens::Mixed), [144, 144]);
        assert_eq!(count(Listens::Gate(HEED)), [144 + 32, 144 + 8]);
        assert_eq!(count(Listens::Each), [8 * 144; 2]);
        assert_eq!(count(Listens::ByRote), [32 * 144, 8 * 144]);
        assert_eq!(count(Listens::GateEach(HEED)), [8 * 144 + 32, 8 * 144 + 8]);
        assert_eq!(count(Listens::Layers), [41 * 144, 17 * 144]);
    }
}
