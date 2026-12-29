//! Other ways to foresee, that only serve to compare.

use amibe_intelligente::base::engine::SIZE;
use amibe_intelligente::worlds::physics::{FORESIGHT, Now, Ring};

const FEELS: f32 = FORESIGHT.feels;
const INPUTS: usize = 4 * SIZE + 1 + 3 * SIZE * SIZE;

/// One rule for all, without memories: it weighs the smell too, and its products with all the rest.
#[derive(Clone)]
pub struct OneRule {
    pub rate: f32,
    /// `[receptor * INPUTS + input]`
    links: Vec<f32>,
    pub now: Now,
}

impl OneRule {
    pub fn new(rate: f32, smell: Ring) -> Self {
        Self {
            rate,
            links: vec![0.0; SIZE * INPUTS],
            now: Now::new(smell),
        }
    }

    fn inputs(now: &Now, pushes: &Ring) -> Vec<f32> {
        let mut felt = Vec::with_capacity(3 * SIZE);
        felt.extend(now.change);
        felt.extend(pushes.iter().chain(&now.felt).map(|one| 0.1 * one));
        let mut inputs = Vec::with_capacity(INPUTS);
        inputs.extend(&felt);
        inputs.extend(now.smell.iter().map(|one| 0.1 * one));
        inputs.push(0.05);
        for smell in now.smell {
            inputs.extend(felt.iter().map(|one| smell * one));
        }
        inputs
    }

    fn change(&self, inputs: &[f32]) -> Ring {
        let mut rows = self.links.chunks(INPUTS);
        std::array::from_fn(|_| {
            let links = rows.next().expect("one row by receptor");
            links.iter().zip(inputs).map(|(a, b)| a * b).sum()
        })
    }

    pub fn expects(&self, now: &Now, pushes: &Ring) -> Now {
        now.imagines(pushes, &self.change(&Self::inputs(now, pushes)), FEELS)
    }

    pub fn learns(&mut self, pushes: &Ring, smell: Ring) {
        let inputs = Self::inputs(&self.now, pushes);
        let expected = self.change(&inputs);
        let strength = 1e-4 + inputs.iter().map(|one| one * one).sum::<f32>();
        for (place, links) in self.links.chunks_mut(INPUTS).enumerate() {
            let error = smell[place] - self.now.smell[place] - expected[place];
            for (link, input) in links.iter_mut().zip(&inputs) {
                *link += self.rate * error * input / strength;
            }
        }
        self.now = self.now.then(pushes, smell, FEELS);
    }
}

type Felt = [f32; 4 * SIZE];

/// Remembers its last moments and what followed each, and expects what followed those most like this one.
#[derive(Clone)]
pub struct Recalls {
    most: usize,
    /// Weight of changes, and of pushes, in what makes two moments alike.
    weights: (f32, f32),
    moments: Vec<(Felt, Ring)>,
    oldest: usize,
    pub now: Now,
}

impl Recalls {
    pub fn new(most: usize, weights: (f32, f32), smell: Ring) -> Self {
        Self {
            most,
            weights,
            moments: Vec::new(),
            oldest: 0,
            now: Now::new(smell),
        }
    }

    fn felt(&self, now: &Now, pushes: &Ring) -> Felt {
        let (changes, acts) = self.weights;
        std::array::from_fn(|i| match i / SIZE {
            0 => now.smell[i],
            1 => changes * now.change[i - SIZE],
            2 => acts * pushes[i - 2 * SIZE],
            _ => acts * now.felt[i - 3 * SIZE],
        })
    }

    pub fn expects(&self, now: &Now, pushes: &Ring) -> Now {
        let felt = self.felt(now, pushes);
        let mut best: Vec<(f32, &Ring)> = Vec::with_capacity(FORESIGHT.asks + 1);
        for (other, followed) in &self.moments {
            let far = felt
                .iter()
                .zip(other)
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f32>();
            if best.len() < FORESIGHT.asks || far < best[best.len() - 1].0 {
                let at = best.partition_point(|one| one.0 <= far);
                best.insert(at, (far, followed));
                best.truncate(FORESIGHT.asks);
            }
        }
        let (mut change, mut all) = ([0.0; SIZE], 1e-9);
        for (far, followed) in best {
            let share = 1.0 / (far.sqrt() + 0.02).powi(2);
            all += share;
            for (change, followed) in change.iter_mut().zip(followed) {
                *change += share * followed;
            }
        }
        now.imagines(pushes, &change.map(|one| one / all), FEELS)
    }

    pub fn learns(&mut self, pushes: &Ring, smell: Ring) {
        let felt = self.felt(&self.now, pushes);
        self.now = self.now.then(pushes, smell, FEELS);
        let moment = (felt, self.now.change);
        if self.moments.len() < self.most {
            self.moments.push(moment);
        } else {
            self.moments[self.oldest] = moment;
            self.oldest = (self.oldest + 1) % self.most;
        }
    }
}
