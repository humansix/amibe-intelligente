//! The soup: a colony of amibes that release what happens to them, for the others to learn from.
//!
//! Each amibe lives on its own territory: they share lessons, never food. A lesson arrives late, as it
//! would from another machine, and nobody waits for it.

use std::collections::VecDeque;

use rand::prelude::*;

use crate::body::Physiology;
use crate::engine::{Engine, Lesson};
use crate::lab::Life;
use crate::world::{Scents, World};

/// What a lesson carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Soup {
    Silent,
    /// What happened, and the scents the sender smelled at that moment.
    WithScents,
    /// Only what happened.
    WithoutScents,
}

#[derive(Debug, Clone, Copy)]
pub struct Colony {
    pub size: usize,
    pub physiology: Physiology,
    pub soup: Soup,
    /// Steps before the others receive a lesson, at least 1.
    pub delay: u64,
    /// Strength of a lesson received, against 1 for one's own experience.
    pub strength: f32,
    /// Do scents mean the same thing on every territory?
    pub same_meanings: bool,
    /// Kind of world. The `code` of a rich one is replaced: it depends on `seed` and `same_meanings`.
    pub scents: Scents,
    /// Each amibe hears as many lessons, on average, as in a colony of this size: each lesson is
    /// sometimes missed, or heard several times. `None` to hear each once.
    pub volume: Option<usize>,
    /// How many times an amibe hears each of its own lessons again, with the same delay and strength.
    /// The senders of a silent colony hear nothing, not even themselves.
    pub rumination: usize,
    pub limit: u64,
}

struct Member {
    engine: Engine,
    world: World,
    age: u64,
    died: bool,
}

impl Colony {
    /// The lives of the colony's amibes. Territories depend only on `seed` and `same_meanings`.
    pub fn live(&self, seed: u64) -> Vec<Life> {
        self.live_from(seed, 0)
    }

    /// The same, on the territories numbered from `first`. A set of territories can thus be shared out
    /// among colonies of any size.
    pub fn live_from(&self, seed: u64, first: u64) -> Vec<Life> {
        self.run(seed, first)
            .into_iter()
            .map(|m| Life {
                age: m.age,
                died: m.died,
                eaten: m.world.eaten,
                eaten_at: m.world.eaten_at,
                eaten_scents: m.world.eaten_scents,
            })
            .collect()
    }

