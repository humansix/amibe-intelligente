# Amibe intelligente

Artificial life made of actors: no tensors, no backpropagation. Each compound has its own memory, energy and
connections, and learns only from what it perceives itself. *Amibe* is French for amoeba.

Vision and steps: [PROJECT.md](PROJECT.md).
Details: [architecture](docs/architecture.md), [biology](docs/biological-inspiration.md), [scaling](docs/scaling.md), [experiments](docs/experiments.md).

## Run

Rust installed with Homebrew (`brew install rustup`) is not in the `PATH` by default:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

```sh
cargo run --release                            # runs the amibe for 1000 steps; run again to continue its life
cargo run --release -- other.db 5000           # another database, another duration
cargo run --release --example simple_amibe     # Hebbian learning experiment
cargo run --release --example survival         # does learning help survival? (15 s)
cargo run --release --example survival_actors  # the same with real actors
cargo run --release --example evolution        # evolves 3 lineages (about 1 min each)
cargo run --release --example surprise         # does learning from surprise help? (30 s)
cargo run --release --example reversal         # can the amibe unlearn? (10 s)
cargo run --release --example throughput       # throughput measurement
cargo test
```

## Results

- **Survival**: in a world where one scent announces food and the other poison, the amibe that learns outlives
  the same one that does not in 561 worlds out of 600, and its share of food rises from 50 to 73%. If the
  scents mean nothing, the advantage disappears. Isolated from each other, the compounds do not manage it
  either. Protocol, limits and failed attempts: [experiments](docs/experiments.md).
- **Evolution**: starting from an ancestor that does not learn, selection finds settings as good as the
  hand-tuned ones in 5 lineages out of 5. The problem is easy: chance gets there 2 times out of 3.
- **Surprise**: learning only from what was not expected raises the long-run share of food from 73 to 90%. The
  survival gain is small.
- **Reversal**: when the scents swap meanings every 1,000 steps, the amibe can unlearn, but surprise becomes the
  worse rule: 46 amibes out of 600 reach 5,000 steps, against 240 without it.
- **Association**: two compounds fed at the same moment link up (0.81), two controls fed at different moments
  do not (0.00). See `examples/simple_amibe.rs`.
