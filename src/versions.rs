//! Several meanings for one situation. When what a situation brings falls far below the usual, a body does not
//! wipe out what it knew: it puts it aside, tries what else it knew there, then starts afresh. If the old meaning
//! comes back, so does what was known of it.

use serde::{Deserialize, Serialize};

/// How meanings are kept and called back.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Turns {
    /// Weight of a step in what a situation brings lately, and usually.
    pub lately: f32,
    pub usual: f32,
    /// A version fails when it brings less than this share of its usual.
    pub under: f32,
    /// Steps a version is given before it is judged.
    pub trial: u32,
    /// Steps in a row under that share before it is given up.
    pub patience: u32,
    /// Steps after which a version that does much worse than another lets it be tried again. Doubles each time it
    /// was for nothing, up to [`LONGEST`] times as many.
    pub again: u32,
    /// How many versions of a situation there may be.
    pub most: usize,
    /// Old versions are taken up again. Otherwise a new one is opened each time.
    pub reuses: bool,
}

const LONGEST: u32 = 4;

/// The best of those tried on practice seeds.
pub const TURNS: Turns = Turns {
    lately: 0.004,
    usual: 0.0003,
    under: 0.25,
    trial: 500,
    patience: 200,
    again: 3_000,
    most: 3,
    reuses: true,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Version {
    /// Where its choices are.
    place: usize,
    usual: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Situation {
    versions: Vec<Version>,
    now: usize,
    lately: f32,
    /// Steps since this version was called up.
    since: u32,
    /// Steps in a row that it failed.
    failing: u32,
    /// Versions that failed since the last one that worked.
    failed: Vec<usize>,
    /// The version to go back to if this one, tried again, still fails.
    back: Option<usize>,
    /// Versions tried again for nothing since one last worked.
    retried: Vec<usize>,
    again: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Versions {
    p: Turns,
    situations: Vec<Situation>,
    places: usize,
}

impl Versions {
    pub fn new(p: Turns) -> Self {
        Self {
            p,
            situations: Vec::new(),
            places: 0,
        }
    }

    /// Where the choices for this situation are.
    pub fn place(&mut self, situation: usize) -> usize {
        while self.situations.len() <= situation {
            self.situations.push(Situation {
                versions: vec![Version {
                    place: self.places,
                    usual: 0.0,
                }],
                now: 0,
                lately: 0.0,
                since: 0,
                failing: 0,
                failed: Vec::new(),
                back: None,
                retried: Vec::new(),
                again: self.p.again,
            });
            self.places += 1;
        }
        let one = &self.situations[situation];
        one.versions[one.now].place
    }

    /// This situation brought this at this step.
    pub fn brings(&mut self, situation: usize, meal: f32) {
        self.place(situation);
        let p = self.p;
        let one = &mut self.situations[situation];
        one.lately += p.lately * (meal - one.lately);
        one.since += 1;
        if one.since < p.trial {
            return;
        }
        let usual = one.versions[one.now].usual;
        if one.lately < p.under * usual {
            one.failing += 1;
            if one.failing >= p.patience {
                one.gives_up(p, &mut self.places);
            }
            return;
        }
        one.failing = 0;
        if one.back.take().is_some() || !one.failed.is_empty() {
            // Taken up, and it works.
            one.failed.clear();
            one.retried.clear();
            one.again = p.again;
        }
        one.versions[one.now].usual += p.usual * (one.lately - usual);
        if p.reuses && one.since >= one.again {
            one.tries_again(p);
        }
    }

    /// Which places are of no use for now: those of versions that were put aside.
    pub fn aside(&self) -> Vec<bool> {
        let mut aside = vec![true; self.places];
        for one in &self.situations {
            aside[one.versions[one.now].place] = false;
        }
        aside
    }
}

impl Situation {
    /// The one that usually brings the most, but for these.
    fn best(&self, but: &[usize]) -> Option<usize> {
        let usual = |&one: &usize| self.versions[one].usual;
        (0..self.versions.len())
            .filter(|one| !but.contains(one))
            .max_by(|a, b| usual(a).total_cmp(&usual(b)))
    }

    /// Calls up a version that usually brought much more than this one does, each in turn.
    fn tries_again(&mut self, p: Turns) {
        let worth = |one: &Self, but: &[usize]| {
            let other = one.best(but)?;
            (one.lately < p.under * one.versions[other].usual).then_some(other)
        };
        let mut but = self.retried.clone();
        but.push(self.now);
        let other = worth(self, &but).or_else(|| {
            self.retried.clear();
            worth(self, &[self.now])
        });
        let Some(other) = other else { return };
        self.retried.push(other);
        self.again = (2 * self.again).min(LONGEST * p.again);
        let now = self.now;
        self.calls(other);
        self.back = Some(now);
    }

    fn gives_up(&mut self, p: Turns, places: &mut usize) {
        if let Some(back) = self.back.take() {
            return self.calls(back);
        }
        self.failed.push(self.now);
        let known = self.best(&self.failed).filter(|_| p.reuses);
        if let Some(other) = known {
            self.calls(other);
        } else if self.versions.len() < p.most {
            self.versions.push(Version {
                place: *places,
                usual: 0.0,
            });
            *places += 1;
            self.again = p.again;
            self.retried.clear();
            self.calls(self.versions.len() - 1);
        } else {
            // No room: it learns again over what it has.
            self.versions[self.now].usual = self.lately;
            self.failing = 0;
        }
    }

    fn calls(&mut self, version: usize) {
        self.now = version;
        self.lately = 0.0;
        self.since = 0;
        self.failing = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A situation feeds once in 30 steps, but only the choices kept in this place. Returns the place at the end.
    fn feeds(one: &mut Versions, situation: usize, place: usize, steps: usize) -> usize {
        for step in 0..steps {
            let fed = one.place(situation) == place && step % 30 == 0;
            one.brings(situation, if fed { 1.0 } else { 0.0 });
        }
        one.place(situation)
    }

    #[test]
    fn a_new_meaning_opens_a_version_and_the_old_one_comes_back() {
        let mut one = Versions::new(TURNS);
        assert_eq!(feeds(&mut one, 0, 0, 10_000), 0);
        // What it knew brings nothing any more: another place is opened, which feeds.
        assert_eq!(feeds(&mut one, 0, 1, 2_000), 1);
        assert_eq!(feeds(&mut one, 0, 1, 10_000), 1);
        // The first meaning is back, then the second. No other place is needed.
        for place in [0, 1, 0, 1] {
            assert_eq!(feeds(&mut one, 0, place, 2_000), place);
            feeds(&mut one, 0, place, 5_000);
        }
        assert_eq!(one.places, 2);
    }

    #[test]
    fn a_bad_patch_is_forgiven() {
        let mut one = Versions::new(TURNS);
        feeds(&mut one, 0, 0, 10_000);
        for _ in 0..10 {
            assert_eq!(feeds(&mut one, 0, 9, 400), 0);
            feeds(&mut one, 0, 0, 2_000);
        }
        assert_eq!(one.places, 1);
    }

    #[test]
    fn situations_have_places_of_their_own() {
        let mut one = Versions::new(TURNS);
        assert_eq!(
            [2, 0, 1, 2].map(|situation| one.place(situation)),
            [2, 0, 1, 2]
        );
        for _ in 0..20 {
            for situation in 0..3 {
                feeds(&mut one, situation, situation, 500);
                assert_eq!(one.place(situation), situation);
            }
        }
        assert_eq!(feeds(&mut one, 1, 3, 2_000), 3);
        assert_eq!([0, 1, 2].map(|situation| one.place(situation)), [0, 3, 2]);
    }

    #[test]
    fn a_new_version_that_does_badly_lets_the_old_one_be_tried_again() {
        let mut one = Versions::new(TURNS);
        feeds(&mut one, 0, 0, 10_000);
        // Nothing feeds for a while, whatever the place.
        assert_eq!(feeds(&mut one, 0, 9, 2_000), 1);
        // The old one would feed again: it is found though the new one never fed.
        assert_eq!(feeds(&mut one, 0, 0, 2 * TURNS.again as usize), 0);
        assert_eq!(one.places, 2);
        // Tried again for nothing, it is left for the one that was there.
        let mut one = Versions::new(TURNS);
        feeds(&mut one, 0, 0, 10_000);
        let mut met = Vec::new();
        for step in 0..8_000 {
            one.brings(0, 0.0);
            if step > 2_000 && met.last() != Some(&one.place(0)) {
                met.push(one.place(0));
            }
        }
        assert_eq!(met, [1, 0, 1]);
    }

    #[test]
    fn once_all_versions_fail_and_no_more_may_come_it_expects_less() {
        let mut one = Versions::new(Turns { most: 1, ..TURNS });
        feeds(&mut one, 0, 0, 10_000);
        let before = one.situations[0].versions[0].usual;
        feeds(&mut one, 0, 9, 2_000);
        assert_eq!(one.places, 1);
        assert!(one.situations[0].versions[0].usual < before / 3.0);
    }

    /// Three versions, places 0 to 2, learned one after the other.
    fn three() -> Versions {
        let mut one = Versions::new(TURNS);
        for place in 0..3 {
            assert_eq!(feeds(&mut one, 0, place, 12_000), place);
        }
        one
    }

    #[test]
    fn no_version_is_lost_after_a_spell_when_nothing_feeds() {
        for spell in [600, 1_500, 3_000, 8_000, 60_000] {
            for place in 0..3 {
                let mut one = three();
                feeds(&mut one, 0, 9, spell);
                // Two others may be tried before it, each after the longest wait.
                let longest = 3 * (LONGEST * TURNS.again + 2_000) as usize;
                assert_eq!(feeds(&mut one, 0, place, longest), place, "{spell}");
                assert_eq!(one.places, 3);
            }
        }
    }

    #[test]
    fn the_one_that_usually_brings_the_most_is_tried_first() {
        let mut one = three();
        for (version, usual) in [(0, 0.02), (1, 0.03), (2, 0.04)] {
            one.situations[0].versions[version].usual = usual;
        }
        let mut met = vec![one.place(0)];
        for _ in 0..2_500 {
            one.brings(0, 0.0);
            if met.last() != Some(&one.place(0)) {
                met.push(one.place(0));
            }
        }
        assert_eq!(met, [2, 1, 0]);
    }

    #[test]
    fn a_version_is_given_time_before_it_is_judged() {
        let mut one = three();
        let mut steps = 0;
        while one.place(0) == 2 {
            one.brings(0, 0.0);
        }
        let second = one.place(0);
        while one.place(0) == second {
            one.brings(0, 0.0);
            steps += 1;
        }
        assert_eq!(steps, TURNS.trial + TURNS.patience - 1);
    }

    #[test]
    fn one_tried_again_for_nothing_leaves_the_place_to_the_one_that_was_there() {
        let mut one = three();
        // Brings a little, much less than the others did.
        for (version, usual) in [(0, 0.04), (1, 0.03), (2, 0.004)] {
            one.situations[0].versions[version].usual = usual;
        }
        let mut met = vec![one.place(0)];
        for step in 0..60_000 {
            let fed = one.place(0) == 2 && step % 200 == 0;
            one.brings(0, if fed { 1.0 } else { 0.0 });
            if met.last() != Some(&one.place(0)) {
                met.push(one.place(0));
            }
        }
        assert_eq!(met[..5], [2, 0, 2, 1, 2]);
        assert_eq!(one.situations[0].again, LONGEST * TURNS.again);
        // It works again: the next trouble is met without delay.
        feeds(&mut one, 0, 0, 40_000);
        assert_eq!(one.place(0), 0);
        assert_eq!(one.situations[0].again, TURNS.again);
    }

    #[test]
    fn the_places_put_aside_are_those_not_in_use() {
        let mut one = three();
        one.place(1);
        assert_eq!(one.aside(), [true, true, false, false]);
        feeds(&mut one, 0, 0, 3_000);
        assert_eq!(one.aside(), [false, true, true, false]);
    }

    #[test]
    fn without_reuse_it_always_opens_another() {
        let mut one = Versions::new(Turns {
            reuses: false,
            most: usize::MAX,
            ..TURNS
        });
        feeds(&mut one, 0, 0, 10_000);
        assert_eq!(feeds(&mut one, 0, 1, 10_000), 1);
        for _ in 0..3_000 {
            one.brings(0, 0.0);
        }
        assert!(one.place(0) > 1);
    }
}