    fn run(&self, seed: u64, first: u64) -> Vec<Member> {
        let mut members: Vec<Member> = (first..first + self.size as u64)
            .map(|i| {
                let territory = seed * 1_000 + i;
                let scents = match self.scents {
                    Scents::Rich { pairs, .. } => Scents::Rich {
                        pairs,
                        code: if self.same_meanings { seed } else { territory },
                    },
                    other => other,
                };
                let world = World::new(territory, scents);
                Member {
                    engine: Engine::new(self.physiology, world.scent_count()),
                    world,
                    age: 0,
                    died: false,
                }
            })
            .collect();
        if self.same_meanings && !matches!(self.scents, Scents::Rich { .. }) {
            let answer = members[0].world.answer_index();
            for member in &mut members {
                if member.world.answer_index() != answer {
                    member.world.swap_scents();
                }
            }
        }

        // How many times each lesson is heard.
        let times = self.volume.map_or(1.0, |volume| {
            (volume.max(1) - 1) as f64 / (self.size.max(2) - 1) as f64
        });
        let mut chance = StdRng::seed_from_u64(seed * 1_000 + first);
        let mut senses = Vec::new();
        // Lessons on their way: step of arrival, sender, lesson.
        let mut soup: VecDeque<(u64, usize, Lesson)> = VecDeque::new();
        for step in 1..=self.limit {
            while soup.front().is_some_and(|(due, ..)| *due <= step) {
                let Some((_, sender, lesson)) = soup.pop_front() else {
                    break;
                };
                for (i, member) in members.iter_mut().enumerate() {
                    if member.died {
                        continue;
                    }
                    if i == sender {
                        for _ in 0..self.rumination {
                            member.engine.listen(lesson, self.strength);
                        }
                    } else {
                        let mut copies = times as usize;
                        if times.fract() > 0.0 {
                            copies += usize::from(chance.random_bool(times.fract()));
                        }
                        for _ in 0..copies {
                            member.engine.listen(lesson, self.strength);
                        }
                    }
                }
            }
            for (i, member) in members.iter_mut().enumerate().filter(|(_, m)| !m.died) {
                member.age = step;
                member.world.sense(&member.engine.pushes, &mut senses);
                member.engine.step(&senses);
                member.died = !member.engine.is_alive();
                let lessons = member.engine.lessons.iter().copied();
                match self.soup {
                    Soup::Silent => {}
                    Soup::WithScents => soup.extend(lessons.map(|l| (step + self.delay, i, l))),
                    Soup::WithoutScents => soup.extend(lessons.map(|l| {
                        let lesson = Lesson { scents: None, ..l };
                        (step + self.delay, i, lesson)
                    })),
                }
            }
            if members.iter().all(|m| m.died) {
                break;
            }
        }
        members
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::MAX_SCENTS;
    use crate::lab::{self, Trial, free_living};

    fn colony(soup: Soup, delay: u64) -> Colony {
        Colony {
            size: 4,
            physiology: free_living(),
            soup,
            delay,
            strength: 0.5,
            same_meanings: false,
            scents: Scents::Informative,
            volume: None,
            rumination: 0,
            limit: 1_500,
        }
    }

    #[test]
    fn a_silent_colony_is_a_set_of_lonely_amibes() {
        let trial = Trial {
            scents: Scents::Informative,
            physiology: free_living(),
            innate_knowledge: false,
            limit: 1_500,
            check_every: 1,
        };
        let alone: Vec<_> = (3_000..3_004).map(|s| lab::live(s, &trial)).collect();
        assert_eq!(colony(Soup::Silent, 1).live(3), alone);
    }

    #[test]
    fn a_lesson_changes_nothing_before_it_arrives() {
        let silent = colony(Soup::Silent, 1).live(3);
        assert_eq!(colony(Soup::WithScents, 10_000).live(3), silent);
        assert_ne!(colony(Soup::WithScents, 50).live(3), silent);
    }

    /// Runs two amibes up to `limit` and returns them.
    fn pair(soup: Soup, limit: u64) -> Vec<Member> {
        let colony = Colony {
            size: 2,
            limit,
            ..colony(soup, 40)
        };
        colony.run(3, 0)
    }

    #[test]
    fn a_lesson_arrives_on_time_and_only_to_the_others() {
        let first = |member: &Member| member.world.eaten_at[0];
        let alone = pair(Soup::Silent, 1_500);
        let (sender, listener) = if first(&alone[0]) < first(&alone[1]) {
            (0, 1)
        } else {
            (1, 0)
        };
        let arrival = first(&alone[sender]) + 40;

        let (told, silent) = (
            pair(Soup::WithScents, arrival - 1),
            pair(Soup::Silent, arrival - 1),
        );
        assert!(
            told[listener].engine == silent[listener].engine,
            "too early"
        );
        let (told, silent) = (pair(Soup::WithScents, arrival), pair(Soup::Silent, arrival));
        assert!(told[listener].engine != silent[listener].engine, "too late");
        assert!(
            told[sender].engine == silent[sender].engine,
            "it heard itself"
        );
        let vague = pair(Soup::WithoutScents, arrival);
        assert!(
            vague[listener].engine != told[listener].engine,
            "scents leaked"
        );
    }

    #[test]
    fn meanings_are_shared_only_when_asked() {
        let answers = |same_meanings, seed| {
            let colony = Colony {
                same_meanings,
                limit: 1,
                ..colony(Soup::Silent, 1)
            };
            let members = colony.run(seed, 0);
            let first = members[0].world.answer_index();
            members.iter().all(|m| m.world.answer_index() == first)
        };
        assert!((0..20).all(|seed| answers(true, seed)));
        assert!(!(0..20).all(|seed| answers(false, seed)));
    }

    #[test]
    fn a_naive_amibe_learns_from_a_lesson_it_did_not_live() {
        let mut engine = Engine::new(free_living(), 2);
        let mut smell = [0.0; MAX_SCENTS];
        smell[0] = 0.5;
        let lesson = |scents| Lesson {
            outcome: 30.0,
            scents,
        };
        engine.listen(lesson(None), 0.5);
        assert_eq!(engine.meaning(0), &[0.0; 12], "it smells nothing itself");
        engine.listen(lesson(Some(smell)), 0.5);
        assert!(engine.meaning(0).iter().all(|&m| m > 0.0));
        assert_eq!(engine.meaning(1), &[0.0; 12]);
    }

    #[test]
    fn a_rich_colony_shares_its_code_but_not_its_territories() {
        let rich = |same_meanings| Colony {
            same_meanings,
            scents: Scents::Rich { pairs: 16, code: 0 },
            limit: 1,
            ..colony(Soup::Silent, 1)
        };
        let codes = |members: Vec<Member>| -> Vec<Vec<bool>> {
            let code = |m: &Member| (0..32).map(|s| m.world.is_food(s)).collect();
            members.iter().map(code).collect()
        };
        let shared = codes(rich(true).run(3, 0));
        assert!(shared.iter().all(|code| *code == shared[0]));
        assert_eq!(codes(rich(true).run(3, 4)), shared, "same code further on");
        let own = codes(rich(false).run(3, 0));
        assert!(own[1..].iter().all(|code| *code != own[0]));
        // Territories 2 and 3 are the same whatever the colony they belong to.
        let four = colony(Soup::Silent, 1).live(3);
        let two = Colony {
            size: 2,
            ..colony(Soup::Silent, 1)
        };
        assert_eq!(two.live_from(3, 2), four[2..]);
    }

    #[test]
    fn volume_changes_how_much_is_heard() {
        let first_meaning = |volume| {
            let colony = Colony {
                volume,
                ..colony(Soup::WithScents, 1)
            };
            colony.run(3, 0).remove(0).engine
        };
        assert!(first_meaning(Some(4)) == first_meaning(None), "same size");
        assert!(first_meaning(Some(7)) != first_meaning(None), "heard twice");
        let silent = colony(Soup::Silent, 1).run(3, 0).remove(0).engine;
        let own = |soup, rumination| Colony {
            size: 1,
            rumination,
            ..colony(soup, 1)
        };
        let alone = |soup, times| own(soup, times).run(3, 0).remove(0).engine;
        assert!(alone(Soup::WithScents, 1) != silent, "it hears itself");
        assert!(alone(Soup::WithScents, 5) != alone(Soup::WithScents, 1));
        assert!(alone(Soup::Silent, 5) == silent);
        assert!(first_meaning(Some(1)) == silent, "nothing heard");
        assert!(first_meaning(Some(2)) != silent, "one lesson out of three");
        assert!(first_meaning(Some(2)) != first_meaning(None));
    }
}
