//! Reads the code of a colony from the signals its amibes left.

use crate::base::engine::MAX_SCENTS;
use crate::worlds::commons::Speaker;

/// Codes are read over this many steps.
pub const WINDOW: u64 = 1_000;

/// How often each signal is left.
pub type Habit = Vec<f64>;

/// What an amibe left for food, or for poison, in the window that ends at step `end` of the colony.
pub fn left(speaker: &Speaker, food: bool, end: u64) -> impl Iterator<Item = usize> {
    let window = end - WINDOW + 1..=end;
    let said = speaker.said.iter();
    said.filter(move |(at, touched, _)| *touched == food && window.contains(&(speaker.born + at)))
        .map(|(_, _, signal)| *signal)
}

fn frequencies(signals: impl Iterator<Item = usize>) -> Option<Habit> {
    let mut count = [0.0; MAX_SCENTS];
    signals.for_each(|signal| count[signal] += 1.0);
    let total: f64 = count.iter().sum();
    (total > 0.0).then(|| count.iter().map(|n| n / total).collect())
}

/// What a colony leaves, each amibe counting as much as it speaks.
pub fn habit(colony: &[Speaker], food: bool, end: u64) -> Option<Habit> {
    frequencies(colony.iter().flat_map(|s| left(s, food, end)))
}

/// Chance that two habits give the same signal.
pub fn same(a: &Habit, b: &Habit) -> f64 {
    100.0 * a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>()
}

/// Chance that two different amibes of a colony leave the same signal, one for `a` and the other for `b`.
pub fn alike(colony: &[Speaker], a: bool, b: bool, end: u64) -> Option<f64> {
    let habits = |food| -> Vec<Option<Habit>> {
        let each = colony.iter().map(|s| frequencies(left(s, food, end)));
        each.collect()
    };
    let (first, second) = (habits(a), habits(b));
    let mut pairs = Vec::new();
    for (i, one) in first.iter().enumerate() {
        for (j, other) in second.iter().enumerate() {
            if let (Some(one), Some(other)) = (one, other)
                && i != j
            {
                pairs.push(same(one, other));
            }
        }
    }
    (!pairs.is_empty()).then(|| mean(pairs.into_iter()))
}

/// Not a number when there is nothing to count.
fn mean(all: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = all.fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
    sum / count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::Life;

    /// Leaves these signals for food, one per step from step `born` + 1.
    fn speaker(born: u64, signals: &[usize]) -> Speaker {
        Speaker {
            number: 0,
            rank: 0,
            born,
            life: Life {
                age: 0,
                died: false,
                eaten: Vec::new(),
                eaten_at: Vec::new(),
                eaten_scents: Vec::new(),
            },
            said: (1..).zip(signals).map(|(at, s)| (at, true, *s)).collect(),
            meanings: Vec::new(),
        }
    }

    #[test]
    fn agreement_is_the_chance_of_the_same_signal() {
        let colony = [speaker(0, &[1, 1]), speaker(0, &[1, 2])];
        assert_eq!(alike(&colony, true, true, WINDOW), Some(50.0));
        assert_eq!(alike(&colony[..1], true, true, WINDOW), None, "alone");
        assert_eq!(alike(&colony, true, false, WINDOW), None, "no poison");
        let all = habit(&colony, true, WINDOW).expect("they spoke");
        assert_eq!(all[..4], [0.0, 0.75, 0.25, 0.0]);
        assert_eq!(same(&all, &all), 62.5);
    }

    #[test]
    fn a_window_leaves_out_what_was_said_before_and_after() {
        let colony = [speaker(WINDOW - 1, &[0, 1, 1])];
        assert_eq!(left(&colony[0], true, WINDOW).collect::<Vec<_>>(), [0]);
        let next = left(&colony[0], true, 2 * WINDOW).collect::<Vec<_>>();
        assert_eq!(next, [1, 1]);
    }
}
