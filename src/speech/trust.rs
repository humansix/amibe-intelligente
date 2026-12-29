//! Trust: how much an amibe listens to each of the others.
//!
//! Nobody says who is reliable. Each amibe remembers separately what it touched itself, and compares every
//! lesson it receives with that memory. Whoever is right no more often than chance ends up ignored.

use crate::base::engine::{Lesson, MAX_SCENTS};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caution {
    /// Trust in a stranger, from -1 (always wrong) to 1 (always right).
    pub start: f32,
    /// How fast trust follows the last lessons.
    pub rate: f32,
    /// Trust below which a sender is ignored, under 1. Above, it is listened to in proportion.
    pub doubt: f32,
    /// How fast the memory of what it touched follows its last encounters.
    pub memory: f32,
}

/// What an amibe knows of the others.
#[derive(Debug, Clone)]
pub struct Trust {
    caution: Caution,
    /// What each scent announced, from its own encounters only.
    lived: [f32; MAX_SCENTS],
    /// Trust in each sender.
    senders: Vec<f32>,
}

impl Trust {
    pub fn new(caution: Caution, senders: usize) -> Self {
        assert!(caution.doubt < 1.0, "nobody would be listened to");
        Self {
            caution,
            lived: [0.0; MAX_SCENTS],
            senders: vec![caution.start; senders],
        }
    }

    /// What it remembers of each scent, from its own encounters.
    pub fn lived(&self) -> &[f32; MAX_SCENTS] {
        &self.lived
    }

    fn expects(&self, lesson: &Lesson) -> f32 {
        let scents = lesson.scents.iter().flatten();
        scents.zip(self.lived).map(|(s, lived)| s * lived).sum()
    }

    /// Remembers something it touched itself.
    pub fn live(&mut self, lesson: &Lesson) {
        let error = lesson.outcome - self.expects(lesson);
        for (lived, scent) in self.lived.iter_mut().zip(lesson.scents.iter().flatten()) {
            *lived += self.caution.memory * scent * error;
        }
    }

    /// Compares a lesson with what it lived. The less it knows of these scents, the less it judges.
    pub fn judge(&mut self, sender: usize, lesson: &Lesson) {
        if lesson.outcome == 0.0 {
            return;
        }
        let agreement = (self.expects(lesson) / lesson.outcome).clamp(-1.0, 1.0);
        let trust = &mut self.senders[sender];
        *trust += self.caution.rate * agreement.abs() * (agreement.signum() - *trust);
    }

    /// How much it listens to a sender, from 0 to 1.
    pub fn weight(&self, sender: usize) -> f32 {
        let doubt = self.caution.doubt;
        ((self.senders[sender] - doubt) / (1.0 - doubt)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAUTION: Caution = Caution {
        start: 0.5,
        rate: 0.1,
        doubt: 0.0,
        memory: 0.3,
    };

    fn lesson(scent: usize, outcome: f32) -> Lesson {
        let mut scents = [0.0; MAX_SCENTS];
        scents[scent] = 0.5;
        Lesson {
            outcome,
            scents: Some(scents),
        }
    }

    #[test]
    fn it_trusts_who_agrees_with_what_it_lived() {
        let mut trust = Trust::new(CAUTION, 4);
        for _ in 0..30 {
            trust.live(&lesson(0, 30.0));
            trust.live(&lesson(1, -30.0));
        }
        for i in 0..60 {
            trust.judge(0, &lesson(0, 30.0));
            trust.judge(1, &lesson(0, -30.0));
            // Right once out of two.
            trust.judge(2, &lesson(1, if i % 2 == 0 { 30.0 } else { -30.0 }));
            // About a scent it never met.
            trust.judge(3, &lesson(5, 30.0));
        }
        assert!(trust.weight(0) > 0.9);
        assert_eq!(trust.weight(1), 0.0);
        assert!(trust.weight(2) < 0.1);
        assert_eq!(trust.weight(3), 0.5, "nothing to judge by");
    }

    #[test]
    fn trust_is_lost_when_the_world_changes() {
        let mut trust = Trust::new(CAUTION, 1);
        let mut live = |outcome| {
            for _ in 0..60 {
                trust.live(&lesson(0, outcome));
                trust.judge(0, &lesson(0, 30.0));
            }
            trust.weight(0)
        };
        assert!(live(30.0) > 0.9);
        assert_eq!(live(-30.0), 0.0);
        assert!(live(30.0) > 0.9);
    }
}
