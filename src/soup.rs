//! The soup: a colony of amibes that release what happens to them, for the others to learn from.
//!
//! Each amibe lives on its own territory: they share lessons, never food. A lesson arrives late, as it
//! would from another machine, and nobody waits for it.

use std::collections::VecDeque;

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
        self.run(seed)
            .into_iter()
            .map(|m| Life {
                age: m.age,
                died: m.died,
                eaten: m.world.eaten,
                eaten_at: m.world.eaten_at,
            })
            .collect()
    }

    fn run(&self, seed: u64) -> Vec<Member> {
        let mut members: Vec<Member> = (0..self.size as u64)
            .map(|i| Member {
                engine: Engine::new(self.physiology),
                world: World::new(seed * 1_000 + i, Scents::Informative),
                age: 0,
                died: false,
            })
            .collect();
        if self.same_meanings {
            let answer = members[0].world.answer_index();
            for member in &mut members {
                if member.world.answer_index() != answer {
                    member.world.swap_scents();
                }
            }
        }

        let mut senses = Vec::new();
        // Lessons on their way: step of arrival, sender, lesson.
        let mut soup: VecDeque<(u64, usize, Lesson)> = VecDeque::new();
        for step in 1..=self.limit {
            while soup.front().is_some_and(|(due, ..)| *due <= step) {
                let Some((_, sender, lesson)) = soup.pop_front() else {
                    break;
                };
                for (i, member) in members.iter_mut().enumerate() {
                    if i != sender && !member.died {
                        member.engine.listen(lesson, self.strength);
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
    use crate::lab::{self, Trial, free_living};

    fn colony(soup: Soup, delay: u64) -> Colony {
        Colony {
            size: 4,
            physiology: free_living(),
            soup,
            delay,
            strength: 0.5,
            same_meanings: false,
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
        colony.run(3)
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
            let members = colony.run(seed);
            let first = members[0].world.answer_index();
            members.iter().all(|m| m.world.answer_index() == first)
        };
        assert!((0..20).all(|seed| answers(true, seed)));
        assert!(!(0..20).all(|seed| answers(false, seed)));
    }

    #[test]
    fn a_naive_amibe_learns_from_a_lesson_it_did_not_live() {
        let mut engine = Engine::new(free_living());
        let lesson = |scents| Lesson {
            outcome: 30.0,
            scents,
        };
        engine.listen(lesson(None), 0.5);
        assert_eq!(engine.meaning(0), &[0.0; 12], "it smells nothing itself");
        engine.listen(lesson(Some([0.5, 0.0])), 0.5);
        assert!(engine.meaning(0).iter().all(|&m| m > 0.0));
        assert_eq!(engine.meaning(1), &[0.0; 12]);
    }
}
