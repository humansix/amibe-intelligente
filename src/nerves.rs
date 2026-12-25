//! Links between compounds that learn which acts to do. Nothing says what an act is for.
//!
//! A compound that receives enough releases one packet, or none: chance decides, and what it receives only
//! changes the odds: one in two when it receives nothing. A link remembers for a while how unexpected the
//! release, or the silence, it took part in was. When a
//! reward spreads through the amibe, each link changes by what it remembers, whatever the others do.

use rand::{RngExt, rngs::StdRng};

use crate::engine::SIZE;

/// What each compound senses, one row per kind.
pub type Senses = Vec<[f32; SIZE]>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plasticity {
    /// How much a reward changes the links that took part.
    pub rate: f32,
    /// Share of the memory of a release kept at each step.
    pub trace: f32,
    /// Share of a link lost at each step by a starving amibe. One that has just eaten loses nothing.
    pub forgetting: f32,
    /// Share of satiety kept at each step.
    pub satiety: f32,
    /// Links start at random between minus this and this.
    pub newborn: f32,
    pub strongest: f32,
}

pub const PLASTICITY: Plasticity = Plasticity {
    rate: 3.0,
    trace: 0.9,
    forgetting: 0.001,
    satiety: 0.999,
    newborn: 0.3,
    strongest: 8.0,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Nerves {
    p: Plasticity,
    /// `[kind][from][to]`: excites if positive, inhibits if negative.
    links: Vec<[[f32; SIZE]; SIZE]>,
    traces: Vec<[[f32; SIZE]; SIZE]>,
    satiety: f32,
}

impl Nerves {
    /// `kinds` is the number of kinds of things sensed.
    pub fn new(p: Plasticity, kinds: usize, rng: &mut StdRng) -> Self {
        let mut links = vec![[[0.0; SIZE]; SIZE]; kinds];
        for link in links.iter_mut().flatten().flatten() {
            *link = rng.random_range(-p.newborn..=p.newborn);
        }
        Self {
            p,
            traces: vec![[[0.0; SIZE]; SIZE]; kinds],
            links,
            satiety: 0.0,
        }
    }

    /// Which compounds release a packet.
    pub fn act(&mut self, senses: &[[f32; SIZE]], rng: &mut StdRng) -> [bool; SIZE] {
        let mut received = [0.0f32; SIZE];
        // Each kind also spreads through the amibe and holds back what all the compounds sense alike.
        let felt: Senses = senses
            .iter()
            .map(|sensed| {
                let common = sensed.iter().sum::<f32>() / SIZE as f32;
                sensed.map(|one| one - common)
            })
            .collect();
        for (links, felt) in self.links.iter().zip(&felt) {
            for (links, felt) in links.iter().zip(felt) {
                for (received, link) in received.iter_mut().zip(links) {
                    *received += link * felt;
                }
            }
        }
        let odds = received.map(|received| 1.0 / (1.0 + (-received).exp()));
        let released = odds.map(|odds| rng.random::<f32>() < odds);
        for (traces, felt) in self.traces.iter_mut().zip(&felt) {
            for (traces, felt) in traces.iter_mut().zip(felt) {
                for (to, trace) in traces.iter_mut().enumerate() {
                    let unexpected = f32::from(released[to]) - odds[to];
                    *trace = *trace * self.p.trace + felt * unexpected;
                }
            }
        }
        released
    }

    /// The reward of this step: positive after a meal, negative after a harm, 0 most of the time.
    pub fn reward(&mut self, reward: f32) {
        self.satiety = if reward > 0.0 {
            1.0
        } else {
            self.satiety * self.p.satiety
        };
        let kept = self.kept();
        let traces = self.traces.iter().flatten().flatten();
        for (link, trace) in self.links.iter_mut().flatten().flatten().zip(traces) {
            let changed = *link * kept + self.p.rate * reward * trace;
            *link = changed.clamp(-self.p.strongest, self.p.strongest);
        }
    }

    /// Share of what it knows that an amibe keeps at this step.
    pub fn kept(&self) -> f32 {
        1.0 - self.p.forgetting * (1.0 - self.satiety)
    }

    /// `[kind][from][to]`.
    pub fn links(&self) -> &[[[f32; SIZE]; SIZE]] {
        &self.links
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    const LASTING: Plasticity = Plasticity {
        forgetting: 0.0,
        ..PLASTICITY
    };

    fn one_side() -> Senses {
        let mut sensed = [0.0; SIZE];
        sensed[2] = 0.8;
        vec![sensed]
    }

    fn rate_of(nerves: &Nerves, compound: usize) -> f32 {
        let mut nerves = nerves.clone();
        let mut rng = StdRng::seed_from_u64(99);
        let acts = (0..2_000).filter(|_| nerves.act(&one_side(), &mut rng)[compound]);
        acts.count() as f32 / 2_000.0
    }

    #[test]
    fn an_act_followed_by_a_reward_comes_back_and_a_punished_one_goes() {
        for (reward, compound) in [(1.0, 5), (1.0, 9), (-1.0, 5)] {
            let mut rng = StdRng::seed_from_u64(1);
            let mut nerves = Nerves::new(LASTING, 1, &mut rng);
            let before = rate_of(&nerves, compound);
            for _ in 0..1_000 {
                let acts = nerves.act(&one_side(), &mut rng);
                nerves.reward(if acts[compound] { 0.2 * reward } else { 0.0 });
            }
            let after = rate_of(&nerves, compound);
            assert!((after - before) * reward > 0.1, "{before} {after}");
        }
    }

    #[test]
    fn without_reward_nothing_is_learned_and_what_all_sense_alike_says_nothing() {
        let mut rng = StdRng::seed_from_u64(2);
        let mut nerves = Nerves::new(LASTING, 1, &mut rng);
        let born = nerves.links().to_vec();
        for _ in 0..100 {
            nerves.act(&one_side(), &mut rng);
            nerves.reward(0.0);
        }
        assert_eq!(nerves.links(), born);
        let mut nerves = Nerves::new(LASTING, 1, &mut rng);
        let born = nerves.links().to_vec();
        nerves.act(&[[0.5; SIZE]], &mut rng);
        nerves.reward(1.0);
        assert_eq!(nerves.links(), born);
    }

    #[test]
    fn hunger_forgets_and_a_meal_stops_it() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut hungry = Nerves::new(PLASTICITY, 1, &mut rng);
        let size = |nerves: &Nerves| {
            nerves
                .links()
                .iter()
                .flatten()
                .flatten()
                .map(|l| l.abs())
                .sum::<f32>()
        };
        let mut fed = hungry.clone();
        let mut poisoned = hungry.clone();
        poisoned.reward(-1.0);
        assert!(poisoned.kept() < 0.9991, "poison does not feed");
        let born = size(&hungry);
        for step in 0..1_000 {
            hungry.reward(0.0);
            fed.reward(if step % 10 == 0 { 1.0 } else { 0.0 });
        }
        assert!((size(&hungry) / born - (-1.0f32).exp()).abs() < 0.01);
        assert!(size(&fed) / born > 0.98);
    }

    #[test]
    fn links_stay_within_bounds() {
        let mut rng = StdRng::seed_from_u64(4);
        let mut nerves = Nerves::new(PLASTICITY, 1, &mut rng);
        for _ in 0..2_000 {
            nerves.act(&one_side(), &mut rng);
            nerves.reward(5.0);
        }
        let mut links = nerves.links().iter().flatten().flatten();
        assert!(links.all(|link| link.abs() <= PLASTICITY.strongest));
    }
}
