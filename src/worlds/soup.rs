//! The soup: a colony of amibes that release what happens to them, for the others to learn from.
//!
//! Each amibe lives on its own territory: they share lessons, never food. A lesson arrives late, as it
//! would from another machine, and nobody waits for it.

use std::collections::VecDeque;

use rand::prelude::*;

use crate::base::engine::{Engine, Lesson};
use crate::lab::Life;
use crate::life::body::Physiology;
use crate::speech::trust::{Caution, Trust};
use crate::worlds::world::{Scents, World};

/// What a lesson carries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Soup {
    Silent,
    /// What happened, and the scents the sender smelled at that moment.
    WithScents,
    /// Only what happened.
    WithoutScents,
}

/// Which members of a colony hear each other. Members are numbered from 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Circles {
    Everyone,
    /// Groups of this many consecutive members: neighbours, from the same region if there are regions.
    Neighbours(usize),
    /// Groups of this many members taken at regular intervals, so from as many regions as possible.
    Scattered(usize),
    /// Those who are, when the lesson arrives, in the region where it was released.
    SameRegion,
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
    /// Kind of world. A code is replaced: it depends on `seed` and `same_meanings`. So is the region
    /// `here`: each region is home to an equal share of consecutive members.
    pub scents: Scents,
    pub circles: Circles,
    /// Step, from 1, at which one member of each region leaves for the next region, for good. See
    /// [`Colony::travels`].
    pub trip: Option<u64>,
    /// Each amibe hears as many lessons, on average, as in a circle of this size: each lesson is
    /// sometimes missed, or heard several times. `None` to hear each once.
    pub volume: Option<usize>,
    /// How many times an amibe hears each of its own lessons again, with the same delay and strength.
    /// The senders of a silent colony hear nothing, not even themselves.
    pub rumination: usize,
    /// How each amibe learns whom to listen to. `None` to believe everyone.
    pub caution: Option<Caution>,
    /// Control: each amibe grants the trust it learned, but to the wrong senders, drawn once for all.
    pub scrambled: bool,
    pub limit: u64,
}

/// Steps over which attention is summed up.
pub const PERIOD: u64 = 500;

/// What an amibe listened to in one period, sender by sender.
#[derive(Debug, Clone, PartialEq)]
pub struct Attention {
    /// Lessons heard, however many times each was repeated.
    pub lessons: Vec<u32>,
    /// Sum of the weights given to them, from 0 to 1 each.
    pub weight: Vec<f32>,
}

struct Member {
    engine: Engine,
    trust: Option<Trust>,
    /// The sender whose trust each sender gets.
    stands_for: Vec<usize>,
    attention: Vec<Attention>,
    world: World,
    age: u64,
    died: bool,
}

impl Member {
    fn life(&self) -> Life {
        Life {
            age: self.age,
            died: self.died,
            eaten: self.world.eaten.clone(),
            eaten_at: self.world.eaten_at.clone(),
            eaten_scents: self.world.eaten_scents.clone(),
        }
    }

    /// Hears `copies` times a lesson from another member, as much as it trusts it.
    fn hear(&mut self, sender: usize, lesson: Lesson, strength: f32, copies: usize, period: usize) {
        if copies == 0 {
            return;
        }
        let weight = self.trust.as_mut().map_or(1.0, |trust| {
            trust.judge(sender, &lesson);
            trust.weight(self.stands_for[sender])
        });
        while self.attention.len() <= period {
            self.attention.push(Attention {
                lessons: vec![0; self.stands_for.len()],
                weight: vec![0.0; self.stands_for.len()],
            });
        }
        let attention = &mut self.attention[period];
        attention.lessons[sender] += 1;
        attention.weight[sender] += weight;
        if weight > 0.0 {
            for _ in 0..copies {
                self.engine.listen(lesson, strength * weight);
            }
        }
    }
}

impl Colony {
    /// Members native to each region, and number of regions.
    fn natives(&self) -> (usize, usize) {
        let regions = match self
            .scents
            .region()
            .map_or(0, |(regions, _)| regions.into())
        {
            0 => 1,
            regions => regions,
        };
        assert!(self.size.is_multiple_of(regions), "unequal regions");
        (self.size / regions, regions)
    }

