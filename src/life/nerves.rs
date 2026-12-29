//! Links between compounds that learn which acts to do. Nothing says what an act is for.
//!
//! A compound that receives enough releases one packet, or none: chance decides, and what it receives only
//! changes the odds: one in two when it receives nothing. A link remembers for a while how unexpected the
//! release, or the silence, it took part in was. When a
//! reward spreads through the amibe, each link changes by what it remembers, whatever the others do.
//!
//! A link may also keep an engraved copy of itself, which hunger does not fade, and links may be born and die.

use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::base::engine::SIZE;

/// What each compound senses, one row per kind.
pub type Senses = Vec<[f32; SIZE]>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Plasticity {
    /// How much a reward changes the links that took part.
    pub rate: f32,
    /// Share of the memory of a release kept at each step.
    pub trace: f32,
    /// Share of satiety kept at each step.
    pub satiety: f32,
    /// Links start at random between minus this and this.
    pub newborn: f32,
    pub strongest: f32,
    /// Share of the rate that a body loses when it has just eaten well: one that fails learns faster.
    pub alert: f32,
    /// How much the kinds of things sensed compete: the most striking one is felt more, the others less. All
    /// are felt alike if 0.
    pub focus: f32,
    pub memory: Memory,
}

/// When links are engraved.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Engraved {
    AtMeals,
    /// At meals too, but more after an outcome further from the usual one.
    BySurprise,
    /// At every step.
    Always,
}

/// What becomes of links once learned.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    /// Share of a link lost at each step by a starving amibe. One that has just eaten loses nothing.
    pub forgetting: f32,
    /// Forgetting follows hunger to this power: from the first steps without a meal if 1, only after many if 2.
    pub patience: i32,
    /// A poor meal leaves hungry: a reward sates for what it is worth, up to 1. Otherwise any reward sates fully.
    pub tasted: bool,
    /// How fast the links that took part are engraved. Hunger brings links back to what is engraved: nothing if 0.
    pub engraves: f32,
    pub engraved: Engraved,
    /// Share of what is engraved lost when a starving amibe is harmed. Of the links themselves if nothing is
    /// ever engraved.
    pub shaken: f32,
    /// Share of forgetting that also reaches what is engraved: a long hunger makes instinct itself doubtful.
    pub doubt: f32,
    /// Share of the links that exist at birth.
    pub born: f32,
    /// Links born at each meal or harm, anywhere, for a starving amibe. One that has just eaten grows none.
    pub sprouts: f32,
    /// Odds that a link too weak to matter dies, at each meal or harm.
    pub dies: f32,
}

/// Hunger fades all links alike, and all exist for life.
pub const FADING: Memory = Memory {
    forgetting: 0.001,
    patience: 1,
    tasted: false,
    engraves: 0.0,
    engraved: Engraved::AtMeals,
    shaken: 0.0,
    doubt: 0.0,
    born: 1.0,
    sprouts: 0.0,
    dies: 0.0,
};

/// The best of those tried on practice seeds: hunger brings links back to what meals engraved, and harms shake
/// what is engraved when hunger lasts.
pub const ENGRAVED: Memory = Memory {
    patience: 2,
    tasted: true,
    engraves: 1.0,
    shaken: 0.5,
    ..FADING
};

/// A link weaker than this may die, if what is engraved is weak too. Links are born weaker.
const WEAK: f32 = 0.3;
/// Weight of the last outcome in the usual one.
const USUAL: f32 = 0.05;

pub const PLASTICITY: Plasticity = Plasticity {
    rate: 3.0,
    trace: 0.9,
    satiety: 0.999,
    newborn: 0.3,
    strongest: 8.0,
    alert: 0.0,
    focus: 0.0,
    memory: FADING,
};

