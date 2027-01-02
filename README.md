# LUDRI

*Linked Units Developing a Recursive Intelligence.* Site: [ludri.org](https://ludri.org).

Artificial life made of actors: no tensors, no backpropagation. Each compound has its own memory, energy and
connections, and learns only from what it perceives itself. The project was first named *Amibe intelligente*
(*amibe* is French for amoeba): the amoeba was step 1, and the aim is now many peers that keep learning, joined in a
network of the kind we call SPIN.

Vision and steps: [PROJECT.md](PROJECT.md).
Details: [architecture](docs/architecture.md), [biology](docs/biological-inspiration.md), [scaling](docs/scaling.md), [experiments](docs/experiments.md), [how SPIN works](docs/spin.md).

## Where it stands

This is a research notebook more than a tool: 51 small experiments, each with a question, controls, results and what it does not show, most with predictions written beforehand. Predictions that failed and mistakes found in review are kept.

- **What it does**: bodies of a few cells learn within one life where to push, how to hold what they reach, and whom to listen to, from what they eat. They can notice that part of their world has changed, learn to foresee a very simple physical world, be saved, and be woken up elsewhere. Lineages pass on genes. A body that reads foresees letters, and learns a second language as fast as a newborn while keeping the first, once it is given a way to tell kinds of text apart. Several such readers, as peers, also find among themselves which one should read, from nothing but how surprised each is: the first step of what we call SPIN (*Surprise-routed Peer Intelligence Network*).
- **What is given**: the senses, the few basic acts, the learning rules and their settings, which cells push and which hold, and, but in experiments 28, 29, 31, 32 and 33, which kind of moment it is. The recent experiments list it. The aim is to give less and less.
- **What it is not**: it does not understand language, nor see images, and is nowhere near a large language model: on letters, simple counts read better than it does. Its worlds are tiny.
- **What is not claimed**: that its parts are new. Learning from local rewards, gates of attention and evolved networks have a long history, and no survey of it was made here.

Much of the code and text was written with an AI assistant, Claude, from the author's ideas and under their direction.

## Run

It needs [Rust](https://www.rust-lang.org/tools/install) 1.89 or later, and a C compiler for SQLite. Times below are for 18 cores. Rust installed with Homebrew (`brew install rustup`) is not in the `PATH` by default:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

```sh
cargo run --release                            # an amibe lives 1000 steps in its world; run again to continue
cargo run --release -- other.db 5000           # another database, another duration
cargo run --release --example simple_amibe     # Hebbian learning experiment
cargo run --release --example survival         # does learning help survival? (1 s)
cargo run --release --example survival_actors  # the same with real actors
cargo run --release --example evolution        # evolves 3 lineages (a few seconds each)
cargo run --release --example surprise         # does learning from surprise help? (1 s)
cargo run --release --example reversal         # can the amibe unlearn? (1 s)
cargo run --release --example exchange         # do lineages adapt to their world? (25 s)
cargo run --release --example engine_speed     # numeric engine against the reference
cargo run --release --example soup             # does an amibe learn from others?
cargo run --release --example network          # the same between two programs (15 s)
cargo run --release --example colony_size      # does a larger colony do better? (1 min)
cargo run --release --example regions          # who protects a traveller? (1 min)
cargo run --release --example trust            # can an amibe learn whom to listen to? (1 min)
cargo run --release --example signals          # can a colony invent its own signals? (1 min)
cargo run --release --example culture          # does its code outlive those who made it? (1 min)
cargo run --release --example bodies           # does a body bring more than a group? (1 min)
cargo run --release --example viewer           # writes target/viewer.html: watch amibes live, in a browser
cargo run --release --example trades           # can the cells of a body divide labour? (1 min)
cargo run --release --example heredity         # do bodies evolve, and resist cheats? (15 min)
cargo run --release --example offspring        # and if a body reproduces through one cell? (15 min)
cargo run --release --example gestures         # can an amibe learn what its own pushes do? (15 s)
cargo run --release --example talk             # can two cells invent how to talk? (10 s)
cargo run --release --example phrase           # can they say two things at once with few substances? (1 min)
cargo run --release --example synapses         # can links keep what matters, and be born and die? (4 min)
cargo run --release --example lineages         # genes, learning, or both? (13 min, live in target/lineages.html)
cargo run --release --example varied           # can lineages face what none has met? (30 min, live in target/varied.html)
cargo run --release --example attention        # can a body learn which sense to listen to? (80 s, then see target/attention.html)
cargo run --release --example listening        # can cells learn to talk, and whom to listen to? (2 min, then see target/listening.html)
cargo run --release --example jobs             # can cells with different jobs each learn whom to listen to? (4 min, see target/jobs.html)
cargo run --release --example wake             # what is a learned body worth once saved and woken up elsewhere? (10 s, see target/wake.html)
cargo run --release --example wake -- live     # one body whose life goes on at each run
cargo run --release --example doubt            # can a body notice by itself that its world has changed? (3 min, see target/doubt.html)
cargo run --release --example situations       # can a body find by itself which situation it is in? (30 s, see target/situations.html)
cargo run --release --example meanings         # can a body learn a new meaning without losing the old one? (100 s, see target/meanings.html)
cargo run --release --example physics          # can a body learn to predict a small physical world? (90 s, see target/physics.html)
cargo run --release --example species          # do whole bodies get better from generation to generation? (25 min, see target/species.html)
python3 examples/reading/texts.py               # downloads the books of experiments 32 and 33
cargo run --release --example reading          # learn one language, then another, and keep the first? (1.5 min, see target/reading.html)
cargo run --release --example peers            # peers that find by their surprise which one reads (SPIN) (1.5 min, see target/peers.html)
cargo run --release --example memory -- target/texts official  # a reader's memory on disk: as fast? (10 min, see target/memory.html)
cargo run --release --example memory -- target/texts official 35  # with little RAM: writing in batches (30 min, see target/memory-35.html)
cargo run --release --example sleeping -- target/texts official  # SPIN peers that sleep in files (6 min, see target/sleeping.html)
cargo run --release --example distant -- target/texts official   # SPIN peers whose messages take time (6 min, see target/distant.html)
cargo run --release --example words -- target/texts official     # can a reader find words by its own surprise, without spaces? (1 min, see target/words.html)
cargo run --release --example neighbours -- target/texts official   # SPIN peers that ask only a few neighbours (14 min, see target/neighbours.html)
SEEDS=1,2,3,4,5,6 cargo run --release --example neighbours -- target/texts official 40   # neighbours scored by their help (26 min, see target/neighbours-40.html)
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12 cargo run --release --example neighbours -- target/texts official 41   # peers that learn again from the neighbour asked (62 min, see target/neighbours-41.html)
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12 cargo run --release --example neighbours -- target/texts official 42   # peers that foresee the next letters together (64 min, see target/neighbours-42.html)
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24 caffeinate -i cargo run --release --example neighbours -- target/texts official 43   # the reading peer learns from its council (2 h, see target/neighbours-43.html)
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24 caffeinate -i cargo run --release --example neighbours -- target/texts official 44   # a peer learns twice the letters that surprised it (2.4 h, see target/neighbours-44.html)
caffeinate -i cargo run --release --example stacking -- target/texts official   # each peer finds its words (4 min, see target/stacking.html)
caffeinate -i cargo run --release --example stacking -- target/texts official 46   # runs of words and phrases (3 min, see target/stacking-46.html)
caffeinate -i cargo run --release --example stacking -- target/texts official 47   # phrases found by last sign (3 min, see target/stacking-47.html)
python3 examples/reading/plays.py && caffeinate -i cargo run --release --example dialogues -- official   # turns from plays (2 min, see target/dialogues.html)
python3 examples/reading/claire.py && caffeinate -i cargo run --release --example answers -- official   # attention made of counts (6 min, 8 GB; needs Claire, see section 49)
python3 examples/reading/claire.py ESLO_interview TCOF_adults CFPP TheatreClassique && caffeinate -i cargo run --release --example senses -- official   # a sense of words by their neighbours (8 min, 10 GB; needs Claire, see section 50)
caffeinate -i cargo run --release --example world -- official   # a small world of shapes and colours with French sentences (24 min, 2.4 GB; nothing to download, see section 51)
cargo run --release --example chat           # talk to SPIN: its surprise letter by letter, at http://127.0.0.1:8037 (also /v1/chat/completions); its page starts it again with the ways of experiments 39 and 42 to 51
cargo run --release --example population       # thousands of amibes at once, one actor each (15 s)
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
- **Adaptation**: evolved in a stable world, lineages come to rely on surprise; evolved in a reversing world, they
  drop it, and survive there 10 times more often. In the stable world, the home lineages eat better but do not
  survive better.
- **Soup**: in a colony of 8, an amibe that receives what happens to the others, even 500 steps late, survives far
  better: about 99% reach 5,000 steps, against 90% alone. If the others live by different rules, listening harms.
- **Network**: the soup keeps its effect between two programs linked by TCP, each amibe living at full speed
  without waiting: 98% reach 5,000 steps, against 90% alone.
- **Colony size**: in a world of 32 scents, each doubling up to 64 amibes improves early choices (60% food alone, 88%
  at 64). Survival stops improving at 4, and most of the gain beyond 8 comes from hearing more lessons, not from
  being more numerous.
- **Regions**: an amibe that travels to a region with other scents chooses right 95% of the time at once if its colony
  has members there, 60% if not, however much its neighbours repeat their lessons. One member per region is nearly
  enough (91%): where the others live counts, not how many they are.
- **Trust**: when regions contradict each other, believing everyone is worse than being alone (53% reach 5,000 steps,
  against 66%). An amibe that compares what it hears with what it lived learns by itself whom to listen to: 98%. It
  does not save a traveller that reaches a region too different from its own.
- **Signals**: amibes that share a world and leave signals with no meaning come to use the same one for food 7 times out
  of 10, a different one from colony to colony, and 55% survive against 22% in silence. Most of the gain does
  not need a shared code, and the code drifts away over generations.
- **Culture**: an invented code can outlive those who made it. With a slower memory, 16 amibes instead of 8 and newborns
  that stay silent at first, 84% of it is kept nearly four lifetimes later, against 32% without and about 25% by
  chance. Newborns do not live longer for it yet.
- **Bodies**: amibes that stick together catch prey too big for one (85% alive, against 29% on their own), without
  seeing each other. A herd that sees where its members are and go does as well, and where food is small and scattered,
  a body is a handicap (58% against 95%).
- **Trades**: the cells of a body, alike at birth, share out sensing, moving and digesting by a local rule. Where food is
  scarcest, 64% of them live (89% if trades are given at birth), against 47% of the best loners tried and none of the
  undivided bodies tried. Where food is less scarce, dividing labour brings little, or costs.
- **Heredity**: from loners, and choosing each cell for its own life only, bodies evolve. Taking without giving then pays,
  and giving disappears from bodies of mixed parents. With trades it evolves even there (0.65, against 0.12 on the same
  land without them), in good part because a cell that digests badly wastes what it keeps.
- **Offspring**: when a whole body is judged and one of its cells, drawn at random, founds the next, cells without trades
  give more than when each is judged alone (0.63 against 0.44, and 0.59 against 0.37). If the cells compete to
  found it, the one that lived best winning, giving disappears (0.09 and 0.06).
- **Gestures**: from links drawn at random, an amibe learns what its own pushes do, and goes from 2 meals to 42. Reverse
  its commands and it learns them again. The rule written by hand eats more (69), but never learns
  its commands again.
- **Talk**: in a body where one cell smells and the other pushes, both can learn to speak and to listen: 39 meals,
  against 2 when nothing passes, and 42 for one cell that does both. Each body invents its own code: a mover from
  another body understands almost nothing at first.
- **Phrase**: two cells can learn to say at once where to go and what to do on arrival, with only 4 substances. With 4, 28
  bodies in 48 do it at the end, with 12, 46; none with 3, or with 4 if they pass one at a time.
- **Synapses**: bodies lost their code because hunger faded links too fast: ten times slower, they keep it (99% of the time
  instead of 59%). But fading alone cannot both survive a long famine and learn again when pushes are reversed. Links
  shaken by harms that strike when hungry do both, and better after a reversal with a lasting copy engraved at meals. Links can be
  born and die meanwhile, but at random: they do not yet grow where they are useful.
- **Lineages**: when bodies inherit a sketch of their links and learn during a life of 6,000 steps, they do better than
  with genes alone (34 against 29) or learning alone (2) if which grip suits which food changes from life to life. Genes write
  where to go; the grip is learned in life, in most lineages by the compounds that hold, in some through the nose and the pushes. In a
  world that never changes, genes suffice and learning adds nothing.
- **Varied lives**: lineages for whom two things vary from life to life still learn when a third one changes, that none of
  their ancestors met, if it is the grips or the scents. Learning does that, not the inherited sketch: without it they do at
  least as well. If pushes never varied and are reversed, most bodies flee everything and learn nothing more. Letting a long
  hunger wear away instinct itself frees most of them (from 1.5 to 16). Specialists born in a famine pay for it (8.3 to 4.0).
  Two simple forms of attention bring little.
- **Attention**: a body with 8 senses, of which one matters at a time, learns which one to listen to in each kind of moment, about as
  well as a body given only the right sense (19.8 against 20.5). One that hears all at once gets 10 to 12, and one that learns each case by rote 11.5, with 26 times
  more links. With 32 senses the gap is wider. When all changes, it learns again. That what smells strong before a reward is what matters is given,
  not learned. With late rewards it does worse than the others unless its gate is set to be patient.
- **Listening**: the 8 cells of a body, each smelling one thing only, learn at once what to say and whom to listen to in each kind of moment
  (23.7 meals, 24.0 if told whom to listen to, 17.2 if they learn each moment by rote with 16 times more links, 8.5 if they hear all alike). As they are all heard through the same ears, they come to speak one language:
  cells can exchange their voices at no loss, but those of another body are not understood (26 to 4). The body recovers when half of 16 cells die or
  fall sick. But a single cell that smells everything does better (26.9, or 28.2 with better settings) with 14 times fewer links: on this land,
  learning to talk costs more (about 9 meals) than several cells that push bring (about 6).
- **Jobs**: legs push a body and mouths hold what it reaches; each needs to listen to other cells, and nothing tells them so. Each cell learns it by the same
  rule: it listens more to what was loud before a reward, and to what pushed it to act before a good surprise. At the end they get 27.6 foods, against 15.8 if the whole body shares one
  choice and 33.5 if each is told. Learning by rote gets 23.8 with 29 times more links, or about 22 if it forgets enough to recover, much more slowly, when all changes. When all mouths die, legs can become mouths, but newborns learn it faster: what they had learned to do seems to slow them down.
- **Waking up**: a learned body can be saved at any step and goes on exactly as if it had never stopped. Woken up on another land where the same things feed, it does as well at once (27.7 foods in the first 4,000
  steps, 1.5 for a newborn). If all has other meanings there, it still gets 4.8 more than a newborn over 80,000 steps, and 7.3 more if it forgets whom it listened to: what cells can do is worth something everywhere, their choices are not.
- **Doubt**: a body that compares what each moment brings lately to what it usually does notices by itself that it has changed, and forgets whom it listened to in that moment only. When one moment of
  four changes it gets 25.2 foods, against 21.0 if it never doubts, 17.7 if it is made to forget all its choices, and 7.3 if it starts over. It costs 0.9 when nothing changes.
- **Situations**: a body finds by itself which kind of moment it is, from a blurred air that goes with each. It is not told how many there are: it makes a memory when the air stays unlike all those it knows.
  It gets 26.8 foods at the end, against 28.6 if it is told, 17.6 with memories drawn at random and 5.9 with one for all. When new kinds of moments come, it learns them and keeps the old ones. With the same settings, an air twice as blurred defeats it.
- **Several meanings**: when a known situation comes to mean something else, a body can put aside what it knew instead of wiping it out, and take it up again if the old meaning comes back.
  When all situations turn back and forth it then gets 8.8 more foods per 1,000 steps than one that wipes out, and 3.0 less than one that is told all. What is put aside must not fade: if it does, the gain is 3.5. It needs time to be sure, and does not clearly learn a new meaning faster.
- **Foresight**: a body that only smells a ball and feels its own pushes learns, from its own errors, to foresee 92% of what will change 5 steps ahead, and 91% of what its pushes change. It has learned something of shocks (68%), though nothing
  tells it that they exist. When the ground turns to mud, one that stopped learning falls to 32%, and one that goes on ends at 97%. Ice stays hard (45%), and new laws wear the old ones away. It does not use what it foresees yet.
- **Whole bodies that reproduce**: 13 genes set how many cells and memories a body has and how it learns, not what is good to eat. From genes drawn at random, 25 generations bring bodies that do better than a random search with as many lives, and than those
  I had set by hand for longer lives. One set by hand for these lives does as well or better. Unable to learn, the same bodies get next to nothing. It is not shown that lineages fit their own world.
- **Peers that read (SPIN)**: readers that ask each other only when surprised hand a new language to a new peer in 298 to 617 letters, and give the first back when it returns, in each of 12 pairs of books, mostly for about 0.05 message per letter (up to 0.35 in two pairs). They keep the first language as well as a reader given how to sort texts by letter frequencies (0.02 to 0.08 bit lost), but one that sorts faster, set in review, does better. Body peers that all taste every letter keep it best (0.02), for 2 messages per letter and 1.6 times the work. Peers can also sleep in files while they do not read: asleep, a body holds about 480 bytes (a peer also keeps about 2 KB of its last surprises), wakes in under a millisecond on average (plus reading its pages as letters come), and peers read exactly as in RAM, bit for bit, holding 2.1 to 2.5 times less memory with 2 peers.
- **Words by surprise**: a reader that reads a book without spaces cuts it where its own surprise rises, and so puts 6 to 7 cuts in 10 at a word start, and finds a little over half of the word starts; about 4 in 10 of the chunks it meets most are real words. A second stage over counts of 5 letters, that counts what follows each chunk and the chunk before, reads 0.02 to 0.08 bit per letter better than those counts alone. Told where words begin, it would read about 0.4 better: these are chunks, not yet words with a meaning.
- **Peers that ask only neighbours**: with 8 to 32 kinds of text (books in ciphers), peers that ask only 3 neighbours, pass the letters on by word of mouth for 2 hops, and ask everyone only before a birth, ask 3.2 to 3.6 times fewer peers at 32 kinds and send 2.6 to 3.7 times fewer messages per letter than peers that ask all, but read 0.11 to 0.16 bit per letter worse there; on the means, the loss grew each time the kinds doubled. At 16 and 32 kinds, neighbours learned from who took the text read about as well as neighbours drawn at random; the two graphs differ in shape, so this does not isolate learning.
- **Neighbours scored by their help**: peers that ask first, alone, the neighbour that helped most, and replace some of those asked again and again for nothing, asked 0.86 to 1.07 times as many peers per comparison as without scores, and read within 0.03 bit per letter on the means, at 16 and 32 kinds with everyone asked before a birth. Scores can save asking only when the best neighbour alone does better; at 32 kinds without hops, about half of the peers asked or more went to asking everyone before a birth, and 0.66 or more of the comparisons changed nothing, even when asking all.
- **Learning from the neighbour asked**: when a neighbour asked did better on the last 500 letters, but not by enough to be given the text, the reading peer can learn those letters again. At 16 and 32 kinds, learning them again from the letters alone read 0.020 bit per letter better than not learning again, on the means (better in 62 of 96 seed pairs). Learning them from what the neighbour expected, at a share of 0.25, read 0.0125 better: about as well as learning them again, not better. Aiming at what the neighbour expected alone read 0.025 worse than learning the letters again, with everyone asked before a birth. Of two rules to choose lessons, taking them only in its field read about as well as taking all of them, for 0.62 to 0.68 times the numbers sent; taking them only when at least two peers did better read 0.021 worse than taking all of them, and no better than not learning again.
- **Foreseeing together**: a few peers can form a council around the reading peer and foresee each next letter together, each heard by a voice that follows how well it foresaw; only the reading peer learns, so peers decide as alone. At 16 and 32 kinds, with its neighbours at every letter, the odds given were 0.039 bit per letter better than the reading peer's alone, and 0.059 with everyone asked before a birth, on the means (0.049 over both, better in 96 of 96 seed pairs), for 6 more messages per letter; at near misses only, 0.008 better for 0.27 to 0.55 more. With equal voices, councils at near misses read 0.024 worse, and a blank that knows nothing changed nothing; a peer drawn at random helped as much as the peer asked that did best, within about 0.002. Asking all still read better, on the means.
- **Learning from the council**: the reading peer can learn twice, at the same place, the letters where its council knew better. At 16 and 32 kinds, with councils at every letter, it then foresaw 0.038 bit per letter better by itself than when it learns as alone (better in 68 of 96 seed pairs), and the odds given were 0.034 better, for no message more; learning twice the letter after instead gained 0.017. But learning twice the letters that surprised it most, using nothing the council gave, did about as well (0.0315), and better at 8 kinds: it is not shown that the council's knowledge is what taught. Aiming at a share of 0.05 of the council's odds read a little worse, nearly as much as aiming at its own (perhaps 0.001 better).
- **Learning twice near its surprise**: a peer reading alone can learn twice, at the same place, the letters that surprised it by 5 bits or more. At 16 and 32 kinds it then foresaw 0.088 bit per letter better (better in 87 of 96 seed pairs), learning about a quarter of the letters twice, for no message more; asking all it gained 0.0755, and a council still added 0.0395 on top. As many letters drawn at random gained 0.034. But the letter after each surprising letter did as well (0.092), and learning every letter twice did better (0.160), learning 4.3 times as many letters twice. The chat now learns this way by default.
- **Each peer finds its words**: in texts with spaces, a stage of words in each peer learns after which sign its surprise is usually higher, and the reading peer found the space by itself (32 of 32 courses of a French and an English book). Counting what follows each word after the word before, SPIN foresaw 0.34 bit per letter better than letters alone, and 90 % of the words SPIN said were words of its books against 57 %, with 49 % of pairs of words found in them against 13 % (at warmth 1, after a book). Peers born new kept their own words, so their own language, in 30 of 32 courses. The chat now gives each peer a stage of words by default.
- **Runs of words**: counting what follows after the three words before, 24 % of the runs of three words SPIN said were found in its books, against 8 % with the word before only, but it foresaw 0.015 bit per letter worse; trusting runs seen seldom less kept the prediction with less than half the gain. Phrases cut by its own surprise did not find where sentences end, and phrases, learned or told, did not help what SPIN said. The chat now counts after the three words before by default.
- **Phrases found by last sign**: judging words by what their last sign alone tells of the next word, the reading peer found by itself that phrases end after a full stop, among other last signs (in 30 of 32 courses, F1 0.64); with these phrases and their starts known it foresaw 0.009 bit per letter better (the starts alone 0.004), 63 % of what a full stop told gives; what it said held together less. The chat offers it, off by default.
- **Turns from plays**: in public-domain plays each turn begins with the same mark in place of the name of who speaks. On 8 official plays, given a line it had not read and the mark, SPIN ended 76 % of its answers by saying the mark, 61 % of those after a full stop, as turns end, against 10 % with marks at random places, which end as often; marks helped it foresee how turns begin. But what it said did not depend on the line: it takes its turn without answering. The chat offers a way of dialogues, in French, off by default.
- **Attention made of counts**: after each turn, the words of the line are kept, weighted by their surprise; links counted from words of a line to words of its answer, and copying the line, move the odds of the answer. On French interviews and classical theatre, the true answer was 0.058 bit per letter easier to foresee in theatre and 0.045 in interviews, and it depended more on its own line, through copying; links learned from lines drawn at random kept most of the links' gain. What SPIN says does not answer yet. The chat's way of dialogues attends.
- **Memory on disk**: the links of a reader's memories can live in a file mapped in memory: it foresees exactly the same, bit for bit, as fast as in RAM, and wakes in 4 to 7 ms instead of 250. Keeping only a part of them in RAM, read from the disk, makes it 3.5 times slower with 59% of them and 18 times with about 30%. Writing the records pushed out in batches, in a journal, makes it about twice as fast (8 to 9 times slower than RAM with about 30%); keeping frequent letters in RAM, or a letter's records side by side, does not help much or reads more, and even a cache that knew the future would stay, by an estimate, at least about 3 times slower, reading a record at a time on this disk.
- **Speed**: the numeric engine plays the same lives, bit for bit, 10 times faster: 3 million amibe steps per
  second on 18 cores, also with 10,000 amibes that are each an actor.
- **Association**: two compounds fed at the same moment link up (0.81), two controls fed at different moments
  do not (0.00). See `examples/simple_amibe.rs`.

## Licence

Copyright 2026 Ludovic Drin. [Apache License 2.0](LICENSE).
