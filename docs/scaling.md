# Scaling

## Measurements

`cargo run --release --example throughput`, 23 December 2026, Apple M5 Pro (18 cores), 3 seconds per size,
a single run. Signals handled by the compounds, biology included:

| Compounds | Signals per second |
|---|---|
| 12 | 12.3 M |
| 100 | 12.6 M |
| 1,000 | 8.4 M |
| 10,000 | 2.5 M |

The network is a plain ring: each stimulus has its own step, so no connection is learned. A signal counts
even when it is refused as a duplicate. The drop at 10,000 compounds is unexplained.

### Dense load

All compounds stimulated at the same step, hence as many learned connections as possible (throwaway
program, not kept in the repository). With 1,000 compounds and 20 steps sent at once:

| | Result |
|---|---|
| No limit on connections | Failure: no answer for over 10 s, 9.7 GB of memory |
| At most 8 learned connections | 42 M signals/s, worst wave handled in 0.25 s, 0.4 GB |

This higher throughput is not a gain in intelligence: one stimulus produces about 470 signals here, many of
them refused duplicates. The useful number to track is *stimulus* throughput.

## Next steps

- Profile the 10,000-compound case before optimising anything.
- Reduce the number of signals per stimulus: most are duplicates in a dense network.
- Cluster: a network message costs far more than a local one. Keep each amibe on a single machine and send
  only the global soup over the network.
- Ractor mailboxes are unbounded: an environment that is too fast fills the memory.
