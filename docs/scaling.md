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

### Numeric engine

`cargo run --release --example engine_speed`, same machine, on 23 December 2026, after the engine learned to handle more than two
scents (it was about 6% faster before):

| | Time per step, one amibe and its world, one core |
|---|---|
| `Body`, one message at a time | 37 to 38 µs |
| `Engine`, flat arrays | 3.7 to 3.8 µs (10 times faster), of which about 1.3 µs for the world |

On all cores: 3.2 to 3.5 million amibe steps per second. The lives are identical bit for bit.

### One actor per amibe

`cargo run --release --example population`, same machine, two runs. The first three rows include periodic saves to
disk; lives in the last one are too short for any:

| Organisms | Million steps per second, all together |
|---|---|
| 1 | 0.22 to 0.27 |
| 18 | 2.4 to 3.3 |
| 1,000 | 2.9 to 3.0 |
| 10,000 | 3.0 to 3.2 |

That is about the speed of the lab, which has no actors (3.0 million): their cost is lost in the noise.

## Low latency on a cluster

The first part is built: two programs share a colony's soup over TCP. The numbers above set the design:

- An amibe takes one step in about 3.7 µs. A round trip between two machines of the same data centre typically
  takes tens to hundreds of µs, so tens of steps. **An amibe must never wait for the network.**
- One actor per amibe (done). Inside, the numeric engine; between actors, messages. The network then carries only what amibes tell each other.
- Signals already carry their step. A signal from another machine can arrive a few steps late and be taken as a
  slow signal, as hormones are next to nerves, instead of blocking everyone.
- Measured in the lab: lessons shared between amibes still save lives up to 500 steps late, about 2 ms of
  computation at full speed, though choices are then less good. They are useless at 2,000 ([experiment 6](experiments.md)).
- What a link is worth depends on what the other machine lives. For a traveller, one amibe at
  its destination is worth far more than any repetition by its neighbours: 91% of good choices on arrival against
  60%, and still 84% with lessons 2,000 steps late ([experiment 9](experiments.md)).
- Messages between machines are grouped by step, not sent one by one.
- Evolution is the easy case: lives are independent, so each machine plays its own and only genomes travel
  (7 numbers each).

## Quantum computers

Nothing here is ready for them, and nothing can honestly be promised. "Post-quantum" usually refers to
cryptography that resists quantum computers, not to faster programs. A quantum computer does not speed up a
simulation like this one step by step. Known algorithms could in theory help a search, such as the search for a
good genome, but with no practical advantage today. What keeps the door open is already done: a genome is a
short list of numbers, and scoring it is a separate function.

## Next steps

- Bound what waits on a slow link, and handle a machine that disappears.
- Try the soup between two real machines (done between two programs on one, [experiment 7](experiments.md)).
- Play several amibes at once in the same instructions (SIMD), then measure whether a GPU is worth it.
- Make links that appear and disappear save time. They can ([experiment 20](experiments.md)), but the program still goes through every place where one could be.
- Test whether strong events should be engraved more deeply, on a land where some meals and harms are far stronger than others. Experiment 20 did not.
- Grow links where they are useful: so far they are born anywhere.
- Let genes set how links are born. They already set how fast links change, fade, are engraved and shaken ([experiment 21](experiments.md)).
- Write the sketch of links with far fewer genes than links: one gene per link does not scale.
- Let selection find how much a body should doubt its instinct, on lands where famines and new changes both happen. In [experiment 22](experiments.md) it is set by hand, or evolves where nothing measurable depends on it.
- Attention that copes with late rewards without being set for them, and that compares things with each other rather than learning a table from moments to senses ([experiment 23](experiments.md)).
- Done in [experiment 25](experiments.md): cells with different jobs each learn whom to listen to. Still to do: jobs that cells find by themselves, and cells that also learn what to say.
- Save the bodies that talk (experiments 18, 19 and 24) as those of [experiment 26](experiments.md) are. Lineages can be saved too.
- Done in [experiment 28](experiments.md): a body finds which moment it is, from an air that goes with it. Still to do: from what happens to it alone.
- Skip the senses that a gate has closed: so far all are smelled, then most are ignored.
- Done in [experiment 29](experiments.md) for two meanings per situation: a world that comes back is found again rather than learned once more. Still to do: many meanings, a quicker way back, and a new meaning that profits from the others.
- Done in [experiment 30](experiments.md): a body foresees what it will smell and what its pushes change. Still to do: choose acts by what they will bring, keep versions of the laws, and memories that do not grow with all that can be met at once.
- Done in [experiment 31](experiments.md): few genes that set how a whole body is made, instead of one per link. Still to do: a selection less misled by luck, genes that make new kinds of cells, and bodies that die.
- Done in [experiment 32](experiments.md): given a way to sort texts, a body reads a second language as fast as a newborn and keeps the first; its cost per letter is capped by design. Still to do: read as well as simple counts, at a cost closer to theirs, and go from letters to words.
- Done in [experiment 33](experiments.md): peers find among themselves which one should read, from their own surprise, with few messages. Still to do: peers over a real network with delays, more kinds of text and more peers, and peers that learn from each other.
- Done in [experiment 34](experiments.md): the links of a reader in a file mapped in memory, as fast as RAM, and wake in milliseconds. Still to do: a reader that reads well with little RAM, as records read from the disk are slow when the reader jumps between letters; and peers whose memory lives in such files.
- Done in [experiment 35](experiments.md): writing the records pushed out of RAM in batches, in a journal, makes a reader with a quarter of its links in RAM about twice as fast (still 8 to 9 times slower than RAM); by an estimate, no cache of that room that reads a record at a time could bring it under about 3 times on this disk. Still to do: read less from the disk at each letter.
- Done in [experiment 36](experiments.md): peers whose memory lives in files, and sleeps there while they do not read. Asleep, a body holds about 480 bytes in RAM (a peer also keeps about 2 KB of its last surprises); 1,000 sleeping bodies fit in half a megabyte; a wake maps its file in under a millisecond on average, and its pages come back as letters are asked (a wake, 500 letters tasted and a sleep: about 9 ms, most likely from the system's cache, 54 to 92 ms, most likely from the disk). Peers read exactly as in RAM. Still to do: wakes measured cold, and many peers working together.
- Done in [experiment 37](experiments.md): peers whose messages arrive a delay later, counted in letters, while the reading peer goes on reading; every message also checked through TCP on one machine. A delay of 30 letters (about 0.4 ms of reading) costs at most 0.022 bit; up to 300, the first peer forgets nothing more, and what is lost most likely comes from the time the text spends with the wrong peer; at 3,000, the body forgets (0.33 to 0.41 bit). Up to 300, body peers send under one byte per letter on the wire. Still to do: peers on several machines, delays that change, lost messages, and the body copies moved, 42 to 53 MB each.

- Profile the 10,000-compound case before optimising anything.
- Reduce the number of signals per stimulus: most are duplicates in a dense network.
- Cluster: a network message costs far more than a local one. Keep each amibe on a single machine and send
  only the global soup over the network.
- Ractor mailboxes are unbounded: an environment that is too fast fills the memory.