    /// Is this member the traveller of its region? Region `r` sends its member `r`, so that travellers
    /// are not all in the same scattered circle.
    pub fn travels(&self, member: usize) -> bool {
        let (natives, _) = self.natives();
        self.trip.is_some() && member % natives == member / natives % natives
    }

    /// The lives of the colony's amibes. Territories depend only on `seed` and `same_meanings`.
    pub fn live(&self, seed: u64) -> Vec<Life> {
        self.live_from(seed, 0)
    }

    /// The same, on the territories numbered from `first`. A set of territories can thus be shared out
    /// among colonies of any size. Not in a world with regions, where a member's home depends on its
    /// rank in the colony.
    pub fn live_from(&self, seed: u64, first: u64) -> Vec<Life> {
        let (_, regions) = self.natives();
        assert!(first == 0 || regions == 1, "homes would change");
        self.run(seed, first)
            .into_iter()
            .map(|m| m.life())
            .collect()
    }

    /// What each member listened to, one entry per [`PERIOD`].
    pub fn attention(&self, seed: u64) -> Vec<(Life, Vec<Attention>)> {
        let members = self.run(seed, 0).into_iter();
        members.map(|m| (m.life(), m.attention)).collect()
    }

    fn run(&self, seed: u64, first: u64) -> Vec<Member> {
        let (natives, regions) = self.natives();
        assert_ne!(self.trip, Some(0), "the first step is 1");
        if let Circles::Neighbours(size) | Circles::Scattered(size) = self.circles {
            let whole = size > 0 && self.size.is_multiple_of(size);
            assert!(whole, "{} members in circles of {size}", self.size);
        }
        let mut members: Vec<Member> = (first..first + self.size as u64)
            .map(|i| {
                let territory = seed * 1_000 + i;
                let code = if self.same_meanings { seed } else { territory };
                let mut scents = self.scents.with_code(code);
                if scents.region().is_some() {
                    scents = scents.in_region(((i - first) as usize / natives) as u8);
                }
                let mut stands_for: Vec<usize> = (0..self.size).collect();
                if self.scrambled {
                    // Itself aside: it is not one of its senders.
                    let me = (i - first) as usize;
                    stands_for.remove(me);
                    stands_for.shuffle(&mut StdRng::seed_from_u64(territory));
                    stands_for.insert(me, me);
                }
                let world = World::new(territory, scents);
                Member {
                    engine: Engine::new(self.physiology, world.scent_count()),
                    trust: self.caution.map(|caution| Trust::new(caution, self.size)),
                    stands_for,
                    attention: Vec::new(),
                    world,
                    age: 0,
                    died: false,
                }
            })
            .collect();
        if self.same_meanings && !self.scents.has_code() {
            let answer = members[0].world.answer_index();
            for member in &mut members {
                if member.world.answer_index() != answer {
                    member.world.swap_scents();
                }
            }
        }

        let times = self.times_heard();
        // The region where each member is.
        let mut place: Vec<usize> = (0..self.size).map(|i| i / natives).collect();
        let mut chance = StdRng::seed_from_u64(seed * 1_000 + first);
        let mut senses = Vec::new();
        // Lessons on their way: step of arrival, sender and its region then, lesson.
        let mut soup: VecDeque<(u64, (usize, usize), Lesson)> = VecDeque::new();
        for step in 1..=self.limit {
            if self.trip == Some(step) {
                for i in (0..self.size).filter(|&i| self.travels(i)) {
                    place[i] = (place[i] + 1) % regions;
                    members[i].world.travel(place[i] as u8);
                }
            }
            while soup.front().is_some_and(|(due, ..)| *due <= step) {
                let Some((_, (sender, origin), lesson)) = soup.pop_front() else {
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
                    } else if self.hears((i, place[i]), (sender, origin)) {
                        let mut copies = times as usize;
                        if times.fract() > 0.0 {
                            copies += usize::from(chance.random_bool(times.fract()));
                        }
                        let period = ((step - 1) / PERIOD) as usize;
                        member.hear(sender, lesson, self.strength, copies, period);
                    }
                }
            }
            for (i, member) in members.iter_mut().enumerate().filter(|(_, m)| !m.died) {
                member.age = step;
                member.world.sense(&member.engine.pushes, &mut senses);
                member.engine.step(&senses);
                member.died = !member.engine.is_alive();
                if let Some(trust) = &mut member.trust {
                    member.engine.lessons.iter().for_each(|l| trust.live(l));
                }
                let lessons = member.engine.lessons.iter().copied();
                match self.soup {
                    Soup::Silent => {}
                    Soup::WithScents => {
                        soup.extend(lessons.map(|l| (step + self.delay, (i, place[i]), l)))
                    }
                    Soup::WithoutScents => soup.extend(lessons.map(|l| {
                        let lesson = Lesson { scents: None, ..l };
                        (step + self.delay, (i, place[i]), lesson)
                    })),
                }
            }
            if members.iter().all(|m| m.died) {
                break;
            }
        }
        members
    }

    /// How many times each lesson is heard, on average.
    fn times_heard(&self) -> f64 {
        self.volume.map_or(1.0, |volume| {
            let circle = match self.circles {
                Circles::Everyone => self.size,
                Circles::Neighbours(size) | Circles::Scattered(size) => size,
                Circles::SameRegion => panic!("the size of these circles varies"),
            };
            (volume.max(1) - 1) as f64 / (circle.max(2) - 1) as f64
        })
    }

    /// Both are a member and its region.
    fn hears(&self, listener: (usize, usize), sender: (usize, usize)) -> bool {
        let same =
            |circle: fn(usize, usize) -> usize, n| circle(listener.0, n) == circle(sender.0, n);
        match self.circles {
            Circles::Everyone => true,
            Circles::Neighbours(size) => same(|i, n| i / n, size),
            Circles::Scattered(size) => same(|i, n| i % n, self.size / size),
            Circles::SameRegion => listener.1 == sender.1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::engine::MAX_SCENTS;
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
            circles: Circles::Everyone,
            trip: None,
            volume: None,
            rumination: 0,
            caution: None,
            scrambled: false,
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

    /// Four regions, eight natives each. The travellers are 0, 9, 18 and 27.
    fn regions(circles: Circles, limit: u64) -> Colony {
        Colony {
            size: 32,
            same_meanings: true,
            scents: Scents::Regions {
                regions: 4,
                here: 0,
                pairs: 4,
                code: 0,
            },
            circles,
            trip: Some(400),
            limit,
            ..colony(Soup::WithScents, 50)
        }
    }

    #[test]
    fn one_native_of_each_region_travels() {
        let colony = regions(Circles::Everyone, 1_500);
        let travellers: Vec<_> = (0..32).filter(|&i| colony.travels(i)).collect();
        assert_eq!(travellers, [0, 9, 18, 27]);
        let mut after = 0;
        for (i, life) in colony.live(3).iter().enumerate() {
            for (scent, at) in life.eaten_scents.iter().zip(&life.eaten_at) {
                let gone = colony.travels(i) && *at >= 400;
                assert_eq!(scent / 8, (i / 8 + usize::from(gone)) % 4, "member {i}");
                after += usize::from(gone);
            }
        }
        assert!(after > 40, "{after}");
    }

    #[test]
    fn circles_hear_only_their_own() {
        // Regions whose scents a member knows, just before the trip, then well after it.
        let known = |circles, limit| -> Vec<Vec<usize>> {
            let members = regions(circles, limit).run(3, 0);
            let knows = |m: &Member, region: usize| {
                (0..8).any(|s| {
                    m.engine
                        .meaning(8 * region + s)
                        .iter()
                        .any(|x| x.abs() > 0.5)
                })
            };
            let regions = |m| (0..4).filter(|&r| knows(m, r)).collect();
            members.iter().map(regions).collect()
        };
        for (i, known) in known(Circles::Neighbours(8), 399).iter().enumerate() {
            assert_eq!(*known, [i / 8], "neighbour {i}");
        }
        for circles in [Circles::Everyone, Circles::Scattered(8)] {
            let known = known(circles, 399);
            assert!(known.iter().all(|k| *k == [0, 1, 2, 3]), "{circles:?}");
        }
        assert_eq!(
            known(Circles::SameRegion, 399),
            known(Circles::Neighbours(8), 399)
        );
        // Whoever stayed hears from the traveller only if it left for elsewhere in the same circle.
        assert_eq!(known(Circles::Neighbours(8), 1_500)[1], [0, 1]);
        assert_eq!(known(Circles::SameRegion, 1_500)[1], [0]);
        let alone = Colony {
            soup: Soup::Silent,
            ..regions(Circles::SameRegion, 440)
        };
        let engine = |colony: Colony| colony.run(3, 0).remove(0).engine;
        assert!(engine(alone) != engine(regions(Circles::SameRegion, 440)));
    }

    #[test]
    fn circles_have_the_right_members() {
        let heard_by = |circles, listener: (usize, usize)| -> Vec<usize> {
            let colony = regions(circles, 1);
            let hears = |i: &usize| colony.hears(listener, (*i, i / 8));
            (0..32).filter(hears).collect()
        };
        let every = |n| (1..32).step_by(n).collect::<Vec<_>>();
        assert_eq!(heard_by(Circles::Everyone, (1, 0)).len(), 32);
        assert_eq!(
            heard_by(Circles::Neighbours(8), (9, 1)),
            [8, 9, 10, 11, 12, 13, 14, 15]
        );
        assert_eq!(heard_by(Circles::Scattered(8), (9, 1)), every(4));
        assert_eq!(heard_by(Circles::Scattered(4), (9, 1)), every(8));
        // Member 0 has gone to region 1.
        assert_eq!(
            heard_by(Circles::SameRegion, (0, 1)),
            [8, 9, 10, 11, 12, 13, 14, 15]
        );

        let times = |circles, volume| {
            let volume = Some(volume);
            Colony {
                volume,
                ..regions(circles, 1)
            }
            .times_heard()
        };
        assert_eq!(times(Circles::Neighbours(8), 32), 31.0 / 7.0);
        assert_eq!(times(Circles::Scattered(8), 8), 1.0);
        assert_eq!(times(Circles::Everyone, 8), 7.0 / 31.0);
    }

    #[test]
    fn the_trip_is_on_time() {
        let region = |limit| {
            let members = regions(Circles::Everyone, limit).run(3, 0);
            match members[9].world.state().scents() {
                Scents::Regions { here, .. } => here,
                _ => unreachable!(),
            }
        };
        assert_eq!([region(399), region(400)], [1, 2]);
    }

    /// Two scents and a code: there is nothing to swap.
    #[test]
    fn a_single_pair_of_scents_always_means_the_same() {
        let colony = Colony {
            same_meanings: true,
            scents: Scents::Rich { pairs: 1, code: 0 },
            ..colony(Soup::Silent, 1)
        };
        let mut checked = 0;
        for seed in 0..10 {
            for member in colony.run(seed, 0) {
                let world = &member.world;
                for (scent, food) in world.eaten_scents.iter().zip(&world.eaten) {
                    assert_eq!(world.is_food(*scent), *food);
                    checked += 1;
                }
            }
        }
        assert!(checked > 100);
    }

    #[test]
    fn circles_live_like_separate_colonies() {
        let whole = Colony {
            size: 8,
            circles: Circles::Neighbours(4),
            ..colony(Soup::WithScents, 50)
        };
        let half = colony(Soup::WithScents, 50);
        let halves = [half.live_from(3, 0), half.live_from(3, 4)].concat();
        assert_eq!(whole.live(3), halves);
        assert_ne!(whole.live(3), Colony { size: 8, ..half }.live(3));
    }

    fn contrary(caution: Option<Caution>, scrambled: bool) -> Colony {
        Colony {
            scents: Scents::Contrary {
                regions: 4,
                here: 0,
                pairs: 16,
                code: 0,
            },
            trip: None,
            caution,
            scrambled,
            ..regions(Circles::Everyone, 2_000)
        }
    }

    const CAUTION: Caution = Caution {
        start: 0.5,
        rate: 0.1,
        doubt: 0.3,
        memory: 2.0,
    };

    /// Mean weight given to a lesson from kin, and from others, in the last period.
    fn weights(colony: Colony) -> [f32; 2] {
        let (mut lessons, mut weight) = ([0; 2], [0.0; 2]);
        for (i, (_, attention)) in colony.attention(3).iter().enumerate() {
            let Some(last) = attention.get(3) else {
                continue;
            };
            for sender in 0..32 {
                let other = usize::from(sender / 8 != i / 8);
                lessons[other] += last.lessons[sender];
                weight[other] += last.weight[sender];
            }
        }
        [0, 1].map(|k| weight[k] / lessons[k] as f32)
    }

    #[test]
    fn kin_are_recognised_among_contrary_regions() {
        let [kin, others] = weights(contrary(Some(CAUTION), false));
        assert!(kin > 0.7 && others < 0.35, "{kin} {others}");
        let [kin, others] = weights(contrary(Some(CAUTION), true));
        assert!((kin - others).abs() < 0.2, "scrambled: {kin} {others}");
        assert_eq!(weights(contrary(None, false)), [1.0, 1.0]);
    }

    #[test]
    fn a_missed_lesson_is_not_judged() {
        let mut member = contrary(Some(CAUTION), false).run(3, 0).remove(0);
        let before = member.attention.clone();
        let lesson = member.engine.lessons.first().copied().unwrap_or(Lesson {
            outcome: 30.0,
            scents: Some([0.5; MAX_SCENTS]),
        });
        member.hear(9, lesson, 0.5, 0, 0);
        assert_eq!(member.attention, before);
    }

    #[test]
    fn a_traveller_takes_its_trust_along() {
        let travelling = |limit| Colony {
            trip: Some(1_000),
            limit,
            ..contrary(Some(CAUTION), false)
        };
        let weights = |limit| {
            let member = travelling(limit).run(3, 0).remove(0);
            let trust = member.trust.expect("it has trust");
            (0..32).map(|s| trust.weight(s)).collect::<Vec<_>>()
        };
        let (before, after) = (weights(999), weights(1_000));
        let kin = |w: &[f32]| w[1..8].iter().sum::<f32>() / 7.0;
        assert!(kin(&before) > 0.6, "{before:?}");
        assert!((kin(&before) - kin(&after)).abs() < 0.1, "{after:?}");
    }

    #[test]
    fn a_lesson_counts_as_much_as_its_sender_is_trusted() {
        let start = |start| Some(Caution { start, ..CAUTION });
        let mut scents = [0.0; MAX_SCENTS];
        scents[0] = 0.5;
        let lesson = Lesson {
            outcome: 30.0,
            scents: Some(scents),
        };
        // It has lived nothing yet: trust stays where it started.
        let learned = |caution| {
            let colony = Colony {
                limit: 0,
                ..contrary(caution, false)
            };
            let mut member = colony.run(3, 0).remove(0);
            member.hear(9, lesson, 0.5, 1, 0);
            member.engine.meaning(0)[0]
        };
        let full = learned(None);
        assert!(full > 0.0);
        assert_eq!(learned(start(1.0)), full);
        assert!((learned(start(0.65)) - full / 2.0).abs() < 1e-3);
        assert_eq!(learned(start(0.3)), 0.0);
    }

    /// Otherwise a liar that was once believed would look honest.
    #[test]
    fn what_others_say_never_changes_what_was_lived() {
        let mut member = contrary(Some(CAUTION), false).run(3, 0).remove(0);
        let mut scents = [0.0; MAX_SCENTS];
        scents[0] = 0.5;
        let lesson = Lesson {
            outcome: 30.0,
            scents: Some(scents),
        };
        let before = *member.trust.as_ref().expect("it has trust").lived();
        assert_ne!(before, [0.0; MAX_SCENTS], "it lived nothing");
        for _ in 0..50 {
            member.hear(9, lesson, 0.5, 1, 0);
        }
        let trust = member.trust.as_ref().expect("it has trust");
        assert_eq!(*trust.lived(), before);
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
