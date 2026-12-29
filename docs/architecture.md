# Architecture decisions

| Module | Role |
|---|---|
| `signals.rs` | Types that travel: `Signal`, `CompoundId`, `CascadeId` |
| `body.rs` | Biology of a compound: pure computation, no actor |
| `compound.rs` | Ractor actor around a `Body` |
| `amibe.rs` | Birth, waking and sleep of a group of compounds |
| `environment.rs` | Actor that moves time forward, sends stimuli and receives pushes |
| `world.rs` | 2D world: scents, food, poison, movement |
| `engine.rs` | The same biology for a whole amibe, on flat arrays of numbers |
| `organism.rs` | Ractor actor holding a whole amibe and its world, on the numeric engine |
| `soup.rs` | Colony of amibes that share lessons, with a delay in the lab |
| `tank.rs` | Actor that passes lessons between the organisms of a machine and to the other machines |
| `link.rs` | Binary frames over TCP between two machines, without authentication or encryption |
| `lab.rs` | Reproducible simulator without actors, for experiments |
| `evolution.rs` | Genome, mutation and selection |
| `persistence.rs` | SQLite thread |
| `dice.rs` | Chance that can be saved |

The other modules are worlds and bodies made for one experiment or a few, with no actor:

| Module | Role |
|---|---|
| `trust.rs` | How much an amibe listens to each of the others |
| `commons.rs`, `language.rs` | A shared world where amibes leave signals, and how their code is read |
| `bodies.rs`, `heredity.rs`, `offspring.rs` | Amibes that stick to each other, how such bodies evolve, and bodies born from one cell |
| `nerves.rs` | Links that learn which acts to do |
| `gestures.rs` | A land where an amibe learns what its own pushes do |
| `talk.rs`, `phrase.rs` | Cells that invent how to talk to each other |
| `lineage.rs` | Lineages that inherit genes and learn during life |
| `attention.rs`, `listening.rs` | Gates that learn which sense, then which cell, to listen to |
| `situations.rs` | Finding from the air which situation one is in |
| `versions.rs` | Several meanings kept for one situation |
| `physics.rs` | A ball that rolls and is pushed, and a body that learns to foresee it |
| `species.rs` | Whole bodies that reproduce: genes for how many cells and memories, and how to learn |
| `reading.rs` | Readers that foresee the next letter: the body, counts and a small network, and a wrapper that sorts kinds of text for any of them |
| `peers.rs` | Peers that read (SPIN): any reader, several times; the one that reads asks the others, by sending its last letters, when it is surprised or young, and the least surprised takes the text, or a new peer is born |
| `jobs.rs` | Bodies whose cells have different jobs, doubt, and settling elsewhere |

## 1. Biology is separate from the actor

`Body` receives a signal and returns effects. It knows nothing about Ractor, SQLite or the wall clock.
Its rules can therefore be tested deterministically, which actor scheduling would prevent.

## 2. Time is logical

The environment numbers the time steps and every signal carries its own. "Firing together" means "at the
same step", whatever order the messages arrive in, including across machines.

## 3. The Hebbian rule is local

A compound stimulated at step `t` that perceives another compound's cascade born at the same step `t`
strengthens its own link to it. Nobody coordinates. A link that is not maintained fades, then disappears.
Limit: a compound only links to one whose cascade reaches it (TTL of 6 hops).

## 4. Four brakes against signal storms

A ring with shortcuts loops forever if nothing stops it:

- attenuation at each hop, with a perception threshold;
- a TTL;
- a compound keeps at most 8 learned connections (`max_learned_links`): a new one only takes a slot if an
  old one has become weaker than it. Without this limit, compounds stimulated all together all link to
  each other and every signal multiplies;
- each compound perceives a cascade only once. A window of 64 cascades per emitter guarantees it: a signal
  older than that is refused. A first version kept the last 32 cascades from all emitters together; under
  load it forgot some and let signals start again.

## 5. Identities are stable

Connections are stored with `CompoundId`s assigned by the database, not with Ractor's `ActorId`, which
changes at every launch. A `Directory` finds the living actor.

## 6. A single thread writes to SQLite

`rusqlite` is blocking. Compounds hand over a copy of their state; the thread groups everything waiting
into one transaction. State is saved every 2 seconds, at each new connection, on exhaustion and on stop.

