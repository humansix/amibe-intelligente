//! Chance that can be saved: the same draws as `StdRng`, and it goes on exactly where it stopped.

use std::convert::Infallible;

use chacha20::ChaCha12Rng;
use rand::{SeedableRng, TryRng};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Saved", into = "Saved")]
pub struct Dice(ChaCha12Rng);

#[derive(Serialize, Deserialize)]
struct Saved {
    seed: [u8; 32],
    /// How many numbers of 32 bits were drawn.
    drawn: u64,
}

impl Dice {
    fn saved(&self) -> Saved {
        let Self(rng) = self;
        Saved {
            seed: rng.get_seed(),
            drawn: u64::try_from(rng.get_word_pos()).expect("a life short enough"),
        }
    }
}

impl From<Dice> for Saved {
    fn from(dice: Dice) -> Self {
        dice.saved()
    }
}

impl Clone for Dice {
    fn clone(&self) -> Self {
        self.saved().into()
    }
}

impl From<Saved> for Dice {
    fn from(saved: Saved) -> Self {
        let mut rng = ChaCha12Rng::from_seed(saved.seed);
        rng.set_word_pos(saved.drawn.into());
        Self(rng)
    }
}

impl SeedableRng for Dice {
    type Seed = [u8; 32];

    fn from_seed(seed: Self::Seed) -> Self {
        Self(ChaCha12Rng::from_seed(seed))
    }
}

impl TryRng for Dice {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        self.0.try_next_u32()
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        self.0.try_next_u64()
    }

    fn try_fill_bytes(&mut self, bytes: &mut [u8]) -> Result<(), Infallible> {
        self.0.try_fill_bytes(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{Rng, RngExt, rngs::StdRng};

    #[test]
    fn it_draws_like_the_usual_generator_and_goes_on_once_saved() {
        let (mut dice, mut usual) = (Dice::seed_from_u64(7), StdRng::seed_from_u64(7));
        for drawn in 0..200 {
            // Numbers of both sizes, so that it stops anywhere in a block.
            assert_eq!(dice.random::<u32>(), usual.random::<u32>());
            if drawn % 3 == 0 {
                assert_eq!(dice.next_u64(), usual.next_u64());
            }
            let saved = serde_json::to_string(&dice).unwrap();
            let woken: Dice = serde_json::from_str(&saved).unwrap();
            assert_eq!(woken.clone().random::<u64>(), dice.clone().random::<u64>());
            dice = woken;
        }
    }
}
