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
    /// Steps after which a new version that does worse than another lets it be tried again. Doubles each time.
    pub again: u32,
    /// How many versions of a situation there may be.
    pub most: usize,
}

/// The best of those tried on practice seeds.
pub const TURNS: Turns = Turns {
    lately: 0.004,
    usual: 0.0003,
    under: 0.25,
    trial: 500,
    patience: 200,
    again: 3_000,
    most: 3,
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
        one.failed.clear();
        one.back = None;
        one.versions[one.now].usual += p.usual * (one.lately - usual);
        let best = one.best(&[one.now]);
        if let Some(other) = best
            && one.since >= one.again
            && one.lately < p.under * one.versions[other].usual
        {
            one.again *= 2;
            let now = one.now;
            one.calls(other);
            one.back = Some(now);
        }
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

    fn gives_up(&mut self, p: Turns, places: &mut usize) {
        if let Some(back) = self.back.take() {
            return self.calls(back);
        }
        self.failed.push(self.now);
        if let Some(other) = self.best(&self.failed) {
            self.calls(other);
        } else if self.versions.len() < p.most {
            self.versions.push(Version {
                place: *places,
                usual: 0.0,
            });
            *places += 1;
            self.again = p.again;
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
}