After an abrupt stop, at most the last few seconds are lost, and compounds may wake up at slightly
different steps. Very short-term memory is never saved.

## 7. Experiments run outside the actors

The order of messages between actors changes at every launch. To compare two amibes in the same world, the
lab plays the same rules in a plain loop: the same seed gives the same life. `survival_actors`
checks that the real actors give a similar result.

## 8. Energy flows and can become a debt

At each step, a compound gives 10% of its energy to each of its two neighbours: none is created. A debt
silences the compound until its neighbours or some food pay it off. See [experiments](experiments.md) for
the reason.

## 9. Evolution happens in the lab, not yet between actors

`evolution.rs` evolves whole amibes by generations, outside the actors. The supervisor, which will let
persistent actors be born and die, is still to be written.

## 10. The lab runs on a numeric engine

`engine.rs` holds the memory, energy and links of an amibe in flat arrays of `f32`, about 1.6 KB in all with two scents and 12 KB with 32. The
rules stay local and there is still no backpropagation: only the representation changes. The gain comes from
three things: no text or lookup tables, no allocation during a step, and no message its receiver would refuse
as a duplicate.

`Body` remains the reference. A test plays 60 random genomes in every kind of world on both, and the lives must
be identical bit for bit. **Any change to a rule must be made in both places**; the test catches an omission.

## 11. One actor per amibe

`organism.rs` holds an amibe and its world in a single actor. It lives in bursts of 256 steps, about a
millisecond, and reads its messages in between. This moves away from the founding text, where each compound is
an actor: the compounds keep their own memory and rules, but they no longer pay for a message at each exchange.
`cargo run` uses it. The version with one actor per compound (`compound.rs`, `amibe.rs`) stays for comparison.

A life is saved every 10,000 steps and on stop. The state of the random generator cannot be saved, so it
restarts at each save from a seed it draws itself, and that seed is saved. A life resumed after a kill is thus
exactly the one that would have gone on, and a test checks it. If its last save was written, at most 10,000 steps
are played again; if a save failed, waking up returns the error.

A normal stop saves at an unplanned step, so it restarts the generator there. Nothing is lost, but the amibe
then meets other chances than if it had not stopped: 300 steps then 300 more is not the same life as 600.

Databases from version 1 still open: the `organisms` table is added to them. Compounds saved there are kept but
`cargo run` no longer reads them.

## 12. Learned bodies and lineages

`Store::keep` saves anything that implements `Keep` under a kind and a name, as JSON in the `kept` table; `Store::wake` gives it back. Two things do: `jobs::Living` (a body of experiment 25 with its land) and
`lineage::Population` (the genes of a lineage and its settings). Their chance is a `Dice`: the same draws as the usual generator, but it says how many were drawn, so it can go on from there. They can thus be saved at any
step without changing the life, unlike the organism above.

A state that cannot be read gives an error, never a newborn. So does one whose last save failed, until a later one succeeds, as long as that store stays open. A state that could not be read again is refused before it replaces a good one. A lineage does not save its land: it must be given the same one. There is no upgrade between versions of these states: a field added later makes old ones unreadable, unless it is given a default, as doubt is.

Databases from versions 1 and 2 still open: the missing tables are added. The program of an earlier version refuses a database of version 3.

## 13. The soup between actors

Organisms join a `Tank`, one per colony and per machine. After each burst (32 steps in a tank instead of 256), an
organism hands its lessons to the tank, which passes them to the other local organisms and to the other machines.
A lesson that arrives from the network is not sent further, so every machine must link to all others. Nobody
waits: a broken link or a stopped organism only means lessons not heard.

An organism yields to Tokio after each burst. Without this, it can keep its core for thousands of steps while the
tank waits behind it.

Exact resume after a kill holds only for an organism alone. The tank is not saved: once awake, an organism must
join again, the lessons heard since its last save are lost, and those it releases while playing those steps again
are heard twice.

Numbers no amibe could have sent are refused, and the link closes. Posting to a link never waits and has no limit: if a machine reads too slowly, what is waiting grows in memory.

## To handle with the supervisor

- A compound restarted alone would resume with cascade numbers that lag behind, and its living neighbours
  would refuse its first signals. Its `fired` counter will have to be moved forward.
- The directory is fixed at waking: a birth will have to broadcast it again.
- In the actor version, an exhausted amibe falls silent but does not die yet.