/// Each kind is felt by its share of what stands out, to this power. The mean of these weights is 1.
fn focus(felt: &mut Senses, power: f32) {
    let strengths: Vec<f32> = felt
        .iter()
        .map(|felt| felt.iter().map(|one| one.abs()).sum::<f32>().powf(power))
        .collect();
    let mean = strengths.iter().sum::<f32>() / felt.len() as f32;
    if mean > 0.0 {
        for (felt, strength) in felt.iter_mut().zip(strengths) {
            felt.iter_mut().for_each(|one| *one *= strength / mean);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nerves {
    p: Plasticity,
    /// `[kind][from][to]`: excites if positive, inhibits if negative.
    links: Vec<[[f32; SIZE]; SIZE]>,
    traces: Vec<[[f32; SIZE]; SIZE]>,
    engraved: Vec<[[f32; SIZE]; SIZE]>,
    /// The others have no strength and no trace.
    exist: Vec<[[bool; SIZE]; SIZE]>,
    satiety: f32,
    /// Mean of the last outcomes.
    usual: f32,
}

impl Nerves {
    /// `kinds` is the number of kinds of things sensed.
    pub fn new(p: Plasticity, kinds: usize, rng: &mut impl Rng) -> Self {
        let mut links = vec![[[0.0; SIZE]; SIZE]; kinds];
        for link in links.iter_mut().flatten().flatten() {
            *link = rng.random_range(-p.newborn..=p.newborn);
        }
        let mut exist = vec![[[true; SIZE]; SIZE]; kinds];
        if p.memory.born < 1.0 {
            let all = exist.iter_mut().flatten().flatten();
            for (exists, link) in all.zip(links.iter_mut().flatten().flatten()) {
                *exists = rng.random::<f32>() < p.memory.born;
                *link *= f32::from(*exists);
            }
        }
        Self {
            p,
            traces: vec![[[0.0; SIZE]; SIZE]; kinds],
            engraved: vec![[[0.0; SIZE]; SIZE]; kinds],
            exist,
            links,
            satiety: 0.0,
            usual: 0.0,
        }
    }

    /// Links given at birth. They are engraved, as if learned long ago: hunger does not fade them, harms may.
    pub fn inborn(p: Plasticity, links: Vec<[[f32; SIZE]; SIZE]>) -> Self {
        let kinds = links.len();
        Self {
            p,
            traces: vec![[[0.0; SIZE]; SIZE]; kinds],
            engraved: links.clone(),
            exist: vec![[[true; SIZE]; SIZE]; kinds],
            links,
            satiety: 0.0,
            usual: 0.0,
        }
    }

    /// Learns otherwise from now on, and keeps what it has learned.
    pub fn learns_as(&mut self, p: Plasticity) {
        self.p = p;
    }

    /// Which compounds release a packet.
    pub fn act(&mut self, senses: &[[f32; SIZE]], rng: &mut impl Rng) -> [bool; SIZE] {
        let mut received = [0.0f32; SIZE];
        // Each kind also spreads through the amibe and holds back what all the compounds sense alike.
        let mut felt: Senses = senses
            .iter()
            .map(|sensed| {
                let common = sensed.iter().sum::<f32>() / SIZE as f32;
                sensed.map(|one| one - common)
            })
            .collect();
        if self.p.focus > 0.0 {
            focus(&mut felt, self.p.focus);
        }
        for (links, felt) in self.links.iter().zip(&felt) {
            for (links, felt) in links.iter().zip(felt) {
                for (received, link) in received.iter_mut().zip(links) {
                    *received += link * felt;
                }
            }
        }
        let odds = received.map(|received| 1.0 / (1.0 + (-received).exp()));
        let released = odds.map(|odds| rng.random::<f32>() < odds);
        if self.fixed() {
            return released;
        }
        for (traces, felt) in self.traces.iter_mut().zip(&felt) {
            for (traces, felt) in traces.iter_mut().zip(felt) {
                for (to, trace) in traces.iter_mut().enumerate() {
                    let unexpected = f32::from(released[to]) - odds[to];
                    *trace = *trace * self.p.trace + felt * unexpected;
                }
            }
        }
        if self.p.memory.born < 1.0 || self.p.memory.dies > 0.0 {
            let traces = self.traces.iter_mut().flatten().flatten();
            for (trace, exists) in traces.zip(self.exist.iter().flatten().flatten()) {
                *trace *= f32::from(*exists);
            }
        }
        released
    }

    /// How much each of these voices, heard as one, pushed this cell towards what it did, compared with what
    /// was to be expected from all it heard. A voice hardly let through counts as if it were heard in full: it
    /// is how much opening to it would have helped. To ask before links change.
    pub fn swayed(
        &self,
        voices: &[[f32; SIZE]],
        open: &[f32],
        released: &[bool; SIZE],
    ) -> Vec<f32> {
        let through = |voice: &[f32; SIZE]| {
            let common = voice.iter().sum::<f32>() / SIZE as f32;
            let mut received = [0.0f32; SIZE];
            for (links, voice) in self.links[0].iter().zip(voice) {
                for (received, link) in received.iter_mut().zip(links) {
                    *received += link * (voice - common);
                }
            }
            received
        };
        let each: Vec<[f32; SIZE]> = voices.iter().map(through).collect();
        let unexpected: [f32; SIZE] = std::array::from_fn(|to| {
            let received: f32 = each
                .iter()
                .zip(open)
                .map(|(one, open)| open * one[to])
                .sum();
            f32::from(released[to]) - 1.0 / (1.0 + (-received).exp())
        });
        each.iter()
            .map(|one| one.iter().zip(&unexpected).map(|(a, b)| a * b).sum())
            .collect()
    }

    /// Nothing changes these links: they have nothing to remember either.
    fn fixed(&self) -> bool {
        let memory = self.p.memory;
        let changes = [memory.forgetting, memory.engraves, memory.shaken];
        let rewires = [memory.sprouts, memory.dies];
        self.p.rate == 0.0 && changes == [0.0; 3] && rewires == [0.0; 2]
    }

    /// The reward of this step: positive after a meal, negative after a harm, 0 most of the time.
    pub fn reward(&mut self, reward: f32) {
        if self.fixed() {
            return;
        }
        let memory = self.p.memory;
        // As it was when the outcome came.
        let hunger = self.hunger();
        let left = self.satiety * self.p.satiety;
        self.satiety = match reward > 0.0 {
            true if memory.tasted => left.max(reward.min(1.0)),
            true => 1.0,
            false => left,
        };
        let kept = self.kept();
        let engraves = match memory.engraved {
            Engraved::Always => memory.engraves,
            _ if reward <= 0.0 => 0.0,
            Engraved::AtMeals => memory.engraves,
            Engraved::BySurprise => memory.engraves * (reward - self.usual).abs(),
        };
        let left = match reward < 0.0 {
            true => 1.0 - memory.shaken * hunger,
            false => 1.0,
        };
        if reward != 0.0 {
            self.usual += USUAL * (reward - self.usual);
        }
        let taught = self.p.rate * (1.0 - self.p.alert * (1.0 - hunger)) * reward;
        let strongest = self.p.strongest;
        let traces = self.traces.iter().flatten();
        let engraved = self.engraved.iter_mut().flatten();
        let rows = self.links.iter_mut().flatten().zip(traces).zip(engraved);
        // Whole rows at once, for speed.
        for ((links, traces), engraved) in rows {
            for i in 0..SIZE {
                let faded = engraved[i] + (links[i] - engraved[i]) * kept;
                links[i] = (faded + taught * traces[i]).max(-strongest).min(strongest);
            }
            if memory.engraves > 0.0 {
                let left = left * (1.0 - memory.doubt * (1.0 - kept));
                if engraves == 0.0 && left == 1.0 {
                    continue;
                }
                for i in 0..SIZE {
                    let share = (engraves * traces[i].abs()).min(1.0);
                    engraved[i] = (engraved[i] + share * (links[i] - engraved[i])) * left;
                }
            } else {
                links.iter_mut().for_each(|link| *link *= left);
            }
        }
    }

    /// From 0 just after a meal to 1 when starving.
    pub fn hunger(&self) -> f32 {
        1.0 - self.satiety
    }

    /// Share of what it knows, and has not engraved, that an amibe keeps at this step.
    pub fn kept(&self) -> f32 {
        1.0 - self.p.memory.forgetting * self.hunger().powi(self.p.memory.patience)
    }

    /// Links are born and die, at a meal or a harm. `hunger` is that of just before.
    pub fn rewire(&mut self, hunger: f32, rng: &mut impl Rng) {
        let memory = self.p.memory;
        if memory.dies > 0.0 {
            let links = self.links.iter_mut().flatten().flatten();
            let engraved = self.engraved.iter_mut().flatten().flatten();
            let exist = self.exist.iter_mut().flatten().flatten();
            for ((link, engraved), exists) in links.zip(engraved).zip(exist) {
                let weak = link.abs() < WEAK && engraved.abs() < WEAK;
                if *exists && weak && rng.random::<f32>() < memory.dies {
                    (*link, *engraved, *exists) = (0.0, 0.0, false);
                }
            }
        }
        if memory.sprouts > 0.0 {
            let mean = memory.sprouts * hunger;
            let born = mean as usize + usize::from(rng.random::<f32>() < mean.fract());
            for _ in 0..born {
                let kind = rng.random_range(0..self.links.len());
                let (from, to) = (rng.random_range(0..SIZE), rng.random_range(0..SIZE));
                // It has no strength yet. Nothing happens if it is already there.
                self.exist[kind][from][to] = true;
            }
        }
    }

    /// Which links exist: `[kind][from][to]`.
    pub fn exist(&self) -> &[[[bool; SIZE]; SIZE]] {
        &self.exist
    }

    pub fn plasticity(&self) -> Plasticity {
        self.p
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
    use rand::rngs::StdRng;

    const LASTING: Plasticity = Plasticity {
        memory: LASTS,
        ..PLASTICITY
    };
    const LASTS: Memory = Memory {
        forgetting: 0.0,
        ..FADING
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
    fn a_voice_that_pushed_to_what_was_done_swayed_it() {
        // The first compound excites the first and holds back the second.
        let mut links = [[0.0; SIZE]; SIZE];
        links[0][0] = 4.0;
        links[0][1] = -4.0;
        let nerves = Nerves::inborn(PLASTICITY, vec![links]);
        let voice = |loud: f32| std::array::from_fn(|i| if i == 0 { loud } else { 0.0 });
        let voices = [voice(1.0), voice(0.0)];
        let did = |first: bool| std::array::from_fn(|i| (i == 0) == first && i < 2);
        let agreed = nerves.swayed(&voices, &[1.0, 1.0], &did(true));
        let resisted = nerves.swayed(&voices, &[1.0, 1.0], &did(false));
        assert!(agreed[0] > 0.0 && resisted[0] < 0.0);
        assert_eq!([agreed[1], resisted[1]], [0.0, 0.0]);
        // One hardly heard did not make it expected: it would have swayed more.
        assert!(nerves.swayed(&voices, &[0.1, 1.0], &did(true))[0] > agreed[0]);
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

    fn total(links: &[[[f32; SIZE]; SIZE]]) -> f32 {
        links
            .iter()
            .flatten()
            .flatten()
            .map(|link| link.abs())
            .sum()
    }

    /// Learns a while, then starves.
    fn starved(memory: Memory) -> (Nerves, f32) {
        let mut rng = StdRng::seed_from_u64(5);
        let mut nerves = Nerves::new(
            Plasticity {
                memory,
                ..PLASTICITY
            },
            1,
            &mut rng,
        );
        for _ in 0..200 {
            let acts = nerves.act(&one_side(), &mut rng);
            nerves.reward(if acts[5] { 0.5 } else { 0.0 });
        }
        let learned = total(nerves.links());
        for _ in 0..20_000 {
            nerves.reward(0.0);
        }
        let kept = total(nerves.links()) / learned;
        (nerves, kept)
    }

    #[test]
    fn what_is_engraved_outlives_a_famine_unless_harms_shake_it() {
        assert!(starved(FADING).1 < 0.01);
        for engraved in [Engraved::AtMeals, Engraved::BySurprise, Engraved::Always] {
            let (mut nerves, kept) = starved(Memory {
                engraved,
                ..ENGRAVED
            });
            assert!(kept > 0.2, "{engraved:?} {kept}");
            let mut fed = nerves.clone();
            // What took part has been forgotten: these harms teach nothing.
            for nerves in [&mut nerves, &mut fed] {
                nerves.traces = vec![[[0.0; SIZE]; SIZE]];
            }
            for _ in 0..20 {
                nerves.reward(-1.0);
                fed.reward(1.0);
                fed.reward(-1.0);
            }
            assert!(total(&nerves.engraved) < 0.01 * total(&fed.engraved));
            for _ in 0..20_000 {
                nerves.reward(0.0);
            }
            assert!(total(nerves.links()) < 0.05);
        }
    }

    #[test]
    fn hunger_does_not_fade_inborn_links_but_harms_may() {
        let sketch = vec![[[1.5; SIZE]; SIZE]];
        let p = Plasticity {
            memory: ENGRAVED,
            ..PLASTICITY
        };
        let mut nerves = Nerves::inborn(p, sketch.clone());
        (0..5_000).for_each(|_| nerves.reward(0.0));
        assert_eq!(nerves.links(), sketch);
        nerves.reward(-1.0);
        (0..20_000).for_each(|_| nerves.reward(0.0));
        assert!(total(nerves.links()) < 0.51 * total(&sketch));
        let still = Plasticity {
            rate: 0.0,
            memory: LASTS,
            ..PLASTICITY
        };
        let mut nerves = Nerves::inborn(still, sketch.clone());
        for reward in [1.0, -1.0] {
            nerves.act(&one_side(), &mut StdRng::seed_from_u64(1));
            nerves.reward(reward);
        }
        assert_eq!(nerves.links(), sketch);
    }

    #[test]
    fn links_that_learn_nothing_still_fade_and_engraving_never_overshoots() {
        let p = Plasticity {
            rate: 0.0,
            ..PLASTICITY
        };
        let mut nerves = Nerves::inborn(p, vec![[[1.0; SIZE]; SIZE]]);
        nerves.engraved = vec![[[0.0; SIZE]; SIZE]];
        (0..1_000).for_each(|_| nerves.reward(0.0));
        assert!(nerves.links()[0][0][0] < 0.4);
        let p = Plasticity {
            rate: 0.0,
            memory: ENGRAVED,
            ..PLASTICITY
        };
        let mut nerves = Nerves::inborn(p, vec![[[1.0; SIZE]; SIZE]]);
        nerves.engraved = vec![[[0.0; SIZE]; SIZE]];
        nerves.traces = vec![[[3.0; SIZE]; SIZE]];
        nerves.reward(1.0);
        assert_eq!(nerves.engraved, nerves.links);
    }

    #[test]
    fn a_long_hunger_reaches_what_is_engraved_only_if_the_body_doubts() {
        let after = |doubt, meals: bool| {
            let memory = Memory { doubt, ..ENGRAVED };
            let p = Plasticity {
                memory,
                ..PLASTICITY
            };
            let mut nerves = Nerves::inborn(p, vec![[[1.0; SIZE]; SIZE]]);
            for step in 0..5_000 {
                nerves.reward(f32::from(u8::from(meals && step % 10 == 0)));
            }
            nerves.links()[0][0][0]
        };
        assert_eq!(after(0.0, false), 1.0);
        let [half, whole] = [0.5, 1.0].map(|doubt| after(doubt, false));
        assert!(whole < 0.1 && whole < half && half < 0.5, "{half} {whole}");
        assert!(after(1.0, true) > 0.95);
        // One step, starving or fed, and with a harm that shakes too.
        let step = |satiety, reward| {
            let memory = Memory {
                doubt: 0.5,
                ..ENGRAVED
            };
            let p = Plasticity {
                memory,
                ..PLASTICITY
            };
            let mut nerves = Nerves::inborn(p, vec![[[1.0; SIZE]; SIZE]]);
            nerves.satiety = satiety;
            nerves.reward(reward);
            nerves.engraved[0][0][0]
        };
        let lost = 0.5 * ENGRAVED.forgetting;
        assert!((step(0.0, 0.0) - (1.0 - lost)).abs() < 1e-5);
        assert!(step(1.0, 0.0) > 1.0 - 1e-5);
        let shaken = 1.0 - ENGRAVED.shaken;
        assert!((step(0.0, -1.0) - shaken * (1.0 - lost)).abs() < 1e-5);
    }

    #[test]
    fn an_alert_body_learns_less_from_a_meal_when_it_is_fed() {
        let learned = |alert, fed: bool, reward| {
            let p = Plasticity { alert, ..LASTING };
            let mut rng = StdRng::seed_from_u64(12);
            let mut nerves = Nerves::new(p, 1, &mut rng);
            nerves.satiety = f32::from(u8::from(fed));
            let before = nerves.links()[0][2];
            nerves.act(&one_side(), &mut rng);
            nerves.reward(reward);
            let after = nerves.links()[0][2];
            (0..SIZE).map(|i| (after[i] - before[i]).abs()).sum::<f32>()
        };
        for reward in [0.1, -0.1] {
            let learned = |alert, fed| learned(alert, fed, reward);
            assert_eq!(learned(0.5, false), learned(0.0, false));
            assert!((learned(0.5, true) / learned(0.0, true) - 0.5).abs() < 1e-3);
        }
    }

    #[test]
    fn what_stands_out_is_felt_more_by_a_focused_body() {
        let [mut faint, mut strong] = [[0.0; SIZE]; 2];
        (faint[0], strong[1]) = (0.1, 0.3);
        let felt = |power| {
            let mut felt = vec![faint, strong];
            focus(&mut felt, power);
            [felt[0][0], felt[1][1]]
        };
        let near = |a: [f32; 2], b: [f32; 2]| (0..2).all(|i| (a[i] - b[i]).abs() < 1e-5);
        assert!(near(felt(0.0), [0.1, 0.3]));
        assert!(near(felt(1.0), [0.05, 0.45]));
        let mut nothing = vec![[0.0; SIZE]; 2];
        focus(&mut nothing, 1.0);
        assert_eq!(nothing, vec![[0.0; SIZE]; 2]);
        let said = |focus| {
            let p = Plasticity { focus, ..LASTING };
            let mut rng = StdRng::seed_from_u64(13);
            let mut nerves = Nerves::inborn(p, vec![[[2.0; SIZE]; SIZE], [[-2.0; SIZE]; SIZE]]);
            (0..50).for_each(|_| _ = nerves.act(&[faint, strong], &mut rng));
            nerves.traces
        };
        assert_ne!(said(0.0), said(1.0));
        assert_ne!(said(1.0), said(2.0));
    }

    #[test]
    fn without_an_engraved_copy_harms_shake_the_links() {
        let mut rng = StdRng::seed_from_u64(6);
        let memory = Memory {
            shaken: 0.5,
            ..LASTS
        };
        let mut nerves = Nerves::new(Plasticity { memory, ..LASTING }, 1, &mut rng);
        let born = total(nerves.links());
        nerves.reward(0.0);
        assert_eq!(total(nerves.links()), born);
        nerves.reward(-1.0);
        assert!((total(nerves.links()) / born - 0.5).abs() < 1e-4);
    }

    #[test]
    fn patience_spares_a_short_hunger_and_not_a_long_one() {
        let nerves = |patience| {
            let memory = Memory { patience, ..FADING };
            let p = Plasticity {
                memory,
                ..PLASTICITY
            };
            let mut nerves = Nerves::new(p, 1, &mut StdRng::seed_from_u64(7));
            nerves.reward(1.0);
            nerves
        };
        let mut both = [nerves(1), nerves(2)];
        let mut lost = |steps| {
            both.each_mut().map(|nerves| {
                (0..steps).for_each(|_| nerves.reward(0.0));
                1.0 - nerves.kept()
            })
        };
        let [soon, later] = lost(50);
        assert!(later < soon / 10.0, "{soon} {later}");
        let [soon, later] = lost(10_000);
        assert!(later > 0.99 * soon, "{soon} {later}");
    }

    #[test]
    fn what_is_engraved_depends_on_the_outcome() {
        let after = |engraved, usual, outcome| {
            let memory = Memory {
                engraved,
                engraves: 0.5,
                ..ENGRAVED
            };
            let p = Plasticity {
                memory,
                ..PLASTICITY
            };
            let mut rng = StdRng::seed_from_u64(10);
            let mut nerves = Nerves::new(p, 1, &mut rng);
            nerves.act(&one_side(), &mut rng);
            nerves.usual = usual;
            nerves.reward(outcome);
            nerves
        };
        let engraved = |mode, usual, outcome| total(&after(mode, usual, outcome).engraved);
        use Engraved::{Always, AtMeals, BySurprise};
        assert!(engraved(AtMeals, 0.0, 1.0) > 0.0);
        assert_eq!(engraved(AtMeals, 0.0, 0.0), 0.0);
        assert_eq!(engraved(AtMeals, 0.0, -1.0), 0.0);
        assert!(engraved(Always, 0.0, 0.0) > 0.0);
        assert_eq!(engraved(BySurprise, 1.0, 1.0), 0.0);
        let [small, large] = [0.5, 0.0].map(|usual| engraved(BySurprise, usual, 1.0));
        assert!((large / small - 2.0).abs() < 1e-3, "{small} {large}");
        assert!((after(AtMeals, 0.0, 1.0).usual - USUAL).abs() < 1e-6);
        // The link is engraved as the meal has just made it.
        let nerves = after(AtMeals, 0.0, 1.0);
        let share = 0.5 * nerves.traces[0][2][5].abs();
        let expected = share * nerves.links[0][2][5];
        assert!((nerves.engraved[0][2][5] - expected).abs() < 1e-6);
    }

    #[test]
    fn a_weak_link_engraved_deeply_does_not_die() {
        let memory = Memory {
            dies: 1.0,
            ..ENGRAVED
        };
        let p = Plasticity {
            memory,
            ..PLASTICITY
        };
        let mut rng = StdRng::seed_from_u64(11);
        let mut nerves = Nerves::new(p, 1, &mut rng);
        nerves.engraved[0][3][4] = 1.0;
        nerves.rewire(0.0, &mut rng);
        let exist = nerves.exist().iter().flatten().flatten();
        assert_eq!(exist.filter(|&&exists| exists).count(), 1);
        assert!(nerves.exist()[0][3][4]);
    }

    #[test]
    fn a_poor_meal_leaves_hungry_if_tasted() {
        let after = |tasted, meals: &[f32]| {
            let memory = Memory { tasted, ..FADING };
            let p = Plasticity {
                memory,
                ..PLASTICITY
            };
            let mut nerves = Nerves::new(p, 1, &mut StdRng::seed_from_u64(9));
            meals.iter().for_each(|&meal| nerves.reward(meal));
            nerves.hunger()
        };
        assert_eq!(after(false, &[0.3]), 0.0);
        assert!((after(true, &[0.3]) - 0.7).abs() < 1e-6);
        assert!(after(true, &[2.0, 0.3]) < 0.01, "it was not hungry");
    }

    #[test]
    fn links_are_born_of_hunger_and_only_weak_ones_die() {
        let mut rng = StdRng::seed_from_u64(8);
        let memory = Memory {
            born: 0.125,
            sprouts: 5.0,
            dies: 0.0,
            ..FADING
        };
        let count = |nerves: &Nerves| {
            nerves
                .exist()
                .iter()
                .flatten()
                .flatten()
                .filter(|&&e| e)
                .count()
        };
        let mut nerves = Nerves::new(
            Plasticity {
                memory,
                ..PLASTICITY
            },
            3,
            &mut rng,
        );
        let born = count(&nerves);
        assert!((30..80).contains(&born), "{born} of 432");
        let absent = |nerves: &Nerves| {
            let all = nerves
                .links
                .iter()
                .flatten()
                .flatten()
                .zip(nerves.traces.iter().flatten().flatten());
            all.zip(nerves.exist.iter().flatten().flatten())
                .filter(|(_, exists)| !**exists)
                .all(|((&link, &trace), _)| link == 0.0 && trace == 0.0)
        };
        let senses = vec![one_side()[0]; 3];
        for _ in 0..20 {
            nerves.act(&senses, &mut rng);
            nerves.reward(1.0);
            nerves.rewire(0.0, &mut rng);
        }
        assert_eq!(count(&nerves), born);
        assert!(absent(&nerves));
        nerves.rewire(1.0, &mut rng);
        assert!((born + 1..=born + 5).contains(&count(&nerves)));
        let strong = |nerves: &Nerves| {
            let links = nerves.links.iter().flatten().flatten();
            links.filter(|link| link.abs() >= WEAK).count()
        };
        let (before, lasting) = (count(&nerves), strong(&nerves));
        assert!(0 < lasting && lasting < before, "{lasting} {before}");
        nerves.p.memory.dies = 1.0;
        nerves.rewire(0.0, &mut rng);
        assert_eq!([count(&nerves), strong(&nerves)], [lasting; 2]);
        nerves.act(&senses, &mut rng);
        assert!(absent(&nerves));
    }
}
