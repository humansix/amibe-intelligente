# Experiments

## 1. Does learning help survival? (23 December 2026)

**Question.** Does an amibe that learns outlive the same one that does not?

**World.** A plane without edges, 8 food items and 8 poison items, two scents. In each world, a random draw
decides which scent announces food: no innate answer can work. Food and poison have the same effect in
opposite directions (+30, −30). Speed is constant.

**Difficulty.** Metabolism was chosen so that an amibe searching at random always ends up dying. The 0%
survival of non-learners is therefore by design: the numbers to remember are the duels in the same world and
the share of food.

**Amibe.** 12 compounds form the membrane. Each one smells the scent at its own place and pushes in its own
direction, according to what it expects from that scent. Movement is the sum of the pushes: no compound
decides alone.

**Learning.** When "food" or "danger" arrives, by contact or through a neighbour's message, the compound ties
that effect to the scents it has just sensed (`Body::associate`).

### Result

200 worlds per series, lives capped at 5,000 steps. Three independent series (seeds 2000, 3000, 4000):

| Amibe | Median age | Alive at 5,000 steps | Share of food after the first 5 items |
|---|---|---|---|
| Does not learn | 940 / 955 / 1,000 | 0% | 50 / 50 / 51% |
| **Learns** | **5,000** (cap) | **88 / 86 / 90%** | **73 / 73 / 73%** |
| Knows from birth (oracle) | 5,000 (cap) | 100% | 97 / 97 / 97% |
| Learns, no Hebbian links | 5,000 (cap) | 74 / 72 / 76% | 72 / 72 / 72% |
| Learns, isolated compounds | 1,158 / 1,195 / 1,151 | 0% | 55 / 57 / 56% |
| Meaningless scents, does not learn | 940 / 955 / 1,000 | 0% | 50 / 50 / 51% |
| Meaningless scents, learns | 881 / 866 / 876 | 0% | 50 / 48 / 49% |

Duels in the same world, over all 600 worlds:

| Duel | Wins | Ties |
|---|---|---|
| Learns / does not learn | 561 to 39 | 0 |
| Connected / isolated compounds | 555 to 45 | 0 |
| With / without Hebbian links | 142 to 63 | 395 |
| Meaningless scents: learns / does not learn | 247 to 352 | 1 |

### What this shows

- Learning helps, and only when there is something to learn. Otherwise it is even a slight handicap.
- Communication between compounds is decisive. Isolated, a compound learns only from what it touches
  itself, and the amibe dies almost as fast as one that does not learn.
- Links beyond the ring help, more modestly. **But their Hebbian choice is of no use here**: with the same
  links redistributed at random at every step, 539 amibes out of 600 are alive at 5,000 steps, against 519
  with Hebbian links and 425 with none (seeds 5000 to 5599, throwaway program). Almost all compounds smell
  something at the same time, so everyone links with everyone.
- These numbers come from the simulator. The real actors agree with it on 30 worlds (`survival_actors`, cap
  of 3,000 steps): 26 alive with learning against 25 in the lab, 73% food against 72%; none alive without
  learning on either side.

### What this does not show

- This is simple conditioning: two scents, one rule that never changes. It is not general intelligence.
- The effect of a scent on movement (expect good: move forward) is written in the code, not discovered.
- 73% is far from the oracle's 97%: one possible reason is that nearby scents get mixed up while learning.
- It has not been compared with other methods, such as standard reinforcement learning.

### Two failed attempts before this one

They matter: the rules were corrected twice after seeing a result, each time followed by a test on new
worlds. The initial protocol (tune everything on the amibe that does not learn) was therefore not kept to
the end.

1. **Seeds 0 to 199: learning killed** (median age 871 against 1,611). Scents saturated and had no direction
   left; even the oracle died sooner than the ignorant amibe. The diagnosis also looked at the learning
   amibe, on calibration worlds. The range, the scent compression and the weight of the pushes were tuned on
   the oracle, without looking at the learning amibe.
2. **Seeds 1000 to 1199: a misleading win.** The learner also won when scents had no meaning. Energy stopped
   at zero: poison cost a starving compound almost nothing, and eating everything paid off. Since then,
   energy can become a debt, and the amibe dies when its total energy runs out. This is a rule of the body,
   the same for every amibe.

### Run it again

```sh
cargo run --release --example survival         # about 1 s; first seed as an argument
cargo run --release --example survival_actors
```

## 2. Does selection find learning and how to use it? (23 December 2026)

**Start.** An ancestor with a learning rate of zero, whose expectations do not move it (zero drive). Each of
the two genes is useless without the other.

**Evolution.** 40 amibes, 40 generations, 4 new worlds per generation, lives capped at 2,000 steps. The
quarter that lives longest reproduces, with mutation of all 6 genes. The energy rules do not mutate.

**Judging.** The final mean genome, in 200 informative worlds never seen before (seeds 6000 to 6199), lives
capped at 5,000 steps.

| Lineage | Learning | Drive | Alive / 200 | Food |
|---|---|---|---|---|
| Ancestor | 0.00 | 0.00 | 0 | 50% |
| Hand-tuned | 0.30 | 1.00 | 173 | 73% |
| Selection 1 to 5 | 0.23 / 0.20 / 0.26 / 0.17 / 0.20 | 1.34 / 1.25 / 1.30 / 1.44 / 1.44 | 182 / 176 / 171 / 181 / 179 | 73% for all |
| Random parents 1 to 3 | 0.26 / 0.41 / 0.45 | −1.62 / 1.85 / 0.37 | 0 / 131 / 168 | 41 / 73 / 70% |
| Meaningless scents 1 to 3 | 0.28 / 0.16 / 0.13 | −0.63 / −0.03 / −0.92 | 0 / 0 / 0 | 40 / 49 / 40% |

### What this shows

- Selection is reliable: 5 lineages out of 5 reach the same place, and most of the gain comes within
  5 generations. At random, genes scatter and one lineage out of three ends up fleeing food.
- In a world with nothing to learn, no lineage moves towards what it believes is good.
- Evolution matches the hand-tuned settings without clearly beating them.

### What this does not show

- **The problem was easy**: 2 lineages out of 3 find a viable solution by plain drift. All it takes is a
  non-zero learning rate and a drive with the right sign.
- The link between expectation and movement exists in the code. Evolution finds its sign and strength; it
  invents neither that link nor any new mechanism.
- The share of food levels off at 73%: these 6 genes are not enough to get close to the oracle (97%).
- Three lineages per control is few.

### Run it again

A few seconds per lineage, on 18 cores:

```sh
cargo run --release --example evolution -- selection 5 1
cargo run --release --example evolution -- random 3 1
cargo run --release --example evolution -- meaningless 3 1
```

## 3. Does learning from surprise raise the share of food? (23 December 2026)

**Question.** Whatever its settings, the amibe levels off at 73% food, against 97% for the oracle. Is that
because it credits every scent present with everything that happens?

**Rule.** With `Physiology::surprise`, a compound adds up what all the present scents announced, and learns
only from the gap with what happens. This is the Rescorla-Wagner rule from animal conditioning (1972). It
stays local: each compound uses only its own memory.

**Protocol, set in advance.** Same learning rate, no tuning, three series of 200 new worlds (seeds 7000, 8000,
9000), lives capped at 5,000 steps. Surprise can build stronger expectations, so a control doubles the drive
of the current rule, to tell better learning from harder pushing.

| Amibe | Alive / 200 | Food, items 1-5 | Items 6-30 | Item 31 on |
|---|---|---|---|---|
| Current rule | 177 / 175 / 172 | 58 / 56 / 55% | 71 / 70 / 72% | 73 / 73 / 73% |
| **Surprise** | 183 / 177 / 180 | 58 / 56 / 56% | 76 / 76 / 76% | **90 / 90 / 90%** |
| Current rule, double drive | 153 / 167 / 159 | 58 / 60 / 59% | 71 / 72 / 72% | 74 / 74 / 73% |
| Knows from birth (oracle) | 200 / 200 / 199 | 100 / 99 / 100% | 98 / 97 / 97% | 97 / 97 / 97% |
| Meaningless scents, surprise | 0 / 0 / 0 | 51 / 49 / 49% | 49 / 48 / 50% | 49 / 49 / 49% |

### What this shows

- The learning rule was the ceiling. Surprise closes most of the gap with the oracle, and keeps improving
  where the current rule stops early. Pushing harder does not do it.
- With nothing to learn, surprise gives no advantage: against an amibe that does not learn, it lives longer in
  248 worlds and shorter in 352.

### What this does not show

- **The survival gain is small**: 540 alive out of 600 against 524; in the same world, longer lives in 61
  worlds and shorter in 40. Both rules start equally ignorant, and the deaths that remain probably happen
  while learning.
- The rule is well known and was added by hand. The amibe did not discover it.
- Tested in the lab only, not with the real actors.

`surprise` is off by default, so the results of experiments 1 and 2 stay reproducible.

### Run it again

```sh
cargo run --release --example surprise   # about 1 s; first seed as an argument
```

## 4. Can the amibe unlearn? (23 December 2026)

**Question.** What happens when the scents swap meanings during its life?

**World.** `Scents::Reversing`: every 1,000 steps, the scent of food becomes the scent of poison and the other
way round, including for items already on the map.

**Protocol, set in advance.** No tuning, three series of 200 new worlds (seeds 10000, 11000, 12000), lives
capped at 5,000 steps, so up to four swaps. One control is born knowing the first answer and cannot change it.

| Amibe | Median age | Alive / 200 |
|---|---|---|
| Does not learn | 950 / 1,000 / 967 | 0 / 0 / 0 |
| Knows the first answer | 1,408 / 1,416 / 1,412 | 0 / 0 / 0 |
| **Current rule** | 4,106 / 4,194 / 4,074 | **80 / 85 / 75** |
| Surprise | 2,003 / 1,989 / 2,001 | 16 / 14 / 16 |
| Surprise, stable world | 5,000 (cap) | 183 / 187 / 181 |

Share of food, by steps since the last swap:

| Amibe | Before the first swap | 0-249 | 250-499 | 500-749 | 750-999 |
|---|---|---|---|---|---|
| Current rule | 73 / 73 / 72% | 50 / 50 / 50% | 71 / 71 / 70% | 73 / 73 / 73% | 73 / 73 / 72% |
| Surprise | 85 / 85 / 86% | 28 / 27 / 30% | 68 / 68 / 71% | 84 / 81 / 83% | 86 / 84 / 86% |

Duels in the same world, over all 600 worlds:

| Duel | Wins |
|---|---|
| Surprise / does not learn | 559 to 41 |
| Surprise / knows the first answer | 522 to 78 |
| Surprise / current rule | **143 to 439** |

### What this shows

- Both rules can unlearn: within 500 steps, the survivors choose food again as well as before.
- A fixed answer, even a perfect one, does not survive the change.
- **The better rule in a stable world is the worse one here.** Surprise chooses better between swaps, but right
  after a swap it eats about 70% poison, against 50% for the current rule, and many amibes die of it. Being
  less sure of itself protects the amibe.

### What this does not show

- Why surprise falls so low. A likely reason, not tested: it builds stronger expectations, which take longer to
  undo and keep pushing towards poison meanwhile.
- That surprise is always worse in a changing world: only one period and one learning rate were tested.
- Shares after a swap count only the amibes still alive, so later columns describe the survivors.
- Tested in the lab only, not with the real actors.

### Run it again

```sh
cargo run --release --example reversal   # about 1 s; first seed as an argument
```

## 5. Do lineages adapt to their own world? (23 December 2026)

**Question.** Surprise wins in a stable world and loses in a reversing one. Does evolution find that out?

**Protocol, set in advance.** `surprise` becomes a gene from 0 to 1. All lineages start from the hand-tuned
settings with surprise at 0.5. Four evolve in the stable world, four in the reversing one, four with parents
drawn at random. 40 amibes, 25 generations, 4 new worlds per generation, lives capped at 4,000 steps. Selection
is on age, then, with equal ages, on food minus poison. Each final mean genome is judged in both worlds, on 200
new worlds each (seeds 20000 to 20199, cap of 5,000 steps). **Prediction: each group beats the other at home.**

| Lineages | Surprise gene | Stable world: alive / 200 | Food | Reversing world: alive / 200 |
|---|---|---|---|---|
| Ancestor | 0.50 | 184 | 77% | 29 |
| Evolved in the stable world | **0.97 / 0.93 / 0.93 / 0.95** | 173 / 167 / 173 / 180 | **88 / 86 / 86 / 87%** | 16 / 5 / 5 / 3 |
| Evolved in the reversing world | **0.13 / 0.20 / 0.22 / 0.08** | 176 / 170 / 168 / 180 | 74 / 74 / 74 / 73% | **86 / 61 / 54 / 93** |
| Random parents | 0.91 / 0.73 / 0.35 / 0.59 | 148 / 189 / 0 / 120 | 86 / 79 / 42 / 78% | 14 / 0 / 0 / 19 |

### What this shows

- Selection moves the surprise gene in opposite directions in the two worlds, in 8 lineages out of 8. With
  random parents it scatters.
- In the reversing world, the prediction holds clearly: 294 amibes alive out of 800 for the lineages evolved
  there, against 29 for the others.
- **In the stable world, it holds only halfway.** The home lineages eat better (86 to 88% food against 73 to
  74%) but do not survive better: 693 alive out of 800 against 694.

### What this does not show

- The stable result rests on the food balance, which was part of the selection. On survival alone, there is no
  home advantage in the stable world.
- No selected lineage beats its ancestor's survival in the stable world (184 / 200).
- Evolution tunes a rule that was written by hand. It does not invent one.

### Run it again

```sh
cargo run --release --example exchange -- stable 4 1      # then reversing, then random; about 25 s each
```

## 6. Does an amibe learn faster from what happens to others? (23 December 2026)

**Colony.** 8 amibes, each on its own territory: they share lessons, never food. The scents mean the same thing
everywhere. All use surprise at 1.

**Soup.** When an amibe touches food or poison, it releases what happened to it and the scents it smelled then.
The others receive this 50 steps later and learn from it at half strength, without having lived it. A compound
that the poison exhausts tells nothing: about 2% of the poison touches are never told, 6% in early life.

**Protocol, set in advance.** No tuning, three series of 100 new colonies (seeds 30000, 31000, 32000), so 800
amibes per series, lives capped at 5,000 steps. Controls: a silent colony on the same territories; a soup without
the scents, which only says what happened; and a trap, where the meaning of the scents is drawn separately for
each territory, so that listening should harm.

| Colony | Alive at 5,000 steps | Dead by step 1,000 | Food, items 1-5 | Items 6-30 | Item 31 on |
|---|---|---|---|---|---|
| Silent | 90.5 / 90.8 / 90.2% | 8.6 / 7.6 / 8.6% | 57 / 57 / 57% | 76 / 76 / 76% | 90 / 90 / 90% |
| **Soup, delay 50** | **99.4 / 98.9 / 98.8%** | **0 / 0 / 0%** | 72 / 71 / 72% | 90 / 90 / 89% | 94 / 94 / 94% |
| Soup, delay 1 | 99.0 / 98.6 / 97.5% | 0 / 0 / 0% | 81 / 81 / 80% | 90 / 90 / 90% | 94 / 94 / 94% |
| Soup, delay 500 | 98.4 / 98.2 / 98.6% | 0.1 / 0 / 0.1% | 58 / 58 / 57% | 79 / 80 / 80% | 94 / 94 / 94% |
| Soup, delay 2,000 | 90.1 / 88.8 / 88.6% | 8.6 / 7.6 / 8.6% | 57 / 57 / 57% | 76 / 76 / 76% | 92 / 92 / 92% |
| Soup without scents | 97.8 / 97.9 / 96.1% | 1.9 / 1.8 / 3.4% | 58 / 58 / 57% | 71 / 71 / 71% | 79 / 79 / 79% |
| Trap, silent | 90.5 / 90.8 / 90.2% | 8.6 / 7.6 / 8.6% | 57 / 57 / 57% | 76 / 76 / 76% | 90 / 90 / 90% |
| Trap, soup, delay 50 | 61.8 / 61.6 / 61.2% | 37.4 / 37.6 / 37.5% | 55 / 54 / 54% | 66 / 65 / 66% | 94 / 94 / 94% |

Duels on the same territory, over all 2,400 amibes (the others tie):

| Duel | Lives longer | Shorter |
|---|---|---|
| Soup / silent | 228 | 22 |
| Soup without scents / silent | 216 | 65 |
| Trap: soup / silent | 145 | 917 |

### What this shows

- Listening to others removes the deaths of early life: about 8% of the amibes die in the first 1,000 steps
  alone, none with the soup at a delay of 50. This was the weak point left by experiment 3.
- **For survival, the delay matters little up to 500 steps**, which take about 2 ms of computation. The choices
  do suffer: 80% food on items 6-30, against 90% with a delay of 50. At 2,000 steps the lessons arrive too late.
- Listening is only good among amibes that live by the same rules. In the trap, it kills more than a third of
  them: they learn what is true elsewhere.
- Saying what happened without the scents gives worse choices (79% food against 90% for a silent colony).

### What this does not show

- Why the soup without scents still helps survival. One possible reason, not tested: most lessons are about food,
  so receivers are drawn to every scent and eat more of everything.
- Lessons cost no energy to send, and no amibe cheats. Territories are separate, so sharing never costs food.
- The format of a lesson was written by hand. The amibes did not invent this language.
- Tested in the lab only: no real actor or network yet.

### Run it again

```sh
cargo run --release --example soup   # about 10 s; first seed as an argument
```

## 7. Does the soup work between two programs? (23 December 2026)

**Setup.** Each colony of 8 is split between two programs, 4 amibes in each, linked by TCP on one machine. Every
amibe is an actor that lives at full speed. Nobody waits: a lesson is heard when it arrives. Colonies live one
after the other.

**Protocol, set in advance.** Three series of 100 new colonies (seeds 40000, 41000, 42000), lives capped at
5,000 steps. Compared: silent colonies, lessons that stay inside each program, lessons that also cross the
network. The same colonies are played in the lab as a check. Prediction: across the network, survival matches the
lab, and is better than with two separate groups of 4.

| Colony | Alive at 5,000 steps | Dead by step 1,000 | Food | Mean delay, same program | Mean delay, other program |
|---|---|---|---|---|---|
| Silent | 90.6 / 90.1 / 90.1% | 7.9 / 8.2 / 8.9% | 89% | | |
| Soup inside each program | 98.9 / 99.1 / 98.8% | 0% | 93% | 100 / 83 / 72 steps | |
| **Soup across the network** | **98.4 / 98.2 / 98.2%** | 0% | 94% | 70 / 64 / 62 steps | **77 / 75 / 67 steps** |
| Lab, soup, delay 50 | 98.8 / 98.8 / 98.0% | 0% | 94% | | |

Silent colonies live exactly the same lives as in the lab, step for step. With the soup, lives depend on the
moment lessons arrive, so a rerun gives slightly different numbers: on seeds 40000, four runs across the network
gave 98.1 to 99.4% alive, and the second duel below changed sign from one run to another.

| Duel, over all 2,400 amibes | Lives longer | Shorter |
|---|---|---|
| Across the network / silent | 233 | 39 |
| Across the network / inside each program | 26 | 40 |

### What this shows

- The soup keeps its effect across two programs, with real and irregular delays (the longest were between
  1,300 and 2,500 steps, depending on the run).
- **Half of the prediction is wrong**: linking the two groups does not help survival. Four amibes that listen to
  each other already avoid almost all deaths, so there is little left to gain here.

### A fault found on the way

On practice seeds (39000), the first version had no effect at all: lessons arrived about 1,800 steps late, even
inside one program. Organisms chained their bursts without ever giving their core back, and the actor that passes
the lessons waited behind them. They now yield after each burst, and a test guards it.

### What this does not show

- Both programs run on one machine. A real network adds latency: a 1 ms trip is already about 280 steps.
- No lost link, slow machine or crowded colony was tested. The link has no authentication or encryption.
- Delays go by the ages of the two amibes, which start almost together. A lesson from an amibe that is ahead
  counts as 0: this was 34% of the lessons in one run. The means are therefore lower than the real travel time.

### Run it again

```sh
cargo run --release --example network   # about 15 s; first seed as an argument
```

## 8. Does a larger colony do better in a richer world? (23 December 2026)

**World.** 32 scents in 16 pairs, one for food and one for poison in each. Pair `n` is `n` times rarer than the
first, and food and poison stay equally frequent. Which scent of a pair is food is drawn for each world.

**Protocol.** Each world has 64 territories, shared out among colonies of 1 to 64, so every size lives on exactly
the same territories. Delay 50, half strength, surprise at 1, 5,000 steps. Three series of 30 worlds (seeds 50000,
51000, 52000), so 1,920 amibes per line and series. The world is the independent unit: duels count worlds.

Practice seeds (49000) were used once, to check that a lone amibe leaves room for improvement. They already showed
that volume matters, so the control of an amibe that repeats its own lessons was added. These predictions were
then set, before the official seeds:

1. Choices improve at each doubling, up to 64.
2. Survival levels off from 4 amibes.
3. Volume explains most of the gain from 8 to 64.
4. An amibe that repeats its own lessons does not catch up with a colony of 64.

| | Alive at 5,000 steps | Food, items 1-30 | Food, rare scents |
|---|---|---|---|
| Alone | 66.6 / 65.1 / 66.2% | 60 / 60 / 60% | 77 / 77 / 77% |
| Colony of 2 | 97.8 / 97.1 / 97.3% | 68 / 68 / 68% | 84 / 84 / 84% |
| Colony of 4 | 99.9 / 99.8 / 99.8% | 73 / 73 / 73% | 87 / 87 / 87% |
| Colony of 8 | 99.7 / 99.7 / 99.6% | 78 / 78 / 78% | 90 / 90 / 90% |
| Colony of 16 | 99.3 / 99.4 / 99.4% | 82 / 82 / 82% | 91 / 91 / 92% |
| Colony of 32 | 98.3 / 98.2 / 98.9% | 85 / 85 / 85% | 92 / 93 / 93% |
| **Colony of 64** | 98.3 / 98.4 / 98.3% | **88 / 87 / 88%** | 93 / 93 / 93% |
| Born knowing the answer | 96.8 / 96.5 / 96.6% | 96 / 96 / 96% | 93 / 93 / 93% |
| *Controls* | | | |
| 64, each hears as much as in a colony of 8 | 99.6 / 99.6 / 99.9% | 78 / 77 / 77% | 90 / 90 / 90% |
| 8, each hears as much as in a colony of 64 | 99.2 / 98.8 / 98.7% | 85 / 85 / 86% | 93 / 93 / 93% |
| Alone, repeats its own lessons 63 times | 14.5 / 16.6 / 15.7% | 71 / 71 / 71% | 81 / 82 / 82% |
| 8, lessons without scents | 59.9 / 60.3 / 59.8% | 57 / 57 / 57% | 70 / 70 / 70% |
| 64, lessons without scents | 20.3 / 20.9 / 20.6% | 53 / 53 / 53% | 60 / 60 / 60% |
| 8, scents mean something else on each territory | 40.0 / 40.9 / 39.0% | 56 / 56 / 56% | 75 / 74 / 74% |
| 64, scents mean something else on each territory | 35.8 / 38.2 / 39.0% | 53 / 53 / 54% | 73 / 74 / 74% |

### What this shows

- **All four predictions hold.** Each doubling improves the first 30 choices in 90 worlds out of 90.
- The gain per doubling shrinks: +7.5 points from 1 to 2, +2.5 from 32 to 64.
- **Survival gains nothing beyond 4 amibes**, and loses 1 to 2 points at 32 and 64.
- **Most of the gain from 8 to 64 is volume.** Of the 10 points on early choices, 8 are recovered by a colony of 8
  that hears each lesson 9 times. The other 2 points need 64 amibes, in 90 worlds out of 90. Conversely, 64 amibes
  that hear no more than 8 do no better than 8.
- Repeating its own lessons 63 times makes an amibe choose better than a lone one, but only 15% survive, against
  66%. The dose matters, see below.
- Lessons must say which scents were there. Without them, a larger colony does much worse.

### Why repeating kills (explored afterwards)

These were not planned in advance.

| Alone, first series (seeds 50000) | Alive at 5,000 steps | Food, items 1-30 |
|---|---|---|
| No repetition | 66.6% | 60% |
| Repeats its own lessons once | 83.9% | 65% |
| 7 times | 67.5% | 70% |
| 63 times | 14.5% | 71% |

A little repetition helps, too much kills. One more lesson from another amibe is worth more than one more of its
own: 97.8% survive in a colony of 2.

Too much repetition kills by hunger. On 10 worlds, amibes that repeat 63 times touch 27 foods per 1,000 steps,
against 63 without repetition. If they repeat only their lessons about food, 81% survive; only those about poison,
none do. The likely reason, not isolated: after 63 repetitions, a single contact with poison makes every scent
present then repulsive, and an amibe that avoids a scent never finds out that it was wrong.

### What this does not show

- Why the largest colonies lose a little survival. Not investigated.
- The amibe born knowing is not a ceiling: it is only taught the value of food and poison, and goes on learning.
- Later choices are those of the survivors, so lines with few survivors look better than they are.
- That a cluster is needed: 64 amibes fit easily on one machine, and 8 that repeat their lessons come close.
- Lab only, with a fixed delay of 50 steps.

### Run it again

```sh
cargo run --release --example colony_size   # about a minute; first seed as an argument
```

## 9. Does a colony spread over several regions protect a traveller? (23 December 2026)

**World.** The 32 scents of experiment 8 are cut into 4 regions of 4 pairs. An amibe meets only the scents of the
region where it is. A scent never means two things.

**Protocol.** Each world has 32 territories, 8 per region. At step 3,000, one native of each region leaves for the
next region, for good; the others stay. Same territories, same travellers and same trips in every condition: only
who hears whom changes. Circles are fixed, except in "same region", where the traveller leaves the circle it knew
and joins the one it finds. Delay 50, half strength, surprise at 1, 5,000 steps. Three series of 100 worlds (seeds
60000, 61000, 62000), so 400 travellers per line and series. The world is the independent unit.

Practice seeds (59000) were used to choose between 4 regions of 8 scents and 8 regions of 4, and to write the
example. These predictions were then set, before the official seeds. That neighbours who never left know nothing of
another region is true by construction; what is measured is how much it costs, and what is enough to avoid it.

1. On the first 10 items after the trip, the traveller of the whole colony beats that of 8 neighbours who hear as
   much, by at least 25 points.
2. Hearing 4 times as much changes nothing for the traveller of the neighbours: less than 3 points.
3. What counts is where the others live, not how many they are: 8 scattered amibes who hear as much as 32 do as well
   as 32, within 2 points.
4. Knowing before is better than joining the locals on arrival, by at least 10 points, even with a single amibe per
   region.
5. The traveller of the whole colony chooses at once as well as those who never left, within 3 points or better, and
   a delay of 500 steps costs it less than 3 points.
6. At least 99% of forewarned travellers survive the trip, against about 90% of those of the neighbours.

| Travellers | Food, items 1-10 after the trip | Items 11-30 | Survived the trip |
|---|---|---|---|
| Alone | 61 / 60 / 61% | 74 / 75 / 73% | 96.4 / 94.3 / 94.2% |
| 8 neighbours | 59 / 61 / 60% | 74 / 74 / 73% | 92.2 / 95.0 / 93.0% |
| 8 neighbours, each hears as much as in 32 | 60 / 60 / 60% | 74 / 74 / 73% | 91.5 / 92.2 / 94.2% |
| Joins those of the same region | 71 / 73 / 72% | 79 / 80 / 79% | 100 / 100 / 100% |
| 4 scattered, one per region | 91 / 91 / 90% | 89 / 88 / 89% | 100 / 100 / 100% |
| 8 scattered, two per region | 94 / 94 / 94% | 92 / 92 / 92% | 100 / 100 / 100% |
| 8 scattered, each hears as much as in 32 | 96 / 96 / 95% | 95 / 94 / 94% | 99.5 / 98.2 / 99.2% |
| 32, each hears as much as in 8 | 93 / 93 / 93% | 91 / 92 / 91% | 100 / 100 / 100% |
| **All 32** | **95 / 96 / 96%** | 94 / 94 / 94% | 99.7 / 98.8 / 99.8% |
| All 32, delay 500 | 95 / 95 / 95% | 94 / 94 / 94% | 99.8 / 100 / 100% |
| All 32, delay 2,000 | 96 / 97 / 96% | 95 / 96 / 95% | 100 / 100 / 99.7% |

"Survived" counts the travellers alive at the trip. Nearly all are, except those of the lines alone, one per region
and delay 2,000, where 9 to 12% died before leaving. Over the same period, those who never left choose food 94% of
the time, both in the whole colony and among neighbours.

### What this shows

- **Predictions 1 to 5 hold in the three series.** The sixth misses once: 98.8% of the travellers of the whole colony
  survive in the second series, not 99%. Those of the neighbours do a little better than expected, 92 to 95%.
- **Repeating does not replace being elsewhere.** The traveller of the neighbours starts again from nothing, like a
  lone amibe, however much they repeat. The whole colony does better in 300 worlds out of 300, by 35 points.
- **Coverage counts, not size.** A single amibe in each region is enough for 90 to 91% of good choices on arrival, and
  8 scattered amibes who repeat their lessons do as well as 32.
- Joining the locals on arrival helps, and every such traveller survives, but knowing before is far better: about 72%
  of good choices against 95%.
- A traveller that was forewarned chooses at once about as well as those who never left. The comparison flatters it
  slightly: everything around it is new, while around the others uneaten poison has piled up (about 1 point).
- **Listening to other regions has a small cost at home**, hidden by the extra volume. At equal volume, those who
  stay choose food 92.4 to 92.5% of the time in the whole colony, against 93.6% among neighbours. Hearing everyone in
  full brings them back to the same level.
- Lessons can be very late, as long as they arrive before the trip and there are enough of them. With all 32, a delay
  of 2,000 costs nothing. With one amibe per region it does: 84% on the first 10 items instead of 91% (first series
  only, added after the review), still far above the 59% of the neighbours.

### What this does not show

- That large colonies are needed. It shows that members must live in different places. How
  much more amibes in the same place would add was not measured here; in experiment 8, early choices went on
  improving up to 64.
- What happens when a scent means different things in different regions. Experiments 6 and 8 suggest that sharing
  everything would then harm.
- What happens when memory is limited. Here an amibe has room for every scent of the world.
- What repeated trips would do. Nomads could carry knowledge from region to region without any link.
- Lines where some die before the trip only show the travellers that remain.
- Lab only, with a single trip at a fixed step.

### Run it again

```sh
cargo run --release --example regions                  # about a minute, 60 worlds
cargo run --release --example regions -- 60000 100     # the first series above
```

## 10. Can an amibe learn whom to listen to? (24 December 2026)

**World.** 4 regions of 8 amibes, all with the 32 scents of experiment 8, but each region draws for itself which
scent of each pair is food. Two regions agree on half of the pairs on average, more or less from one world to the
next. Everyone hears everyone, 50 steps late.

**Rule.** Each amibe keeps a second, small memory: what each scent announced when it touched something *itself*.
Lessons never change it. When a lesson arrives, the amibe compares it with that memory. If they agree, its trust in
the sender rises, otherwise it falls, and the lesson counts in proportion to trust. A sender right no more often
than chance ends up ignored. Nobody is told who is kin, and there is no leader. See `src/speech/trust.rs`.

**Protocol.** Same territories in every condition. First part: nobody travels, 5,000 steps. Second part: at step
3,000 one native of each region leaves for the next one, where its old neighbours are now wrong, up to step 6,000.
Three series of 40 worlds (seeds 80000, 81000, 82000), so 1,280 amibes and 160 travellers per line and series. The
world is the independent unit.

The four settings of trust were chosen among 26 on 12 practice worlds (79000), mostly on survival. The example was
then tried on 20 others (79100), which already showed that travellers do badly. The rule was kept as it was. These
predictions were then set, before the official seeds:

1. Believing everyone is worse for survival than hearing nobody, and trust brings at least 95% alive.
2. Trust does less well than being told who the neighbours are, on early choices, by 5 to 10 points.
3. It matters whom one trusts, not only how much: the same trust given to the wrong senders loses at least 20 points
   of survival.
4. In the last period, at least 60% of what an amibe listens to comes from its own region, against 23% if it listened
   to everyone equally, and trust in another region grows with how often the two really agree.
5. When all regions agree, caution costs 4 to 7 points on the first 30 items, and nothing in survival.
6. **Expected failure:** travellers do not adapt in time. At most 65% survive the trip, against at least 95% if they are
   told to listen to the locals, and they still give their old neighbours a third of full weight or more 1,000 steps later.

First part, nobody travels:

| | Alive at 5,000 steps | Food, items 1-30 | Items 31-100 | Listening that goes to its own region |
|---|---|---|---|---|
| Alone | 65.9 / 66.6 / 66.1% | 60 / 61 / 60% | 70 / 70 / 70% | |
| Everyone, believed | 53.5 / 54.2 / 52.2% | 64 / 66 / 66% | 78 / 79 / 80% | 41 / 40 / 40% |
| Everyone, as quiet as a colony of 8 | 67.9 / 70.7 / 67.8% | 62 / 63 / 63% | 71 / 72 / 72% | 31 / 29 / 31% |
| **Trust learned** | **97.8 / 98.8 / 98.0%** | 70 / 71 / 70% | 83 / 83 / 83% | **73 / 73 / 71%** |
| Trust learned, believing everyone at first | 97.1 / 96.2 / 96.2% | 70 / 70 / 70% | 84 / 84 / 84% | 73 / 73 / 71% |
| Same trust, given to the wrong senders | 70.4 / 71.8 / 68.6% | 63 / 64 / 64% | 72 / 72 / 73% | 31 / 29 / 29% |
| Told who the neighbours are | 99.8 / 100 / 99.8% | 78 / 78 / 77% | 87 / 87 / 87% | 100% |
| *All regions agree* | | | | |
| Everyone, believed | 97.9 / 99.1 / 98.8% | 85 / 85 / 85% | 92 / 92 / 92% | |
| Trust learned | 99.4 / 99.4 / 99.7% | 79 / 79 / 79% | 90 / 90 / 90% | |

The last column is measured over the last 500 steps. It exceeds 23% even when everyone is believed, because
amibes die by whole regions and the dead send nothing.

Weight given to a lesson in the last 500 steps, by how often the two regions really agree:

| 0-20% | 20-40% | 40-60% | 60-80% | 80-100% | Same region |
|---|---|---|---|---|---|
| 0.00 | 0.01 | 0.05 | 0.19 to 0.20 | 0.46 to 0.49 | 0.89 |

Second part, travellers alive at step 3,000, then followed to step 6,000:

| | Alive at the trip | Food, items 1-30 after it | Items 31-100 | Survived the trip | Alive at 6,000, of all travellers born |
|---|---|---|---|---|---|
| Alone | 60 / 68 / 74% | 49 / 52 / 49% | 72 / 71 / 71% | 29 / 37 / 27% | 18 / 25 / 20% |
| Everyone, believed | 59 / 60 / 58% | 63 / 62 / 67% | 84 / 83 / 85% | 46 / 40 / 47% | 28 / 24 / 28% |
| Only its old neighbours | 100 / 100 / 100% | 51 / 51 / 52% | 83 / 72 / 86% | 3 / 0 / 2% | 3 / 0 / 2% |
| **Trust learned** | 96 / 99 / 98% | 57 / 58 / 54% | 85 / 85 / 85% | **37 / 42 / 36%** | **36 / 41 / 35%** |
| Told to listen to the locals | 100 / 100 / 100% | 65 / 67 / 66% | 85 / 84 / 85% | 100 / 99 / 99% | 100 / 99 / 99% |

"Survived the trip" only counts those alive at the trip, who are fewer when everyone is believed. The last column
counts everyone, and is the one to compare.

Travellers with trust that survived the trip, by how often the region they left and the one they reached really
agree (three series together, looked at after the review):

| 0-20% | 20-40% | 40-60% | 60-80% | 80-100% |
|---|---|---|---|---|
| 0 of 22 | 6 of 134 | 38 of 158 | 111 of 132 | 24 of 24 |

Weight they give to a lesson, by period of 500 steps after the trip (range of the three series; the dead leave the
average as they die):

| | 1st | 2nd | 3rd | 4th |
|---|---|---|---|---|
| Survivors, to old neighbours | 0.76-0.78 | 0.62-0.70 | 0.59-0.66 | 0.50-0.59 |
| Survivors, to the locals | 0.30-0.35 | 0.56-0.59 | 0.71-0.73 | 0.80-0.81 |
| Those that die, to old neighbours | 0.48-0.51 | 0.28-0.32 | 0.38-0.41 | 0.52-0.58 |
| Those that die, to the locals | 0.03 | 0.03-0.04 | 0.05-0.07 | 0.08-0.12 |

### What this shows

- **All six predictions hold, including the failure.** For the sixth, the weight given to old neighbours 500 to 1,000
  steps after the trip is 0.44 to 0.46 on average, but that average mixes two very different groups, see above.
- **An amibe can find out by itself whom to listen to.** Where believing everyone is worse than being alone
  (53% alive against 66%), trust brings 98% alive, and beats believing in 119 worlds out of 120.
- Believing everyone harms by its volume. Heard as little as in a colony of 8, everyone does no harm, and helps
  little: 68 to 71% alive.
- **Groups form by themselves**, with no leader and nobody told: about 72% of what an amibe listens to comes from the
  7 others of its region. Foreigners are listened to as far as their region really agrees.
- Whom one trusts is what matters. The same rule, with its trust handed to the wrong senders, brings about 70% alive.
  The total amount heard is not exactly the same in both.
- Starting by believing everyone changes little: 1 to 3 points of survival less.
- Trust takes time: it is 8 points behind an amibe told who its neighbours are on the first 30 items, 4 on the
  next 70. When everyone is right, caution costs 6 points on the first 30, 2 on the next 70, and nothing in survival.
- **Trust does not save a traveller that reaches a very different region.** When the two regions agree 60% of the time
  or more, 87% survive the trip; below, 14%. Those that die lose part of their trust in their old neighbours, but
  hardly ever give any to the locals: they end up listening to almost nobody. Survivors turn to the locals 1,000 to
  1,500 steps after the trip.
- It still helps: 35 to 41% of all travellers reach step 6,000, against 24 to 28% when everyone is believed.

### What this does not show

- That trust would hold against amibes that lie on purpose. Here everyone reports what really happened to it.
- That one trust per sender is the best rule. A region right about half of the scents is ignored altogether, and what
  it is right about is lost.
- What it costs in a very large colony: each amibe keeps one number per sender.
- How it behaves between programs. The messages of the network do not say who sent them, so this is lab only.
- Why those that die never come to trust the locals. The likely reason, not isolated: they judge by what they lived,
  which is now wrong, and avoid the scents that would show them so.
- That these settings suit another world. They were chosen for this one, on practice seeds.

### Run it again

```sh
cargo run --release --example trust   # about a minute; first seed as an argument
```

## 11. Can a colony agree on the meaning of signals nobody defined? (24 December 2026)

**World.** For the first time, amibes share one world, the commons (`src/worlds/commons.rs`). 8 amibes live among 10 patches
of food or poison that smell of nothing: only touching finds them. A patch lasts 1,000 steps, then another grows
elsewhere. Food eaten grows back in its patch, so sharing it costs nothing.

**Signals.** An amibe that touches something leaves a signal there, for a little energy. There are 4 signals. Each is a
scent that spreads and fades, and means nothing at first. The engine learns what each one announces, as it does for
any scent. An amibe does not smell its own signals, and lessons are not shared.

**Rule.** On touching food, an amibe leaves the signal that, *to itself*, best announces food; on touching poison, the
one that best announces poison; any of them when several do equally. It thus speaks as it understands. That it leaves a
signal at all is innate, and so is this rule. Which signal means what is not.

**Protocol.** Patches grow at the same places and times in every condition. The colony is the independent unit. First
part: one generation, 5,000 steps. Second part: 20,000 steps, one amibe replaced by a newborn every 500 steps, each in
turn, and the dead at once, so no founder is left after step 4,000. Three series of 100 colonies (seeds 100000,
101000, 102000).

The world was changed several times on practice seeds (99000), until a code given in advance was worth something: at
first food was too scarce, or poison too deadly, or everything had a scent that made signals useless. The rule was not
changed. The example was then tried on 40 colonies (99100). These predictions were set after that, before the official
seeds:

1. Invented signals bring at least 25 points of survival over silence, and at least 15 over random signals, which cost
   as much.
2. They do better than a private code for each amibe, by at least 5 points, and less well than a code given to all, by
   at most 15.
3. In the last 1,000 steps, two amibes that touch food leave the same signal at least 70% of the time, against 25% by
   chance. They agree less on poison.
4. The code is arbitrary: each of the 4 signals is the main one for food in 15 to 35 colonies out of 100.
5. **Expected failure:** the code does not outlive its makers for long. At step 20,000 it is no closer to that of step
   5,000 than another colony's is, within 8 points, though two amibes living together still agree at least 45% of the
   time.
6. Being born in a colony that already speaks does not help: newborns do not eat better in their first 1,000 steps than
   founders did.

One generation:

| | Alive at 5,000 steps | Food among what is touched | Food touched per 1,000 steps | Same signal for food | Same signal for poison |
|---|---|---|---|---|---|
| Silent | 22 / 23 / 21% | 52 / 53 / 52% | 24 / 25 / 24 | | |
| Random signals | 29 / 35 / 31% | 70 / 70 / 71% | 41 / 40 / 41 | 25 / 25 / 25% | 26 / 25 / 25% |
| A private code for each amibe | 49 / 50 / 47% | 76 / 77 / 75% | 48 / 49 / 47 | 23 / 26 / 19% | 32 / 23 / 23% |
| **Signals invented** | **55 / 54 / 57%** | 81 / 81 / 81% | 55 / 55 / 55 | **73 / 72 / 69%** | 50 / 46 / 46% |
| Same code given to all | 59 / 62 / 58% | 85 / 85 / 83% | 60 / 62 / 58 | 100% | 100% |

"Same signal" is the chance that two different amibes of a colony leave the same signal, over the last 1,000 steps. It
only covers amibes that are still there to leave some.

Colonies by the signal they use most for food: 17, 29, 28 and 23 for signals 0 to 3 in the first series, 26, 15, 27
and 28 in the second, 25, 26, 23 and 23 in the third (the rest had nobody left to touch food).

Share of food at the first touch after more than 100 steps without any, then at the other touches (added after the
review):

| | On arrival | Afterwards |
|---|---|---|
| Silent | 52 / 52 / 51% | 52 / 53 / 52% |
| Random signals | 50 / 52 / 52% | 71 / 71 / 72% |
| A private code for each amibe | 58 / 58 / 57% | 77 / 78 / 76% |
| Signals invented | 59 / 61 / 61% | 82 / 82 / 82% |
| Same code given to all | 64 / 64 / 64% | 85 / 86 / 84% |

Generations, signals invented:

| | Steps 4,000-5,000 | 9,000-10,000 | 14,000-15,000 | 19,000-20,000 |
|---|---|---|---|---|
| Two amibes together leave the same signal for food | 57 / 56 / 53% | 56 / 61 / 56% | 55 / 58 / 57% | 55 / 55 / 55% |
| Same signal for food as the colony at step 5,000 | 74 / 73 / 71% | 48 / 50 / 43% | 35 / 36 / 37% | 27 / 31 / 29% |
| Same signal for food as *another* colony at step 5,000 | 24 / 26 / 28% | 28 / 24 / 31% | 28 / 22 / 26% | 27 / 22 / 24% |

### What this shows

- **A shared code appears from meaningless signals.** Two amibes that touch food end up leaving the same signal 69 to 73%
  of the time, against 25% by chance, with no leader. They agree less on poison, 46 to 50%.
- **It is arbitrary.** Each signal ends up meaning food in 15 to 29 colonies out of 100.
- **It helps to live.** 54 to 57% survive, against 21 to 23% in silence and 29 to 35% with random signals that cost as
  much. A code given in advance does a little better, by 1 to 8 points.
- **Most of the gain over silence does not need a shared code.** Random signals bring 7 to 12 points, a private code for
  each amibe 15 to 20 more, sharing the code another 4 to 9.
- **Signals serve above all to stay or leave, less to find.** On arrival, invented signals bring 8 to 10 points of good
  choices over silence; afterwards, about 30. Random signals bring nothing on arrival, but 18 to 20 points
  afterwards. The likely reason, not isolated: whatever the signal, an amibe learns on the spot what it goes with here.
- **The language does not last.** Two amibes living together go on agreeing 55% of the time, but the code itself drifts.
  For food, about half or less of what set it apart from other colonies is left after 5,000 steps, and little or
  nothing after 15,000. For poison, where they agreed less, nothing is left after 5,000.
- Newborns hardly eat better in a colony that already speaks than founders did: 69 to 70% food in both cases, among
  those due to live 1,000 steps. This says little about invented signals, as the same holds with the code given to
  all (71 to 73% for founders, 70 to 71% for newborns).
- **Predictions.** 1, 4 and 6 hold in the three series (6 by a hair: newborns are 1 point ahead in the first). Three miss once, by little: sharing the code adds 4.1 points
  over private codes in the second series, not 5; agreement on food is 69% in the third, not 70%; and in the second,
  the code of step 20,000 is 9 points closer to that of step 5,000 than another colony's, not 8.

### What this does not show

- That amibes would invent signalling itself. Leaving a signal on each touch, and speaking as one understands, are
  innate. With this second rule a common code is likely; what the colony settles is which one.
- That signalling would survive selection. A signal costs its sender and helps the others. Here food is never short, so
  helping costs little, and nobody cheats.
- Anything like grammar. There are two things to say, and one signal for each.
- Why the code drifts. See experiment 12.
- That signals help in any world. This one was adjusted until they could.

### Run it again

```sh
cargo run --release --example signals   # about a minute; first seed as an argument
```

## 12. What makes a colony lose the code it invented? (24 December 2026)

**Question.** In experiment 11, colonies invent a code, then it drifts away as amibes are replaced. The first
explanation was that newborns know nothing, speak at random and blur it. Three possible causes are compared:

- **Newborns speak too soon.** With *patience*, an amibe that has no signal of its own understanding for what it just
  touched stays silent until the age of 1,000 steps. Everyone follows this rule, founders included.
- **Memory is too short.** Each encounter corrects what a signal means by up to 30%, so even old amibes change their
  minds quickly. It is compared with 10%. This slows down everything an amibe learns, not only from newborns.
- **The colony is too small.** With 8 amibes, a few chance events can turn the whole code. It is compared with 16 on
  the same land.

**Protocol.** World and rule of experiment 11, with turnover: an amibe lives 4,000 steps at most, and the dead are
replaced at once. The code is first read at step 5,000, when no founder is left, then compared with itself up to step
20,000. "Kept" is the chance that a signal left for food at a later time is one the colony would have left at step
5,000; another colony gives what chance would. Four series of 30 colonies (seeds 120000, 121000, 122000, 123000), taken
together: 120 colonies per condition, the same worlds in each. The colony is the independent unit.

Practice seeds (99200) were used to explore patience from 300 to 3,000 steps, memory from 1% to 30% and 8 to 32
amibes. They already spoke against the first explanation. The example was then tried on 20 colonies (99300). These
predictions were set after that, before the official seeds, on the 120 colonies together:

1. **The first explanation is wrong:** listening first, alone, changes what is kept at step 20,000 by less than 8 points,
   though two amibes together agree at least 4 points more.
2. Slower memory keeps at least 10 points more at step 20,000, and amibes touch at least 2 more foods per 1,000 steps.
3. With slower memory, 16 amibes keep at least 5 points more than 8 at step 20,000.
4. With slower memory, listening first does help: at least 5 points more kept at step 20,000, for 8 and for 16.
5. With all three, at least 65% is kept at step 20,000, but the code still drifts: less than at step 5,000 by at least 5
   points.
6. Nothing of the code for poison is kept, in any condition: within 8 points of chance at step 20,000.

Chance of the same signal for food, mean of the four series:

| | Two amibes together, step 20,000 | Kept at 5,000 | 10,000 | 15,000 | 20,000 | Another colony, 20,000 |
|---|---|---|---|---|---|---|
| As in experiment 11 | 56% | 74% | 44% | 32% | 30% | 23% |
| Listens first | 66% | 78% | 43% | 27% | 28% | 34% |
| Slower memory | 65% | 84% | 68% | 55% | 47% | 27% |
| Slower memory, listens first | 78% | 87% | 68% | 58% | 49% | 26% |
| 16 amibes | 61% | 75% | 57% | 46% | 37% | 26% |
| 16, slower memory | 74% | 85% | 77% | 73% | 66% | 27% |
| **16, slower memory, listens first** | **80%** | 88% | 81% | 76% | **71%** | 29% |

The first column of "kept" is the colony compared with itself: it is below 100% because its amibes do not all agree.

Colony by colony, 120 pairs, mean difference in points with its 95% margin:

| | Together at 20,000 | Kept at 20,000 | Food touched per 1,000 steps |
|---|---|---|---|
| Listens first / not | +9.7 ±4.9 | -1.3 ±7.5 | -0.6 ±1.0 |
| Slower memory / not | +9.3 ±4.5 | **+17.0 ±8.4** | **+4.0 ±1.0** |
| 16 / 8 | +5.5 ±4.7 | +7.2 ±7.6 | +0.1 ±0.9 |
| With slower memory, 16 / 8 | +9.2 ±4.0 | **+19.5 ±7.8** | -1.6 ±0.9 |
| With slower memory, listens first / not | +13.1 ±4.5 | +2.0 ±9.9 | -1.2 ±0.9 |
| With slower memory and 16, listens first / not | +5.8 ±3.4 | +4.8 ±9.0 | -0.8 ±0.7 |

Predictions 2, 3, 5 and 6 hold. The fourth fails: listening first adds 2.0 and 4.8 points, not at least 5. The first
holds as a number (-1.3), but **not what it was meant to prove**: patience silences only 7% of touches, so it
hardly tests whether newborns blur the code. See the second test.

### Second test: silencing the young for good (planned after the review)

The review showed that patience hardly silences anybody: before 1,000 steps, newborns still leave a signal after 86 to
90% of what they touch. It therefore could not tell whether newborns blur the code. On its own seeds, the review
silenced them for good, and the code lasted longer. The test is done again here, with two precautions:

- Codes are read from adults only, over 1,000 steps old, in every condition. Otherwise, silencing the young would also
  remove them from what is measured. Figures cannot be compared with those of the first part.
- Silence itself may matter. In one more condition, amibes of any age keep silent after a third of what they touch,
  which is as much silence as the mute young make.

Five series of 30 colonies (seeds 140000 to 144000), taken together: 150 colonies per condition. Practice seeds: 99400
and 99500. Predictions, set before the official seeds, on what is kept at step 20,000:

1. With slower memory, muting the young keeps at least 8 points more than letting them speak, for 8 amibes.
2. So does it for 16 amibes, by at least 5 points.
3. It is not a matter of quantity: it keeps at least 8 points more than the same silence shared by all ages.
4. It has a price: with slower memory and 8 amibes, at least 2 foods fewer per 1,000 steps.

Mean of the five series, codes read from adults only:

| | Silent touches | Kept at 5,000 | 10,000 | 20,000 | Same main signal at 5,000 and 20,000 | Food touched per 1,000 steps |
|---|---|---|---|---|---|---|
| As in experiment 11 | 0% | 78% | 53% | 32% | 33% | 51 |
| Mute young | 35% | 77% | 54% | 33% | 36% | 48 |
| Slower memory | 0% | 92% | 73% | 54% | 57% | 55 |
| Slower memory, mute young | 34% | 90% | 83% | **67%** | 69% | 49 |
| Slower memory, all quieter | 33% | 92% | 72% | 43% | 43% | **59** |
| 16, slower memory | 0% | 90% | 84% | 76% | 81% | 53 |
| **16, slower memory, mute young** | 32% | 91% | 87% | **84%** | **88%** | 52 |

Another colony gives 21 to 27% at step 20,000. Colony by colony, 150 pairs:

| | Kept at 20,000 | Food touched per 1,000 steps |
|---|---|---|
| Mute young / not | +1.7 ±7.9 | -2.8 ±0.9 |
| Slower memory / not | +22.3 ±9.3 | +3.8 ±0.9 |
| With slower memory, mute young / not | **+13.3 ±9.0** | -5.2 ±0.9 |
| With slower memory, all quieter / not | -11.1 ±10.4 | +4.4 ±1.1 |
| With slower memory, mute young / all quieter | **+24.3 ±9.8** | -9.6 ±1.0 |
| With slower memory, 16 / 8 | +21.8 ±8.9 | -1.9 ±0.8 |
| With slower memory and 16, mute young / not | **+8.4 ±6.2** | -0.8 ±0.7 |

The four predictions hold.

### What this shows

- **Newborns do blur the code**, once memory is slow enough to keep one. Silencing them for good makes it last longer,
  with 8 amibes and with 16. With a fast memory, no effect is seen: the code is lost anyway.
- **It is a matter of who speaks, not of how much is said.** The same silence shared by all ages does not keep the code.
- **A slower memory and a larger colony each keep it longer**, in both tests.
- **With all three, a code lasts:** nearly four lifetimes after it was read (an amibe lives 4,000 steps at most), 84% of
  it is kept, and 88% of the colonies still use the same main signal for food.
- **Silencing the young has a price:** 5 foods fewer per 1,000 steps with 8 amibes, 1 with 16.
- Nothing, or little, of the code for poison lasts, in any condition: at most 33% kept, against 23 to 27% by chance.

### What this does not show

- **That a lasting code helps those who are born into it.** 80 to 85% of the newborns live 1,000 steps in every
  condition, whether the code lasts or not.
- Why a larger colony keeps its code. 16 amibes on the same land also leave more signals and meet more often.
- **How much better silencing the young is than silence at all ages.** An independent review, on 300 other colonies of 8
  amibes, confirms what the young do (+12.2 ±7.3) but finds a smaller gap with silence at all ages: +9.1 ±6.6, not
  +24.3. There, silence at all ages does not harm the code either (+3.1 ±7.2). It also finds that muting ages 1,000 to
  2,000 instead does not keep the code.
- Why silencing the young costs food. In that review, on 100 colonies, silencing older amibes as much costs about the
  same.
- Why amibes that are all quieter eat better. This was not expected and not investigated.
- That 1,000 steps of silence or 10% of memory are the best values, or suit another world. Where meanings change, a slow
  memory should be a handicap.
- That amibes would come to be silent when young by themselves. The rule is given to them.

### Run it again

```sh
cargo run --release --example culture                  # first test, about a minute, 30 colonies
cargo run --release --example culture -- 140000 30 2   # second test, about a minute
```

## 13. Does forming a body bring more than living in a group?

**World.** 16 amibes in 4 groups of 4, born side by side, on a common land of side 160. They take up room and cannot
cross each other. 1,000 steps of plenty alternate with 1,000 steps of famine, when nothing grows. Two lands:

- **Prey**: 10 places for small food and 8 for prey, worth 12 meals. Three amibes must touch a prey during the same step
  to catch it, and share it out. What is not eaten vanishes after 200 steps.
- **Small food only**: 80 places for small food and no prey. A body should be a handicap here.

**Body.** Members that touch stick for good, up to 4. Each keeps its own engine and pulls its own way: a bond only holds
two amibes side by side, and nobody steers the body. An amibe goes on the way it was really moved, as in every
condition. The dead drop off.

**Conditions**, for 6,000 steps:

- Each on its own.
- **Herds**, without bonds. One gathers: its members see where the others are, up to a distance of 30. One also follows:
  its members see which way the others go. The last is short-sighted: it follows too, but sees up to 10.
- Body.
- Sharing energy, for amibes on their own, for the herd that follows and for the body. Without bonds, a group shares at
  any distance, which is an ideal.
- Body in step: all its members pull the way of their sum, another ideal.
- Herd and body born knowing that both scents announce food, to set learning aside.

Bonds, herds and sharing are given: nothing here evolves, and nobody can take without giving. Bonded amibes are side by
side by construction, so the herds are the fair comparison, not loners.

**Settled on practice seeds** (149000 to 149279). In a first world where prey stayed 1,000 steps, even the ideal body did
no better than loners, who had time to gather. A first herd, always pulled to its middle, moved half as fast as a body
and lost to it. The herds here are among the best of 24 settings tried.

**Predictions**, set before the official seeds (150000 to 150199, 200 worlds per condition), in points of survival.
With prey:

1. The body does at least 35 points better than each on its own.
2. It does at least 3 points better than the herd that gathers.
3. It does no better, nor worse, than the herd that follows: less than 5 points apart.
4. Sharing adds at least 3 points to the body and to the herd that follows, and both stay less than 4 points apart.
5. Pulling in step adds less than 4 points to a body that shares.

With small food only:

6. The body does at least 20 points worse than each on its own, and 5 points worse than the herd that follows.
7. Sharing gives the body at least 20 points, but it stays at least 4 points below amibes that share on their own.

### Results

200 worlds per condition. Food counts small food and meals from prey, per amibe over its life.

| | Prey: alive | Food | Small food only: alive | Food |
|---|---|---|---|---|
| Each on its own | 29% | 36 | **95%** | 76 |
| Herd that gathers | 80% | 86 | 74% | 65 |
| Herd that follows | **86%** | 90 | 72% | 61 |
| Herd that follows, short-sighted | 79% | 83 | 83% | 71 |
| Body | **85%** | 90 | 58% | 59 |
| Body in step | 86% | 89 | 68% | 59 |
| On its own, sharing | 48% | 44 | **100%** | 76 |
| Herd that follows, sharing | **92%** | 90 | 95% | 62 |
| Body, sharing | **90%** | 90 | 91% | 58 |
| Body, sharing, in step | 89% | 89 | 93% | 59 |
| Herd that follows, born knowing | 99% | 100 | 80% | 66 |
| Body, born knowing | 99% | 100 | 59% | 62 |

World by world, difference in points of survival, with its 95% margin:

| | Prey | Small food only |
|---|---|---|
| Body / each on its own | **+56.3 ±3.6** | **-37.7 ±1.0** |
| Body / herd that gathers | +5.0 ±2.2 | -15.9 ±1.2 |
| Body / herd that follows | -1.5 ±1.7 | -14.0 ±1.2 |
| Body / short-sighted herd | +6.5 ±2.2 | -25.2 ±1.2 |
| Sharing / not, for the herd that follows | +5.7 ±1.3 | +23.2 ±1.6 |
| Sharing / not, for the body | +5.2 ±1.4 | **+32.8 ±2.0** |
| Body / herd that follows, both sharing | -2.0 ±2.4 | -4.4 ±2.4 |
| Body / on its own, both sharing | +42.6 ±5.9 | -9.4 ±1.9 |
| In step / not, for a body | +0.6 ±1.9 | **+10.5 ±1.3** |
| In step / not, for a body that shares | -1.6 ±2.6 | +2.1 ±2.4 |

The seven predictions hold. They were made after practice seeds in the same worlds, so this confirms them rather than
puts them at risk. The body in step without sharing was added after an independent review, with no prediction. The first
version of this text said that a body needs no pilot, after a test with sharing only.

### What this shows

- **Here, a body brings nothing more than a good herd.** What pays is to be together where prey must be caught together.
- **But it needs less.** To do as well, the herd must see where the others are and which way they go. Bonded amibes see
  nothing of each other. A herd that sees less, or sees only places, does a little worse than the body. The review tuned
  these two herds again on 200 other worlds: they stay about 3 points below.
- **A body costs a lot when food is small and scattered.** It finds less than loners do. It finds almost as much as the
  herd that follows, yet fewer of its members live.
- **Sharing makes a group survive on no more food.** It helps the body more than the herd on small food, and both alike
  with prey. Herds share here at any distance, which is generous: only amibes that touch could plausibly share.
- **Pulling the same way helps a body that does not share, on small food.** With prey, the gain is small at best (+3 in
  the review, +0.6 here), and none is seen in a body that shares.

### What this does not show

- Why a body on small food survives less than a herd that eats almost as much. How evenly food falls among members may
  matter, as sharing helps, but this was not isolated.
- That bodies would appear by themselves, or resist cheaters: bonds and sharing are given to all.
- That a body is only worth a herd everywhere. Nothing here pushes amibes apart, attacks them, or asks some of them to do
  what others cannot. Those are other reasons to form a body.
- That the herds are the best possible: other settings might do better. It would not favour the body.
- What happens in groups of another size than 4.
- That a body finds its way without any help from the rules: that an amibe goes on the way it was really moved is given.

### Run it again

```sh
cargo run --release --example bodies   # about a minute; first seed and number of worlds as arguments
```

## 14. Can cells that start alike divide labour within a body?

**Trades.** Each amibe devotes itself to sensing, moving and digesting, in shares that add up to 1. A share gives a
capacity of `(3 × share)^gain`: 1 for a generalist, 0 for one that does nothing of it, and with a gain of 1.5, 5.2 for
one that does nothing else.

- Sensing: the area in which it smells.
- Moving: how fast it pulls. A body moves at the mean of what its members pull, and carries those that do not.
- Digesting: the energy drawn from a meal.

**What crosses a body.** Energy, as in experiment 13; meals, digested by all, each its part; and through nerves, the
pushes of all the compounds and the news of a meal. At this news, each links the meal to what itself has just smelled:
so a nose that never eats can learn what food smells like. Bodies of generalists have the same exchanges.

**The rule.** All start as generalists, but for a random 5%. At each step, an amibe devotes itself a little less to what
the others do (the brake, which spreads through the whole body like a chemical), and a little more to digesting when it
has less energy than at birth, less when it has more (hunger). Nobody is told its trade, but the rule is ours.

**Conditions**, on small food only, 200 worlds of 16 amibes in 4 groups, 6,000 steps:

- Each on its own; body of generalists.
- Trades given: one senses, one moves, two digest. It is, with a near variant, the best of 15 divisions tried. Also
  without nerves, without sharing, and in a herd, which exchanges the same at any distance but cannot carry anybody.
- The rule; with a brake felt by touch only; without hunger; without brake; with habit alone (each does more of what
  it does most, blind to the others); with a constant leaning to digestion instead of hunger; in a herd.

**Lands.** Lean, with 25 places for food; rich, with 80. A middle one, with 50, serves to vary the gain.

**Settled on practice seeds** (169000 to 169139). A first rule, with a brake felt by touch only and a taste for habit,
gave all three trades to 40 to 65% of the bodies: two amibes that do not touch cannot know that they do the same.

**Predictions**, set before the official seeds (170000 to 170199). Predictions 5 to 8 bear on conditions never run
before. In points of survival, on the lean land unless stated otherwise:

1. At most 5% of the generalists in bodies live. Trades given do at least 50 points better than each on its own.
2. The rule gives all three trades to at least 95% of the bodies. It does at least 40 points better than generalists,
   but at least 5 points worse than trades given.
3. With a brake felt by touch only, less than 35% of the bodies have the three trades, and it does at least 10 points
   worse than the rule.
4. Without hunger, the rule does at least 20 points worse.
5. Trades given are worth at least 40 points less without nerves, without sharing, or in a herd.
6. A constant leaning to digestion does as well as hunger, within 10 points.
7. On the rich land, the rule devotes at least 5 points less to digesting than on the lean one.
8. On the middle land, trades given do at least 40 points better than generalists even with a gain of 1, when devoting
   oneself brings nothing by itself.

### Results

An independent review added three conditions, with no prediction: loners and bodies whose cells all have the best single
mix it found (sensing, moving, digesting: 15, 25, 60% and 10, 35, 55%), and the rule started from the trades given. The
first version compared bodies only with generalists at 33, 33, 33%, which are far from the best.

Lean land, gain 1.5, 200 worlds per condition. "Three trades" is the part of bodies in which, at the end, each trade
takes more than half of somebody. Shares are means over the steps lived, so
those who live longer count more: without sharing, noses and movers keep their trades but die first.

| | Alive | Steps lived | Three trades | Sensing, moving, digesting |
|---|---|---|---|---|
| Each on its own, generalist | 9% | 3,111 | 0% | 33, 33, 33% |
| Each on its own, best mix | 47% | 4,592 | 0% | 15, 25, 60% |
| Body of generalists | 0% | 2,508 | 0% | 33, 33, 33% |
| Body, best single mix | 0% | 3,218 | 0% | 10, 35, 55% |
| **Trades given** | **89%** | 5,919 | 100% | 25, 25, 50% |
| Trades given, no nerves | 0% | 3,507 | 100% | 25, 25, 50% |
| Trades given, no sharing | 0% | 2,786 | 100% | 15, 15, 70% |
| Trades given, herd | 12% | 4,355 | 100% | 25, 25, 50% |
| **The rule** | **64%** | 5,500 | 100% | 27, 27, 46% |
| The rule, from trades given | 78% | 5,837 | 100% | 27, 27, 46% |
| Brake by touch only | 32% | 3,854 | 4% | 20, 35, 45% |
| No hunger | 20% | 4,011 | 100% | 32, 34, 34% |
| No brake | 0% | 2,007 | 0% | 7, 7, 87% |
| Habit alone | 28% | 3,529 | 43% | 30, 34, 36% |
| Leaning instead of hunger | 77% | 5,763 | 100% | 25, 25, 49% |
| The rule, herd | 6% | 3,910 | 100% | 26, 27, 47% |

Differences in points of survival, with 95% margins:

| Lean land | Trades given | The rule |
|---|---|---|
| Against loners with the best mix | **+41.8 ±2.0** | **+17.3 ±2.3** |
| Against bodies of generalists, or with the best single mix | +88.9 ±1.9 | +64.4 ±2.1 |

Against the rule, a brake by touch does -32.9 ±3.2, no hunger -44.6 ±3.0, a leaning +12.9 ±2.9.

On the middle land, survival by gain:

| | 1 | 1.25 | 1.5 | 2 |
|---|---|---|---|---|
| Each on its own, best mix | **96%** | 97% | 98% | 98% |
| Body, best single mix | 63% | 83% | 95% | 98% |
| Trades given | 62% | 99% | 100% | 100% |
| The rule | 32% | 97% | 100% | 100% |

Generalists live there at 54% on their own and 3% in bodies. On the rich land, nearly all live in most conditions.

Seven predictions hold. **The sixth fails:** on the lean land, a constant leaning to digestion does 12.9 points better
than hunger, not within 10. The eighth holds as a number, but does not show that dividing labour pays with a gain of 1:
a body whose cells all have the same good mix does as well (-0.9 ±3.2).

### What this shows

- **Amibes that start alike divide labour by a local rule**, with nobody to give them their trade. On the lean land they
  come close to the division found by hand: one senses, one moves, two digest.
- **Where food is scarcest and devoting oneself pays, divided bodies live better than the best loners tried**, and
  undivided bodies do not live at all. In experiment 13, food small and scattered was where bodies did worst.
- **Elsewhere, division brings little or costs.** On the middle land, loners with a good mix do as well or nearly, and
  much better when devoting oneself does not pay (gain of 1).
- **The brake must reach the whole body.** Felt by touch only, it lets most bodies miss a trade.
- **The division follows the land.** Over a life, the rule devotes 46% to digesting on the lean land and 20% on the rich
  one. It also follows the seasons: on the rich land, the review read 14% at the end of plenty and 25% at the end of
  famine. But this brings no measured gain in survival: a constant leaning is never worse, on these two
  lands or, in the review, on the middle one.
- **On the lean land, trades need nerves to survive.** On the rich one, bodies live without them. That trades need
  shared energy is so by construction: noses and movers digest nothing.

### What this does not show

- That amibes invented this rule: it is ours, and so are the three trades, the exchanges and what each of them brings.
  Nothing here evolves.
- That trades are better than a herd in general. A herd fails here because it cannot carry those that do not move, which
  is so by construction.
- That the mixes and the rule are the best possible. The rule does worse than trades given at birth; about half of the
  gap goes when it starts from them, so the time it takes to divide labour is only a part.
- That a body repairs itself when a cell dies: it was not tested.
- Anything about prey, other sizes of bodies or more trades.

### Run it again

```sh
cargo run --release --example trades   # about 75 s; first seed and number of worlds as arguments
```

## 15. Do cells evolve into bodies, and do bodies resist cheats?

So far, we decided that amibes stick and share. Here each cell inherits it, and nobody is rewarded for its body.

**Genes.** Two, from 0 to 1, both 0 in the ancestors, which are loners:

- Stick: two amibes of a group that touch stick with the product of their genes as probability, at each step. For good.
- Give: the part of its meals that a cell lets its body digest, and of its surplus of energy that it lets go. Taking is
  free: a cell that gives nothing still receives. We call it a cheat.

**Selection.** 64 cells per generation, in groups of 4, 16 to a world. Each lives two lives with the same mates. The
quarter that lives longest (then, with equal lives, ends with the most energy) has four children each, which mutate
(normal, 0.08). A cell is chosen for its own life only.

**What changes: the mates.** *Kin*: the four children of a parent live together. *Mixed*: the same children, shuffled.
*Chance*: parents drawn at random, which measures drift. Its genes do not depend on the land.

**Lands**, 6,000 steps, a trade gain of 1.5:

- Long famines (1,800 steps instead of 1,000), 8 prey and 10 places for small food; cells remain generalists.
- Few prey: 4, and nothing else; cells remain generalists.
- Few prey, with trades: the same, and cells follow the rule of experiment 14.

**Tests.** Before evolution, one cheat among three givers, and the reverse, in each place in turn, over 300 worlds. After
it, the last generation in 12 unseen worlds per 16 cells, against its ancestors, bodies made by hand and the best of 28
mixes for loners. Last, 15 generations without mutation of cells that all stick, from 90% or 10% of givers.

**Settled on practice seeds** (179000 to 179500): the lands, for the first gate was a bad one. There, a cheat lived
better than its three givers, but four givers did not live either: giving was simply useless.

**Predictions**, set before the official seeds (180000 to 180011: 12 lineages of 80 generations), after a rehearsal with
6 lineages:

1. With long famines, a cheat among givers lives better than four givers, which live better than four cheats, by at
   least 5 points each time; less than 2% of the givers among cheats live.
2. With trades, a cheat among givers does not do better than four givers, nor than its mates by more than 5 points.
3. Bodies evolve: under selection, cells spend at least 95% of their life stuck on every land.
4. With long famines, giving ends below 0.10 in mixed bodies, and at least 0.15 higher among kin.
5. But kin only protect giving: with long famines, it does not end above chance (the 95% margin includes 0, or is below).
6. With few prey, giving in mixed bodies ends at least 0.3 higher with trades than without.
7. Evolved bodies live at least 20 points better than their ancestors, and better than the best loners, on every land.
   Those of kin live less than 5 points better than mixed ones.
8. Without mutation, from 90% of givers: at least 95% with trades for kin and mixed; at most 5% with long famines when
   mixed, and more among kin. From 10%, givers disappear with long famines, even among kin.

### Results

The eight predictions hold; the rehearsal had shown most of them. An independent review then found three explanations
that went too far. It led to these additions, with no prediction, on the same seeds:

- A fourth land, *trades, keep well*: what a cell keeps of a meal, it digests at least as well as a generalist. Under
  the rule, a cell that mostly moves or senses digests badly, and wastes what it does not give.
- *Length only*: with long famines, most cells live to the end, so the energy they have left picks the parents. Here,
  equal lives are drawn at random instead.
- Chance over 1,000 lineages, and for longer.
- A new start for the test without mutation. The first one put each rare giver alone among cheats, even for kin: givers
  died before any body of kin existed. Kin now start in whole bodies. Prediction 8 bore on the first version,
  which gave, for kin and mixed: from 90%, 76% and 0% with long famines, 100% and 100% with trades; from 10%, 0% and 0%
  with long famines.

Part alive at the end, 300 worlds, all margins at most 3 points:

| One cell and its three mates | Long famines | Few prey | Few prey, trades | Trades, keep well |
|---|---|---|---|---|
| Loners | 52% | 10% | 0% | 1% |
| Four givers | 87% | 49% | 53% | 53% |
| Four cheats | 79% | 47% | 21% | 46% |
| **Cheat among givers** | **96%** | **66%** | **48%** | **50%** |
| Its three mates | 58% | 28% | 47% | 50% |
| Giver among cheats | 0% | 0% | 26% | 34% |
| Its three mates | 94% | 61% | 25% | 48% |

Genes at the end, 12 lineages, means of the last 10 of 80 generations, with 95% margins between lineages. Chance leaves
giving at 0.43 ±0.01 after 80 generations and at 0.50 from 160 on:

| | Stick | Give, kin | Give, mixed | Kin - mixed |
|---|---|---|---|---|
| Long famines | 0.81, 0.83 | 0.23 ±0.15 | **0.05 ±0.01** | +0.17 ±0.14 |
| Long famines, length only | 0.79, 0.75 | 0.56 ±0.18 | 0.19 ±0.08 | |
| Few prey | 0.84, 0.80 | 0.41 ±0.18 | **0.12 ±0.03** | +0.29 ±0.19 |
| Few prey, trades | 0.79, 0.78 | 0.75 ±0.09 | **0.65 ±0.08** | +0.10 ±0.15 |
| Trades, keep well | 0.83, 0.80 | 0.39 ±0.10 | 0.41 ±0.12 | -0.02 ±0.12 |

Evolved cells spend 98 to 99% of their life stuck; those left to chance, 80%.

Alive in unseen worlds:

| | Long famines | Few prey | Few prey, trades | Trades, keep well |
|---|---|---|---|---|
| Ancestors | 51% | 12% | 0% | 1% |
| Best loners of 28 mixes | 57% | 16% | 16% | 21% |
| Evolved by chance | 78% | 43% | 38% | 42% |
| Evolved, kin | 84% | 49% | 54% | 55% |
| Evolved, mixed | 83% | 48% | 55% | 55% |
| Made by hand, all givers | 86% | 53% | 54% | 54% |
| Made by hand, no giver | 80% | 49% | 18% | 44% |

Part of givers after 15 generations without mutation:

| Start | 7 in 8 | 4 in 8 | 1 in 8 |
|---|---|---|---|
| Long famines, kin | 81 ±22% | 50 ±30% | 11 ±15% |
| Long famines, mixed | 0% | 0% | 0% |
| Few prey, kin | 92 ±18% | 83 ±22% | 21 ±25% |
| Few prey, mixed | 0% | 0% | 0% |
| Few prey, trades, kin | 100% | 100% | 92 ±18% |
| Few prey, trades, mixed | 99 ±2% | 72 ±23% | 25 ±29% |
| Trades, keep well, kin | 94 ±14% | 62 ±31% | 50 ±33% |
| Trades, keep well, mixed | 92 ±18% | 0% | 0% |

### What this shows

- **Bodies evolve from loners** on every land, though nobody is rewarded for its body. This one is easy: a bond is for
  good, so even chance keeps cells stuck 80% of their life.
- **Without trades, cheating pays, and giving disappears from mixed bodies.** Among kin it lasts. Whether kin also favour
  it is not settled: no clear difference from chance with few prey; with long famines, less than chance, but no longer so
  when equal lives are drawn at random.
- **With trades, giving evolves even among cells of different parents**: 0.65, against 0.12 on the same land without
  trades and 0.43 by chance.
- **Much of it is plain self-interest.** A cell that has a trade other than digesting wastes the meals it keeps, so giving
  serves it too. When what is kept is digested well, giving in mixed bodies falls from 0.65 to 0.41 on these seeds, and
  to 0.31 ±0.05 over 48 lineages in the review: below chance. Without mutation, starting from half givers, none are left, against
  72%. So a body does not resist a cheat here: with that waste, cheating does not pay in the first place.
- **Trades still weaken the temptation without that waste.** A cheat among givers does no better than four givers (50%
  against 53%), when without trades it does far better (66% against 49%).

### What this does not show

- That kin make better bodies: they live no better than mixed ones, by 1 point at most on every land.
- That trades evolve. The rule of experiment 14 is given to all cells, and cannot be refused. It is also deadly for
  loners, which makes sticking worth more there.
- That 12 lineages are enough for a fine measure: without waste, ours give 0.41 ±0.12, and the 36 others of the review
  0.27 ±0.04.
- That giving starts easily: when mixed, givers from 1 in 8 disappear without trades, and seldom win with them.
- That bodies punish cheats or shut them out: they cannot, and a bond cannot be undone. Nor do bodies reproduce as
  bodies: each cell has its children on its own.
- Anything about other sizes of bodies, other genes or stronger mutations. Mutation alone keeps giving a little above 0.

```sh
cargo run --release --example heredity   # about 15 min; first seed, lineages and generations as arguments
```

## 16. When a whole body reproduces through a single cell, do its cells give more?

In experiment 15, each cell had its own children, and giving disappeared where cheating paid. Animals do otherwise: the
whole body lives or fails, and a new one starts from one cell.

**An egg with reserves.** A cell alone hardly ever finds enough to divide on these lands: out of 400, less than 5% ever
pass 800 of energy from 600 at birth, and none or 1% live to the end. So a parent gives its egg the reserves of the four
cells it becomes, and the egg divides twice before the body has to eat. Bodies start as in experiment 15.

**Genes.** Only giving evolves, from 0. Cells are stuck from birth. Each division mutates (normal, 0.057), which makes
0.08 from egg to cell, as before: cheats appear within a body, even from one egg.

**Selection.** 32 bodies per generation, one life each, 4 to a world. A quarter have four offspring each, scattered over
the worlds. One candidate cell is drawn in each body, so the number of parents and the severity are the same whoever is
judged. The best cell alone adds a contest within the body.

| Condition | Whose life decides | The new body comes from |
|---|---|---|
| Cell judged, egg | the candidate's | the candidate |
| Body judged, egg | the four cells' | the candidate, drawn at random |
| Body judged, best cell | the four cells' | the cell that lived best in the body |
| Body judged, cutting | the four cells' | the four cells, each giving one |
| Body judged, mixture | the four cells' | four cells of any of the chosen bodies |

A life is worth its length, then the energy left. With long famines, where most live to the end, *length only* draws
equal lengths at random instead. Chance judges nobody, over 500 lineages.

**Lands**: those of experiment 15 where giving did not evolve among unrelated cells: long famines, few prey, and trades
where what a cell keeps is digested well.

**Predictions**, set before the official seeds (200000 to 200015: 16 lineages of 80 generations), after a rehearsal with
6 lineages:

1. With long famines, body judged with an egg gives at least 0.6, at least 0.2 more than cell judged, and more than chance.
2. With few prey, it gives at least 0.2 more than cell judged.
3. When the best cell is the egg, giving stays below 0.12 on every land.
4. With long famines, an egg gives at least 0.1 more than cuttings. On the other lands, the 95% margin includes 0.
5. Giving differs at least 3 times less within a body from an egg than within a cutting.
6. Cuttings and mixtures differ by less than 0.15 on every land.
7. Part alive: body judged with an egg is less than 4 points above cell judged on every land.
8. With length only, body judged is still above cell judged, but by less than when energy counts.
9. With trades and good keeping, giving stays below chance in all five conditions.

### Results

Giving at the end, 16 lineages, means of the last 10 of 80 generations, with 95% margins between lineages. Chance leaves
it at 0.45 ±0.02 after 80 generations and near 0.50 from 160 on, whatever a new body comes from:

| | Long famines | Few prey | Trades, keep well |
|---|---|---|---|
| Cell judged, egg | 0.44 ±0.14 | 0.37 ±0.13 | 0.27 ±0.04 |
| **Body judged, egg** | **0.63 ±0.10** | **0.59 ±0.10** | 0.28 ±0.03 |
| **Body judged, best cell** | **0.09 ±0.02** | **0.06 ±0.01** | **0.05 ±0.00** |
| Body judged, cutting | 0.54 ±0.06 | 0.49 ±0.06 | 0.35 ±0.04 |
| Body judged, mixture | 0.56 ±0.06 | 0.57 ±0.08 | 0.31 ±0.04 |
| Cell judged, egg, length only | 0.44 ±0.10 | | |
| Body judged, egg, length only | 0.53 ±0.09 | | |

| Giving, difference by lineage | Long famines | Few prey | Trades, keep well |
|---|---|---|---|
| Body - cell judged, egg | +0.18 ±0.16 | +0.22 ±0.15 | +0.01 ±0.05 |
| The same, length only | +0.09 ±0.09 | | |
| Drawn egg - best cell | +0.54 ±0.10 | +0.54 ±0.10 | +0.23 ±0.04 |
| Egg - cutting | +0.09 ±0.11 | +0.11 ±0.11 | -0.07 ±0.07 |
| Cutting - mixture | -0.03 ±0.09 | -0.08 ±0.09 | +0.05 ±0.06 |

Within a body, giving differs by 0.06 from cell to cell with an egg, by 0.21 to 0.24 with a cutting.

Part alive, over the last 10 generations, margins of 1 point:

| | Long famines | Few prey | Trades, keep well |
|---|---|---|---|
| Cell judged, egg | 86% | 50% | 55% |
| Body judged, egg | 87% | 49% | 55% |
| Body judged, best cell | 85% | 49% | 52% |
| Body judged, cutting | 88% | 49% | 54% |
| Body judged, mixture | 86% | 49% | 54% |

Seven predictions out of nine hold. The first fails in part: with long famines, judging the body adds 0.18 of giving, not
0.2. The fourth fails: an egg is not shown to do better than cuttings. The rehearsal, with 6 lineages, had made both
effects look larger. The second passes by a hair.

An independent review ran these again on other seeds (from 210000), and added conditions of its own:

| Giving | Lineages | Long famines | Few prey |
|---|---|---|---|
| Cell judged, egg | 32 | 0.42 ±0.09 | 0.36 ±0.08 |
| Body judged, egg | 32 | 0.61 ±0.07 | 0.51 ±0.07 |
| Judged on one cell, the egg being another draw | 32 | 0.49 ±0.08 | 0.39 ±0.07 |
| Nobody judged, best cell | 16 | 0.06 ±0.01 | 0.06 ±0.00 |
| Body judged, best of two cells | 16 | 0.30 ±0.06 | |

### What this shows

- **A contest between the cells of a body removes giving, even when whole bodies are judged.** If the cell that lived best
  founds the next body, giving disappears on every land: within a body, the one that keeps lives best. This contest is a
  second selection, one cell out of four, on top of one body out of four. On the two lands without trades, it is enough by itself, and a milder one, the
  best of two, removes less. An egg drawn at random is one way to have no contest.
- **Judging the whole body rather than one cell makes cells give more** on the two lands without trades. With trades and
  good keeping it changes nothing, and giving stays below chance. Without trades it ends above what chance leaves at the
  same time, but with few prey the review finds it level with the 0.50 of the long run.

### What this does not show

- That passing through a single cell matters. Cells of a body are then much more alike, but giving does not end clearly
  higher than when the four cells are copied.
- That it is because the interest of the body replaces that of the egg. The four cells together also tell better than one
  whether a body is good: judged on a single cell drawn independently of the egg, bodies gain little over cell judged
  (+0.07 ±0.12, +0.03 ±0.10).
- That giving makes much better bodies: the conditions where cells give live at most 3 points better than those where
  they do not. In experiment 15, four full givers did 8 points better than four cheats with long famines.
- How such a rule could appear. We decide that the body is judged, that the egg is drawn at random, and that cells do not
  fight for it. Real animals had to evolve this.
- That a body can grow by eating from a single cell: here the egg has all its reserves, and its divisions are not lived.
- Anything about the land with trades where kept meals are wasted: giving already evolved there by itself.

```sh
cargo run --release --example offspring   # about 15 min; first seed, lineages and generations as arguments
```

## 17. Can an amibe learn its own gestures?

*Run on 25 December 2026.*

### Question

Until now an amibe learned what a scent means, but a rule written by hand turned that meaning into movement. Here the
rule is gone. Can an amibe find out what its own pushes do, and find out again when they change?

### Setup

An amibe lives alone among 8 foods and 8 poisons, each with its scent. What it takes comes back elsewhere.

| Given | Learned |
|---|---|
| Each of the 12 compounds can push the amibe from its place | Which compounds push, and when |
| Links from every compound to every compound, weak and drawn at random, for each scent | What each link does |
| A reward: +1 after food, -1 after poison | That a scent is worth approaching or fleeing |
| How links change: see below | |

- **Release.** A compound releases one packet or none, by chance. What it receives through its links only changes the
  odds, one in two when it receives nothing. The amibe moves by the sum of the packets, with some inertia.
- **Brake.** Each scent also spreads through the whole amibe, and holds back what all the compounds smell alike. This is
  not a rule between neighbours: it stands for a substance that mixes at once.
- **Reward.** A link remembers for some ten steps how unexpected the release, or the silence, it took part in was. A reward spreads
  through the amibe, and each link changes by what it remembers. No error is computed or sent back.
- **Forgetting.** A starving amibe loses 0.1% of its links at each step, one that has just eaten loses nothing.

This is a small network of units that release at random, whose links follow a reward: a known method, reinforcement
learning, and the closest this project has come to a neural network. It uses no backpropagation. The chance in a release is
ordinary chance: nothing here is quantum computing.

Lives last 60,000 steps, ten times those of the bodies. At half-life the pushes are **reversed**, **scrambled** (their
ways are dealt out again at random), **crippled** (six drawn at random move nothing), or the two scents are **swapped**. Energy is refilled
at each step, so nobody dies, except where hunger kills.

The learner is compared with the engine's own rule, which learns scents but not pushes, with its steering and wandering
tuned on the same practice seeds; with a learner that never forgets; with newborns that never learn; and with amibes
rewarded or punished at random.

### Predictions

Written before the official seeds. Practice used seeds from 230000, where every change but "crippled" was seen.
Meals are per 1,000 steps, over the last 5,000 steps before the change and the last 5,000 of life.

1. Before the change the learner eats at least 30, newborns under 4, amibes rewarded at random under 10.
2. The written rule, tuned, eats at least 1.4 times more than the learner.
3. Reversed: the learner comes back to at least 80% of its meals, the written rule stays under 10.
4. Scrambled: the same.
5. Swapped: the learner comes back to at least 80%. The written rule, which can learn scents again, stays under 10.
6. Reversed: the learner that never forgets stays under 5.
7. Crippled, never tried: the learner comes back to at least 50%.
8. When hunger kills, at least 70% of the learners live to the end, and no newborn.

    cargo run --release --example gestures

### Results

48 amibes per row, from seed 240000. Meals per 1,000 steps, with 95% margins.

| At half-life | Mind | Before | End of life | In the 5,000 steps after the change |
|---|---|---|---|---|
| Nothing | Written rule | 69.1 ±0.6 | 69.1 ±0.7 | |
| | Learned | 41.6 ±1.7 | 42.3 ±1.7 | |
| | Newborn for life | 2.2 ±0.2 | 2.3 ±0.2 | |
| | Rewarded at random | 3.8 ±1.2 | 2.8 ±0.7 | |
| Reversed | Written rule | 69.1 | 2.2 ±0.3 | 1 |
| | Learned | 41.6 | 41.3 ±1.7 | 0 |
| | Learned, never forgets | 44.4 ±1.9 | 0.0 ±0.0 | 0 |
| Scrambled | Written rule | 69.1 | 7.4 ±4.2 | 9 |
| | Learned | 41.6 | 44.2 ±1.6 | 9 |
| | Learned, never forgets | 44.4 | 12.9 ±5.5 | 6 |
| Crippled | Written rule | 69.1 | 1.5 ±2.4 | 6 |
| | Learned | 41.6 | 29.6 ±2.7 | 20 |
| | Learned, never forgets | 44.4 | 30.1 ±3.4 | 21 |
| Swapped | Written rule | 69.1 | 0.0 ±0.0 | 0 |
| | Learned | 41.6 | 42.6 ±1.4 | 4 |
| | Learned, never forgets | 44.4 | 7.5 ±4.2 | 4 |

When hunger kills, 46 learners out of 48 live to the end, all 48 with the written rule, and no newborn.

All eight predictions hold.

- **An amibe learns its own gestures.** From links drawn at random it goes from 2 meals to 42, ten foods for one poison,
  and nobody told it which compound pushes where.
- **It learns them again.** After each change its meals fall, then come back within 15,000 to 20,000 steps. Without
  six of its pushes it recovers in part only, 30 meals.
- **Forgetting when hungry is what saves it from a reversal.** An amibe that never forgets flees food for the rest of its
  life: it meets none, so nothing corrects it. Forgetting costs little while nothing changes (42 against 44).
- **The written rule cannot learn pushes again, but it can learn scents again if it forgets too** (see below). Its zero
  after a swap comes from the lack of forgetting, not from being written by hand.
- **The written rule is better as long as the world is the one it was written for**: 69 meals, and it reaches them at once.

### Added after the review

No prediction was made for these rows. Same 48 seeds, meals per 1,000 steps at the end of life. "Forgets" gives the
written rule the same forgetting when hungry, on what scents mean.

| | Written rule, forgets | The same, hunger kills | Learned, hunger kills |
|---|---|---|---|
| Reversed | 4.5 ±0.1 | 0 alive | 32.7 ±5.0, 38 alive |
| Scrambled | 12.4 ±4.2 | 9.2 ±4.6, 14 alive | 40.3 ±3.8, 44 alive |
| Crippled | 11.0 ±3.5 | 9.8 ±3.7, 35 alive | 28.2 ±3.2, 45 alive |
| Swapped | 69.6 ±0.7 | 62.3 ±6.1, 43 alive | 0 alive |

A blind amibe that wanders at full speed eats 10.8 foods and 10.2 poisons. Newborns eat less because they tremble on the
spot: part of what a learner learns is to travel.

The review ran more controls on other seeds (from 250000). Learners that stop learning at half-life do not recover (0.0
reversed, 2.6 scrambled, 4.3 swapped, 16.2 crippled). Without the brake, a learner eats 6 meals. Amibes crippled from
birth reach 28.8, so about 30 seems to be what such a body can do.

### What this does not show

- That learning is fast enough for a real life. It takes about 15,000 steps to eat well; the bodies of experiments 13 to
  16 live 6,000. Food here is close, and hunger, where it kills, is a third of what it is there.
- That nothing is given. The reward, the brake, the inertia, the forgetting and the rule by which links change are mine,
  and their strengths were tuned on practice seeds.
- That the written rule could not be repaired: turning its pushes back is one more rule.
- That a learner survives any change. When hunger kills, none survives a swap (see above).
- A choice between many gestures. There is one kind here, a push, and one reward follows it within a few steps.

## 18. Can two cells invent how to talk to each other?

*Run on 25 December 2026.*

### Question

In experiment 11 a colony agreed on a code, but that an amibe leaves a signal when it touches something, and how it picks
one, was written by hand. Here neither speaking nor listening is given. Can two cells learn both, together?

### Setup

A body is made of two cells, on the land of experiment 17. The **nose** smells but cannot push. The **mover** pushes but
cannot smell. Each compound of the nose touches one compound of the mover: a packet it releases is sensed there, and
half of it is still there at the next step. The body eats only if what the nose releases tells the mover where to go.

| Given | Learned |
|---|---|
| Which cell smells, which one pushes, and what touches what | When the nose releases a packet, and where |
| Weak random links in both cells, and how they change (experiment 17) | What the mover does with it |
| One reward, shared by the two cells when the body eats | That packets are worth anything |

Neither cell knows what the other did, only that the body ate. Lives last 120,000 steps and nobody dies. The two
strengths of learning (rate 2, trace 0.8) are the best of twelve on practice seeds.

Compared with: only the mover learns, only the nose learns, packets lost, packets at random, and one cell that smells and
pushes by itself. At half-life, the body is left alone, or **rewired** (each compound of the nose touches another compound
of the mover), or its mover is replaced by a **stranger** (the mover of another body, as old), or by a **child** (a newborn).

### Predictions

Written before the official seeds. Practice used seeds from 260000. "Stranger" was never tried, "child" only in a test on four bodies written with these predictions. Meals are per 1,000
steps, over 10,000 steps unless said otherwise.

1. Before half-life, two cells that both learn eat at least 30. The four bodies where one does not learn, or where
   packets do not pass, eat under 6.
2. They eat at least 80% of what one cell does.
3. Rewired: meals fall by at least half in the next 1,000 steps, then come back to at least 80%.
4. Stranger: the two do not understand each other. Meals fall by at least half in the next 1,000 steps, then
   come back to at least 80%.
5. A stranger that needs no talk, in a body of one cell, changes nothing: within 10% over 10,000 steps.
6. Child: with a nose that already talks, the first 10,000 steps give at least 1.5 times the meals of the first 10,000
   steps of two newborns.

    cargo run --release --example talk

### Results

48 bodies per row, from seed 270000. Meals per 1,000 steps, with 95% margins.

| Body | 10,000 steps before half-life | 1,000 after | 10,000 after | Last 10,000 |
|---|---|---|---|---|
| **Both cells learn** | **39.0 ±1.5** | 38.0 ±2.9 | 39.1 ±1.1 | 39.2 ±1.4 |
| Only the mover learns | 3.1 ±0.2 | 3.1 ±0.7 | 3.1 ±0.2 | 2.9 ±0.2 |
| Only the nose learns | 2.4 ±0.2 | 2.5 ±0.5 | 2.3 ±0.2 | 2.5 ±0.2 |
| Packets lost | 2.3 ±0.2 | 2.4 ±0.4 | 2.3 ±0.2 | 2.4 ±0.2 |
| Packets at random | 2.9 ±0.2 | 3.5 ±0.6 | 3.1 ±0.2 | 3.2 ±0.2 |
| One cell does both | 41.7 ±1.6 | 40.9 ±3.1 | 42.7 ±1.4 | 42.3 ±1.5 |
| Both learn, rewired | 39.0 | 7.8 ±2.9 | 17.2 ±3.3 | 39.7 ±1.4 |
| Both learn, stranger | 39.0 | 6.8 ±2.7 | 17.1 ±3.2 | 39.2 ±1.5 |
| Both learn, child | 39.0 | 9.3 ±2.5 | 24.5 ±2.8 | 40.5 ±1.2 |
| One cell, stranger | 41.7 | 42.4 ±2.6 | 43.6 ±1.2 | 42.4 ±1.3 |

All six predictions hold.

- **Two cells invent how to talk.** From random links, one learns to speak and the other to listen, with nothing but a
  shared reward. They end close to a single cell that needs no talk.
- **It does not take two learners.** Beside a cell that stays as it was born, the other hardly eats, but only because
  newborn links are too weak to say or do much. With strong random links, a nose alone eats as well,
  and a mover alone up to 29 (see below).
- **Each body has its own code.** A mover that ate well in another body is almost lost with this nose, about as much as if
  the wires had been drawn again. Between bodies of one cell, the same exchange changes nothing.
- **The talk comes back**: most of it within 20,000 steps, all of it by the end.
- **A newborn learns faster beside a nose that already talks**: 24.5 meals in its first 10,000 steps, against 14 for two
  newborns (the 14 is the first period of the rows above, printed by the example).

### Added after the review

No prediction was made for these rows. Same 48 seeds, meals in the last 10,000 steps, by the strength of the links the
cell that does not learn is born with:

| | ±0.3 | ±2 | ±4 | ±8 |
|---|---|---|---|---|
| Only the nose learns | 2.5 ±0.2 | 29.4 ±2.2 | 38.0 ±1.5 | 40.5 ±1.5 |
| Only the mover learns | 2.9 ±0.2 | 6.7 ±1.0 | 18.4 ±1.9 | 28.8 ±2.1 |

So a nose can find out how to drive a mover that reacts at random, as well as when both learn. A mover beside a nose that
speaks at random does less well.

The review ran more controls, on other seeds (from 280000):

- Replacing both cells by those of another body costs nothing (40.5 in the next 1,000 steps). If neither cell learns
  after the swap, a body with a stranger stays at 6.0. This supports that the code belongs to the pair.
- The code drifts: the mover the same body had 30,000 steps earlier falls to 27.9 in the
  next 1,000 steps, then learns again.
- A child beside a nose that talks eats 28.0 in its first 10,000 steps, 17.1 beside a random nose just as strong, and 13.5
  if both are newborn. About a quarter of the gain is thus the strength of the links, the rest what the nose knows.
- After a stranger, the talk comes back as fast if only the mover learns.

### What this does not show

- A language. The nose says at each step where to go, and there is nothing else to say. No packet stands for a
  thing, and packets are not combined.
- That cells would choose to talk. They share one reward by construction, so neither gains by lying or by staying silent.
- That the parts could be invented: which cell smells, which one pushes, and the wires between them are given.
- That it is fast enough for a real life. Eating well takes about 20,000 steps, and nobody dies here.

## 19. Can two cells say two things at once with few substances?

*Run on 25 December 2026.*

### Question

In experiment 18 there was one thing to say: where to go. Here there are two, and too few substances to give each
message its own. Do the cells learn to combine them?

### Setup

The nose and the mover of experiment 18, on the same land. There are now two foods, four of each, and eight poisons. The
foods smell the same but **taste** different: one is eaten with an open grip, the other with a closed one. With the
wrong grip, or none, the reward is 0.3 instead of 1. Taste carries as far as scent, but tells nothing of the way. So the nose must tell **where** to go and **what** to do on arrival.

The mover has two groups of 12 compounds: one pushes; the other holds, and its majority opens or closes the grip.

There are 2, 3, 4, 6 or 12 **substances**. Each is released by one compound of the nose and felt by as many compounds of
the mover as the others. With 12 ways and 2 foods there are 24 messages, so one substance per message is never possible.

| Given | Learned |
|---|---|
| Two foods, a scent, a taste, a grip, and which cell has what | When each substance is released |
| Which compounds of the mover feel each substance | What the mover does with it, for the pushes and for the grip |
| Links that add up: each compound sums what it receives | Which substances speak of where, of what, or of both |
| One reward, shared | |

The third given matters. Because links add up, a compound can speak of two things at once without inventing how.
What is asked is whether two cells that share only a reward find such a code, not whether they invent the principle.

Compared with: where only (the grip is always right), what only (the mover smells and tastes its way by itself, and only the grip
depends on substances), one substance at a time, substances that do not linger, a mute nose, and one cell that does it all.

Lives last 240,000 steps and nobody dies. Numbers are taken over the last 20,000. A body **does both** if it reaches 20 foods per 1,000
steps with at least 65 right grips in 100. A grip that never changes is right 50 times in 100; one drawn at random about 40, since
it is sometimes neither open nor closed.

Practice, on seeds from 500000, went through several failures. Without poison, or with a separate scent for each food,
even one cell learned badly. A strong taste drowned the scents. With wires that touch nothing, all failed below 12 substances.
The strengths of learning are the best of 15 tried with 4 substances; one substance at a time had the same 15 tries.

### Predictions

Written before the official seeds.

1. With 12 substances, two cells do both: at least 30 foods, 75 right grips in 100, and at least 40 bodies in 48.
2. Where alone works with 3 substances and more (at least 25 foods), not with 2 (under 8). What alone works from 2 (at
   least 75 right).
3. Both together fail with 3 substances (at most 5 bodies in 48) although each alone works with 3.
4. With 4, part of the bodies do both: between 14 and 36 in 48. With 6, at least 36.
5. With 4 and one substance at a time, no more than 3 bodies do both, although each thing alone still works (at least 15
   foods; at least 65 right).
6. In the bodies that do both with 4 substances, at least 0.5 substance per body speaks of both where and what, before a
   food at 5.

    cargo run --release --example phrase

### Results

48 bodies per row, from seed 300000. Last 20,000 of 240,000 steps, with 95% margins. "Foods" are reached per 1,000 steps,
"right" is right grips in 100 foods, "able" the bodies that do both.

| Substances | Where only: foods | What only: right | Both: foods | Both: right | Able, in 48 |
|---|---|---|---|---|---|
| 2 | 3.6 ±0.2 | 88.0 ±1.0 | 2.9 ±0.2 | 40.5 ±1.9 | 0 |
| 3 | 38.1 ±1.6 | 88.0 ±1.0 | 7.7 ±2.1 | 42.3 ±2.3 | 0 |
| **4** | 38.5 ±1.5 | 86.5 ±1.1 | **25.3 ±3.5** | **65.8 ±4.6** | **28** |
| 6 | 37.5 ±1.4 | 86.0 ±1.1 | 32.7 ±2.0 | 76.1 ±2.6 | 42 |
| 12 | 39.4 ±1.1 | 84.9 ±1.4 | 36.2 ±1.4 | 79.4 ±1.7 | 46 |

| Body | Foods | Right | Able, in 48 |
|---|---|---|---|
| 4 substances, both, one at a time | 3.8 ±0.3 | 39.7 ±1.9 | 0 |
| 4 substances, where only, one at a time | 21.5 ±3.0 | given | |
| 4 substances, what only, one at a time | 39.2 ±1.1 | 76.3 ±1.4 | |
| 4 substances, both, nothing lingers | 5.0 ±1.6 | 39.4 ±2.2 | 0 |
| 4 substances, both, mute | 2.3 ±0.1 | 38.9 ±2.1 | 0 |
| One cell | 41.7 ±1.2 | 86.9 ±0.9 | 48 |

What each substance says in the bodies that do both. The nose is put before one food alone, in each of the 12 ways, and
learns nothing meanwhile. A substance speaks of where, or of what, if its odds of being released stray by 0.1 or more from
their mean because of it. Substances per body:

| Substances | Food at | Nothing | Only where | Only what | Both |
|---|---|---|---|---|---|
| 4 (28 bodies) | 5 | 0.04 | 1.75 | 0.64 | **1.57** |
| | 12 | 0.07 | 2.61 | 0.61 | 0.71 |
| 6 (42 bodies) | 5 | 0.00 | 2.36 | 0.88 | 2.76 |
| | 12 | 0.17 | 3.43 | 1.02 | 1.38 |
| 12 (46 bodies) | 5 | 0.04 | 4.76 | 1.91 | 5.28 |
| | 12 | 0.93 | 6.72 | 2.02 | 2.33 |

All six predictions hold.

- **Two cells say two things at once with four substances**, but only 28 bodies in 48 do it at the end.
- **Three substances are enough for each thing alone, and not for both.** A likely reason: a compound compares what it feels to the
  mean of its group, which uses up one substance; where needs two more, and what needs one more. See below for
  what supports it.
- **What the nose releases must pass together.** One substance at a time, each thing can still be learned alone, where less
  well, but no body learns both.
- **Without lingering, almost no body does both** with four (none here, 2 in 48 on the seeds of the review). The mover probably needs to average a few steps of noisy releases.
- **What is already said from afar**, not only on arrival, though by fewer substances. Taste carries that far.

Prediction 6 holds, but proves nothing: see the first point below.

### Added after the review

**Noses with one thing to say also have substances that speak of both.** The same count, same seeds, food at 5, in all the bodies that
learned only one thing, and in those that do both:

| Substances | Where only | What only | Both |
|---|---|---|---|
| 4 | 1.27 | 1.23 | 1.57 |
| 6 | 2.12 | 2.46 | 2.76 |
| 12 | 4.85 | 5.00 | 5.28 |

So mixed substances are mostly a by-product of how links learn. They do not show that the cells combine messages because they
have two, nor because substances are few. What shows that both things pass is what the bodies do.

The review ran more controls, on other seeds (48 bodies from 310000), where 29 bodies do both with 4 substances:

- **With 4 substances, bodies find the code but do not keep it.** Over 960,000 steps, all 48 do both in at least one
  period of 20,000 steps, but none in every period after 240,000: 71% of those periods on average, against 91% with 6
  substances, 98% with 12 and 100% for one cell. So 28 in 48 counts a moment, not two kinds of bodies. With 3
  substances, or 4 one at a time, no body does both in any period. Why the code is lost was not measured
  here: see experiment 20.
- **Why three are not enough**: with three substances and a fourth that never changes, 18 bodies do both if the fourth stays at half
  strength, none if it is always on or always off. So giving back what the mean uses up helps, but it is not the
  whole story.
- **It is not a matter of quantity**: if all that is released passes, but weakened so that the total is always that of one substance,
  19 bodies do both. If one of those released passes, none.
- **Directions are rough**: before a food at 5, over 10 steps, the pushes of an able body with 4 substances point to the right way among
  12 in 38% of cases (chance: 8%), and miss by 0.84 way on average. One cell: 66%, and 0.43. So the 24 messages are
  not told apart exactly.

### What this does not show

- A grammar. Links add up, so saying two things at once comes almost free once each is learned: that is given, as said
  above. There is no order, no word, and nothing that stands for a thing out of sight.
- That substances that speak of both are needed: a body could in principle keep three for where and one for what.
- That learning is reliable. With 4 substances, 20 bodies in 48 do not do both after 240,000 steps, and one that does may stop.
- That it is fast enough for a real life: bodies in the earlier experiments live about 6,000 steps.
- That new links can appear. Here every link exists from birth, and only its strength changes.

## 20. Can links keep what matters, and be born as a body learns?

*Run on 27 December 2026.*

### Question

In experiment 19, bodies with 4 substances found a code, then lost it. Why, and can links keep what they learned
without preventing a body from learning again when the world changes? And can links be created while it learns, instead
of all existing from birth?

### Why the code was lost

First, on practice seeds: 48 bodies of experiment 19, from seed 600000, 4 substances, 960,000 steps. Something is changed at step 240,000 and
the share of the later periods of 20,000 steps where the body does both is counted.

| From step 240,000 | Does both | Right grips in 100 | Their spread from period to period, within a body |
|---|---|---|---|
| As before | 74% | 70.8 | 11.9 |
| Nothing is learned or forgotten any more | 57% | 63.9 | 2.6 |
| It learns but no longer forgets | **95%** | **87.1** | 8.5 |

The loss is real: frozen bodies vary far less. And **forgetting causes most of it**. But experiment 17 showed that without
forgetting, an amibe whose pushes are reversed never recovers.

This table comes from a copy of the program that is not kept here. The review wrote its own and found the same (74, 57 and
95%).

### Setup

The bodies and the land of experiment 19. Lives last 240,000 steps. At half-life, nothing changes, or:

- the pushes are **turned** the opposite way;
- the **grips** are swapped: each food needs the one of the other;
- a **famine**: no food at all for 20,000 steps, then the same world as before. What was learned still holds.

Turned pushes ask to forget, a famine asks not to. Links can now follow these rules, each tried apart:

| Rule | What it does |
|---|---|
| Long hunger | Forgetting follows the square of hunger: little for a late meal, as before for a starving body |
| A poor meal leaves hungry | A meal spoiled by a wrong grip sates for 0.3, not fully |
| Engraving | At each meal, the links that took part are copied into a lasting copy. Hunger brings links back to that copy, not to nothing |
| Shaking | A harm that strikes a hungry body erases part of what is engraved: half if it starves, almost nothing if it is well fed |
| Birth and death | One link in 8 exists at birth. At each meal or harm new ones are born anywhere, up to 30 if the body starves and none if it is well fed. A weak one has 2 chances in 100 of dying |

"Engraved" below means the first four together. All the rules are mine: what is learned is the links.

Practice, on seeds from 610000 to 621000, also tried (the code of the first two is not kept):

- Learning from the gap between a reward and the usual one, instead of the reward. It learned less well at every
  setting tried.
- Birth between compounds that have just been active, rather than anywhere: no better (33 to 37 in the second half, against 33 to 37).
- With one cell, engraving without the second rule: grips swapped, it stays at 17. It eats just enough never to
  be hungry, so it questions nothing. That is why the rule was added.

### Predictions

Written before the official seeds. Reward from food per 1,000 steps: 1 for a right grip, 0.3 otherwise. "End" is the
last 60,000 steps.

1. Nothing changes: engraved bodies do both in at least 90% of the periods of 5,000 steps, those of experiment 19 in under 75%.
2. Steps 20,000 to 40,000: engraved bodies get at least 1.4 times the reward of those of experiment 19.
3. Right after the famine, engraved bodies get at least 22. Those that fade, by any rule without a lasting copy, get under 5.
4. Pushes turned: at the end engraved bodies get at least 27, those that never fade under 5.
5. Engraving by surprise, or at every step, is not better than at meals: no difference above 5 in the second half when nothing changes.
6. Links that are born and die: at least 33 in the second half when nothing changes, but later (less than the engraved with all their
   links between 20,000 and 40,000). One link in 8 for life: under 5.
7. One cell, engraved: at least 40 at the end in all four worlds. Without the poor meal rule, under 25 when grips are swapped.
8. "Fades ten times slower" was never tried: it keeps the code when nothing changes (at least 85%) but
   recovers less than the engraved when pushes are turned.

    cargo run --release --example synapses

### Results

48 bodies per row, from seed 320000. Reward from food per 1,000 steps, with 95% margins. "Both" is the share of the periods of
5,000 steps, in the second half, where the body does both. Rows marked * were added after the review, without predictions.

Two cells, 4 substances:

| Links | Steps 20,000 to 40,000 | Second half | Both | Turned: end | Swapped: end | Just after the famine | Famine: end |
|---|---|---|---|---|---|---|---|
| Fade with hunger, as in experiment 19 | 6.4 ±1.5 | 21.5 ±2.7 | 59% | 10.3 ±2.4 | 20.7 ±3.0 | 2.3 ±0.4 | 11.5 ±2.6 |
| Fade ten times slower | 17.0 ±2.3 | 37.0 ±0.7 | 99% | 29.6 ±1.7 | 31.9 ±1.4 | 7.5 ±1.0 | 34.5 ±1.3 |
| Fade thirty times slower * | 21.8 ±2.4 | 36.8 ±1.1 | 97% | 4.8 ±1.6 | 30.1 ±1.4 | 28.7 ±1.9 | 35.7 ±1.5 |
| Never fade | 19.2 ±2.7 | 35.2 ±2.0 | 94% | 0.8 ±1.6 | 27.4 ±2.3 | 34.7 ±2.8 | 37.5 ±0.9 |
| Long hunger, any meal sates | 18.5 ±2.9 | 36.2 ±1.1 | 95% | 30.5 ±2.4 | 32.2 ±1.5 | 2.1 ±0.3 | 29.9 ±2.2 |
| Long hunger | 11.6 ±2.7 | 35.0 ±1.2 | 93% | 24.9 ±3.2 | 35.1 ±1.3 | 2.0 ±0.4 | 23.7 ±3.1 |
| **Never fade, harms shake them** (0.15), any meal sates * | 14.4 ±2.6 | 34.6 ±1.7 | 95% | **27.7 ±2.6** | 33.9 ±1.9 | **34.2 ±1.9** | 35.9 ±0.8 |
| Never fade, harms shake them (0.2) | 7.8 ±1.5 | 32.1 ±1.3 | 93% | 25.9 ±2.2 | 30.9 ±1.3 | 24.6 ±3.8 | 31.4 ±2.1 |
| Engraved, any meal sates | 18.9 ±2.2 | 36.1 ±0.8 | 97% | 34.0 ±1.8 | 31.3 ±1.6 | 33.5 ±2.7 | 37.3 ±1.1 |
| **Engraved** | 15.1 ±2.3 | 36.9 ±0.7 | 99% | **32.4 ±2.2** | 33.9 ±1.3 | **32.6 ±3.1** | 35.8 ±1.2 |
| Engraved by surprise | 12.9 ±2.6 | 36.7 ±0.7 | 97% | 32.8 ±2.3 | 34.9 ±1.3 | 31.3 ±3.2 | 36.9 ±1.0 |
| Engraved at every step (0.03 as strongly) | 18.4 ±2.7 | 36.3 ±1.0 | 97% | 34.1 ±1.4 | 35.2 ±1.3 | 33.9 ±2.7 | 36.8 ±0.8 |
| Engraved ten times less * | 13.1 ±2.7 | 36.0 ±1.4 | 95% | 29.3 ±3.0 | 35.1 ±1.4 | 16.6 ±4.2 | 29.6 ±3.3 |
| Ten times less, by surprise * | 9.5 ±2.3 | 35.8 ±1.6 | 93% | 31.0 ±2.4 | 35.0 ±1.1 | 2.0 ±0.3 | 25.1 ±3.2 |

Links that are born and die, all engraved. "Number" counts those that exist at the end, of 432 that can do something:

| Links | Number | Steps 20,000 to 40,000 | Second half | Both | Turned: end | Just after the famine |
|---|---|---|---|---|---|---|
| All, for life | 432 | 15.1 ±2.3 | 36.9 ±0.7 | 99% | 32.4 ±2.2 | 32.6 ±3.1 |
| One in 8 at birth, then born and die | 379 | 7.2 ±1.7 | 35.9 ±0.9 | 97% | 28.6 ±2.5 | 27.2 ±3.8 |
| One in 8 at birth, then born, none dies * | 432 | 11.7 ±2.3 | 36.5 ±0.8 | 99% | 34.2 ±1.2 | 33.3 ±3.1 |
| Three in 4, for life * | 324 | 8.7 ±1.6 | 33.4 ±0.8 | 96% | 29.2 ±1.8 | 26.3 ±4.0 |
| One in 8, for life | 55 | 1.5 ±0.1 | 1.4 ±0.0 | 0% | 1.4 ±0.0 | 1.4 ±0.2 |
| All at birth, then only die | 24 | 4.7 ±2.0 | 5.9 ±2.8 | 9% | 1.3 ±0.0 | 2.3 ±1.5 |

One cell that does it all:

| Links | Second half | Turned: end | Swapped: end | Just after the famine |
|---|---|---|---|---|
| Fade with hunger, as before | 37.0 ±0.5 | 36.8 ±0.8 | 37.3 ±0.8 | 2.4 ±0.5 |
| Never fade | 45.6 ±0.6 | 0.0 ±0.0 | 15.6 ±1.0 | 46.5 ±1.4 |
| Long hunger | 45.2 ±0.6 | 44.8 ±0.7 | 44.9 ±0.8 | 2.6 ±0.6 |
| Engraved, any meal sates | 45.2 ±1.0 | 43.7 ±2.9 | **16.7 ±1.6** | 47.0 ±1.3 |
| **Engraved** | 45.6 ±0.6 | 44.9 ±2.0 | 45.2 ±0.7 | 45.5 ±1.4 |

Predictions 1, 2, 4, 5, 6 and 7 hold. **Prediction 3 fails in part**: links that fade ten times slower get 7.5 just after the
famine, not under 5. Prediction 8 holds for keeping the code; the difference when pushes are turned (29.6 against 32.4) is within the margins.

- **Bodies no longer lose their code, and that needs no new rule.** Links simply faded too fast. (Before: 59% here, 41% on another set of seeds in the review.) In the review, half the rate from step
  240,000, still fading all links alike, was enough to keep the code 97% of the time.
- **Uniform fading must choose.** Ten times slower, a body relearns turned pushes but loses its code in the famine. Thirty times slower, it is
  the reverse.
- **A harm that strikes when hungry is a good sign that the world has changed**, and lets a body do both. Links that never
  fade, but are shaken by such harms, get through the famine and recover from turned pushes, with no lasting copy.
- **The copy adds a better recovery when pushes are turned**: 34.0 against 27.7 if any meal sates, and 34 to 35 against 28 to 30 on
  three other sets of seeds in the review (the strength 0.15 was chosen on one of them). After the famine it adds nothing measurable.
- **How strongly links are engraved matters, when does not, at full strength.** Ten times weaker, much is lost in the famine, and
  nearly all of it by surprise, which also engraves less in all. Whether strong events should be engraved more deeply was **not really tested**: a
  meal is worth 0.3 or 1 here, and harms engrave nothing.
- **One cell with engraved links must feel that its life is poor.** With swapped grips it stays at 17 if any meal sates it.
- **Learning survives the birth and death of links, but links do not grow because of learning.** A body born with one link in 8 refills most of
  the rest at random in its first 5,000 steps, before it eats well (measured in the review), then learns. In the end it does a little better than with three links
  in 4 for life when nothing changes, and no better after a change. Death only costs here.

### What this does not show

- That fewer links are enough, or that any time is saved: the program still goes through all the places where a link could be.
- That links grow where they are useful. They are born anywhere, and birth between active compounds brought nothing in practice.
- That memory survives a famine full of harms. Bodies here avoid nearly all poison during the famine, so nothing shakes what they know.
- That one set of rules suits all: with two cells, the poor meal rule probably slows the start (15.1 against 18.9 here, the same way on two other sets of
  seeds) and helps little.
- That it lasts beyond this task. The strengths were tuned on this land, and each life sees one change only.
- That it is fast enough: a body still needs more than 40,000 steps to reach its level, and the bodies of experiments 13 to 16 live 6,000.
- That old memories are kept beside new ones. After a change, the new code replaces the old one.

## 21. Do genes and learning do more together than apart?

*Run on 27 December 2026.*

### Question

The bodies of experiment 20 need more than 40,000 steps to eat well. Those of experiments 13 to 16 live 6,000. A newborn
cannot start from nothing. If genes write a sketch of the links, and set how links learn, does a short life suffice? And
what do lineages leave to learning?

### Setup

The body of two cells of experiment 19, with 4 substances, on the same land. A life lasts **6,000 steps**, and nobody
dies.

- **Genes**: the strength of each link at birth (720, of which 432 do something), and 7 settings of learning: how fast
  links change and how long they remember an act, for the grip and for the rest, then forgetting, engraving and shaking.
- **A sketch is engraved at birth**, as if learned long ago: hunger does not fade it, harms may.
- **What a parent learned is not passed on.** Only its genes are.
- 48 bodies, 200 generations. Each lives 2 lives, on lands new at each generation. The best 12 are the parents. Each compound of a
  child takes its links from one of two parents, then 2 links in 100 change, by about 3 (the strongest is 8).
- A life is worth 1 for a food held right, 0.3 for one held wrong, and -1 for a poison.
- The first bodies have links drawn at random and the settings tuned by hand in experiment 20.

Lineages pass on **genes only** (a body keeps the links of its birth), **learning only** (links drawn at random at each
birth, settings inherited), or **both**. Two worlds: one that **never changes**, and one where **each life draws** which
grip suits which food (in evolution, one of the two lives of each body goes one way, the other the other way). No parent can know what its child will need there, but where to push stays the same.

What is given: the two cells, their 4 substances, what is worth eating, the learning rule and which settings exist. What
evolves: the links at birth and the settings. What is learned: the links that change during a life.

The last generation is judged on lands never seen, 4 lives per body. Margins are over lineages, not over bodies
(Student's, for 8). Lineages of the same rank start from the same seed in every row. The best mutations were
chosen on practice seeds (720000 and 730000), for genes only and for both: the same suit them.

### Predictions

Written before the official seeds, after a practice of 3 lineages per row.

1. Drawn world: both is worth at least 5 more than genes only.
2. Learning only is worth less than 5 in both worlds.
3. Drawn world, both: the last sixth of life is worth at least 6 more than the first, and at least 70 grips in 100 are right. Without
   learning, the same bodies hold right less than 55 times in 100.
4. World that never changes: genes only does as well as both (less than 3 apart), and learning adds nothing to the bodies of
   "both" (less than 3).
5. Drawn world, both: selection lowers the learning rate of the pushes and the nose under 0.6 (2 at the start), and keeps that of the
   grip above 2.
6. Bodies whose ancestors knew only the world that never changes do badly in the drawn one: at least 5 less than those that evolved in it.
7. Pushes turned, which no ancestor has met: every lineage falls under 3. What genes have written is not learned again.
8. Setting learning by hand costs: with a sketch that evolves but fixed settings, at least 3 less than both.
9. One cell instead of two: predictions 1 and 2 hold too, except that learning only may reach 12.

### Results

8 lineages per row. Worth of a life per 1,000 steps, in the last generation on new lands.

Two cells, seeds 330000 to 330007:

| World where each life draws the grips | Worth | Right grips in 100 | First sixth of life | Last sixth |
|---|---|---|---|---|
| Genes only | 28.7 ±0.4 | 48 | 28.6 | 28.6 |
| Learning only | 1.9 ±0.2 | 45 | -0.9 | 3.9 |
| **Both** | **34.2 ±2.4** | 70 | 28.5 | 36.6 |
| — the same bodies, unable to learn | 22.5 ±1.9 | 36 | 22.3 | 22.5 |
| — the same, grip unable to learn | 22.6 ±1.8 | 36 | 22.6 | 22.6 |
| — the same, nose and pushes unable to learn | 34.4 ±2.4 | 70 | 28.4 | 37.1 |
| — the same, without their sketch | -1.1 ±0.0 | 39 | -1.1 | -1.0 |
| — the same, in the world that never changes | 34.3 ±2.1 | 70 | 28.1 | 37.0 |
| — the same, pushes turned | -3.5 ±0.4 | 38 | -8.7 | -1.6 |
| Both, learning set by hand | 29.7 ±1.4 | 63 | 26.5 | 31.1 |
| Both, parents drawn at random | -0.5 ±0.8 | 41 | -1.3 | -0.2 |

| World that never changes | Worth | Right grips in 100 | First sixth of life | Last sixth |
|---|---|---|---|---|
| Genes only | 44.3 ±0.6 | 92 | 44.1 | 44.4 |
| Learning only | 2.2 ±0.2 | 46 | -0.9 | 4.3 |
| Both | 43.6 ±0.8 | 91 | 43.6 | 43.6 |
| — the same bodies, unable to learn | 43.9 ±0.7 | 91 | 43.7 | 43.8 |
| — the same, in the world where each life draws | 27.8 ±0.6 | 50 | 27.8 | 27.9 |
| — the same, pushes turned | -2.8 ±0.2 | 40 | -7.3 | -1.4 |

One cell, seeds 340000 to 340007:

| | Each life draws the grips | Never changes |
|---|---|---|
| Genes only | 27.8 ±0.6 | 45.4 ±0.7 |
| Learning only | 8.1 ±0.4 | 8.2 ±0.4 |
| **Both** | **36.7 ±0.6** | 43.8 ±0.9 |
| — the same bodies, unable to learn | 24.1 ±0.5 | 44.0 ±0.9 |
| Both, learning set by hand | 32.5 ±0.4 | |

The eight lineages of two cells that pass on both, in the world where each life draws:

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Worth | 35.1 | 34.3 | 34.1 | 35.3 | 36.1 | 35.4 | 36.0 | **27.5** |
| Rate of the nose and the pushes (2 at the start) | 0.28 | 0.35 | 0.56 | 0.20 | 0.26 | 0.22 | 0.27 | 0.19 |
| Rate of the grip (3 at the start) | 6.61 | 2.69 | 5.05 | 4.87 | 3.76 | 2.91 | 4.86 | 0.70 |

Mean rates of the lineages that pass on both in the world that never changes: 0.26 ±0.05 for the nose and the pushes and 0.56 ±0.28 for the
grip with two cells, 0.58 ±0.12 and 4.9 ±2.0 with one.

On these seeds the nine predictions hold, but 1, 3, 6 and 8 by less than their margins. An independent review evolved 14 more lineages of
"both" (two cells, seeds from 910000 and 920000): 32.7 and 33.7, against 28.4 for genes only (8 lineages, from 910000). There both beats genes only by about 4.7, not 5, and
prediction 5 fails: 4 lineages lowered the rate of the grip and kept that of the nose and the pushes.

- **Where something changes from life to life, both together beat each alone.** Genes bring a body that feeds from its first steps.
  Learning adds in a lifetime what no parent could know: which grip.
- **Selection chose where to keep learning, between the two rates I gave it.** Here 7 lineages in 8 kept that of the grip, and one learned no
  grip (27.5). In the review, of 14 more, 9 kept that of the grip, 4 that of the nose and the pushes, and one learned no grip. Without
  learning, the same bodies hold right less often (36 against 48) than those of genes only: their genes leave the choice of grip partly
  undecided.
- **In a world that never changes, learning no longer does anything.** Without it the same bodies do as well, and they do not learn the grip
  when put in the other world. With two cells both rates fall; with one cell that of the grip does not on average (4.9 ±2.0,
  from 3), though it does in 2 lineages of 8.
- **Settings found by selection beat mine** by 4.5 with two cells and 4.2 with one.

### What this does not show

- That bodies can face anything new. They learn again only what kept varying for their ancestors. Turn their pushes, and
  they do not recover within a life of 6,000 steps.
- That learning is cheap overall. A lineage lives 115 million steps to write its genes; experiment 20 learned nearly all of it in one
  life of 240,000. What is short is the life of each body, not the history of its lineage.
- That learning only is hopeless: here it has 6,000 steps, and starts from weak random links.
- That these settings are the best: with one cell, the rate of the grip ends near its highest value allowed (7.5 of 8).
- That genes could describe a larger body: there is one gene for each link, which does not scale. Nature has far fewer genes than
  links.
- That it works among mortals: nobody dies, and exactly 12 bodies reproduce at each generation.

### Run it again

About 13 minutes for each number of cells, on 18 cores. While it runs, `target/lineages.html` shows the curves and a body of each kind.

```sh
cargo run --release --example lineages
cargo run --release --example lineages -- 340000 8 200 1
```

## 22. Can lineages learn to face what none of them has met?

*Run on 27 December 2026.*

### Question

The bodies of experiment 21 learn again only what kept varying for their ancestors. If several things vary, does selection make
bodies that learn in general, and cope with a change that no ancestor met? And do two simple forms of attention help?

### Setup

One cell, which learns faster than two: this is about learning, not talking. A life lasts 12,000 steps. The land, the genes and the
selection are those of experiment 21, with 80 generations, 4 lives per body, and 3 links in 100 that mutate by about 2.

Three things can be reversed: which **grip** suits which food, what the two **scents** mean, and where the **pushes** go.
In a lineage, two of them vary, and each body lives once in each of the four worlds they make. **The third never varies.** Bodies of the
last generation are then put in worlds where it is reversed: none of their ancestors met that. They also meet pushes **scrambled** at
random. Specialists, whose ancestors knew one world only, are the control.

New genes:

- **Strength**: how strong the inborn sketch is, from nothing to whole. All lineages have it.
- **Alertness**: a body that has just eaten learns less, so one that fails learns faster.
- **Focus**: the kinds of things sensed compete, and the most striking one is felt more. This is the nearest thing here to the attention of
  language models: what counts depends on the situation. Nothing learns what to attend to.

Alertness and focus start at zero, in lineages apart ("attention"). Another lineage draws its parents at random, to tell selection from drift.

**Doubt** was added after the practice. A body whose instinct is wrong may flee everything: no meal, no harm, nothing to learn from, and
nothing erases what is engraved. With doubt, a long hunger wears away instinct itself. It is set by hand on the bodies of the last
generation, and no lineage of the predictions evolved with it (one did later, see the controls). Its likely price is tested too: a body born in a famine of 6,000 steps, then in the usual world.

### Predictions

Written before the official seeds, after practices of 2 to 4 lineages per row (seeds from 750000 to 770000). Worth per 1,000 steps.

1. Lineages whose pushes never varied are helpless when they are reversed: under 3 over 36,000 steps, and at least 80 lives in 100 meet fewer
   than 10 foods and poisons.
2. When grips or scents are the third thing, the new change is overcome: at least 20 over 36,000 steps, at least 10 over the first 12,000.
3. Against pushes scrambled, lineages that lived varied pushes do better than specialists, by at least 3.
4. Specialists do best in their own world: at least 10 more than any varied lineage in its worlds. That is the price of being ready.
5. Learning only does as well in the new world as in those of its ancestors (less than 3 apart): with no instinct, nothing is new.
6. Attention adds less than 3 in the worlds of the ancestors and in the new ones.
7. A doubt of 1 frees the helpless bodies of prediction 1: at least 10 over 36,000 steps. It costs less than 1 in the worlds of their ancestors.
8. The price of doubt: specialists born in a famine lose at least 5 with a doubt of 1. Never tried.

### Results

8 lineages per row, seeds 350000 to 350007. Worth per 1,000 steps. "New" is the thing that never varied, reversed.

| Lineage | Worlds of its ancestors | New, 12,000 steps | New, 36,000 steps | Lives with fewer than 10 events there | Pushes scrambled |
|---|---|---|---|---|---|
| Both, grips never vary | 19.3 ±1.1 | 11.6 ±1.7 | 25.2 ±0.8 | 0% | 14.1 ±1.3 |
| — with attention | 20.8 ±1.0 | 14.0 ±3.0 | 25.0 ±1.6 | 0% | 14.7 ±1.5 |
| Both, scents never vary | 17.0 ±1.0 | 15.1 ±1.0 | 25.8 ±0.5 | 0% | 13.4 ±1.1 |
| — with attention | 19.3 ±0.8 | 16.9 ±1.3 | 25.2 ±1.1 | 0% | 13.8 ±1.6 |
| Both, pushes never vary | 24.1 ±0.3 | 0.1 ±0.3 | 1.5 ±1.5 | 86% | 9.2 ±1.3 |
| — with attention | 23.8 ±0.8 | 0.2 ±0.2 | 1.6 ±1.2 | 84% | 9.5 ±1.6 |
| Learning only, pushes never vary | 16.3 ±0.6 | 16.4 ±0.6 | 26.2 ±1.1 | 0% | 16.4 ±0.8 |
| Genes only, pushes never vary | 0.0 ±0.0 | -8.0 ±0.9 | -8.0 ±0.9 | 0% | -1.2 ±0.1 |
| Attention, parents drawn at random, pushes never vary | 4.2 ±2.9 | 3.9 ±2.4 | 12.5 ±5.8 | 2% | 4.5 ±2.6 |
| Specialists, in the worlds of the lineage whose grips never vary | 32.7 ±1.3 | 5.9 ±1.1 | 15.8 ±2.0 | 20% | 7.7 ±1.5 |
| Specialists, in the worlds of the lineage whose scents never vary | 32.7 ±1.3 | 1.0 ±2.6 | 11.0 ±2.4 | 30% | 7.7 ±1.5 |
| Specialists, in the worlds of the lineage whose pushes never vary | 32.7 ±1.3 | 0.6 ±0.6 | 6.6 ±2.6 | 38% | 7.7 ±1.5 |

### Controls added afterwards

A review asked for these. They use the bodies of the same official seeds, and had no prediction. The rows of specialists in the worlds of others,
above, were added afterwards too.

**One change alone.** In the worlds of the varied lineages, specialists meet up to three things new to them, and the varied lineages one. Here
one thing is reversed and nothing varies, over 36,000 steps:

| Reversed alone | Specialists | Lineages for whom it never varied | Difference, by lineage |
|---|---|---|---|
| Grips | 32.3 ±1.5 | 25.4 ±1.2 | -6.9 ±2.3 |
| Scents | 20.9 ±4.2 | 25.9 ±1.0 | +5.1 ±4.1 |
| Pushes | 10.8 ±4.9 | 1.5 ±1.8 | -9.3 ±4.8 |

**Without the sketch.** The same bodies, but their inherited links are set to 0 at birth. They keep how they learn. The new change is the one of the
first table, and pushes reversed alone for specialists.

| Lineage | Worlds of its ancestors: with, without | New, 36,000 steps: with, without | Pushes scrambled: with, without |
|---|---|---|---|
| Both, grips never vary | 19.3, 16.2 | 25.2, 27.3 | 14.1, 15.7 |
| Both, scents never vary | 17.0, 16.8 | 25.8, 26.6 | 13.4, 16.5 |
| Both, pushes never vary | 24.1, 15.8 | 1.5, 27.9 | 9.2, 15.8 |
| Specialists | 32.7, 11.8 | 10.8, 26.9 | 7.7, 11.9 |

**Doubt that evolves.** In one more lineage doubt evolves from 0, with alertness and focus, and pushes never vary. It ends at 0.22 ±0.09. Before
reversed pushes these bodies reach 14.5 ±3.9 over 36,000 steps (13 lives in 100 with fewer than 10 events), and 1.4 ±1.3 with their doubt set back
to 0. It changes nothing in the worlds of their ancestors (23.7 both ways).

### Doubt

With doubt set by hand on the same bodies ("new" for specialists is pushes reversed alone):

| Lineage | Doubt | Worlds of its ancestors | New, 36,000 steps | Lives with fewer than 10 events there | Born in a famine |
|---|---|---|---|---|---|
| Both, pushes never vary | 0 | 24.1 ±0.3 | 1.5 ±1.5 | 86% | 4.2 ±1.5 |
| | 0.3 | 24.1 ±0.3 | 11.9 ±5.9 | 22% | 4.2 ±1.4 |
| | 1 | 24.1 ±0.6 | 15.9 ±5.5 | 14% | 4.3 ±1.3 |
| — with attention | 0 | 23.8 ±0.8 | 1.6 ±1.2 | 84% | 3.6 ±0.6 |
| | 0.3 | 23.8 ±0.7 | 17.5 ±3.9 | 5% | 3.7 ±0.7 |
| | 1 | 23.9 ±0.8 | 21.6 ±2.6 | 3% | 3.3 ±0.8 |
| Specialists | 0 | 32.7 ±1.3 | 10.8 ±4.9 | 14% | 8.3 ±3.3 |
| | 0.3 | 32.7 ±1.3 | 15.9 ±5.0 | 7% | 5.3 ±2.9 |
| | 1 | 32.6 ±1.3 | 17.2 ±5.7 | 7% | 4.0 ±3.2 |

### Predictions checked

Six predictions of eight hold (1, 2, 3, 5, 6 and 7). Two fail:

- **Prediction 4**: specialists do best at home (32.7), but by 8.6 only over the lineages whose pushes never vary (24.1), not 10.
- **Prediction 8**: born in a famine, specialists with a doubt of 1 lose 4.3, not 5. The price of doubt is there, smaller than I thought.

What this shows:

- **Lineages that lived varied changes still learn when a third thing changes**, if it is the grips or the scents: about 25 over 36,000 steps.
  Specialists reach 15.8 and 11.0 in the same worlds, but there they also meet the two other changes, which the varied ancestors knew. One change
  alone gives no rule: specialists do better before reversed grips, less well before reversed scents. So this does not show that varied
  lives prepare for what is new in general.
- **What copes with the new is mostly learning, not the sketch.** Without it, the varied lineages do at least as well before the new change and
  before scrambled pushes, and so do specialists before reversed or scrambled pushes. When the change leaves most of the instinct right, as
  reversed grips do for specialists (32.3), the sketch probably still helps: that was not run without it. Learning only does well there too (26.2, and 16.4 before scrambled pushes). The sketch pays for what stays
  the same: it brings 21 to specialists at home, 8 when pushes never vary, 3 when grips never vary and nothing measurable when scents never vary (without attention).
- **A sure instinct can be a trap.** When pushes never varied and are reversed, 86 lives in 100 meet almost nothing in 36,000 steps. These bodies
  do not learn badly: without their sketch, they reach 27.9.
- **Doubt opens the trap for most of these bodies**: from 1.5 to 15.9, and it costs nothing measurable in the worlds of their ancestors, nor in a famine.
  It only undoes part of the harm: having no sketch does better. It helps specialists less surely (from 10.8 to 17.2), and they are the ones who pay most
  when born in a famine (8.3 without, 4.0 with, a difference of 4.3 ±3.7 by lineage): they lose an instinct that was right.
- **Doubt can appear by itself**, enough to open the trap. In the worlds of the ancestors it changes nothing measurable, so this may be drift
  rather than selection: no lineage with doubt and parents drawn at random was run to tell.
- **Attention brings little**: 1.6 ±1.5 and 2.3 ±0.4 more in the worlds of the ancestors where pushes vary, nothing where they do not, and
  nothing in the new worlds over 36,000 steps. With a doubt of 1, bodies with attention do better before reversed pushes (21.6 against 15.9), which was
  not predicted: a lead, not a result. Focus ends between 0.2 and 0.6, no higher than with parents drawn at random (0.66 ±0.29), and alertness near 0.1.

### What this does not show

- That a body can face anything. The new change is one of three I chose, close to the others: reversing something.
- That doubt suits all bodies: one lineage in 8 stays under 5, and its strength is mine.
- That attention is useless. This one only makes the strongest sense stronger. It does not learn what to attend to, and there are only three kinds of
  things to sense.
- That the same holds for bodies of several cells, which learn more slowly.
- That genes and learning beat learning only whenever things vary: that was compared only when pushes never vary.

### Run it again

About 30 minutes on 18 cores. While it runs, `target/varied.html` shows the curves, and bodies in the worlds that are new to them.

```sh
cargo run --release --example varied
```

## 23. Can a body learn which of its senses to listen to?

*Run on 28 December 2026.*

### Question

Experiment 22 had a simple attention: the strongest sense is felt more. Nothing learned what to attend to. In a language model, what counts
depends on the situation, and that is learned. Can a body with many senses learn it too, with local changes only, and is it worth it?

### Setup

One cell on the land of experiment 17, for 60,000 steps. It has 8 senses, and each smells one kind of thing. There are 4 things of each kind.
**At any moment one kind only feeds** (worth 1), and the others do nothing. There are 4 kinds of moments. Each lasts 500 steps, and
the next one is drawn at random. The body feels which moment it is, but nothing says what to smell then. **At half-life all changes**: no
moment keeps its food.

**The gate.** Each kind of moment has a link to each sense. All senses go through one set of links that push, each more or less
according to its link: the one with the strongest link whole, the others less (by the exponential of the difference). At birth all are equal, and the body hears everything. When a reward spreads through the
body, the senses that smelled more than usual just before it get a stronger link from the present moment. Hunger fades these links. No error is computed or
sent back. What is given: that senses may be let through more or less, and that a smell present before a reward is what to listen to. What is learned: which
sense, in which moment, what it takes to walk towards it, and all again after the change.

It is like the attention of language models in that the situation decides what counts, and that all senses share the links that follow. It is far simpler: one
table from moments to senses, no comparison between things, no layers.

| Compared with | |
|---|---|
| All, mixed | The same body without a gate: all senses at once |
| All, own links | Each sense has its own links that push. It does not feel the moment |
| By rote | Its own links for each sense in each moment: it can learn everything, case by case. Those of other moments wait, unchanged |
| Told what to smell | The right sense only, given by hand. I took it for a ceiling: it is not, see the controls |
| Attention, no moment | The gate does not feel the moment |
| Attention, misled | Rewards reach the gate 200 steps late |
| Some, or one, by trial | The gate opens to senses drawn by chance, and a reward keeps what was tried. One was my first idea |
| Attention, long memory | The gate remembers smells four times longer |

Settings were chosen on practice seeds from 780000 to 782015. The gate keeps the same ones everywhere, the best over five meadows.
The rivals without a gate have the best of four rates in each meadow (3 to 24, too high for all mixed with many senses). Gates by trial had fewer settings tried in the final form.

Other meadows: 16 and 32 senses; 16 senses and 16 kinds of moments; **uneven** senses, some up to 4 times stronger and others 4 times weaker; **others harm**
(-0.3 each); **late rewards**, 10 steps after the thing is reached; **short moments** of 100 steps.

### Predictions

Written before the official seeds, after the practices, except the last one: short moments were never tried. Worth per 1,000 steps, over a whole life unless said.

1. With 8 senses, attention does better than all bodies that are not told, by at least 6, and is less than 3 below the one that is told.
2. With 32 senses it still gets at least 15, when all senses mixed fall under half of what they give with 8.
3. With 16 senses and 16 moments it does better than by rote by at least 10, with 100 times fewer links or almost (400 against 36,864).
4. When all changes, it loses at least 7 in the period that follows. In periods 9 and 10 it is less than 2 below what it was in periods 4 and 5.
5. Without the moment, or misled, it loses at least 8.
6. With late rewards it does worse than by rote. A longer memory gains at least 3, but stays at least 5 below the body that is told.
7. With uneven senses, and when others harm, it does better than all bodies that are not told, by at least 2. When others harm it stays at least 4 below
   the one that is told.
8. With short moments it does better than all bodies that are not told, by at least 5.

### Results

64 lives per row, seeds 360000 to 360063. Worth per 1,000 steps. "Attention does better by" compares the same seeds.

With 8 senses:

| Body | Whole life | Periods 4 and 5 | Period 6, all has changed | Periods 9 and 10 | Attention does better by | Links | Used at each step |
|---|---|---|---|---|---|---|---|
| Attention | 19.8 ±0.4 | 23.0 ±0.8 | 11.8 ±1.1 | 23.5 ±0.7 |  | 176 | 152 |
| All, mixed | 10.1 ±0.3 | 10.9 ±0.5 | 11.2 ±0.6 | 10.7 ±0.5 | +9.7 ±0.5 | 144 | 144 |
| All, own links | 8.3 ±0.3 | 9.6 ±0.6 | 7.6 ±0.8 | 9.3 ±0.5 | +11.5 ±0.6 | 1152 | 1152 |
| By rote | 11.5 ±0.3 | 15.3 ±0.6 | 5.1 ±0.6 | 14.5 ±0.7 | +8.3 ±0.5 | 4608 | 1152 |
| Told what to smell | 20.5 ±0.4 | 21.9 ±0.8 | 21.8 ±0.7 | 22.6 ±0.7 | -0.7 ±0.6 | 144 | 144 |
| Attention, no moment | 8.8 ±0.6 | 9.9 ±1.1 | 8.8 ±1.2 | 10.7 ±1.1 | +11.0 ±0.7 | 176 | 152 |
| Attention, misled | 6.1 ±0.3 | 6.6 ±0.5 | 6.5 ±0.8 | 6.2 ±0.5 | +13.7 ±0.5 | 176 | 152 |
| Some, by trial | 11.9 ±0.5 | 14.1 ±0.9 | 10.1 ±0.9 | 14.7 ±0.9 | +7.9 ±0.7 | 176 | 152 |
| One, by trial | 4.2 ±0.6 | 4.9 ±1.3 | 3.1 ±0.6 | 6.0 ±1.3 | +15.6 ±0.7 | 176 | 152 |
| Attention, long memory | 19.1 ±0.3 | 21.2 ±0.6 | 13.8 ±1.0 | 22.4 ±0.6 | +0.6 ±0.5 | 176 | 152 |

In all meadows, over a whole life:

| Meadow | Attention | All, mixed | All, own links | By rote | Told what to smell |
|---|---|---|---|---|---|
| 8 senses | 19.8 ±0.4 | 10.1 ±0.3 | 8.3 ±0.3 | 11.5 ±0.3 | 20.5 ±0.4 |
| 16 senses | 19.5 ±0.6 | 6.5 ±0.4 | 6.6 ±0.3 | 9.7 ±0.3 | 20.5 ±0.3 |
| 32 senses | 18.8 ±0.7 | 3.6 ±0.4 | 5.1 ±0.2 | 7.9 ±0.3 | 20.7 ±0.4 |
| 16 senses, 16 moments | 17.6 ±0.5 | 6.7 ±0.3 | 4.1 ±0.2 | 5.4 ±0.3 | 20.7 ±0.3 |
| Uneven senses | 14.7 ±1.1 | 7.6 ±0.6 | 5.2 ±0.6 | 7.5 ±0.7 | 16.8 ±0.7 |
| Others harm | 5.8 ±1.2 | -0.5 ±0.1 | -0.3 ±0.1 | 3.0 ±0.2 | 14.1 ±0.3 |
| Late rewards | 2.3 ±0.2 | 4.4 ±0.5 | 3.0 ±0.2 | 5.0 ±0.3 | 16.4 ±0.5 |
| Short moments | 20.8 ±0.5 | 10.3 ±0.2 | 7.8 ±0.3 | 12.5 ±0.3 | 23.0 ±0.4 |

With late rewards, attention with a long memory gets 6.9 ±0.7.

**All eight predictions hold.** Seven were written after practices that had shown much the same; the last one, on short moments, had never been tried.

Two were less severe than they look. All mixed falls under half in prediction 2 partly because its rates were too high for 32 senses: with better ones it falls from 11.6
to 6.3, just over half. In prediction 7, the lead over by rote when others harm is 2.8 ±1.2, so it could be under 2.

### Controls added after a review

On the same seeds, with settings chosen on practice seeds from 783000, and no prediction. Worth over a whole life:

| Meadow | Attention | Attention, least 0.1 | Attention, patient | Attention, own links | Mixed, forgets less | Layers, no gate | Told | Told, others at 0.1 |
|---|---|---|---|---|---|---|---|---|
| 8 senses | 19.8 ±0.4 | 22.8 ±0.5 | 19.3 ±0.4 | 13.6 ±0.4 | 11.6 ±0.3 | 12.4 ±0.3 | 20.5 ±0.4 | 24.8 ±0.4 |
| 16 senses | 19.5 ±0.6 | 22.4 ±0.6 | 18.9 ±0.6 | 13.2 ±0.4 | 8.1 ±0.3 | 8.0 ±0.4 | 20.5 ±0.3 | 26.3 ±0.4 |
| 32 senses | 18.8 ±0.7 | 21.0 ±0.7 | 18.1 ±0.7 | 12.8 ±0.4 | 6.3 ±0.3 | not run | 20.7 ±0.4 | 25.9 ±0.4 |
| 16 senses, 16 moments | 17.6 ±0.5 | 20.6 ±0.6 | 16.5 ±0.6 | 6.7 ±0.3 | 8.0 ±0.3 | 7.0 ±0.3 | 20.7 ±0.3 | 25.8 ±0.3 |
| Uneven senses | 14.7 ±1.1 | 16.9 ±1.2 | 13.5 ±1.0 | 7.1 ±0.7 | 9.6 ±0.6 | 8.1 ±0.8 | 16.8 ±0.7 | 21.1 ±0.9 |
| Others harm | 5.8 ±1.2 | 5.0 ±0.9 | 3.7 ±1.1 | 3.1 ±0.6 | -0.3 ±0.0 | -0.4 ±0.1 | 14.1 ±0.3 | 11.0 ±0.4 |
| Late rewards | 2.3 ±0.2 | 2.4 ±0.2 | 9.9 ±0.7 | 1.7 ±0.1 | 6.3 ±0.6 | 4.9 ±0.6 | 16.4 ±0.5 | 17.8 ±0.8 |
| Short moments | 20.8 ±0.5 | 22.3 ±0.5 | 20.4 ±0.4 | 14.5 ±0.4 | 11.7 ±0.2 | 11.8 ±0.4 | 23.0 ±0.4 | 25.1 ±0.3 |

- **Least 0.1**: the gate never closes a sense under a tenth.
- **Patient**: it learns three times slower and remembers smells four times longer.
- **Own links**: a gate too, but behind it each sense has its own links that push. They learn at the same rate in all meadows, the best over them.
- **Forgets less**: mixed, with links that fade three times slower, and lower rates where there are many senses.
- **Layers**: no gate, but links shared by all senses, links for each sense, and links for each sense in each moment, all at once.
- **Told, others at 0.1**: the right sense by hand, and a tenth of the others.

What this shows:

- **A body can learn what to listen to, moment by moment.** It does about as well as one given the right sense and nothing else (19.8 against 20.5 with 8 senses), and far better than
  all those without a gate: 8.3 to 12.4.
- **The more senses, the more it is worth.** From 8 to 32 senses attention goes from 19.8 to 18.8, the best mixed body from 11.6 to 6.3, and by rote from 11.5 to 7.9.
- **It is better not to close the other senses.** With a tenth of them the body that is told goes from 20.5 to 24.8, and the one that learns from 19.8 to 22.8. Perhaps other things draw it
  across the land when no food is near: I did not test why. When others harm, it costs the body
  that is told 3.1 and brings nothing to the one that learns. With late rewards it brings nothing to the one that learns either.
- **It needs few links**: 176 against 4,608 by rote with 8 senses and 4 moments, 400 against 36,864 with 16 and 16. A sense or a moment more adds
  a few links to the gate, not a new way to walk. On one core, land included, a life with 8 senses runs at about 930,000 steps per second, against 610,000 by rote.
- **It learns again when all changes**, without being told. In the period that follows it falls to 11.8, about what a body that hears everything gets, then comes back whole
  (23.5).
- **Sharing the walk counts too.** With a gate but own links behind it, a body gets 13.6 rather than 19.8, and falls to 5.7 after the change, perhaps because it walks badly towards what it seldom followed.
- **It must feel the moment.** Without it, it gets 8.8, a little less than with no gate. Misled, it gets 6.1, much less.
- **Late rewards ask for another setting.** With the usual one, it gets 2.3 when rewards come 10 steps late, less than all those without a gate. A patient gate gets 9.9, more than all bodies that are
  not told, and loses about 1 or less in the other meadows, 2 when others harm. It stays far below the 16.4 of the body that is told.
- **Trying by chance does not do as well** with the settings I tried: 11.9 if several senses may open, 4.2 if only one may. The last one opens to the right sense a third of the time only, and
  lives differ a lot. I did not look for the cause.

### What this does not show

- That it finds what matters when that is not what smells strong before a reward. This is given, and it is most of the trick.
- That it copes well with harm. When all that does not feed harms, it gets 5.8 against 14.1 when told, and lives differ a lot.
- That it understands. It learns a table from moments to senses. It cannot guess what to listen to in a moment it has never lived, or compare things with each other, as language
  models do.
- That the moment can be anything: here the body feels it without error, among 4 to 16 that are given.
- That no body without a gate could do as well: I tried those above.

### Run it again

About 80 seconds on 18 cores. It writes `target/attention.html`, where a body with attention and one that hears all live side by side.

```sh
cargo run --release --example attention
```

## 24. Can the cells of a body learn to talk, and whom to listen to?

*Run on 28 December 2026.*

### Question

In experiment 18 two cells learned to talk, one to the other. In experiment 23 one cell learned which of its senses to listen to. Can the
cells of a larger body learn both at once: what to say, and whom to listen to? Do they come to speak alike? What is left when cells die or fall sick?

### Setup

The land and the moments of experiment 23: 8 kinds of things, 4 of each, 4 kinds of moments of 500 steps, and **one kind only feeds in each moment**.
Lives last 120,000 steps and nobody starves.

A body has 4, 8 or 16 cells. With 8, each smells one kind only. With 4, each smells two; with 16, each kind is smelled by two cells. At each step a cell:

1. **speaks**: which of its 12 compounds release a packet depends on what it smells, through links that it learns. It speaks louder when the smell is
   stronger (given);
2. **listens** to all cells, itself included, more or less: the gate of experiment 23, from moments to cells instead of senses. It never closes under a tenth;
3. **pushes** the body, through links that it learns too. It hears all cells through the same links, its **ears**, as if they were one.

| Given | Learned |
|---|---|
| Who smells what, and which moment it is | What to say |
| That a voice is as loud as the smell | Whom to listen to in each moment |
| That a cell louder than usual just before a meal is one to listen to | What a packet means: where to push |
| **The echo**: a cell learns to speak only as much as it is listened to | |
| One reward for all cells, when the body eats | |

All cells hear the same and receive the same reward, so **all learn to listen to the same ones**: a body of 8 cells has 8 identical gates, not 8 opinions. I expected
otherwise when I proposed this experiment.

Compared with: cells that **hear all** alike; cells that are **told** whom to listen to (the others at a tenth); each hears only itself; voices that stay as they were born;
no echo; smells passed on as they are, with nothing to learn to say; **ears apart** (each cell has other links for each cell it hears); and the single cell of
experiment 23, with all the senses.

At half-life, one of these may happen:

- **foods change**: each moment gets another food, that never fed before;
- **voices are exchanged** among the four cells that smell what feeds, or replaced by those of **strangers**: the cells with the same role in another body, as old;
- in a body of 16, one cell of each pair **dies** (it says nothing and does not push) or **falls sick** (it says anything, as loud as it can).

To know what repairs a body, some stop learning at half-life whom to listen to, or everything.

Settings were chosen on practice seeds from 790000 to 797015. Cells that hear all have rates of their own, the best of about 20 settings. With ears apart and all heard, voices keep the usual rate.

### Predictions

Written before the official seeds, after practices that showed much the same, except the last one, never tried. Meals per 1,000 steps. "Before" is
periods 4 and 5, "after" is period 6, "at the end" periods 9 and 10.

1. With 4, 8 and 16 cells, the body that learns whom to listen to gets at least twice what the one that hears all gets, and is less than 3 below the one that is told, over a whole life.
2. More cells do not help much: 16 cells get less than 3 more than 8. One cell with all the senses does at least as well as 8 cells, before half-life.
3. Without the echo a body loses at least 3. With voices as born, or if each hears itself, it gets less than 6.
4. When foods change, it falls under 10, then ends less than 3 below what it got before. If it no longer learns whom to listen to, it ends under 6.
5. **A common language.** Voices exchanged and nothing learned any more: with shared ears, it keeps at least 85% of what it gets if nothing happens (after and at the end). With ears
   apart, less than 35%.
6. **A dialect.** With the voices of strangers and nothing learned any more, it keeps less than 30%.
7. When half of 16 cells die, it falls by at least 5, then ends less than 3 below what it got before. It is not by listening to others: if it stops learning whom to listen to, it ends as well,
   within 3. If it stops learning everything, it ends at least 8 lower.
8. When half fall sick, whom to listen to matters: if it stops learning it, it ends at least 2 lower.
9. Never tried: with 16 cells, voices exchanged and nothing learned any more, it keeps at least 85% too.

### Results

32 lives per row, seeds 370000 to 370031. Meals per 1,000 steps, with 95% margins.

| Body | Whole life | Before (4 and 5) | After (6) | End (9 and 10) | Links |
|---|---|---|---|---|---|
| **4 cells, learned** | 20.4 ±0.8 | 21.5 ±1.5 | 23.7 ±1.2 | 24.8 ±1.3 | 1,792 |
| 4 cells, hear all | 9.3 ±0.3 | 9.5 ±0.6 | 10.7 ±0.7 | 11.6 ±0.5 | 1,728 |
| 4 cells, told | 21.7 ±0.5 | 23.4 ±0.8 | 24.5 ±0.7 | 24.5 ±0.6 | 1,728 |
| **8 cells, learned** | 23.7 ±0.6 | 26.0 ±0.9 | 26.9 ±0.9 | 28.2 ±0.7 | 2,560 |
| 8 cells, hear all | 8.5 ±0.5 | 8.6 ±0.7 | 9.5 ±0.8 | 10.9 ±0.6 | 2,304 |
| 8 cells, told | 24.0 ±0.5 | 26.2 ±0.9 | 26.6 ±0.7 | 26.6 ±0.7 | 2,304 |
| **16 cells, learned** | 22.8 ±0.5 | 25.0 ±0.9 | 26.3 ±1.1 | 27.1 ±0.8 | 5,632 |
| 16 cells, hear all | 8.7 ±0.4 | 9.0 ±0.6 | 9.8 ±0.7 | 10.7 ±0.7 | 4,608 |
| 16 cells, told | 24.3 ±0.6 | 25.9 ±1.3 | 27.4 ±1.3 | 27.1 ±0.9 | 4,608 |
| One cell, all senses, attention | – | 27.3 ±0.7 | – | – | 176 |

Nothing happens at half-life in these rows, except for the single cell, whose foods change: only what comes before can be compared. See the controls for a whole life.

What counts, with 8 cells, over a whole life (23.7 with everything):

| | |
|---|---|
| Each hears itself | 3.1 ±0.1 |
| Voices as born | 4.2 ±0.5 |
| Hear all, ears apart | 11.6 ±0.3 |
| No echo | 18.9 ±0.9 |
| Smells passed on, nothing to learn to say | 32.9 ±0.5 |

What happens at half-life:

| | Before | After | End |
|---|---|---|---|
| **8 cells, foods change** | 26.0 ±0.9 | 6.1 ±0.7 | 25.5 ±1.4 |
| Hear all | 8.6 ±0.7 | 5.3 ±0.6 | 9.5 ±0.8 |
| Told whom to listen to | 26.2 ±0.9 | 13.8 ±1.6 | 27.2 ±0.9 |
| No longer learns whom to listen to | 26.0 ±0.9 | 4.7 ±0.2 | 3.9 ±0.2 |
| **16 cells, half of them die** | 25.0 ±0.9 | 17.3 ±2.2 | 25.0 ±1.3 |
| Hear all | 9.0 ±0.6 | 6.5 ±0.7 | 9.8 ±0.6 |
| No longer learns whom to listen to | 25.0 ±0.9 | 16.6 ±2.3 | 24.8 ±1.3 |
| No longer learns anything | 25.0 ±0.9 | 12.6 ±2.2 | 11.9 ±2.2 |
| **16 cells, half of them fall sick** | 25.0 ±0.9 | 19.5 ±1.6 | 25.4 ±0.7 |
| Hear all | 9.0 ±0.6 | 6.7 ±0.5 | 7.7 ±0.5 |
| No longer learns whom to listen to | 25.0 ±0.9 | 16.8 ±1.4 | 20.9 ±0.8 |
| No longer learns anything | 25.0 ±0.9 | 14.2 ±1.6 | 14.3 ±1.7 |

Do cells speak the same language? Nothing is learned any more after half-life, unless said:

| | Before | After | End |
|---|---|---|---|
| 8 cells, nothing happens | 26.0 ±0.9 | 26.9 ±1.2 | 27.0 ±1.2 |
| **Voices exchanged in the body** | 26.0 ±0.9 | 26.4 ±1.5 | 27.0 ±1.4 |
| **Voices of strangers** | 26.0 ±0.9 | 4.1 ±1.3 | 3.8 ±1.2 |
| Voices of strangers, still learns | 26.0 ±0.9 | 8.1 ±2.3 | 24.7 ±1.3 |
| Ears apart, nothing happens | 27.1 ±0.7 | 27.2 ±0.8 | 27.5 ±0.8 |
| Ears apart, voices exchanged | 27.1 ±0.7 | 3.3 ±1.0 | 3.4 ±0.8 |
| Ears apart, voices exchanged, still learns | 27.1 ±0.7 | 6.8 ±1.7 | 25.7 ±1.0 |
| 16 cells, nothing happens | 25.0 ±0.9 | 25.4 ±1.4 | 25.6 ±1.6 |
| 16 cells, voices exchanged | 25.0 ±0.9 | 23.5 ±1.7 | 24.0 ±1.5 |

**All nine predictions hold.** Eight were written after practices that had shown much the same; the ninth had never been tried. In the ninth, one cell only of each pair
exchanges its voice (see below).

### Controls added after a review

No prediction. Same seeds, with settings chosen on other ones (from 921000). Meals per 1,000 steps:

| | Whole life | Before | After | End | Links |
|---|---|---|---|---|---|
| 8 cells, learned (as above) | 23.7 ±0.6 | 26.0 ±0.9 | 26.9 ±0.9 | 28.2 ±0.7 | 2,560 |
| By rote, voices at rate 9 | 17.2 ±0.4 | 18.8 ±0.7 | 19.9 ±0.7 | 21.0 ±0.6 | 41,472 |
| By rote, voices at rate 6 | 16.1 ±0.3 | 16.2 ±0.6 | 19.0 ±0.7 | 21.5 ±0.5 | 41,472 |
| One cell, all senses, attention | 26.9 ±0.5 | 27.3 ±0.7 | 28.2 ±1.1 | 28.3 ±0.8 | 176 |
| The same, better settings | 28.2 ±0.6 | 30.4 ±0.8 | 31.0 ±1.0 | 30.3 ±0.6 | 176 |
| Smells passed on, 1 cell pushes | 27.2 ±0.5 | 29.2 ±0.8 | 29.1 ±0.9 | 29.1 ±0.8 | 1,408 |
| Smells passed on, 2 push | 30.3 ±0.6 | 31.7 ±0.9 | 31.8 ±0.9 | 31.9 ±0.8 | 1,408 |
| Smells passed on, 4 push | 32.4 ±0.4 | 33.8 ±0.6 | 34.2 ±0.9 | 34.4 ±0.7 | 1,408 |
| Smells passed on, all 8 push (as above) | 32.9 ±0.5 | 34.5 ±0.6 | 34.9 ±1.0 | 34.5 ±0.7 | 1,408 |

- **By rote**: no gate, but the body feels the moment. Each cell speaks, and hears each other cell, through links of their own for each moment. Cells that hear all alike
  do not feel the moment, so they could not know what feeds, whatever their settings.

Nothing is learned any more after half-life:

| | Before | After | End |
|---|---|---|---|
| 8 cells, voices and ears of strangers | 26.0 ±0.9 | 25.8 ±1.2 | 26.2 ±1.0 |
| 16 cells, both cells of each pair exchange their voices | 25.0 ±0.9 | 25.2 ±1.7 | 25.8 ±1.3 |

How alike are the four voices that matter, at the end, from -1 to 1? **As said** compares packets. **As heard** compares which way the body is pushed for a thing on a given side.

| | As said | As heard |
|---|---|---|
| 8 cells | 0.22 | 0.82 |
| 16 cells | 0.11 | 0.51 |

What this shows:

- **Cells can learn what to say and whom to listen to at the same time**, from nothing but shared meals. With 8 cells they do about as well as if told whom to listen to (23.7 against 24.0; with 4 and 16,
  a little less). They do more than twice as well as cells that hear all alike, but these do not feel the moment. Against the best rival without a gate that does, by rote, the lead is
  about 1.4 times, with 16 times fewer links.
- **In a body of 8, cells come to speak one language, and each body has its own.** Any of the four cells can speak in the place of another at no loss. The same cells of another body are not understood, unless
  they come with their ears.
- **With 8 cells, the words differ, not what they mean**: the packets are little alike, but the same ears make them mean the same.
- **It is because they share ears.** If each cell is heard through other links, each has a private code, the body does as well or slightly better, with four times more links, and an exchange ruins it.
  The common language is thus imposed by how the body is built, not agreed on.
- **With 16 cells, the two of a pair speak together.** If one of each pair exchanges its voice, the body loses a little: about 2 on these seeds, 2.6 to 2.8 on the 64 lives of the review. If both do, it loses nothing.
- **The echo helps**: without it, the body loses 4.8.
- **After a change of food, listening again to the right cells is what counts**: cells that no longer learn it never recover. The new ones must also learn to speak: even told whom to listen to,
  the body first falls by half.
- **When half the cells die, the body heals, but not by listening to others**: the gate makes no difference. If nothing is learned, it does not heal. In the review (32 lives), silence alone and no longer
  pushing alone each explained about half of the fall. When half fall sick, whom to listen to matters: learning it brings 4.5 meals out of 25.

What does not go as hoped:

- **A single cell that smells everything does better**, by 3 to 4.5 meals over a whole life, with 14 times fewer links and four times as many steps per second.
- **Several cells that push do help**, by about 6 meals, when smells are passed on as they are. **But learning to talk costs more than that**: about 9. It must be worth it: here one cell can smell everything,
  so there is no need to talk.
- **Going from 8 to 16 cells brings nothing.** Going from 4 to 8 brings 3.

### What this does not show

- That each cell chooses for itself: all hear and receive the same, so all choose the same.
- A language as we mean it. Each voice says one thing, where to go, and packets are not combined.
- That cells find who smells what, that a voice should be loud when the smell is strong, or the echo: these are given.
- That bodies would survive this: nobody starves here, and learning takes about 30,000 steps.

### Run it again

About 2 minutes on 18 cores. It writes `target/listening.html`, where a body that learns whom to listen to and one that hears all live side by side.

```sh
cargo run --release --example listening
```

## 25. Can cells with different jobs each learn whom to listen to?

*Run on 28 December 2026.*

### Question

In experiment 24 all cells ended up listening to the same ones, because all did the same job, heard the same and got the same reward. Here cells have different jobs, and
the body needs both. Does each learn to listen to what its own job needs? Can a cell change job when others die?

### Setup

The land and moments of experiments 23 and 24: 8 kinds of things, 4 of each, 4 kinds of moments of 500 steps, and one kind only feeds in each moment. Lives last 160,000 steps and nobody starves.

- 12 cells **sense**: 8 **noses**, each for one kind of thing, and 4 **tongues**, each for one thing about whatever is the nearest. They pass on what they sense as it is: nobody learns to talk here.
- **Legs** push the body.
- **Mouths** hold what comes, in one of two ways, by vote. In each kind of moment one tongue only tells the right way. A food held badly is lost and does not feed.

So legs need the nose of what feeds now, and mouths need the tongue that tells how to hold it. The other 10 senses are noise, and so is the sense of the other job, or nearly: a tongue tells a leg nothing about where to go.

Each cell has a gate, from moments to senses. Two things change it, by the same rule for all cells:

- **Loudness**: a sense louder than usual just before a reward is listened to more, as in experiments 23 and 24. Here a reward is a meal, plus the surprise below: spilling food makes it negative, and what was loud is then listened to less.
- **Influence**: after a good surprise, a sense that pushed this cell to do what it did is listened to more; after a bad surprise, less. A surprise is an outcome better or worse than the usual one.
  This counts a sense hardly listened to as if it were heard in full: it is how much opening to it would have helped.

Loudness is the same for all cells. Influence is not: it depends on what each cell does and on its own links.

| Given | Learned |
|---|---|
| Who smells or tastes what, and which moment it is | Whom to listen to in each moment, by each cell |
| Which cells are legs and which are mouths | Where to push, how to hold |
| The two rules above, and that a reward is worth more when it is a surprise | |
| That legs and mouths do not learn their acts at the same speed | |
| One outcome for all cells: nobody is told whose fault it was | |

Compared with: **one choice for all** (a single gate for the body, which all cells teach); cells that are **told** what their job needs, or are all told the same two senses; cells that **hear all** alike; and
cells that learn **by rote**, with no gate but links of their own for each sense in each moment. A single cell cannot live here, by construction: the same 12 compounds cannot both push and hold. The nearest to it is one leg and one mouth that share one choice.

At half-life, one of these may happen:

- **foods and tongues change**: each moment gets a food that never fed before, and another tongue;
- **all mouths die, and half the legs become mouths**. Either they keep all they have learned, or newborn cells take their place.

Settings were chosen on practice seeds from 800000 to 820023, those of the rivals too. The first ones, chosen on 9 lives, did worse on others: the last ones were chosen on 24 lives in three situations, for the cells that choose for themselves only.

### Predictions

Written before the official seeds, after a rehearsal on other seeds (830000 to 830031) that showed much the same, except the last one, never tried. Foods held well per 1,000 steps. "Before" is
periods 4 and 5, "after" is period 6, "at the end" periods 9 and 10.

1. **Different groups appear.** At the end, at least 95% of legs listen more to the nose than to the tongue. Mouths do less well: between 50% and 75% listen more to the tongue than to the nose. With one choice for all, under 5% of mouths do.
2. Cells that choose for themselves end at least 1.5 times higher than with one choice for all, but 3 to 8 below those that are told.
3. With one choice for all, foods are held no better than by chance: 45% to 55%. With a choice of their own, at least 88%.
4. Both rules are needed: with loudness only, or influence only, the body ends under 60% of what it gets with both.
5. By rote, a body ends 2 to 8 lower, with 29 times more links. When foods and tongues change, it ends under half of what it got before; cells that choose for themselves end at least as high as before.
6. More cells make a life better up to 4 + 4, not beyond: over a whole life 1 + 1 gets at least 4 less than 4 + 4, and 8 + 8 gets no more than 2 more.
7. **A cell can change job, but what it has learned gets in the way**: legs that become mouths end lower than newborns do, by at least 2, and less than 8 below what the body got before.
8. Never tried: with 8 + 8 cells too, legs that become mouths end lower than newborns do.

### Results

32 lives per row, seeds 380000 to 380031. Foods held well per 1,000 steps, with 95% margins. "Held well" is their share among foods reached, at the end. "Legs on nose" is the
share of legs that listen more, in the last period, to the nose of what feeds than to the tongue that tells how to hold it, and "mouths on tongue" the reverse.

| Body | Whole life | Before (4 and 5) | After (6) | End (9 and 10) | Held well | Legs on nose | Mouths on tongue | Links |
|---|---|---|---|---|---|---|---|---|
| **4 + 4, each its own choice** | 21.3 ±1.4 | 23.8 ±2.4 | 26.2 ±2.0 | 27.6 ±0.9 | 93% | 100% | 58% | 1,920 |
| 4 + 4, told, each its own | 30.6 ±0.4 | 32.4 ±0.5 | 32.6 ±0.8 | 33.5 ±0.5 | 97% | 100% | 100% | 1,152 |
| 4 + 4, one choice for all | 13.2 ±1.0 | 14.1 ±1.3 | 14.6 ±1.2 | 15.8 ±0.9 | 50% | 100% | 0% | 1,248 |
| 4 + 4, told, the same for all | 22.0 ±0.3 | 23.9 ±0.5 | 24.5 ±0.8 | 24.8 ±0.4 | 95% | – | – | 1,152 |
| 4 + 4, hear all | 2.1 ±0.3 | 2.0 ±0.5 | 2.6 ±0.6 | 2.3 ±0.6 | 60% | – | – | 1,152 |
| 4 + 4, by rote | 16.4 ±0.6 | 16.0 ±0.9 | 20.2 ±0.9 | 23.8 ±0.5 | 96% | – | – | 55,296 |
| 1 + 1, each its own choice | 15.2 ±2.7 | 15.8 ±3.7 | 19.4 ±4.1 | 23.0 ±3.4 | 95% | 94% | 97% | 480 |
| 1 + 1, told | 24.7 ±0.4 | 27.1 ±0.7 | 27.5 ±0.8 | 27.8 ±0.6 | 97% | 100% | 100% | 288 |
| 1 + 1, one choice for all | 7.6 ±1.0 | 8.1 ±1.5 | 8.3 ±1.5 | 10.3 ±0.9 | 48% | 100% | 0% | 384 |
| 2 + 2, each its own choice | 18.6 ±2.2 | 19.1 ±3.6 | 22.7 ±3.4 | 26.9 ±1.4 | 94% | 100% | 69% | 960 |
| 2 + 2, told | 28.9 ±0.4 | 30.7 ±0.7 | 30.7 ±0.9 | 31.9 ±0.7 | 97% | 100% | 100% | 576 |
| 2 + 2, one choice for all | 10.3 ±1.1 | 10.5 ±1.6 | 12.4 ±1.5 | 13.4 ±1.1 | 49% | 97% | 3% | 672 |
| 8 + 8, each its own choice | 20.5 ±1.6 | 20.9 ±2.7 | 24.9 ±2.2 | 27.9 ±0.9 | 92% | 99% | 44% | 3,840 |
| 8 + 8, told | 31.5 ±0.4 | 33.1 ±0.6 | 33.7 ±0.8 | 34.2 ±0.5 | 97% | 100% | 100% | 2,304 |
| 8 + 8, one choice for all | 14.2 ±0.6 | 15.6 ±0.8 | 15.8 ±0.5 | 16.5 ±0.4 | 51% | 100% | 0% | 2,400 |

Cells that hear all alike do not feel the moment: they could not know what feeds, whatever their settings.

What counts, with 4 + 4 cells that each make their own choice:

| Body | Whole life | Before (4 and 5) | After (6) | End (9 and 10) | Held well | Legs on nose | Mouths on tongue | Links |
|---|---|---|---|---|---|---|---|---|
| Loudness only | 12.6 ±0.9 | 13.0 ±1.5 | 14.6 ±1.2 | 15.5 ±0.5 | 50% | 100% | 0% | 1,920 |
| Influence only | 3.1 ±0.4 | 2.9 ±0.6 | 3.5 ±0.8 | 3.8 ±0.5 | 66% | 38% | 82% | 1,920 |
| Influence learned from rewards (meal plus surprise), not from surprises alone | 12.9 ±1.2 | 12.1 ±2.3 | 16.4 ±1.9 | 19.4 ±1.7 | 83% | 96% | 58% | 1,920 |
| Legs and mouths learn their acts at the same speed | 18.3 ±1.1 | 18.3 ±1.9 | 22.3 ±1.6 | 26.6 ±0.9 | 92% | 99% | 45% | 1,920 |

The third row keeps the strength of influence that was tuned for surprises alone: see the controls below.

What happens at half-life:

| Body | Whole life | Before (4 and 5) | After (6) | End (9 and 10) | Held well | Legs on nose | Mouths on tongue | Links |
|---|---|---|---|---|---|---|---|---|
| **Foods and tongues change**, each its own choice | 17.2 ±1.2 | 23.8 ±2.4 | 5.5 ±0.9 | 25.3 ±1.4 | 88% | 100% | 44% | 1,920 |
| Told | 30.6 ±0.5 | 32.4 ±0.5 | 32.9 ±0.6 | 33.4 ±0.8 | 97% | 100% | 100% | 1,152 |
| One choice for all | 12.3 ±0.9 | 14.1 ±1.3 | 8.4 ±0.9 | 15.4 ±0.4 | 51% | 100% | 0% | 1,248 |
| By rote | 6.5 ±0.4 | 16.0 ±0.9 | 1.8 ±0.1 | 3.3 ±0.3 | 55% | – | – | 55,296 |
| By rote, forgets more | 7.5 ±0.4 | 14.6 ±1.0 | 1.7 ±0.2 | 9.2 ±0.8 | 86% | – | – | 55,296 |
| **Mouths die, 2 legs become mouths** with what they learned | 14.8 ±1.4 | 23.8 ±2.4 | 7.7 ±1.6 | 18.9 ±2.7 | 78% | 98% | 52% | 1,920 |
| 2 newborn mouths instead | 17.0 ±1.4 | 23.8 ±2.4 | 7.9 ±1.8 | 24.5 ±2.5 | 92% | 100% | 73% | 1,920 |
| Told, with what they learned | 28.7 ±0.5 | 32.4 ±0.5 | 25.2 ±1.6 | 31.4 ±0.7 | 97% | 100% | 100% | 1,152 |
| 8 + 8, 4 legs become mouths with what they learned | 15.1 ±1.4 | 20.9 ±2.7 | 9.4 ±1.5 | 20.9 ±1.6 | 73% | 100% | 25% | 3,840 |
| 8 + 8, 4 newborn mouths instead | 17.8 ±1.3 | 20.9 ±2.7 | 11.5 ±1.5 | 27.0 ±1.1 | 91% | 100% | 53% | 3,840 |

**Seven of the eight predictions hold, and the fifth only in part.** By rote, the body that forgets little ends at 3.3 after a change, but the one that forgets more ends at 9.2, over half of the 14.6 it got before.
The rehearsal showed it already: I worded it badly. The eighth, never tried, holds.

### Controls added after a review

No prediction. Same seeds. The review suggested them after trying them on these seeds and on others (from 840000).

| Body | Whole life | Before (4 and 5) | After (6) | End (9 and 10) |
|---|---|---|---|---|
| Influence learned from rewards, four times weaker | 18.7 ±1.1 | 17.5 ±1.7 | 22.6 ±1.7 | 27.5 ±0.9 |
| Mouths die: 2 legs become mouths with new acts and their old choice | 16.2 ±1.6 | 23.8 ±2.4 | 6.7 ±1.8 | 23.9 ±2.6 |
| With a new choice and their old acts | 14.8 ±1.6 | 23.8 ±2.4 | 8.2 ±1.7 | 19.1 ±2.9 |
| Told whom to listen to, 2 newborn mouths instead | 28.6 ±0.5 | 32.4 ±0.5 | 23.2 ±2.1 | 31.2 ±0.6 |

Lives twice as long, where the event comes after period 10:

| | 9 and 10 | 11 and 12 | 13 and 14 | 15 and 16 | 17 and 18 | 19 and 20 |
|---|---|---|---|---|---|---|
| Foods and tongues change, each its own choice | 27.6 ±0.9 | 11.0 ±1.0 | 24.3 ±1.3 | 26.8 ±1.8 | 27.3 ±1.0 | 28.3 ±0.7 |
| By rote, forgets more | 21.8 ±0.5 | 2.1 ±0.2 | 5.2 ±0.5 | 12.3 ±0.9 | 17.0 ±0.9 | 20.1 ±0.7 |
| Mouths die, legs become mouths with what they learned | 27.6 ±0.9 | 10.7 ±1.4 | 16.2 ±2.0 | 22.4 ±2.0 | 26.5 ±1.2 | 27.6 ±0.6 |
| Newborn mouths instead | 27.6 ±0.9 | 14.9 ±2.0 | 23.2 ±2.2 | 26.0 ±1.5 | 27.4 ±1.0 | 28.1 ±0.7 |

What this shows:

- **Different groups appear, though nobody is told its group nor whose fault a failure was.** All legs listen more to the nose, and just over half of the mouths listen more to the tongue. With one choice for the whole body, all follow the nose,
  and foods are held by chance.
- **To have a choice of one's own is what counts here**: 27.6 at the end, against 15.8 with one choice for all. It even ends higher than a body told the two right senses, but the same for all (24.8): each job gains by not hearing what serves the other.
- **It takes both rules.** Loudness finds what is good for the body, and cannot tell a leg from a mouth. Influence can, but alone it hardly starts, probably because a body that seldom eats has few good surprises.
- **It learns again when all changes**, from 5.5 to 25.3. Learning by rote stays about 4 lower as long as nothing changes (23.8), with 29 times more links, and
  comes back much more slowly to what it got in periods 4 and 5: about 100,000 steps, and only with the setting that forgets more, against about 50,000.
- **A cell can change job.** After all mouths die, legs that become mouths bring the body from 7.7 back to 18.9, and to 27.6 if it lives longer: all that it had.

What does not go as hoped:

- **What a cell has learned slows it down in its new job.** Newborns learn faster: 24.5 against 18.9 after 80,000 steps, and 27.0 against 20.9 with 8 + 8. After 160,000 steps they are alike (tried with 4 + 4 only). What it had learned to do
  seems to blame more than whom it listened to: new acts are enough to do about as well as newborns (23.9), a new choice is not (19.1). If told whom to listen to, old acts cost nothing.
- **Mouths choose badly**: only 58% listen more to the tongue than to the nose. Once foods are held well there are few surprises left, which may be why they stop there. The body stays 6 below one that is told.
- **It is slow**: about 100,000 steps to reach its best, against about 30,000 for a body that is told.
- **More than 4 + 4 cells bring nothing**, and at the end 2 + 2 do as well.
- **Settings are delicate.** On practice seeds, others that looked as good on 9 lives left some bodies that never learned.

### What this does not show

- That a body beats a single cell: a cell that can push and hold at once does not exist here, by construction.
- That influence must be learned from surprises alone: learned from rewards, and four times weaker, it ends as high, only more slowly.
- That cells find their job: which are legs and which are mouths is given, and so is the change of job.
- That it would work if cells also had to learn what to say, as in experiment 24: here senses are passed on as they are.
- That bodies would survive this: nobody starves here.

### Run it again

About 4 minutes on 18 cores. It writes `target/jobs.html` at once, where a body whose cells each choose and one with a single choice live side by side; the results fill in there as they come.

```sh
cargo run --release --example jobs
```

## 26. What is a learned body worth once saved and woken up elsewhere?

*Run on 28 December 2026.*

### Question

Until now all that bodies learned since experiment 17 was lost when the program stopped. Can a body be saved and go on as if nothing had happened? And is what it learned on one land worth anything on another?

### Setup

The body of experiment 25: 4 legs and 4 mouths, each with a choice of its own. A body learns for 160,000 steps and is saved in a database: its links and what they remember, its choices, its hunger, its land, and
where chance stands. The database is closed, opened again, and the body woken up.

Then it is moved to a land where none of them lived, for 80,000 more steps. Things are elsewhere. Either **the same kinds** feed in the same moments, and the same tongues tell how to hold them, or
these **meanings are drawn again**. The body keeps all it learned, or only **what its cells learned to do** (their links), or only **whom they listen to** (their gates). What it does not keep is as in a newborn.

A newborn lives on the same land, with the same things at the start.

### Predictions

Written after a rehearsal on other seeds (850000 to 850031) that showed much the same. Foods held well per 1,000 steps.

1. Every body woken up lives the next 20,000 steps exactly as if it had never stopped.
2. Where meanings are the same, a woken body gets at least 22 from the first 4,000 steps; a newborn gets less than 3.
3. Where meanings are others, a woken body still gets at least 4 more than a newborn over the 80,000 steps.
4. There, what cells learned to do is what serves: with it alone, a body does at least as well as with all it learned, within 1. With its choices alone, it does worse than a newborn.

By mistake, a first run on the seeds meant to be official (390000 to 390031) came before these predictions were committed. It does not count: the results below come from fresh seeds, and the predictions were not changed in between.

### Results

32 bodies, seeds 395000 to 395031, on lands of seeds 396000 to 396031. Foods held well per 1,000 steps, with 95% margins, by steps after waking up.

| | 1 to 4,000 | 1 to 20,000 | 20,001 to 40,000 | 60,001 to 80,000 | All | More than a newborn |
|---|---|---|---|---|---|---|
| Newborn | 1.5 ±0.4 | 4.4 ±1.1 | 11.3 ±2.4 | 24.9 ±1.7 | 14.7 ±1.7 | |
| **Same meanings**, woken with all it learned | 27.7 ±2.4 | 27.4 ±1.9 | 26.8 ±1.8 | 27.4 ±1.8 | 27.2 ±1.8 | +12.5 ±2.8 |
| **Other meanings**, woken with all it learned | 4.7 ±1.5 | 8.5 ±1.3 | 18.3 ±1.8 | 27.2 ±1.3 | 19.5 ±1.3 | +4.8 ±2.2 |
| Other meanings, keeps only what it can do | 7.5 ±2.0 | 13.3 ±1.7 | 21.9 ±1.8 | 27.2 ±1.0 | 22.0 ±1.3 | +7.3 ±2.2 |
| Other meanings, keeps only whom it listens to | 1.2 ±0.5 | 2.5 ±0.8 | 8.9 ±2.3 | 20.4 ±3.0 | 11.9 ±2.2 | -2.8 ±2.7 |

All 32 lived the next 20,000 steps exactly as if they had never stopped. A body takes about 62 KB, is handed over and written in less than 1 ms, and read again in less than 1 ms.

**The last row was corrected after a review.** A body that kept only its choices also kept what it expected of a food, so its newborn cells were disappointed by nearly all they got. That alone cost most of what the row first showed: 7.2, or 7.5 less than a newborn. What a body expects now goes with what it can do. The other rows are not changed by it.

As the code had changed, 96 more bodies were tried on fresh seeds (410000 to 410095), all steps together:

| | All | More than a newborn |
|---|---|---|
| Newborn | 12.2 ±1.2 | |
| Same meanings, woken with all it learned | 28.2 ±0.3 | +16.1 ±1.2 |
| Other meanings, woken with all it learned | 19.4 ±0.6 | +7.2 ±1.3 |
| Other meanings, keeps only what it can do | 22.5 ±0.5 | +10.4 ±1.3 |
| Other meanings, keeps only whom it listens to | 10.7 ±1.1 | -1.5 ±1.6 |

**Predictions 1 to 3 hold, and the first half of the fourth.** Its second half is not shown: with its choices alone, a body does no better than a newborn, but the 96 fresh bodies do not say clearly that it does worse.

What this shows:

- **A learned body can be saved at any step and woken up as if nothing had happened.** The first amibe could only do so at planned steps.
- **What it learned works at once on another land where the same things feed.**
- **Where all has other meanings, experience still helps**: pushing towards what one listens to, and holding as the tongue says, are worth something everywhere. Which nose and which tongue to listen to are not.
- **Old choices are a burden there.** A body that forgets them does better than one that keeps all (+2.4 ±1.1, and +3.2 ±0.8 on the fresh seeds), and with them alone it does no better than a newborn. Nothing in the body tells it to forget them: here it is done by hand.

### What this does not show

- That it would work on a land of another nature: here smells spread alike, and there are as many noses and tongues.
- That a body could tell by itself that all has changed, and forget the right part.
- That a life resumed on another kind of machine would be the same to the last bit: sines and exponentials may differ there. What was learned would be the same.

### Run it again

About 10 seconds on 18 cores. It writes `target/wake.html`.

```sh
cargo run --release --example wake
cargo run --release --example wake -- live    # one body whose life goes on at each run
```

## 27. Can a body notice by itself that its world has changed?

*Run on 28 December 2026.*

### Question

In experiment 26 a body did better on a land where all had other meanings once it had forgotten whom it listened to, but not what it could do. It was made to forget by hand. Can it notice by itself, and forget the right part?

### Setup

The body and land of experiment 25. It learns for 100,000 steps. Then, four times, every 40,000 steps, none, one, two or all of the four moments change: each of them gets a food that fed in none, and another tongue. Nothing tells the body.

**Doubt.** For each moment, each cell keeps what a step brings lately (about the last 250 steps of that moment) and what it usually brings (about the last 10,000). When what comes lately falls under half of the usual, it doubts:
the links that say whom to listen to in that moment fade, faster when it has fallen further. What the cell can do does not fade more than usual. Meanwhile it lowers what it expects, so it stops doubting once it gets used to little.

| Given | Not given |
|---|---|
| That a moment that brings far less than usual is to be learned again | That something has changed, when, and in which moments |
| That choices are to be forgotten, not acts | |
| The two spans, the threshold, how fast links fade | |

Compared with: a body that **never doubts**; one that **doubts all moments together**; and bodies that never doubt but are made to forget **by hand** at the very step of the change: whom to listen to in the moments that changed, in all
moments, or everything, acts as well.

Settings were chosen on practice seeds: 860000 to 861015 for the body that doubts the moment that fails, 866000 to 866019 for the one that doubts all together (the best of eight: spans four times longer, as each moment comes one step in four).

### Predictions

Written after a rehearsal on other seeds (862000 to 862031) that showed much the same, except for two moments, never tried. Foods held well per 1,000 steps, in all steps after the first change. "Gains" are over a body that never doubts in the same world.

1. When nothing changes, doubt costs less than 1.5.
2. When one moment or all change, doubting the moment that fails gains at least 2.
3. When one moment changes, that is better than forgetting all choices by hand, by at least 4. Forgetting them all by hand does worse than never doubting.
4. When all change, forgetting by hand at once stays better than doubt, by 1 to 4.
5. Doubting all moments together does worse than doubting the one that fails when one changes, by at least 3.
6. Forgetting acts as well is by far the worst: under 6 in all worlds that change.
7. Never tried: when two moments change, doubting the moment that fails gains at least 2, and does at least as well as forgetting all choices by hand.

### Predictions for a second run

A first run (seeds 400000 to 400031) was reviewed. The body that doubts all moments together had the settings of the other one, which do not suit it, so the comparison was unfair. The moments that changed were not the same for all bodies. And those that started over kept what they expected of a food. All three were corrected, and all bodies live again on fresh seeds (420000 to 420031). Predictions 1 to 4 and 7 stay. The two others are replaced, after what the practice seeds showed:

5. Doubting all moments together, well set, does about as well as never doubting when one moment changes (within 1.5), and worse than doubting the one that fails, by at least 1.5. When all change, the two ways to doubt are within 2 of each other.
6. Forgetting acts as well is by far the worst: under 9 in all worlds that change.

### Results

Second run: 32 lives per row, seeds 420000 to 420031. Foods held well per 1,000 steps, with 95% margins, in all the steps after the first change (or where it would have been):

| | Nothing changes | One moment changes | Two change | All change |
|---|---|---|---|---|
| Never doubts | 28.3 ±0.3 | 21.0 ±0.6 | 17.4 ±0.6 | 12.9 ±0.4 |
| **Doubts the moment that fails** | 27.4 ±0.7 | 25.2 ±0.7 | 22.0 ±0.6 | 16.1 ±0.7 |
| Doubts all moments together | 27.1 ±0.8 | 20.8 ±0.8 | 17.9 ±0.6 | 15.5 ±0.8 |
| By hand: whom to listen to, where it changed | – | 25.9 ±0.5 | 23.7 ±0.5 | 17.7 ±1.0 |
| By hand: whom to listen to, everywhere | – | 17.7 ±0.7 | 18.1 ±0.6 | 17.7 ±1.0 |
| By hand: all, acts as well | – | 7.3 ±0.9 | 6.2 ±0.9 | 7.2 ±0.7 |

In the first 10,000 steps after each change:

| | Nothing changes | One moment changes | Two change | All change |
|---|---|---|---|---|
| Never doubts | 28.4 ±0.5 | 19.4 ±0.8 | 13.9 ±0.7 | 4.7 ±0.3 |
| **Doubts the moment that fails** | 27.0 ±0.9 | 21.8 ±0.8 | 16.6 ±0.7 | 6.9 ±0.4 |
| Doubts all moments together | 26.9 ±1.0 | 18.6 ±0.9 | 13.7 ±0.7 | 6.9 ±0.6 |
| By hand: whom to listen to, where it changed | – | 23.7 ±0.6 | 19.9 ±0.6 | 10.4 ±1.1 |
| By hand: whom to listen to, everywhere | – | 10.1 ±0.8 | 10.9 ±0.7 | 10.4 ±1.1 |
| By hand: all, acts as well | – | 2.2 ±0.3 | 1.8 ±0.3 | 2.3 ±0.3 |

While learning, before any change, a body that never doubts gets 16.4 ±2.0, one that doubts the moment that fails 14.3 ±2.1, one that doubts all of them together 15.6 ±2.2.

**All seven predictions hold**, but the fifth and the sixth were rewritten after the first run. In that run, a body that doubts the moment that fails got 27.7, 25.4, 21.5 and 16.0, much as here. The old sixth, under 6 for bodies that start over, fails on these seeds: they get 6.2 to 7.3.

What this shows:

- **A body can notice by itself that part of its world has changed**, from nothing but what it eats, and forget what no longer holds there. It gains 3.2 to 4.5 over a body that never doubts.
- **What matters is to forget only what changed.** Where one or two moments change, a body that doubts all of them together gains nothing clear. Where one changes, forgetting all choices by hand is worse than forgetting nothing. Where all change, the two ways to doubt are not told apart.
- **What cells can do is to be kept**: starting over is by far the worst.
- **Faster forgetting does not explain it.** The reviewer tried it on other seeds (863000 to 863023). Where one moment changes, forgetting twice as fast all along gained nothing, 4 and 8 times as fast lost 1.8 and 11.1, against a gain of 3.7 for doubt.

What does not go as hoped:

- **Doubt has a cost when nothing changes**: 0.9 ±0.8.
- **It is slower than being told.** Forgetting by hand at the right step and in the right moments stays 0.7 to 1.7 better: doubt first has to see several failures.
- **When all moments change, 40,000 steps are not quite enough to recover**: in the last 10,000 before the next change it gets 23.3, against 27.6 at the same age in a world that does not change.
- **It may slow the first learning**: it was lower in both runs, each time within the margins.

### What this does not show

- That the body feels which moment it is by itself: this is given, and doubt relies on it.
- That it invents doubt: the rule, and that choices rather than acts are to be doubted, are given. In a land where acts lose their meaning it would forget the wrong part.
- That it would cope with a slow change, or with foods that become rare without anything else changing: it would then doubt for nothing.

### Run it again

About 3 minutes on 18 cores. It writes `target/doubt.html`.

```sh
cargo run --release --example doubt
```

## 28. Can a body find by itself which situation it is in?

*Run on 28 December 2026.*

### Question

Since experiment 23, bodies learn whom to listen to in each kind of moment, but they are told which kind it is. Doubt, in experiment 27, relies on it too. Can a body find it by itself?

It could not on the land as it was: nothing a body sensed there depended on the kind of moment, only what fed it. A first measure on practice seeds (870000 to 870015) showed what is at stake: told the moment, a body ends at 28 foods per 1,000 steps. With one choice for all moments it ends at 5, and at 6 at best with other settings.

### Setup

The body and land of experiment 25, with one thing more: **each kind of moment has an air of its own**, 12 substances drawn at random. At each step the air is blurred: each substance is up to 1 above or below its level, itself between 0 and 1. One step says little.

A body that **finds situations** keeps what the air smells of lately (about the last 14 steps), and memories of airs. The nearest memory is called up. If it is near enough, it follows the air a little. When the air stays unlike all memories for 60 steps, it becomes a new one, up to 12.
Each cell then learns whom to listen to for each memory, as it did for each kind of moment. All cells of a body share the memories.

A life has 120,000 steps with 4 kinds of moments, then 80,000 with 6: **two kinds never met** come among the others, each with a food that never fed. They use the tongues of two of the first four.

| Given | Not given |
|---|---|
| That an air goes with each kind of moment, and lasts | Which kind of moment it is, how many there are, when one ends, when new ones come |
| The rule that makes and calls up memories, and its settings | Which memory goes with what feeds, and with whom to listen to |

Compared with: a body **told** the moment; at most **3 memories**; **24 memories drawn at random** that never change; a body that judges the air **step by step**; **one memory for all**. The same body also lives in an air not blurred, and twice as blurred, with settings that were not chosen for it.

A moment is *known* when it calls up its own memory: the one it calls up most, if no other kind of moment calls it up more.

Settings were chosen on practice seeds (871000 to 872023), those of the rivals too: 4 numbers of drawn memories, 4 ways to judge step by step, and 4 other settings of learning with a single choice.

### Predictions

Written after a rehearsal on other seeds (873000 to 873031) that showed much the same. Foods held well per 1,000 steps.

1. A body that finds situations makes one memory for each kind of moment: 4.0 on average before the new ones come, within 0.2, and 6.0 at the end, within 0.3. It knows the moment at least 95% of the time.
2. It gets less than a body that is told, by 0 to 5 over the whole life, and at least 22 in its last 40,000 steps.
3. New situations do not wipe out old ones: in the last 40,000 steps it gets at least 24 in the first four kinds of moments.
4. With 3 memories, with drawn ones, step by step, or with one for all, a body gets less in the last 40,000 steps, by at least 7. With one for all it gets under 8.
5. An air twice as blurred defeats it: it knows the moment under 50% of the time and gets under 16 at the end.

### Results

32 lives per row, seeds 430000 to 430031. Foods held well per 1,000 steps, with 95% margins. New kinds of moments come after step 120,000. "Old kinds" is what a body gets in the first four kinds of moments, in the last 40,000 steps. "Known" and "memories" (those called up at least 1% of the time) are given for the 40,000 steps before the new kinds come, then for the last 40,000.

| | 1 to 40,000 | 80,001 to 120,000 | 120,001 to 160,000 | Last 40,000 | Than told, whole life | Old kinds, last 40,000 | Known, before | Known, last | Memories, before | Memories, last |
|---|---|---|---|---|---|---|---|---|---|---|
| Told the moment | 6.2 ±1.8 | 25.5 ±1.4 | 25.0 ±1.1 | 28.6 ±0.8 | – | 29.4 ±0.7 | 100.0% | 100.0% | 4.0 | 6.0 |
| **Finds situations** | 7.0 ±1.3 | 24.4 ±2.6 | 23.4 ±1.8 | 26.8 ±1.5 | -0.5 ±2.3 | 28.1 ±1.4 | 98.5% | 98.3% | 4.0 | 6.0 |
| 3 memories at most | 4.7 ±1.0 | 18.3 ±1.6 | 13.6 ±1.1 | 13.4 ±1.0 | -8.3 ±1.5 | 17.0 ±1.3 | 76.3% | 53.9% | 3.0 | 3.0 |
| 24 memories drawn at random | 4.9 ±1.0 | 17.8 ±1.3 | 16.3 ±0.9 | 17.6 ±1.1 | -7.1 ±1.5 | 19.1 ±1.3 | 57.0% | 53.2% | 10.1 | 12.0 |
| Judges step by step | 3.6 ±0.8 | 14.8 ±1.8 | 13.1 ±1.2 | 13.8 ±1.3 | -9.9 ±1.7 | 14.3 ±1.3 | 71.3% | 61.9% | 4.0 | 6.0 |
| Makes its memories so too | 2.7 ±0.5 | 6.1 ±1.1 | 5.4 ±0.9 | 5.6 ±0.9 | -15.9 ±1.2 | 5.8 ±1.0 | 33.3% | 29.8% | 6.8 | 7.8 |
| One memory for all | 2.9 ±0.7 | 5.6 ±0.5 | 5.8 ±0.5 | 5.9 ±0.3 | -15.8 ±1.2 | 5.9 ±0.4 | 31.1% | 22.8% | 1.0 | 1.0 |
| Finds, air not blurred | 6.7 ±1.5 | 25.9 ±1.5 | 23.5 ±1.3 | 27.7 ±1.3 | -0.0 ±1.8 | 29.0 ±1.2 | 98.6% | 98.0% | 4.0 | 6.0 |
| Finds, air twice as blurred | 3.8 ±1.0 | 12.6 ±2.0 | 11.0 ±1.6 | 11.3 ±1.8 | -11.4 ±1.9 | 12.6 ±2.2 | 38.8% | 35.8% | 11.5 | 11.7 |

**All five predictions hold.** In a review on other seeds (875000 to 875031), four held; the second did not strictly, as the body that finds got 0.7 ±2.4 more than the one that is told. The row "judges step by step" was added after that review: the first run only had the one below it, where memories are made of single steps as well, which is a weaker rival. The new row has the settings of the favourite: none were chosen for it.

What this shows:

- **A body can find which situation it is in, without being told how many there are.** It makes four memories, then two more when new kinds come, and calls up the right one 98% of the time. The rest is mostly the few steps it needs to recognise a change.
- **It lives about as well as a body that is told**: 0.5 ±2.3 less over the whole life. At the end a small cost shows: 1.8 ±1.3 less here, 0.6 ±1.2 and 1.1 ±1.0 on the reviewer's seeds (64 lives each, from 430000, 875000 and 960000).
- **New situations do not wipe out old ones**: it gets 28.1 in the old kinds at the end, against 24.4 before the new ones came. A body that is told goes from 25.5 to 29.4 meanwhile: both go on learning.
- **Memories must be made from what is met.** Twice as many as it makes at most, but drawn at random, bring 17.6. Several kinds of moments then call up the same one, or one kind calls up several, each to be learned apart.
- **It must take its time.** Judging by the air of each step, with memories just as good, brings half as much. If memories are made of single steps too, it is worth no more than one memory for all.

What does not go as hoped:

- **An air twice as blurred defeats it.** Its settings suit one blur: with more, it makes nearly all the memories it can, and knows the moment a third of the time. The best of 8 other settings the reviewer tried gets 14.9 there, against 10.2 with these on the same seeds.

### What this does not show

- That a body could do without an air. Here a sign goes with each kind of moment, and it is put there for the body to find. It does not find a situation from what happens to it alone.
- That it knows which signs matter: the air is a sense apart, given as such, and says nothing else.
- That it could tell that two airs mean the same, or that one air has come to mean something else. The doubt of experiment 27 might serve there; the two were not tried together.
- That grouping what looks alike is new. It is an old idea, and the rule here is a simple form of it.

### Run it again

About 30 seconds on 18 cores. It writes `target/situations.html`.

```sh
cargo run --release --example situations
```

## 29. Can a body learn a new meaning without losing the old one?

*Run on 28 December 2026.*

### Question

In experiment 27 a body that doubts wipes out what fails, then learns again. In experiment 28 it finds which situation it is in, from an air. What if a known situation comes to mean something else, with the same air, and what if the old meaning then comes back? Can a body keep both, without being told anything?

### Setup

The body, land and air of experiment 28, with 4 kinds of moments. A body learns for 100,000 steps. Then the meaning of some moments turns: another food feeds, one that never fed, and another tongue tells how to hold it. The air stays the same. After 40,000 steps the first meaning is back, then the second, then the first: four turns in all.

A body that **keeps versions** follows, for each situation, what it brings lately and what it usually brings. All steps below are steps of that situation, about four times as many steps of life.

- When it brings under a quarter of the usual for 200 steps in a row, the body does not wipe out whom it listens to there: it puts that aside. **What is put aside neither learns nor fades.**
- It tries the other versions it has, the one that usually brings the most first, each for at least 500 steps. If all fail it opens a new one, up to 3 per situation. If there is no room left, it learns over the last one it tried.
- If a version does much worse than another usually did, the others are tried again, each in turn: after 3,000 steps, then after twice as long each time it was for nothing, up to 12,000.

| Given | Not given |
|---|---|
| The rule that puts aside, tries and opens versions, and its settings | That a meaning turned, when, in which moments, and that it came back |
| An air for each kind of moment | Which version goes with which meaning, and whom to listen to in each |

Compared with:

- a body that **never doubts**;
- one that **wipes out** when it doubts, as in experiment 27;
- one that **always starts afresh**: it notices in the same way, but opens a new version each time, without limit, and never takes up an old one;
- one whose **versions fade**: what is put aside goes on being forgotten slowly, like all the rest;
- one that is **told all**, both the kind of moment and which of its two meanings holds, with choices apart for each, kept intact as well.

All but the last find situations by themselves.

Settings were chosen on practice seeds (880000 to 881023), for versions that fade (14 settings tried) and for the body that wipes out (4 tried; it now forgets three times as fast as in experiment 27). None were chosen again for versions kept intact.

### A first run, and what its review changed

The first official run (seeds 440000 to 440031, commit c5268e7 for its predictions) had only versions that fade. Its five predictions held: once known meanings came back, such a body got 4.0 ±1.3 more than one that wipes out when all moments turned, and 2.6 ±0.9 when two did. The review found:

- that versions put aside faded, to about a fifth of their strength before they served again, so that the body did not keep what it knew, as was first written here;
- that a third version could be lost for good after a spell when nothing fed, and that the wait before trying again grew without limit;
- that tests would not have seen a body told of the turns.

All three were fixed, the control that always starts afresh comes from the review, and everything below is a second run on new seeds, with new predictions.

### Predictions

Written after a rehearsal on other seeds (883000 to 883031) that showed much the same. Foods held well per 1,000 steps. "Later" is all steps after the second turn, when only known meanings come.

1. A body that keeps versions intact gets more later than one that wipes out: by at least 6 when all moments turn, and at least 3 when two do. Both 95% margins exclude 0.
2. Keeping them intact matters: when all moments turn, it gets at least 2.5 more later than if they fade, and the margin excludes 0.
3. Starting afresh each time is not enough: later, within 2 of wiping out in both worlds.
4. It does not learn a new meaning faster: in the 40,000 steps after the first turn, at most 1.5 more than the one that wipes out, in both worlds.
5. It stays behind the body that is told all: later, by 1 to 5 when all moments turn.
6. When nothing turns, versions cost little: later, within 1 of the one that wipes out, though it uses at least 2 more sets of choices.

### Results

32 lives per row, seeds 450000 to 450031. Foods held well per 1,000 steps, with 95% margins, in the 40,000 steps after each turn. "Later" is the difference with the body that wipes out, on the same lives, in all steps after the second turn.

| | First turn: new meaning | Second: the old one is back | Third: the new one is back | Fourth: the old one is back | Later, than wiping out | Sets of choices used |
|---|---|---|---|---|---|---|
| **All moments turn** | | | | | | |
| Never doubts | 12.1 ±0.7 | 13.4 ±1.0 | 14.0 ±0.8 | 14.1 ±0.7 | -2.1 ±0.9 | 4.0 |
| Wipes out | 14.5 ±1.7 | 15.3 ±1.2 | 15.7 ±1.3 | 16.7 ±1.0 | – | 4.0 |
| Always starts afresh | 16.7 ±1.1 | 16.7 ±1.4 | 16.7 ±1.0 | 17.3 ±0.8 | +1.0 ±1.2 | 25.8 |
| Versions fade | 16.5 ±0.9 | 19.0 ±1.3 | 19.1 ±1.6 | 20.0 ±1.4 | +3.5 ±1.4 | 10.5 |
| **Keeps versions intact** | 15.9 ±1.3 | 23.4 ±1.2 | 24.6 ±1.1 | 26.0 ±1.1 | +8.8 ±1.3 | 10.0 |
| Told all | 18.8 ±1.2 | 27.4 ±0.8 | 27.4 ±1.1 | 28.3 ±0.6 | +11.8 ±1.2 | 8.0 |
| **Two moments of four turn** | | | | | | |
| Never doubts | 16.3 ±0.8 | 21.4 ±1.1 | 19.4 ±1.2 | 21.0 ±1.4 | -1.2 ±1.1 | 4.0 |
| Wipes out | 20.4 ±2.0 | 21.3 ±1.5 | 21.6 ±1.2 | 22.4 ±1.1 | – | 4.0 |
| Always starts afresh | 21.9 ±1.0 | 22.1 ±1.0 | 22.3 ±0.9 | 22.4 ±0.9 | +0.5 ±1.1 | 18.7 |
| Versions fade | 21.5 ±1.4 | 25.0 ±1.0 | 24.3 ±1.0 | 24.7 ±0.9 | +2.9 ±1.1 | 9.6 |
| **Keeps versions intact** | 21.8 ±0.8 | 26.8 ±1.0 | 26.3 ±0.9 | 26.8 ±0.7 | +4.9 ±1.2 | 9.2 |
| Told all | 23.2 ±1.5 | 27.7 ±0.8 | 28.3 ±0.5 | 28.6 ±0.7 | +6.4 ±1.1 | 6.0 |
| **Nothing turns** | | | | | | |
| Never doubts | 27.6 ±0.7 | 27.9 ±0.5 | 27.6 ±1.1 | 27.7 ±0.9 | +0.5 ±0.6 | 4.0 |
| Wipes out | 25.5 ±1.9 | 27.2 ±0.9 | 26.9 ±0.8 | 27.5 ±0.9 | – | 4.0 |
| Always starts afresh | 27.4 ±0.8 | 26.5 ±0.9 | 26.6 ±0.9 | 27.2 ±0.7 | -0.4 ±0.8 | 11.9 |
| Versions fade | 25.9 ±1.3 | 27.1 ±1.0 | 27.7 ±0.5 | 27.5 ±0.7 | +0.2 ±0.7 | 8.7 |
| **Keeps versions intact** | 26.6 ±1.3 | 27.2 ±0.6 | 27.1 ±0.7 | 27.4 ±0.6 | +0.0 ±0.8 | 8.4 |
| Told all | 27.1 ±1.2 | 27.8 ±0.6 | 28.1 ±0.6 | 28.4 ±0.6 | +0.9 ±0.7 | 4.0 |

**All six predictions hold**, the fourth narrowly: after the first turn, the body that keeps versions gets 1.4 more than the one that wipes out in both worlds, and the limit was 1.5. In a review on other seeds (895000 to 895031) it fails when all moments turn, with 2.1 more; the five others hold.

What this shows:

- **A body can take up again what it knew, instead of learning it once more.** When all moments turn, it gets 8.8 ±1.3 more than one that wipes out once known meanings come back, and 3.0 less than one that is told all.
- **It is the old knowledge that helps, not the fresh start.** A body that opens a new version each time gets 1.0 ±1.2 more than one that wipes out: nothing that can be told from chance.
- **What is put aside must not fade.** Kept intact, versions bring 5.3 ±1.4 more than if they fade when all moments turn, and 2.0 ±0.8 more when two do.
- **What did not turn is left alone.** When two moments of four turn, it gets 28.2 ±0.8 in the two others in the 10,000 steps after each turn, about as much as a body that is told all (27.8 ±1.0).

What does not go as hoped:

- **Versions are kept intact only while they are put aside.** One goes on learning and forgetting while it fails, and while it is tried under the wrong meaning. The reviewer measured that when its meaning came back, about two thirds of its strength was left, against a fifth for versions that fade.
- **Coming back is not immediate.** In the first 10,000 steps after each of the last three turns, a body told all gets 27.4 ±0.8, and this one 18.3 ±1.1 (8.1 ±0.5 for the one that wipes out). It takes hundreds of steps of failure in each situation to be sure, then a trial of each version.
- **A new meaning is not clearly learned faster**: 15.9 ±1.3 against 14.5 ±1.7 for the one that wipes out, and 16.7 ±1.1 for the one that starts afresh.
- **It opens versions for nothing**: 8.4 sets of choices where 4 are enough when nothing turns. Here they cost no more than can be measured in foods, but they do cost memory. A new meaning may also land in such a spare version, that had learned a little already.

### What this does not show

- That it could cope with many meanings: there are two for each situation, and room for three versions. Without room, it learns over one of them.
- That it could tell the versions apart by a sign. It only finds out by failing.
- That what one meaning taught helps to learn the next.
- That it learns languages. This is a small case of the same question: learn a second thing, then find the first one again.
- That keeping several models and calling up the one that works is new. It is an old idea, and the rule here is a simple form of it.

### Run it again

About 100 seconds on 18 cores. It writes `target/meanings.html`.

```sh
cargo run --release --example meanings
```

## 30. Can a body learn to predict a small physical world?

*Run on 28 December 2026.*

### Question

So far bodies learn what to do, never what will happen. Can a body learn, by itself and from its own errors only, to foresee what it will sense next, and what its own acts will change? And does it go on learning when the laws of its world change?

### Setup

**The world.** A ball on a land without edges. It rolls and slows down, and faint random gusts push it. When the body runs into it, both are knocked, and momentum is kept. The body too has a speed that it loses little by little.

**The body** smells the ball on 12 receptors around it, and feels its own pushes. It never knows where the ball is, how fast it goes, or that there is a ball. It pushes at random: it does not choose what to do here, it only watches what happens.

**How it learns.** It keeps memories of smells, and makes a new one when a smell is unlike all those it has. Each memory has links of its own, from what the body feels (how each smell has just changed, its pushes, its last pushes) to what each receptor expects to change next. The 5 nearest memories answer together, the nearest counting more. Then each receptor compares what it expected with what it smells, and corrects its own links by its own error. No error is sent back through layers: there is only one.

To foresee further, it imagines: it takes what it expects for what it smells, and goes on from there.

| Given | Not given |
|---|---|
| The rule that makes memories and corrects links, and its settings | That there is a ball, where it is, how fast it goes |
| That what comes next depends on what is smelled, what just changed, its pushes and its last ones; how much each of these is felt at first, and how fast last pushes fade | The laws, what a push does, that a shock exists |
| Random pushes, held for a while; when it foresees, those that will come. That a smell stays between 0 and 1 | That the laws change, when, and how |

**Lives** last 300,000 steps in three parts of 100,000: it learns, then the laws change, then the first ones are back. Three changes are tried apart: the ground turns to **mud** and the ball gets 8 times heavier; it turns to **ice**; or the body's **pushes lead a quarter turn aside**.

**The measure.** Every 50 steps, the body foresees 1, 5 and 15 steps, knowing which pushes will come. The score is the share of the change foreseen: 0% if it does no better than expecting nothing to change, 100% if all is right, below 0 if it does worse. Two more scores, 5 steps ahead:

- **with a shock**: only the moments when the body runs into the ball meanwhile. They are few, and a good score overall says little about them;
- **effect of a push**: the same moment is lived twice, with opposite pushes held for 5 steps, and the score is about the difference between the two only.

Compared with a body that:

- expects all to **go on as lately**;
- has **one rule for all**, without memories, that also weighs the smell itself and its products with all the rest;
- **recalls** its last 5,000 moments and what followed each, and expects what followed the 5 most alike. It has no links;
- **ignores its own pushes**, but is the same otherwise. It cannot foresee what a push changes: its 0% there is no result;
- **stops learning** after 100,000 steps, and goes on using what it knows;
- is **told all but that shocks exist**: the laws, where things are and how fast they go, but for it the ball goes through the body;
- is **told all**. Only gusts surprise it.

**A review came before the official run.** It found that the smell of the ball jumped from one side of the body to the other when the ball crossed the seam of the land, which was hard to foresee from smells alone: 41% of the body's error 5 steps ahead came from there. It also found the first "one rule for all" too weak, since it did not weigh the smell itself. It proposed the two rivals above and the score with a shock. All was changed before any official seed was used.

Settings were chosen on practice seeds (890000 to 902015, but for those of the rehearsal): 27 for the body, 9 to 10 for each of the three rivals that learn. A first change of laws, where only the ball got heavier and slower, was given up: it changed what is smelled so little that a body that stopped learning lost almost nothing.

### Predictions

Written after a rehearsal on seeds 901000 to 901031. "At first" is steps 80,001 to 100,000. All are about means over the lives, 5 steps ahead unless said otherwise, and differences are taken life by life.

1. At first, the body foresees at least 87% of the change, at least 75% at 15 steps, and at least 85% of the effect of a push.
2. That is at least 12 more than one rule for all, one that recalls and one that ignores its pushes, and at least 3 more than one that is told all but shocks.
3. With a shock it foresees between 55% and 80%: more than any other but the one told all, by at least 10.
4. In mud and with turned pushes, a body that goes on learning ends the second part above 85%, at least 45 more than one that stopped.
5. On ice it ends the second part between 35% and 55%: at least 20 more than one that stopped, but behind one that is told all but shocks by at least 10.
6. New laws wear the old ones away: in the first 10,000 steps after these are back, it foresees less than the one that stopped, by 1 to 15 after mud and ice, and by 18 to 38 after turned pushes. In the last 20,000 steps it is within 3 of it.

### Results

32 lives per row, seeds 460000 to 460031. Share of the change foreseen, in %, with 95% margins. First in steps 80,001 to 100,000, before the laws change:

| | 1 step ahead | 5 steps | 15 steps | 5 steps, with a shock | Effect of a push |
|---|---|---|---|---|---|
| Goes on as lately | 77.6 ±2.4 | 20.5 ±3.0 | -141.9 ±5.8 | -203.9 ±29.5 | 0.0 ±0.0 |
| One rule for all | 85.0 ±1.9 | 70.7 ±1.2 | 46.9 ±1.2 | -25.3 ±13.7 | 68.6 ±0.6 |
| Recalls its last moments | 84.6 ±1.5 | 74.0 ±1.0 | 50.7 ±1.0 | 21.8 ±7.5 | 65.4 ±0.9 |
| Ignores its own pushes | 88.9 ±0.9 | 62.2 ±1.1 | 2.5 ±1.9 | 47.5 ±4.4 | 0.0 ±0.0 |
| Stops learning | 93.9 ±0.7 | 91.5 ±0.4 | 81.4 ±0.7 | 68.5 ±2.9 | 90.9 ±0.3 |
| **Goes on learning** | 93.9 ±0.7 | 91.5 ±0.4 | 81.4 ±0.7 | 68.5 ±2.9 | 90.9 ±0.3 |
| Told all but shocks | 88.1 ±2.4 | 84.9 ±1.3 | 75.8 ±1.4 | -93.3 ±17.5 | 91.9 ±0.7 |
| Told all | 100.0 ±0.0 | 99.9 ±0.1 | 99.7 ±0.0 | 99.1 ±0.5 | 99.9 ±0.0 |

Then 5 steps ahead, once the laws change. "Than one that stops" is taken life by life.

| | Laws just changed (10,000 steps) | Last 20,000 steps with them | First laws just back (10,000 steps) | Last 20,000 steps of life | Than one that stops: with them | First laws just back | End |
|---|---|---|---|---|---|---|---|
| **The ground turns to mud** | | | | | | | |
| Goes on as lately | 39.4 ±3.3 | 42.2 ±2.7 | 15.5 ±6.1 | 20.5 ±2.9 | +10.6 ±3.1 | -74.7 ±5.6 | -70.5 ±2.6 |
| One rule for all | 78.9 ±0.8 | 84.8 ±0.6 | 67.7 ±2.2 | 73.8 ±1.2 | +53.3 ±1.9 | -22.5 ±1.9 | -17.2 ±1.0 |
| Recalls its last moments | 76.4 ±1.2 | 82.5 ±0.6 | 68.0 ±1.3 | 74.2 ±1.0 | +50.9 ±1.8 | -22.2 ±1.0 | -16.8 ±0.8 |
| Ignores its own pushes | 55.1 ±2.5 | 57.7 ±2.0 | 60.2 ±1.9 | 63.8 ±1.1 | +26.2 ±2.7 | -30.1 ±1.6 | -27.2 ±0.9 |
| Stops learning | 30.9 ±2.3 | 31.6 ±1.8 | 90.2 ±0.6 | 91.0 ±0.4 | – | – | – |
| **Goes on learning** | 81.9 ±0.7 | 97.5 ±0.1 | 86.3 ±0.8 | 92.3 ±0.3 | +65.9 ±1.8 | -3.9 ±0.5 | +1.3 ±0.3 |
| Told all but shocks | 90.6 ±1.2 | 90.3 ±1.0 | 82.6 ±2.5 | 84.4 ±1.5 | +58.7 ±2.0 | -7.6 ±2.2 | -6.6 ±1.3 |
| Told all | 99.9 ±0.0 | 99.9 ±0.0 | 99.9 ±0.0 | 99.9 ±0.0 | +68.3 ±1.8 | +9.7 ±0.6 | +8.9 ±0.4 |
| **The ground turns to ice** | | | | | | | |
| Goes on as lately | -110.2 ±8.5 | -116.3 ±6.0 | 21.7 ±3.8 | 18.4 ±4.1 | -131.0 ±4.7 | -69.1 ±3.5 | -72.3 ±3.8 |
| One rule for all | 16.2 ±2.6 | 27.3 ±1.8 | 66.1 ±1.3 | 74.3 ±1.6 | +12.6 ±1.8 | -24.7 ±1.2 | -16.4 ±1.3 |
| Recalls its last moments | 26.5 ±2.7 | 31.1 ±1.8 | 69.7 ±1.1 | 73.5 ±1.3 | +16.4 ±2.0 | -21.1 ±1.0 | -17.2 ±1.0 |
| Ignores its own pushes | 19.1 ±2.7 | 30.9 ±1.7 | 64.9 ±1.8 | 63.7 ±1.5 | +16.2 ±1.0 | -25.9 ±1.6 | -27.0 ±1.3 |
| Stops learning | 16.1 ±2.6 | 14.7 ±2.0 | 90.8 ±0.5 | 90.7 ±0.4 | – | – | – |
| **Goes on learning** | 32.7 ±2.4 | 45.4 ±1.4 | 84.2 ±0.9 | 92.4 ±0.5 | +30.7 ±1.2 | -6.6 ±0.8 | +1.7 ±0.2 |
| Told all but shocks | 65.8 ±3.3 | 65.8 ±2.4 | 85.3 ±2.1 | 83.6 ±2.2 | +51.1 ±2.2 | -5.4 ±1.9 | -7.1 ±1.9 |
| Told all | 99.8 ±0.1 | 99.8 ±0.1 | 99.9 ±0.1 | 99.9 ±0.0 | +85.1 ±1.9 | +9.1 ±0.5 | +9.2 ±0.4 |
| **Its pushes lead a quarter turn aside** | | | | | | | |
| Goes on as lately | 16.2 ±4.2 | 19.3 ±3.8 | 19.6 ±5.2 | 17.2 ±3.2 | +10.8 ±4.4 | -71.3 ±4.7 | -73.3 ±2.9 |
| One rule for all | 43.5 ±2.8 | 69.7 ±1.4 | 49.1 ±2.4 | 71.3 ±1.0 | +61.2 ±2.7 | -41.8 ±1.9 | -19.3 ±0.9 |
| Recalls its last moments | 62.8 ±1.6 | 73.1 ±1.1 | 62.6 ±1.7 | 72.9 ±1.0 | +64.6 ±2.3 | -28.4 ±1.5 | -17.6 ±0.8 |
| Ignores its own pushes | 61.1 ±1.5 | 62.9 ±1.2 | 62.1 ±1.4 | 63.0 ±1.2 | +54.4 ±2.1 | -28.8 ±1.3 | -27.5 ±1.0 |
| Stops learning | 11.6 ±2.8 | 8.5 ±2.2 | 90.9 ±0.7 | 90.5 ±0.4 | – | – | – |
| **Goes on learning** | 59.8 ±1.7 | 91.4 ±0.4 | 62.4 ±2.0 | 91.6 ±0.4 | +82.9 ±2.2 | -28.5 ±1.9 | +1.1 ±0.3 |
| Told all but shocks | 83.2 ±2.1 | 84.2 ±2.0 | 84.9 ±2.6 | 83.2 ±1.4 | +75.7 ±3.1 | -6.1 ±2.2 | -7.3 ±1.2 |
| Told all | 99.8 ±0.1 | 99.9 ±0.0 | 99.9 ±0.1 | 99.9 ±0.0 | +91.4 ±2.2 | +8.9 ±0.6 | +9.4 ±0.4 |

**All six predictions hold.**

What this shows:

- **A body can learn to foresee a small physical world from its own errors only**, each receptor correcting its own links: 91.5% of what changes 5 steps ahead and 81.4% at 15 steps, though it learned one step at a time.
- **It learns what its own acts do**: 90.9% of what a push changes 5 steps later. Without feeling its pushes it foresees 62.2% of all that changes, against 91.5%.
- **Links by memory do as well as remembering everything, with far less.** One rule without memories gets 70.7%, and one that recalls its last 5,000 moments 74.0%. In a check after the run, on other seeds (905000 to 905031), one that recalls all its 100,000 moments did as well as the body (92.3 ±0.4%, against 91.5 ±0.4%), but it keeps about 110 times more numbers: 6 million, against 53,000 in 117 memories.
- **It has learned something of shocks**, though nothing tells it that they exist: 68.5 ±2.9% when one happens, against 47.5 ±4.4% at best for the other three that learn, with 5,000 moments for the one that recalls. One that is told all but shocks does worse there than expecting no change. It comes from having lived them: in the same check, a body that learned where the ball goes through it, then was asked in the real world, got -111 ±24%.
- **It goes on learning.** When the ground turns to mud or its pushes are turned, one that stopped learning falls to 31.6% and 8.5%, and one that goes on ends at 97.5% and 91.4%.

What does not go as hoped:

- **Shocks remain its weak point**, with a third of the change not foreseen.
- **Ice stays hard**: 45.4 ±1.4%. In the same check, bodies born on ice did no better than those that moved there (42.6 ±1.8% after 100,000 steps, against 44.7%): what is hard is ice, not the change.
- **New laws wear the old ones away.** When the first ones are back, it foresees 28.5 ±1.9 less than one that learned nothing since, if its pushes had been turned (3.9 less after mud, 6.6 after ice). It then catches up. It has one set of links by memory, not versions as in [experiment 29](#29-can-a-body-learn-a-new-meaning-without-losing-the-old-one).

### What this does not show

- That it uses what it foresees: it pushes at random, and does not choose its acts by what they will bring.
- That it understands that there is a ball. It foresees smells, no more.
- That it could cope with a richer world: one ball, no walls, one smell, and nothing hidden for long. Memories are as many as the kinds of smells it meets, which would not scale to many balls.
- That the rule is new. Correcting links by the error is a rule from 1960 (Widrow and Hoff), and doing it near remembered cases is an old idea too. It is not backpropagation, as there are no layers to go back through, but it is close to simple networks.

### Run it again

About 90 seconds on 18 cores. It writes `target/physics.html`, where one can watch a body and what it foresees.

```sh
cargo run --release --example physics
```

## 31. Do whole bodies get better from generation to generation?

*Run on 28 December 2026.*

### Question

In experiment 21 genes held the strength of each link, one gene per link, for a body of two cells. That does not scale. Here genes are few, and set how a body is made: how many cells, how many memories, and how it learns. Do lineages of such bodies find by themselves better ones than those set by hand? And do they fit the world they live in?

### Setup

The body, land and moments of [experiment 29](#29-can-a-body-learn-a-new-meaning-without-losing-the-old-one): 8 kinds of things, 4 kinds of moments that the body has to find from the air, one kind that feeds in each, and one tongue that tells how to hold it. **A life lasts 40,000 steps only.**

Two worlds:

- **calm**: what feeds in each moment, and how to hold it, stays the same for life;
- **restless**: all of it changes after each quarter of life, back and forth between two meanings.

**13 genes**: legs (1 to 12), mouths (1 to 12), memories at most (1 to 6) and versions of a meaning at most (1 to 4); then how fast legs and mouths learn, how much a cell learns from what is loud and from what swayed it, how little it lets through at least, how wide a memory is and how long it waits before making one, how fast choices fade, and how fast doubt wipes them out (it never does only if this gene is at its very least).

**What genes do not say**: which kind feeds, which tongue tells and what the air smells of are drawn at each birth. No parent could know them. The links of what cells do are drawn at random at birth, those of whom they listen to start at 0, and nothing that a parent learned is passed on.

**What it costs**: 0.3 foods per 1,000 steps for each cell, and 0.1 for each set of choices used at least once (a memory, or a version of one). A life is worth the foods held well, less that. Nobody starves.

**Lineages**: 32 bodies with genes drawn at random. Each lives 2 lives, on lands that all share and that are new at each generation. The best 8 are the parents. A child takes each gene from one of two parents, then each gene moves by about 4% of its range. 25 generations. The last 8 parents are then judged on lands never seen, 4 lives each.

Compared with:

- **genes drawn at random**, those of the first generation;
- **parents at random**: the same births and mutations, whatever lives were worth;
- **set by hand**: the settings of the experiments before, with versions or not. They were tuned for lives 3 to 6.5 times longer, and with nothing to pay for cells;
- **by hand again**: one body for each world, found by a review of this experiment for these short lives and costs. It took about 2,400 lives per world, one and a half times a lineage. For the calm world, one mouth instead of four. For the restless one, four settings of learning changed;
- **a random search** with as many lives as a lineage, 1,600: 640 bodies live once, the best 160 twice, the best 40 8 times and the best 10 32 times. The best 8 are kept, and the first of them is also judged alone, next to the first parent of each lineage;
- those that **evolved in the other world**;
- the evolved bodies **unable to learn**, or with only their structure or only their learning, the rest being set by hand.

| Given | Evolves | Learned in a life |
|---|---|---|
| The land, the senses, the jobs (leg or mouth), what is good for the body, the learning rules, which genes exist and their bounds, what cells and memories cost, how many reproduce, how much genes change; all settings that are not genes | How many cells, memories and versions; how it learns | Which moment it is, whom to listen to, where to push, how to hold |

Margins are over lineages, not over bodies (Student's). Lineages of the same rank start from the same bodies in both worlds, and live on the same lands.

**How it was set.** Mutations of 4%, 8% and 15% were tried on one practice lineage per world, and 4% did best. After the review, four ways of spending the same lives were tried on 3 lineages per world (smaller mutations, fewer bodies that live more, fewer parents): no difference stood out, and the first way was kept.

**What a review changed before the official run.** The bodies set by hand and the random search were too easy to beat: both were made stronger. Above 5, the number of memories changed nothing around the settings made by hand: its highest value went from 12 to 6. Bodies unable to learn still forgot a little.

### Predictions

Written before the official seeds, from a rehearsal (4 lineages per world, seeds 931000 to 931003, before these changes), the trials after them (3 lineages, from 933000) and the review (3 lineages, from 940000). There was no full rehearsal of the final version, only one lineage per world (seed 934000) to check that it ran. Worth is in foods per 1,000 steps, less what the body burns; all are about means over 8 lineages.

1. Lineages end at least 4.5 above genes drawn at random in the calm world, and at least 3.5 in the restless one. With parents at random, they end within 1.5 of them.
2. They do better than the random search: by at least 1 in the calm world and 0.5 in the restless one. First against first, the difference is under 2 either way in the calm world, and above 0 in the restless one.
3. They do better than both bodies set by hand before, but by less than 3.
4. They do **not** beat the body set by hand again for the calm world: it is ahead by at least 0.5. In the restless world the two are within 1.5.
5. Unable to learn, they get less than 1.5 foods in both worlds.
6. Over both worlds taken together, lineages do better in the world where they evolved than those that come from the other.
7. In the restless world choices fade faster: this gene ends at least 0.1 higher, from 0 to 1.

### Results

8 lineages per row, seeds 470000 to 470007. Foods per 1,000 steps. "Worth" is foods less what the body burns.

| Calm world | Worth | Foods | Foods in the last quarter of life | Cells | Sets of choices |
|---|---|---|---|---|---|
| Genes drawn at random | -1.84 ±0.22 | 2.55 ±0.20 | 3.42 ±0.34 | 13.05 ±0.36 | 4.74 ±0.36 |
| Parents at random | -1.37 ±0.79 | 2.43 ±0.71 | 3.05 ±1.04 | 11.42 ±3.58 | 3.73 ±1.06 |
| Set by hand | 3.42 ±0.51 | 6.22 ±0.51 | 10.93 ±0.76 | 8.00 ±0.00 | 4.00 ±0.00 |
| By hand, with versions | 2.98 ±0.52 | 6.08 ±0.51 | 10.57 ±0.66 | 8.00 ±0.00 | 7.02 ±0.17 |
| By hand again, for the calm world | 5.54 ±0.97 | 7.44 ±0.97 | 14.33 ±1.51 | 5.00 ±0.00 | 4.00 ±0.00 |
| By hand again, for the restless world | 5.49 ±0.50 | 8.29 ±0.50 | 11.41 ±0.46 | 8.00 ±0.00 | 4.00 ±0.00 |
| Random search in the calm world | 2.34 ±0.47 | 5.63 ±0.65 | 7.88 ±0.85 | 9.20 ±1.01 | 5.37 ±0.50 |
| Random search in the restless world | 1.70 ±0.50 | 4.30 ±0.79 | 5.96 ±1.11 | 7.17 ±1.36 | 4.43 ±0.59 |
| **Evolved in the calm world** | 4.84 ±0.93 | 7.48 ±1.09 | 11.69 ±2.10 | 7.06 ±1.07 | 5.23 ±0.80 |
| **Evolved in the restless world** | 3.75 ±0.50 | 6.41 ±0.57 | 8.78 ±0.46 | 6.86 ±0.99 | 6.09 ±1.13 |
| First of the random search here, alone | 2.94 ±0.76 | 6.07 ±0.94 | 8.50 ±1.16 | 8.75 ±2.92 | 5.11 ±0.92 |
| First of the lineage from here, alone | 5.19 ±0.82 | 7.93 ±1.13 | 12.44 ±2.72 | 7.50 ±1.78 | 4.93 ±0.76 |
| — evolved here, unable to learn | -1.89 ±0.37 | 0.90 ±0.07 | 0.89 ±0.07 | 7.06 ±1.07 | 6.73 ±2.23 |
| — its structure, learning set by hand | 5.58 ±0.66 | 8.21 ±0.74 | 15.07 ±1.53 | 7.06 ±1.07 | 5.16 ±1.06 |
| — its learning, structure set by hand | 4.33 ±0.90 | 7.17 ±0.90 | 10.55 ±1.02 | 8.00 ±0.00 | 4.33 ±0.38 |

| Restless world | Worth | Foods | Foods in the last quarter of life | Cells | Sets of choices |
|---|---|---|---|---|---|
| Genes drawn at random | -2.11 ±0.24 | 2.29 ±0.20 | 2.86 ±0.29 | 13.05 ±0.36 | 4.80 ±0.33 |
| Parents at random | -1.60 ±0.66 | 2.21 ±0.66 | 2.70 ±0.87 | 11.42 ±3.58 | 3.82 ±1.11 |
| Set by hand | 0.77 ±0.35 | 3.57 ±0.35 | 5.09 ±0.42 | 8.00 ±0.00 | 4.00 ±0.00 |
| By hand, with versions | 0.51 ±0.38 | 3.73 ±0.36 | 5.37 ±0.50 | 8.00 ±0.00 | 8.13 ±0.28 |
| By hand again, for the calm world | 1.74 ±0.51 | 3.64 ±0.51 | 5.46 ±0.61 | 5.00 ±0.00 | 4.00 ±0.00 |
| By hand again, for the restless world | 3.20 ±0.43 | 6.00 ±0.43 | 8.05 ±0.48 | 8.00 ±0.00 | 4.00 ±0.00 |
| Random search in the calm world | 0.62 ±0.29 | 3.99 ±0.51 | 5.07 ±0.79 | 9.20 ±1.01 | 6.12 ±0.63 |
| Random search in the restless world | 0.98 ±0.25 | 3.62 ±0.58 | 4.70 ±0.71 | 7.17 ±1.36 | 4.83 ±0.71 |
| **Evolved in the calm world** | 1.81 ±0.46 | 4.52 ±0.47 | 6.07 ±0.61 | 7.06 ±1.07 | 5.95 ±1.33 |
| **Evolved in the restless world** | 2.17 ±0.41 | 4.91 ±0.59 | 6.41 ±0.62 | 6.86 ±0.99 | 6.82 ±1.49 |
| First of the random search here, alone | 1.62 ±0.51 | 4.58 ±0.87 | 6.09 ±1.25 | 8.25 ±2.85 | 4.79 ±1.29 |
| First of the lineage from here, alone | 2.11 ±0.89 | 4.92 ±0.73 | 6.78 ±1.09 | 7.12 ±1.75 | 6.65 ±1.36 |
| — evolved here, unable to learn | -2.03 ±0.35 | 0.89 ±0.07 | 0.88 ±0.11 | 6.86 ±0.99 | 8.57 ±2.49 |
| — its structure, learning set by hand | 1.21 ±0.52 | 3.97 ±0.41 | 5.68 ±0.55 | 6.86 ±0.99 | 7.02 ±1.57 |
| — its learning, structure set by hand | 2.03 ±0.48 | 5.19 ±0.46 | 6.72 ±0.64 | 8.00 ±0.00 | 7.58 ±0.21 |

How much more lineages are worth in the world where they evolved, lineage by lineage:

| More than | Calm | Restless |
|---|---|---|
| Genes drawn at random | +6.68 ±0.97 | +4.27 ±0.53 |
| Parents at random | +6.22 ±1.23 | +3.77 ±0.49 |
| Set by hand | +1.42 ±0.77 | +1.40 ±0.53 |
| By hand, with versions | +1.86 ±0.81 | +1.65 ±0.49 |
| By hand again, for this world | -0.69 ±1.49 | -1.04 ±0.50 |
| The random search in this world | +2.51 ±0.92 | +1.18 ±0.63 |
| Lineages from the other world | +1.10 ±1.22 | +0.36 ±0.71 |
| First against first: the random search | +2.25 ±1.23 | +0.49 ±1.09 |

**Predictions 1, 3, 4, 5, 6 and 7 hold; 2 holds but for one part.** First against first in the calm world, lineages are 2.25 ahead of the random search, and I had said less than 2. Four hold on the means only, as their margins reach further: 4 in the calm world (0.69 ±1.49, for at least 0.5), the restless part of first against first in 2 (0.49 ±1.09), 6, and 7 by a hair (0.11 ±0.30, for at least 0.1).

What this shows:

- **Selection makes whole bodies better from generation to generation**, from genes drawn at random: worth goes from -1.8 to 4.8 in the calm world, and from -2.1 to 2.2 in the restless one. With parents at random, next to nothing is gained. Most of the progress comes in the first 10 generations.
- **It finds better bodies than a random search** with as many lives, by 2.5 ±0.9 and 1.2 ±0.6.
- **It finds better bodies than those I had set by hand for longer lives**, by 1.4 to 1.9.
- **Genes do not replace learning here.** The same bodies, unable to learn, get 0.9 foods instead of 7.5 and 4.9. What genes pass on is how to be built and how to learn, not what to eat.

What does not go as hoped:

- **A body set by hand for these lives does as well or better.** It is ahead by 1.0 ±0.5 in the restless world. In the calm one it is ahead by 0.7 ±1.5, which is not settled; on new lands, with the same lineages, the review found 0.9 ±0.4. After about 10 generations lineages gain little: 0.4 ±0.6 and 0.4 ±0.3.
- **In the calm world, it is not shown that the learning that lineages found is better than mine**: with their structure, bodies are worth 4.8 with theirs and 5.6 with mine, 0.7 ±1.2 apart, and the order reverses on other lands (5.1 and 4.8, in the review). In the restless world theirs gives 2.2 and mine 1.2 (margin of the difference not computed).
- **It is not shown that lineages fit their own world.** They do better there than those from the other, by 1.1 ±1.2 and 0.4 ±0.7: neither excludes 0. No gene differs clearly between the two worlds.

### What this does not show

- That heredity as such is needed. In the review, a simple climb from the best of 100 bodies drawn at random, changed a little at a time with as many lives in all, did about as well in the calm world (4.3, against 4.3 for the first of each lineage, 3 lineages) and less well in the restless one (1.6, against 2.9).
- That genes invent anything: I chose which 13 genes exist and their bounds. They set numbers of cells, not new kinds of cells or senses.
- That versions of a meaning help in such short lives: the review found no clear gain from them, and genes do not agree on how many to have.
- That it would work among mortals: nobody dies, and exactly 8 of 32 reproduce.
- That these lineages are good at long lives: they were selected on 40,000 steps.

### Run it again

About 25 minutes on 18 cores when nothing else runs. `target/species.html` follows the run.

```sh
cargo run --release --example species
```

## 32. Can a body that reads learn a second language as fast as a newborn, and keep the first?

*Run on 29 December 2026.*

### Question

A language model learns all it knows once, then stops. Learning more afterwards is hard: what is new is learned slowly, or wipes out what was known. Here a reader reads a book in one language, letter by letter, then a book in another, with nothing to tell it that the book changed. Does it learn the second one as fast as a newborn would? Does it keep the first? Does each letter cost more as it knows more?

This is not about understanding a text. A reader only says, before each letter, how likely each letter is to come. It is the first step of what a language model does, on a much smaller scale.

### Setup

**Texts**: twenty books from Project Gutenberg, all in the public domain (their authors died between 1874 and 1930), listed in `examples/reading/texts.py`, which downloads and cleans them. They are not stored in this repository. Two themes in two languages: adventure (Jules Verne in French, Arthur Conan Doyle in English) and children's books (Comtesse de Ségur in French; Frances Hodgson Burnett and E. Nesbit in English). Four books, one of each, are for practice: all settings were chosen on them. Eight more were used by a reviewer to try rivals, then for a rehearsal of the whole run, after which these predictions were written. The last eight were read only once they were. Letters are lower-case, accents kept, with a space and three signs: 43 in all.

**A course**: 160,000 letters of a first book, then 160,000 of a second, then 40,000 more of the first. The last 20,000 letters of the first book are kept apart: they are never learned, and are asked at the end of each book, on a copy that learns nothing. Four kinds of course, each on 4 pairs of books (two books of each group, each with each):

- French adventure, then English children's book: both language and theme change;
- French adventure, then French children's book: the theme only;
- French adventure, then English adventure: the language only;
- English children's book, then French adventure: the first, the other way.

**The score**: before each letter, a reader gives the odds of each letter, and pays the bits it takes to tell the letter that came with these odds. Fewer is better: 5.4 is knowing nothing. No letter is given less than 1 chance in 43,000. Each letter is scored before the reader learns from it.

**The body** keeps memories of the contexts it meets, as the one of experiment 30 does of what it smells. Each memory belongs to the last letter read; its context is the two letters before it, and a fading trace of those before them. When a context is unlike all memories of its letter, a new one is made, up to 64 per letter, starting from what the nearest one knows. The 3 nearest memories give the odds, through links from the context to each letter that may come; each of these corrects its links by its own error.

Compared with:

- **counts**: for each context of up to 5 letters, how often each letter came after it, longer contexts mixed with shorter ones (absolute discounting). An old and strong way to model text;
- **counts that fade**: the same, but the counts of a context are halved when they add up to more than 64, so that what came lately weighs more;
- a **small network** of the usual kind: the last 5 letters, 128 hidden units, learning online by backpropagation, its first links drawn with another seed for each pair of books; and the same network that also **learns old moments again**: it keeps 20,000 moments drawn evenly from all it learned, and learns one of them again at each letter.

The body, counts, counts that fade and the network are also run **newborn** on the second book, and all but counts that fade are run **told**: a newborn reads the second book, and the first reader comes back with the first book, which is the best that keeping the first can do. The body is also run when it **stops learning** after the first book.

**Sorting texts** is given to the body, to counts and to the network in the same way, as a wrapper around the reader. It follows how often each letter came lately, over about the last 1,000 letters. When this has been, for 300 letters in a row, farther than 0.2 from all kinds of text it knows (adding the differences of all letters), it makes a new kind, with a reader of its own; it then uses the reader of the nearest kind, if one is within 0.2. Only that reader expects and learns; the others read along, without learning, so that they know the last letters when their kind comes back. A copy that is asked without learning still chooses its kind from what it reads. A new kind starts **from a copy** of the reader that was in use, or **from a newborn**: both are run for each reader, as which one is better depends on the reader. It is not told how many kinds there are (at most 4), nor when the text changes. As in [experiment 28](#28-can-a-body-find-by-itself-which-situation-it-is-in), the way to sort is given; which kinds exist is found.

| Given | Learned |
|---|---|
| The alphabet; the texts; how memories are made, asked and taught; that a kind of text shows in how often its letters come; how far apart two kinds must be, how long to wait, and whether a new kind starts from a copy or a newborn; all settings | Memories and their links; which kinds of text exist |

Settings were chosen on the practice books, with the mean bits over all letters of the four courses as the only aim: 14 tries for the body, 8 for counts, 13 for the network, 5 for counts that fade. The network that learns old moments again was not tuned. A first body, with a learning rate 20 times lower, learned much worse. The way to sort was not tuned either: its settings were set from how far apart the letter frequencies of the practice books are. French and English are about 0.33 apart, two themes of the same language 0.05 to 0.11. On the 12 practice and rehearsal books, the last 1,000 letters or so are within 0.16 of their whole book at least 99% of the time in 9 books, about 99% in two by Ségur (12993, 15059) and 95% in the third (12783); they stray up to 0.22, for a few hundred letters at a time: hence the 300 letters of patience. The official French children's books are by Ségur too. Its other settings are fixed: a kind follows its texts fast for its first 3,000 letters (3 times the weight of a letter), then by 1 in 10,000 at each letter; nothing is sorted in the first 3,000 letters read. The body without sorting lost about half of what it knew of the first language (it read the part kept apart 1.2 bits worse, where a newborn of the second book reads it 2.3 bits worse), which is why sorting was added, after the practice runs.

Margins are over the 4 pairs of books of each course (Student's), which are few. They are also narrower than they should be: the 4 pairs cross two books with two, and three of the four courses share the same two first books, so they are not 4 independent draws. The program prints the value of each pair, and the predictions are about each pair where they can be. The body and counts draw nothing at random.

### Predictions

Written after the rehearsal on the eight rehearsal books, before the official ones were read. "Where the language changes" means the three courses where it does, 12 pairs in all.

1. Readers that sort find 2 kinds of text in each pair where the language changes, and 1 in each pair where only the theme does. Which kinds are made depends only on the letters, not on the reader, so this is one test per pair, not one per reader.
2. The body that sorts from a copy reads the first 40,000 letters of the second book at most 0.10 bits worse than the body newborn, in each pair where the language changes; where only the theme changes, better by at least 0.3 in each pair. The body that does not sort gives the same numbers, as the new kind is a copy and learns the second book exactly as the plain body does: this tests the body, not the sorting.
3. In each pair where the language changes, the body that sorts from a copy loses less than 0.15 bits on the part of the first book kept apart, while the body that does not sort, and the network, lose more than 0.7. The network that sorts, from a copy or from a newborn, and the one that learns old moments again lose at least 0.2 more than the body that sorts.
4. In each pair where the language changes, when the first book comes back the body that sorts from a copy reads its first 10,000 letters at most 0.15 bits worse than the body that is told.
5. In each pair where the language changes, counts, and counts that sort from a copy, read the start of the second book worse than counts newborn by at least 0.3; counts that fade by at least 0.15. Counts that sort from a newborn are within 0.15 of counts newborn, but when the first book comes back they are worse than counts that are told by at least 0.1. Counts that sort from a copy read the second book exactly as counts do, by construction.
6. Counts that sort from a newborn read better than the body that sorts from a copy, at the end of the first book, at the start of the second and at its end, by at least 0.1 bits on the mean of each course where the language changes. The network reads worse than the body that sorts from a copy at the end of the first book and of the second.

These are facts of the design, not predictions: the body never holds more than 64 memories per letter, and has about 81% of them after the first book, nearly all of those of the letters that come often, so it does about as many products per letter in the second book as in the first (about 42,000); counts do 264 to 522, the network about 18,000, and twice that when it learns old moments again. The body that sorts from a copy holds about twice the numbers of the body that does not sort, once it found the second kind.

### Results

The 8 official books, 4 pairs per course. Bits per letter, fewer is better; ± is the 95% margin over the 4 pairs, too narrow as said above. French adventure, then English children's book:

| Reader | End of book 1 | Start of book 2 | Than its newborn | End of book 2 | Book 1 kept apart, at its end, then lost | Book 1 back | Numbers held | Products per letter, book 2 |
|---|---|---|---|---|---|---|---|---|
| Body | 2.36 | 2.78 | -0.02 ±0.04 | 2.15 | 2.36, +1.26 ±0.05 | 2.80 | 13.2 M | 41,858 |
| Body, newborn | | 2.80 | | 2.18 | +2.43 | 3.58 | 10.4 M | |
| Body, told | | 2.80 | | 2.18 | 0 | 2.29 | 23.2 M | |
| **Body that sorts** | 2.36 | 2.78 | -0.02 ±0.04 | 2.15 | 2.36, +0.07 ±0.02 | 2.39 | 26.1 M | 41,987 |
| Body that sorts, from a newborn | 2.36 | 2.86 | +0.06 ±0.00 | 2.18 | +0.11 | 2.47 | 23.4 M | 41,891 |
| Counts | 2.11 | 2.95 | +0.47 ±0.01 | 2.07 | 2.02, +0.09 | 2.14 | 4.0 M | 264 |
| Counts, told | | 2.48 | | 1.98 | 0 | 2.05 | 4.6 M | |
| Counts that sort | 2.11 | 2.95 | +0.47 ±0.01 | 2.07 | +0.00 | 2.06 | 6.6 M | 393 |
| **Counts that sort, from a newborn** | 2.11 | 2.57 | +0.09 ±0.02 | 1.98 | +0.14 ±0.01 | 2.30 | 4.7 M | 393 |
| Counts that fade | 2.10 | 2.75 | +0.28 ±0.01 | 2.02 | 2.02, +0.15 | 2.14 | 4.0 M | 522 |
| Network | 2.88 | 3.04 | -0.14 ±0.03 | 2.61 | 2.89, +1.54 ±0.17 | 3.24 | 33 k | 17,835 |
| Network, told | | 3.18 | | 2.68 | 0 | 2.80 | 66 k | |
| Network that sorts | 2.88 | 3.04 | -0.14 ±0.03 | 2.61 | +0.46 ±0.05 | 2.91 | 66 k | 17,964 |
| Network that sorts, from a newborn | 2.88 | 3.21 | +0.03 ±0.00 | 2.69 | +0.47 | 2.94 | 66 k | 17,964 |
| Network that learns old moments again | 2.74 | 3.19 | | 2.65 | 2.72, +0.48 ±0.02 | 2.92 | 153 k | 35,670 |

The two other courses where the language changes give the same picture. In each of their 8 pairs, and the 4 above, the body that sorts from a copy reads the start of book 2 between 0.09 better and 0.00 worse than the body newborn; it loses 0.04 to 0.09 on the part kept apart; and when book 1 comes back it is 0.07 to 0.12 behind the body that is told. Where only the theme changes, it reads the start of the children's book 0.47 to 0.52 better than a newborn, loses 0.11 to 0.24 of the adventure book, and finds no second kind, like every reader.

**All six predictions hold, in each pair where they are about pairs.** The closest: in prediction 3, the network that sorts lost 0.20 more than the body that sorts in one pair (0.203, for at least 0.2). This threshold was 0.25 until the review before the official run; at 0.25 this pair would have failed, as would one of the network that sorts from a newborn (0.216). In prediction 4, the body that sorts came back 0.12 behind the body that is told in one pair (for at most 0.15). In prediction 6, counts that sort from a newborn read the end of book 2 0.16 better than the body that sorts on one course (for at least 0.1).

What this shows:

- **Sorting texts by how often their letters come lets the body and counts learn a second language while losing little of the first**; the network that sorts still loses 0.25 to 0.50, against 1.3 to 1.8 without. It finds a second kind in each of the 12 pairs where the language changes (in the review, on practice and rehearsal books, 1,064 to 1,290 letters after the change), and in none of the 4 where only the theme does. It is given, and works around any reader.
- **Measured against its own newborn and its own told reader, the body that sorts from a copy is the only reader that, in every pair, is within 0.1 of its newborn on the new language, loses less than 0.1 bit of the old one, and comes back within 0.12 of the told reader.** In absolute bits, counts that sort from a newborn still read better. It does so because a copy of what it knew learns the new language as fast as a newborn would. Counts that start from a copy are 0.46 to 0.63 slower than a newborn; counts that start from a newborn lose 0.09 to 0.16 of the first book, and are 0.18 to 0.29 behind counts that are told when it comes back. The network that sorts, from a copy or not, loses 0.25 to 0.50 of the first book in the thousand letters or so before the new kind is found; the network that learns old moments again, which does not sort, loses 0.42 to 0.54. The body loses 0.04 to 0.09, probably because each of its memories learns on its own.
- **Its cost per letter does not grow, by design** (at most 64 memories per letter, about 81% of them filled after book 1): about 42,000 products per letter in each book. The numbers it holds double with the second kind.
- **Without sorting, the body is as fast as a newborn but loses about half of the first language** (1.1 to 1.3 bits on the part kept apart), and the network loses more (1.3 to 1.8). Learning in a new language does not slow it down; what it lacks on its own is a way to keep the old.

What does not go as hoped:

- **Counts that sort from a newborn read better than the body everywhere**, by 0.16 to 0.26 bits at the end of book 1 and at the start and end of book 2, and by 0.06 to 0.12 when book 1 comes back, with about 100 times fewer products per letter and 5 times fewer numbers. On these texts, the body is not the better reader; its gain is in how it moves from one language to the other, not in how well it reads either.
- **The keeping comes from the sorting, which I gave.** Which kinds exist is found, but that kinds show in letter frequencies, how far apart they must be and how long to wait were chosen by me, from the practice books.

### What this does not show

- That it understands anything: it foresees letters, with contexts of a few letters. It has no words, no meaning, and no notion of a theme. Two themes of the same language are, for it, the same kind of text.
- That it would work with languages that share most of their letters and their frequencies, or with many languages: one pair was tried here (a reviewer saw a third language, German, found and kept apart, on two other books, its umlauts written as ae, oe, ue, ss, as the alphabet has none).
- That it is good at reading: a small model of 5 letters, counts, does better, and real language models do far better with far more text.
- That kinds are found well in short texts: in a review, a second book of 1,000 letters made no kind, and one of 2,000 letters made a kind that then drifted back and came to duplicate the first (37 switches when the first came back); and texts that come back make it switch a few times in their first hundreds of letters.
- That margins are honest: 4 pairs crossing two books with two, with first books shared between courses, are not 4 independent draws. Values pair by pair are printed by the program, and were close to each other.

### Run it again

About 1.5 minutes on 18 cores, once the books are downloaded from Project Gutenberg. `target/reading.html` shows the curves and the tables.

```sh
python3 examples/reading/texts.py
cargo run --release --example reading
```


## 33. Can peers find by their own surprise which of them should read?

*Predictions written on 29 December 2026, before the official books were read; results added the same day.*

### Question

In [experiment 32](#32-can-a-body-that-reads-learn-a-second-language-as-fast-as-a-newborn-and-keep-the-first), a reader kept a reader of its own for each kind of text, and chose among them by how often each letter came: a way to sort that I gave. The model this project aims at, which we call **SPIN** (*Surprise-routed Peer Intelligence Network*), is made of many peers, each with what it learned, and no one above them. Here, can peers find among themselves which one should read a text, from nothing but how surprised each one is, as well as a reader given how to sort, and with few messages?

### Setup

**Texts, courses and score**: as in experiment 32: 160,000 letters of a first book, 160,000 of a second, 40,000 more of the first; the last 20,000 letters of the first book kept apart, never learned, asked at the end of each book on a copy that learns nothing; bits per letter, fewer is better; four kinds of course, 4 pairs of books each. The books of experiment 32 (20 in all) were used here for practice and rehearsal; eight new books, by the same authors, are the official ones: Jules Verne (*Vingt mille lieues sous les mers*, *L'île mystérieuse*), Comtesse de Ségur (*Les deux nigauds*, *Le général Dourakine*), Arthur Conan Doyle (*A Study in Scarlet*, *The Return of Sherlock Holmes*) and E. Nesbit (*The Story of the Treasure Seekers*, *The Phoenix and the Carpet*). The first 200 letters of each were looked at, to check its language, before the predictions; nothing else.

**Peers** (`src/texts/peers.rs`) wrap any reader, as the sorting of experiment 32 does. There is one peer at first. One peer reads at a time: it alone expects and learns. It follows how surprised it was lately (over about the last 100 letters) and how surprised it usually is. Peers compare themselves on the last 500 letters: the reading peer sends them to the others, who taste them (expect each letter, without learning) and answer with their bits per letter; the reading peer knows its own on these same letters. The text goes to the least surprised other peer if it took at least 0.2 bit fewer. They compare when the reading peer has been surprised (0.5 bit above its usual) for 300 letters in a row, waiting twice as long after each time comparing changed nothing; and, every 2,000 letters, while the reading peer is young (its first 20,000 letters) or while a newborn learns beside it. A young peer gives the text away only to one 1.5 bits better: a newborn does not yet know what it usually feels, and a copy, born with its parent's usual, would otherwise hand the text back and forth with its parent, as they start alike. If no other peer does better and the reading peer, not young, took 1.5 bits more than usual on these letters, a new peer is born, at most 4 in all: either **from a copy** of the least surprised peer, which reads at once; or **from a newborn**, which is sent the last letters, learns beside the reading peer, and is given the text once it does as well on the last 500 letters while the reading peer is still surprised, or is given up after 20,000 letters, or as soon as the text goes to another peer. A peer that is not reading learns nothing, and reads nothing unless it is sent letters to taste. A copy that is asked without learning still compares and chooses a peer, but gives birth to no one.

All peers live in one program. Messages are counted: each letter sent, each answer, each hand-over. Moving a whole reader when a copy is born is not counted, and the reader that sorts is shown with no messages although its idle readers read every letter. There is no network and no delay: what a delay costs is for a later experiment. Products are counted as in experiment 32; a peer that tastes a letter is billed only for expecting it (about 25,000 products for a body with 64 memories, against about 42,000 to expect and learn).

**Peers that all taste every letter** are run too: every peer is sent every letter and tastes it, and peers compare at every letter, on the last 500, with the same rules. This shows what asking only when surprised gives up, and what it saves.

Run for the body and for counts (the readers of experiment 32), each **from a copy** and **from a newborn**, and peers that all taste every letter (from a copy for the body, from a newborn for counts, the better of the two for each in experiment 32). Compared with the **reader that sorts** of experiment 32, with its settings (from a copy for the body, from a newborn for counts); with the **reader that sorts faster**, proposed in review (letter frequencies over about 500 letters instead of 1,000, and up to 0.28 from a kind instead of 0.2); and with each reader plain, newborn on the second book, and told. The network of experiment 32 is not run here.

| Given | Learned |
|---|---|
| The alphabet; the texts; each reader; that a peer reads, is surprised, and asks; how long a peer is young, how surprised it must be to ask or give birth, how much better another must do, how many letters are tasted; whether a new peer is a copy or a newborn; all settings | What each peer knows; how many peers there are; which one reads |

Settings were chosen on the 4 practice books (4 courses of one pair) and on the 8 official books of experiment 32, read once more (4 courses of four pairs), in about twelve rounds of changes to the rules, each judged on how much of the first book was lost, how far the first book was read from the told reader when it came back, and how many peers were made. The first rules failed in several ways, which shaped the ones above: a peer judging itself against its own usual could never notice it was the wrong one when it was a newborn (it is surprised by everything); comparing a reader's recent surprise with another's on other letters gave wrong hand-overs; two twins compared every few hundred letters handed the text back and forth. Peers that all taste every letter were judged on the same rounds. Measured on the practice books by a reviewer, as bits above its usual on the last 500 letters, a lone peer's surprise rises by up to 0.62 (body) and 0.95 (counts) when the theme changes, up to 0.91 and 1.20 on passages within a book, and by 2.2 to 4.2 when the language changes: hence 1.5 bits to give birth, which leaves counts only about 0.3 bit of margin within a book.

The reader that sorts was first given three other settings on the same books, all following letter frequencies faster (over 500 or 250 letters, waiting 100 to 300 letters) with the same 0.2 apart: it then found a new kind sooner and lost a little less of the first book with the body, but made 3 or 4 kinds where there are 2, split themes, and was farther from the told reader when the first book came back. A reviewer then also let letter frequencies stray farther from a kind (0.28), which fixed this in all but one pair of the practice and again books, where it made its new kind in the wrong book and lost 1.16 bits; that setting is run here as the reader that sorts faster.

The rules were then frozen and run on the 8 rehearsal books of experiment 32 (twice, to check that it gives exactly the same numbers). After the review, products of tasting peers were billed at their real cost and the reader that sorts faster was added; the rehearsal was run again, after which these predictions were written. Margins are over the 4 pairs of each course, too narrow, as in experiment 32. Nothing is drawn at random. Values pair by pair are printed with 3 decimals, and predictions are judged on these; a mean of a course, when a prediction is about it, is the mean of these 4 values.

### Predictions

"Where the language changes" means the three courses where it does, 12 pairs. "Body peers" means the row *body peers* (from a copy); "counts peers" means the row *counts peers, from newborn*.

1. Body peers and counts peers end with 2 peers in each pair where the language changes, and 1 in each pair where only the theme does; where the language changes, the reading peer changes exactly once in the second book and once when the first book comes back, and the first peer reads at the end.
2. In each pair where the language changes, body peers and counts peers give the second book to another peer sooner than the body that sorts makes its new kind. This mostly compares how fast each one is set to react (about 100 letters of surprise and 300 of patience, against about 1,000 letters of frequencies and 300 of patience). When the first book comes back, counts peers give it back to the first peer within 400 letters, body peers within 1,200.
3. In each pair where the language changes, the body's peers that all taste every letter lose less of the part kept apart than the body that sorts, and read the first book, when it comes back, closer to the told body.
4. In each pair where the language changes, body peers lose at most 0.03 bit more than the body that sorts on the part kept apart, and read the first book, when it comes back, at most 0.06 bit farther from the told body than it.
5. In each pair where the language changes, counts peers read the first book, when it comes back, at least 0.05 bit closer to the told counts than counts that sort from a newborn. On the mean of each course where the language changes, counts peers lose at least 0.02 bit less of the part kept apart than counts that sort from a newborn.
6. In each pair where the language changes, body peers read the start of the second book at most 0.10 bit worse than the body newborn, and counts peers at most 0.10 worse than counts newborn. For body peers this holds nearly by construction: they read as the plain body until the new peer is born, and a copy then learns as the body would.
7. On the mean of each course where the language changes, body peers and counts peers send at most 0.15 message per letter during the second book; peers that all taste every letter at least 1.9.
8. On the mean of each course where the language changes, body peers do at most 1.1 times the products per letter of the body that sorts during the second book, and the body's peers that all taste every letter at least 1.5 times; counts peers do fewer than counts that sort from a newborn, which is mostly a matter of design (sorting adds 43 products per letter for each kind and one more).
9. Body peers from a newborn fail to give the second book to the newborn in at least one pair where the language changes: a body newborn does not learn a new language faster than a body that goes on, so it is seldom less surprised than the reading peer.
10. The reader that sorts faster does better than body peers on most pairs, but fails on some: of the 12 pairs where the language changes, the body that sorts faster loses less of the part kept apart than body peers in at least 6; but body peers and counts peers lose less than 0.2 bit in each of the 12, while the body that sorts faster or counts that sort faster, from a newborn, lose more than 0.5, or read the start of the second book more than 0.3 bit worse than their newborn, in at least one.

### Results

The 8 official books, 4 pairs per course. Bits per letter, fewer is better; ± is the 95% margin over the 4 pairs, too narrow as said above. French adventure, then English children's book:

| Reader | End of book 1 | Start of book 2 | Than its newborn | Book 1 kept apart, lost | Book 1 back | Letters before another reads, book 2, then book 1 back | Messages per letter, book 2 | Products per letter, book 2 |
|---|---|---|---|---|---|---|---|---|
| Body | 2.29 | 2.88 | +0.03 ±0.03 | +1.18 ±0.08 | 2.83 | | | 41,856 |
| Body, newborn | | 2.85 | | +2.24 | 3.59 | | | 41,761 |
| Body, told | | 2.85 | | 0 | 2.35 | | | 41,761 |
| Body that sorts (experiment 32) | 2.29 | 2.88 | +0.03 ±0.03 | +0.06 ±0.01 | 2.43 | 1,050, 652 | | 41,984 |
| Body that sorts faster | 2.29 | 2.88 | +0.03 ±0.03 | +0.04 ±0.02 | 2.39 | 1,026, 275 | | 41,984 |
| **Body peers** | 2.29 | 2.88 | +0.03 ±0.03 | +0.06 ±0.01 | 2.45 | 308, 910 | 0.044 | 42,944 |
| Body peers, from a newborn | 2.29 | 2.87 | +0.02 ±0.00 | +0.08 ±0.05 | 2.43 | 1,510, 306 | 0.061 | 43,151 |
| **Body peers, all taste** | 2.29 | 2.88 | +0.03 ±0.03 | +0.02 ±0.00 | 2.39 | 248, 361 | 1.997 | 66,706 |
| Counts | 2.05 | 3.06 | +0.53 ±0.05 | +0.07 ±0.03 | 2.14 | | | 264 |
| Counts, newborn | | 2.53 | | +3.52 | 4.14 | | | 264 |
| Counts, told | | 2.53 | | 0 | 2.07 | | | 264 |
| Counts that sort, from a newborn (experiment 32) | 2.05 | 2.61 | +0.08 ±0.02 | +0.11 ±0.03 | 2.29 | 1,050, 652 | | 393 |
| Counts that sort faster, from a newborn | 2.05 | 2.61 | +0.08 ±0.03 | +0.05 ±0.01 | 2.17 | 1,026, 275 | | 393 |
| Counts peers, from a copy | 2.05 | 3.10 | +0.57 ±0.06 | +0.07 ±0.03 | 2.14 | 302, none | 0.078 | 284 |
| **Counts peers, from a newborn** | 2.05 | 2.57 | +0.04 ±0.00 | +0.05 ±0.01 | 2.17 | 603, 292 | 0.205 | 301 |
| Counts peers, all taste, from a newborn | 2.19 ±0.32 | 2.55 | +0.02 ±0.00 | +0.05 ±0.01 | 2.18 | 442, 276 | 3.255 | 685 |

Where only the theme changes, body peers and counts peers stay one peer and read exactly as the plain reader, as does each reader that sorts; counts peers that all taste every letter made a second peer in 3 of the 4 pairs, which read book 1 back up to 0.03 worse than counts that sort.

**Seven predictions hold, three fail.**

1. Holds. Body peers and counts peers end with 2 peers in each of the 12 pairs where the language changes, with one change of reader in book 2 and one when book 1 comes back, the first peer reading at the end; and 1 peer where only the theme changes.
2. Holds. Body peers give book 2 to the new peer after 298 to 323 letters, counts peers after 578 to 617, against 859 to 1,383 for the body that sorts. When book 1 comes back, counts peers give it back within 275 to 315 letters, body peers within 370 to 976.
3. Holds. In each of the 12 pairs, the body's peers that all taste lose 0.015 to 0.026 of the part kept apart, against 0.029 to 0.069 for the body that sorts, and read book 1 back 0.041 to 0.055 from the told body, against 0.061 to 0.104.
4. Holds. Body peers lose at most 0.013 more than the body that sorts on the part kept apart (for at most 0.03), and read book 1 back at most 0.038 farther from the told body (for at most 0.06).
5. **Fails in one pair.** Counts peers read book 1 back 0.046 to 0.193 closer to the told counts than counts that sort from a newborn: in 11 of the 12 pairs by at least 0.05, but by 0.046 in one (*L'île mystérieuse*, then *A Study in Scarlet*). On the course means they lose 0.050 to 0.080 less of the part kept apart (for at least 0.02).
6. Holds. At the start of book 2, body peers are at most 0.052 worse than the body newborn, counts peers at most 0.041 worse than counts newborn.
7. **Fails on one course.** Body peers send 0.044 to 0.052 message per letter in book 2, counts peers 0.054 and 0.063 on two courses, but 0.205 on the first (for at most 0.15): 0.35 in the two pairs whose book 2 is *The Story of the Treasure Seekers*, 0.06 in the two others. Their change of reader counts show no extra hand-over there. These pairs send exactly 45,512 messages more than the two others, which is what a newborn that learned beside the reading peer and was given up costs: 500 letters sent at its birth, 2 messages for each of its 20,001 letters, and 10 comparisons of 501 messages while it was there. So a passage of that book most likely surprised counts more than 1.5 bits above their usual; this was found from the counts, not checked by looking inside. Peers that all taste every letter send 1.996 to 3.255 (for at least 1.9).
8. Holds. Body peers do 1.02 to 1.03 times the products per letter of the body that sorts in book 2, the body's peers that all taste 1.58 to 1.59 times; counts peers do 277 to 301, against 393 for counts that sort.
9. Holds. Body peers from a newborn give book 2 to no one in 4 of the 12 pairs, and lose 1.14 to 1.23 bits of book 1 in those.
10. **Fails.** The body that sorts faster loses less of the part kept apart than body peers in all 12 pairs (for at least 6), and body peers and counts peers lose less than 0.2 in each pair (at most 0.078). But the readers that sort faster did not fail on these books: they lose at most 0.094 and read the start of book 2 at most 0.101 worse than their newborn. The failures seen before, in one pair of the practice and again books and two pairs of the rehearsal books, did not come back.

What this shows:

- **Peers find which of them should read from their own surprise alone, with no frequencies of letters given, and as well as the reader given how to sort.** Body peers lose as little of the first book as the body that sorts (0.02 to 0.07), and come back within 0.04 of it; counts peers, from a newborn, do better than counts that sort on both. With body peers and counts peers, each of the 16 pairs ends with as many peers as there are languages, and the reader changes only when the book does.
- **Asking only when surprised costs little**: about 0.05 message per letter in most courses, and 2 to 3% more products than the body that sorts. The body's peers that all taste every letter keep the first book best on average (0.02 lost, within 0.06 of the told body when it comes back; in 2 pairs the body that sorts faster lost slightly less), for 2 messages per letter and 1.6 times the products.
- **A peer born as a copy works for the body; a peer born new works for counts**: a body newborn does not learn faster than a copy, and failed to take the text in 4 of the 12 pairs; counts from a copy read the start of the new language 0.5 to 0.6 bit worse than a newborn, so counts peers from a copy read as plain counts do: they keep the first book (0.07 lost, as plain counts) but read the second as poorly, change reader up to 7 times in book 2, and never give book 1 back to the first peer.
- **What is given is less, not nothing**: how surprised a peer must be, for how long, how much better another must do, and how many letters are tasted were chosen by me on practice books, in about twelve rounds.

What does not go as hoped:

- **The reader that sorts faster, set in review, does better than peers that ask only when surprised**: on these books it loses 0.004 to 0.051 of book 1 against 0.017 to 0.066 for body peers, and reads book 1 back 0.037 to 0.056 from the told body, against 0.046 to 0.114. It is given that kinds of text show in letter frequencies; peers are not, but here this did not make them better. Only peers that all taste every letter match it.
- **Counts peers sometimes send many messages to no avail** (prediction 7), and when book 1 comes back the reader that sorts faster switches between its readers up to 11 times, as in review, where body peers and counts peers from a newborn switch once (counts peers that all taste switch 3 times in four pairs).
- **Peers do not read better than the readers they are made of**: the body still reads 0.2 bit worse than counts, as in experiment 32.

### What this does not show

- That peers would work over a network: all peers live in one program, messages cost nothing and arrive at once. A delay of a few hundred letters would change how soon the text is handed over.
- That it works with more than two kinds of text, or with many peers: at most 2 were ever needed on the official books (4 for counts peers that all taste, which made extra peers in book 1, and 3 for counts peers from a copy in two pairs).
- That peers learn from each other: each learns only what it reads.
- That margins are honest: as in experiment 32, the 4 pairs of a course share their books. Values pair by pair are printed by the program.
- That the settings are not fitted to these kinds of books: the official books are new, but by the same four authors as the practice and rehearsal books.

### Run it again

About 1.5 minutes on 18 cores, once the books are downloaded from Project Gutenberg. `target/peers.html` shows the curves and the tables; `rehearsal`, `again` or `practice` after the folder of texts runs the other books.

```sh
python3 examples/reading/texts.py
cargo run --release --example peers
```


## 34. Can a body that reads keep its memory on disk, and read as fast?

*Predictions written on 29 December 2026, before the official pairs were run; results added the same day.*

### Question

So far every reader holds all it knows in RAM, and is saved as text in SQLite: to wake it, all of it is read again. A body that has read two books holds about 13 million numbers. Many peers ([experiment 33](#33-can-peers-find-by-their-own-surprise-which-of-them-should-read)), on a small machine, would not fit. Yet at each letter the body touches little: the contexts of the memories of the last letter (at most 64, 33 KB; all contexts together are about 1.4 MB), then the links of 3 of them (22 KB each). Can the links stay on disk, with only a part in RAM, and the body read as fast, with exactly the same results?

### Setup

**Course**: the body of experiment 32 reads, and learns at each letter, 160,000 letters of a French adventure book, 160,000 of an English children's book, then the first 40,000 of the French book again. Scored as in experiment 32, in bits per letter. Practice: *4791* then *1874*. Official: the four pairs of experiment 33 of the same kinds (*Vingt mille lieues sous les mers* or *L'île mystérieuse*, then *The Story of the Treasure Seekers* or *The Phoenix and the Carpet*). Each store reads each pair in a process of its own, one after another, on an otherwise quiet machine (18 cores, an internal SSD).

**Stores** (`src/storage/links.rs`): the reader on a store (`src/texts/stored.rs`) keeps the contexts of its memories in RAM, and the links of each memory in a record of 5,590 numbers (22,360 bytes), found by its number. Room for 64 memories per letter, 2,752 records, 61.5 MB; the body ends the course with about 2,330 of them.

| Store | What it is |
|---|---|
| Today | The body as it is (`Reads`): all in RAM, saved as text (JSON) in a row of SQLite |
| RAM | The reader on a store, all records in RAM: the control for the store itself, and for RAM. Today holds about 15 MB more for the same numbers, as the system rounds up the size of each of its many small rows of links (520 bytes become 640) |
| Mapped | The records in a file mapped in memory: the system reads a page when it is touched, and may drop it when memory is short |
| Plain, 50% or 25% | The records in a plain file, read and written past the system's cache (`F_NOCACHE`); room in RAM for 1,376 or 688 of the most recently used records (about 59% or 29% of those the body holds). A record pushed out is written back if it changed, which nearly every one has, as it was learned on. Nearly every read is a read from the disk: records share pages at their edges, and a page the system still holds is served from memory |
| SQLite, 25% | The records in SQLite, one row each, with the same room in RAM as Plain 25%. SQLite reads and writes through the system's cache, which is not counted as the program's RAM |

**Measured**: whether every odds it foresaw are the same, bit for bit, as today's (a hash of all of them); letters per second; the most RAM the process held while reading, then once it has slept and woken; records read from and written to disk, and the time spent on each. Today and Mapped are then put to sleep (Today: its whole state written as text in SQLite, with the project's settings; Mapped: the records written to their file, and the contexts as text in a small file), woken in the same process, and read 20,000 letters more of the French book, which must also give the same odds. Mapped's sleep ends with a full flush to the disk (`F_FULLFSYNC` on macOS), heavier than SQLite's.

| Given | Learned |
|---|---|
| The body and its settings; how records are laid out and cached; the room in RAM | Nothing new: what the body learns is the same as in experiment 32 |

On the practice pair, a room of a tenth was tried first: it read 2,009 letters per second, 37 times slower than today, with 1.8 records read per letter, and took 3 minutes; it was replaced by a quarter. All stores gave the same odds as today. Today's sleep raised its peak RAM from 75 to 432 MB, as its whole state is written as text at once. A review before the official run measured that a random read of a record past the system's cache takes about 0.1 ms on this disk and a write about 0.17 ms, which is most of Plain's time.

Limits known beforehand:

- The system's cache of the disk cannot be emptied without an administrator, so the mapped file and SQLite are read warm, from the system's cache; only the plain file reads from the disk itself.
- The mapped file is never short of memory here: the machine has 48 GB, so the system keeps all of it in RAM, and it is counted in the program's RAM. Whether it reads as fast with only a part of it in RAM is not tested.
- Each pair is run once, so times have no margin. Plain 25% alone writes about 6 GB to the disk per pair.

### Predictions

For each of the 4 official pairs:

1. Every store gives the same odds as today, bit for bit, on the course; and Mapped, after sleeping and waking, the same as today after waking.
2. Mapped reads at least 0.9 times as many letters per second as RAM, and after waking at least 0.9 times as many as today after waking.
3. Mapped wakes at least 20 times faster than today, and sleeps at least 5 times faster. Today's peak RAM with sleep is at least 3 times its peak while reading; Mapped's at most 1.2 times.
4. Mapped's peak RAM while reading is at least 90% of RAM's: here, it holds the whole file in RAM.
5. Records read from disk per letter: 0.06 to 0.25 for Plain 50%, 0.5 to 1.2 for Plain 25% and SQLite 25%; and as many written, within 10%.
6. Plain 50% reads 2 to 6 times slower than RAM, Plain 25% more than 10 times slower, SQLite 25% 3 to 8 times slower.
7. Peak RAM while reading: Plain 50% at most 70% of RAM's, Plain 25% at most 45%. This follows from the room given, and checks that nothing else is held.

### Results

The four official pairs; each store read each pair once. *Vingt mille lieues sous les mers*, then *The Story of the Treasure Seekers*:

| Store | Seconds | Letters per second | Same odds | Peak RAM while reading | With sleep | Records read from disk (seconds) | Written (seconds) | Sleep | Wake | Letters per second after waking |
|---|---|---|---|---|---|---|---|---|---|---|
| Today | 4.9 | 74,018 | yes | 75.0 MB | 427.6 MB | | | 518 ms | 254 ms | 70,078 |
| RAM | 4.6 | 77,592 | yes | 59.4 MB | | | | | | |
| Mapped | 4.6 | 77,478 | yes | 58.0 MB | 60.9 MB | | | 41 ms | 4.6 ms | 75,635 |
| Plain 50% | 16.3 | 22,082 | yes | 38.5 MB | | 42,440 (3.5) | 43,131 (7.9) | | | |
| Plain 25% | 84.6 | 4,255 | yes | 23.2 MB | | 289,293 (26.3) | 290,148 (53.1) | | | |
| SQLite 25% | 23.8 | 15,130 | yes | 27.1 MB | | 289,293 (2.5) | 290,148 (16.5) | | | |

The three other pairs give nearly the same numbers: the body ends with 2,316 to 2,323 memories in each.

**All seven predictions hold, in each of the 4 pairs.**

1. Every store gives the same odds as today, bit for bit, on the course; and Mapped after waking the same as today after waking.
2. Mapped reads 0.996 to 1.001 times as many letters per second as RAM, and after waking 1.04 to 1.08 times as many as today after waking.
3. Mapped wakes 35 to 62 times faster than today (4.2 to 7.1 ms against 249 to 259 ms), and sleeps 13 to 16 times faster (29 to 41 ms against 463 to 518 ms). Today's peak RAM with sleep is 5.7 times its peak while reading (426 to 429 MB against 75 to 76); Mapped's is 1.05 times.
4. Mapped's peak RAM while reading is 96 to 98% of RAM's.
5. Records read per letter: 0.118 to 0.125 for Plain 50%, 0.80 to 0.83 for Plain 25% and SQLite 25%; written: 1.6% and 0.3% more than read.
6. Against RAM, Plain 50% reads 3.5 to 3.8 times slower, Plain 25% 18 to 19 times slower, SQLite 25% 5.0 to 5.2 times slower.
7. Peak RAM while reading: Plain 50% 65% of RAM's, Plain 25% 39 to 40%.

The closest: in prediction 7, Plain 50% held 65.5% of RAM's peak in one pair (*L'île mystérieuse*, then *The Phoenix and the Carpet*, for at most 70%); in prediction 4, Mapped held 96.4% of RAM's in the same pair (for at least 90%).

What this shows:

- **The links of a reader can be kept outside its own RAM without changing anything it foresees or learns**: in every store, every number is the same, bit for bit; and, for the mapped file, also after sleeping in it and waking.
- **A file mapped in memory reads as fast as RAM, and sleeps and wakes far faster than saving as text**: 4 to 7 ms to wake instead of a quarter of a second, and no burst of RAM when it sleeps and wakes (today's text of the whole body takes 350 MB more for an instant). Its wake reads only the small file of contexts and maps the records, which then come in as they are touched; today's reads the whole body back at once. A sleeping reader is then two files on disk, and needs no RAM of its own.
- **Holding only a part of the links in RAM costs time, and costs it in writing**: with 59% of the records in RAM, a record is read about once every 8 letters and the reader is 3.5 times slower; with about 30%, about 4 records are read every 5 letters and it is 18 times slower. About half to two thirds of the time goes into writing back records that were learned on. SQLite with the same room is faster than the plain file, most likely because it reads and writes through the system's cache, which this measure does not count as RAM, and groups its writes.
- **The store itself costs nothing**: the reader on a store in RAM is 3 to 5% faster than today and holds a fifth less RAM, as the system rounds up the many small rows of today's body.

What does not go as hoped:

- **A small machine is not shown to work**: here the mapped file was always all in RAM. When records are really read from the disk, as with the plain file, keeping a quarter of them in RAM makes the reader 18 times slower. The reader jumps from the memories of one letter to those of another at each letter, so few records stay useful in a small room.

### What this does not show

- That the mapped file reads as fast when memory is short: the machine has 48 GB, and the system kept the whole file in RAM. On a machine with little memory, it would read the disk as the plain file does.
- That it holds cold: the system's cache of the disk could not be emptied, so the mapped file and SQLite were read warm, and the records touched after waking came from the system's cache.
- That other readers gain as much: only the body was put on a store. Counts are small enough to stay in RAM.
- Anything about the times beyond this machine and this disk: each pair was run once.

### Run it again

About 10 minutes, once the books are downloaded. It writes several tens of GB to the disk, most of it for the stores with a room of a quarter. `target/memory.html` shows the tables; without `official`, it runs the practice pair in 2.5 minutes.

```sh
python3 examples/reading/texts.py
cargo run --release --example memory -- target/texts official
```

## 35. Can a body read fast with only a part of its memory in RAM?

*Predictions written on 29 December 2026, before the official pairs were run; revised the same day after a review, still before; results added the same day.* The review found two faults in the journal's flush, which the official run does not use: it could loop forever, and a write after it could read past the end of the file; both were fixed. It also found that the first rival for frequent letters, *most asked, never forgotten*, was unfair, and *frequent letters kept* was added. Prediction 2 was lowered from 1.8 to 1.6 times, as a fourth practice run gave 1.88, and prediction 5 was rewritten for the new rival. The first versions of predictions 2 and 5 would also have held.

### Question

In [experiment 34](#34-can-a-body-that-reads-keep-its-memory-on-disk-and-read-as-fast), a body whose links were in a plain file, with a quarter of them in RAM, read 18 times slower than in RAM: about 0.8 records read from the disk per letter, and as many written back, as nearly every record pushed out of RAM has been learned on, and a write cost more than a read. The aim agreed before this experiment was to come under 2 times slower with a quarter in RAM, by keeping the records of frequent letters in RAM, by laying out the records of a letter side by side on the disk, and by writing in batches. Which of these helps, and how close does it come?

### Setup

**Course, pairs and scoring**: as in experiment 34. Each store reads each pair in a process of its own, one after another, in the order of the table.

**The journal** (`Logged` in `src/storage/links.rs`):
- The records are in a file read and written past the system's cache, as in Plain, and the most recently used are kept in RAM.
- A record pushed out that has changed is not written at its place. It waits with others, and 32 of them (715 KB) are written together, one after the other, in a free segment of the file; its old place is then dead.
- When no segment is free and the file holds twice the records alive, the segment with fewest records alive is read whole, and those records are written again with the next batches. These segment reads are counted apart from the records read.
- The room counts the records waiting: of 688 records (a quarter), 656 are the cache. For an instant, while a segment is freed, up to 15 more may wait (corrected after the run, from "about 10").
- Where each record is, is kept only in RAM: the file cannot be opened again by another process. The journal can be flushed, but here it never sleeps. (A sentence saying that its file then grows instead of freeing segments was removed after the run, when the flush was changed.)

| Store | What it is |
|---|---|
| Today | The body as it is: all in RAM, saved as text in SQLite (experiment 34) |
| RAM | The reader on a store, all records in RAM: the control |
| Plain, 25% or 10% | The plain file of experiment 34, room in RAM for 688 or 275 records (about 29% or 12% of those the body holds) |
| Journal, 25% or 10% | The journal, with the same room |

**The other two ideas, measured without a store**: the runner records which records the body asks for, in order, and counts how many records caches of the same room would read from the disk per letter (`--bound`; records made are not counted, as they are made in RAM):

- *used longest ago*: the cache of Plain and the journal.
- *most asked, never forgotten*: keeps the records asked for most often since the start.
- *frequent letters kept*: the letters asked for most often over the whole course, given in advance (which favours it), keep all their records in RAM, up to three quarters of the room; the other records share the rest, used longest ago out.
- *side by side*: keeps all the records of a letter together, reads all of them when one is missing, and pushes out whole letters. It is also counted in letters read and in bytes, as a letter's records would be read in one go.
- *knowing the future*: pushes out the record that will be asked for last. No cache of that room that reads a record at a time can read fewer (Bélády).

**Measured**: as in experiment 34, and also the segments read to free them, the time spent on it, and the size of the journal's file at the end.

| Given | Learned |
|---|---|
| The body and its settings; how records are laid out, cached and written; the room in RAM | Nothing new: what the body learns is the same as in experiment 32 |

**On the practice pair** (*4791* then *1874*):

- Run four times, Plain and the journal each time. The journal read 1.88 to 2.41 times as many letters per second as Plain at 25%: 7,344 to 10,291 against 3,904 to 4,316. It stayed 7.4 to 10.5 times slower than RAM. The lowest ratio was the last run, while another test was writing to the disk.
- At 10%, run twice, it read 2.13 and 2.38 times as many as Plain (4,017 and 4,394 against 1,890 and 1,846).
- The journal spends 2.3 to 4.5 s writing, against Plain's 52 to 58 s. In the last run, at 25%, reading records took 34.1 s, writing 4.5 s, and freeing 10,847 segments 3.9 s. Reading is now 80% of its time on disk, at 79 to 114 µs per record.
- Its file ended at 105.9 MB, 2.03 times the records it holds.
- Records read per letter, at 25% and 10%:
  - used longest ago: 0.798 and 1.790;
  - most asked, never forgotten: 1.644 and 3.937;
  - frequent letters kept: 0.757 and 1.736, about 5% and 3% fewer;
  - side by side: 26.5 and 50.8 records (0.42 and 0.80 letters, 0.59 and 1.14 MB per letter, against 18 and 40 KB for used longest ago);
  - knowing the future: 0.318 and 0.914.
- At each letter only 3 of a letter's memories are asked for, so reading a whole letter reads mostly what is not needed. At the rate the journal reads a segment (0.38 to 0.5 µs per KB), side by side would spend roughly 0.2 to 0.3 ms per letter on the disk, about 3 times more than reading records one at a time; this is an estimate, not a measure.
- Reading the records that will be needed at once, in parallel threads, was tried first. They are rarely missing more than 3 at a time, and it gained 0 to 6%. It was dropped, and that code is not kept.

**What this means for the aim, before the official run**: even a cache that knows the future reads 0.32 records per letter with a quarter in RAM. At 79 µs a read, the best mean seen here, that is about 25 µs per letter on top of the 13 µs per letter of RAM: about 3 times slower. This is an estimate, as faster reads may exist on this disk, but the aim of 2 times slower is not expected to be met by a cache of that room, and the journal does not meet it.

Limits known beforehand:

- Each pair is run once. Times vary by up to a third between runs, so ratios near a limit are not settled. Each journal run comes right after a Plain run that wrote several GB.
- The journal's file may grow to twice the records alive: it trades disk space for fewer writes.
- What it does after sleeping is not tested, and its file could not be woken by another process.

### Predictions

For each of the 4 official pairs:

1. Every store gives the same odds as today, bit for bit.
2. The journal reads at least 1.6 times as many letters per second as Plain with the same room, at 25% and at 10%.
3. Writing takes at most 15% of the journal's time on disk (reading, writing, and reading segments to free them), at both rooms.
4. The journal reads from the disk at most 10% more records per letter than *used longest ago* with the same room (its cache is a little smaller).
5. At both rooms: *most asked, never forgotten* reads at least 1.5 times as many records per letter as *used longest ago*; *frequent letters kept* reads at least 0.85 times as many, so it saves at most 15%; *side by side* reads at least 10 times as many bytes.
6. *Knowing the future* reads at least 0.25 records per letter at 25%, and at least 0.7 at 10%.
7. The aim is not met: the journal 25% is at least 4 times slower than RAM.
8. The journal's peak RAM while reading is at most 1.3 times Plain's with the same room. As a check of the code, which caps it, its file is at most 2.1 times the records it holds.

### Results

The four official pairs; each store read each pair once, about 30 minutes in all. *Vingt mille lieues sous les mers*, then *The Story of the Treasure Seekers*:

| Store | Seconds | Letters per second | Same odds | Peak RAM while reading | Records read from disk (seconds) | Records written (seconds) | Segments read to free them (seconds) | File |
|---|---|---|---|---|---|---|---|---|
| Today | 5.0 | 71,540 | yes | 75.0 MB | | | | |
| RAM | 4.9 | 73,827 | yes | 59.5 MB | | | | |
| Plain 25% | 89.7 | 4,011 | yes | 23.1 MB | 289,293 (27.5) | 290,148 (57.0) | | |
| Journal 25% | 38.7 | 9,294 | yes | 25.6 MB | 300,559 (27.2) | 355,552 (2.4) | 10,963 (2.9) | 105.2 MB |
| Plain 10% | 197.9 | 1,820 | yes | 14.3 MB | 657,629 (63.3) | 658,356 (129.1) | | |
| Journal 10% | 89.9 | 4,004 | yes | 15.8 MB | 680,743 (68.5) | 887,616 (6.2) | 27,591 (7.3) | 105.2 MB |

Records read from the disk per letter by the caches, on the same pair:

| Room | Used longest ago | Most asked, never forgotten | Frequent letters kept | Side by side (letters read) | Knowing the future |
|---|---|---|---|---|---|
| 25% | 0.804 | 1.697 | 0.760 | 26.8 (0.42) | 0.319 |
| 10% | 1.827 | 4.061 | 1.736 | 50.9 (0.80) | 0.931 |

The three other pairs give nearly the same numbers.

**All eight predictions hold, in each of the 4 pairs.**

1. Every store gives the same odds as today, bit for bit.
2. The journal reads 2.18 to 2.32 times as many letters per second as Plain at 25%, and 2.16 to 2.48 times at 10%.
3. Writing takes 6.9% to 7.4% of the journal's time on disk at 25%, and 7.2% to 7.7% at 10%.
4. The journal reads 3.8% to 3.9% more records per letter than *used longest ago* at 25%, and 3.4% to 3.5% more at 10%.
5. *Most asked, never forgotten* reads 2.07 to 2.23 times as many records as *used longest ago*. *Frequent letters kept* reads 0.935 to 0.952 times as many, so it saves 4.8% to 6.5%. *Side by side* reads 27.5 to 33.3 times as many bytes.
6. *Knowing the future* reads 0.319 to 0.331 records per letter at 25%, and 0.931 to 0.947 at 10%.
7. The journal 25% is 7.9 to 8.9 times slower than RAM (Plain 25%: 18.3 to 20.5 times). At 10%, 18.3 to 18.4 times (Plain 10%: 39.7 to 45.4).
8. The journal's peak RAM is 1.09 to 1.11 times Plain's at 25%, and 1.10 to 1.16 times at 10%. Its file is 2.03 to 2.04 times the records it holds.

**What it shows**:
- Writing in batches removes most of the cost of writing. The journal spends 20 to 26 times less time writing than Plain, for 1.2 to 1.35 times as many records; counting the segments it reads to free them, which only batches need, 9 to 11 times less. It is about twice as fast in all.
- With room in RAM for a quarter of the 2,752 records (about 30% of those it holds), its peak RAM is 0.43 to 0.44 times the RAM store's, at a cost of twice the disk space.
- What is left is reading, about 90 to 100 µs per record, one at a time, with 0.835 to 0.861 records per letter at 25%.
- Of the three ideas agreed before, only writing in batches helps much. Keeping the frequent letters in RAM saves about 5% of the reads, even when their frequency is given in advance. Laying out a letter's records side by side reads about 30 times as many bytes, as only 3 of a letter's memories are asked for at each letter.

**What does not go as hoped**: the aim of under 2 times slower than RAM with a quarter in RAM is not met: 7.9 to 8.9 times. Even a cache that knew the future would read 0.319 to 0.331 records per letter. This was counted, not run: at each pair's own time per read, that alone is 3.1 to 3.5 times slower than RAM, before any time to write or free segments. So, reading a record at a time on this disk, no cache of that room could come under about 3 times. To come closer, a body would have to read less from the disk at each letter (smaller records, or fewer memories asked), or a read would have to cost less.

### What this does not show

- That it holds on another disk or machine: each pair was run once, on one internal SSD, and times vary by up to a third between runs.
- That the journal wakes: where each record is lives only in RAM, so its file cannot be opened again; and its flush, tested, was not used here. Its flush was changed after the run, so that frequent flushes keep the file within twice the records; the run did not flush, so its numbers are not changed.
- That the other ideas cannot help in another form: all caches but used longest ago (*most asked*, *frequent letters kept*, *side by side*, *knowing the future*) were counted from the body's trace, not run as stores; the time side by side would take, and the floor of about 3 times, are estimates.
- Anything about peers: only one body was put on a store.

### Run it again

About 30 minutes, once the books are downloaded; it writes about 200 GB to the disk (about 112 GB for the journal and 86 GB for the plain files), and the journal reads about 111 GB more to free segments. `target/memory-35.html` shows the tables, and is rewritten after each run; with `practice 35` instead of `official 35`, it runs the practice pair in about 7 minutes and writes `target/memory-35-practice.html`. `--bound` alone gives the caches' counts for one pair in a few seconds.

```sh
python3 examples/reading/texts.py
cargo run --release --example memory -- target/texts official 35
cargo run --release --example memory -- --bound target/texts 5097 770
```

## 36. Can peers sleep in files, holding nothing in RAM while they do not read?

*Predictions written on 30 December 2026, before the official pairs were run; revised the same day after a review, still before.* The review found no fault that changes a number, but four in the measure. The footprint never counts the pages of a mapped file, written or not, so it cannot show what sleeping saves: peers in files that never sleep were added as the control, and the footprint is kept only to show where the links live. A wake was timed without the reading of its pages, which comes later, as letters are asked: a second round was added to `many`, and wakes are now also timed with their tasting. The disk's free space, read for the whole disk, was too noisy to be predicted. Some thresholds were too tight against practice and were loosened. Under the first wording, three predictions would have failed on the official run, not one: the RAM footprint of at least 130 MB (in 2 courses), resident pages under 130 MB with sleep (in 4 courses, at 130.5 to 130.7 MB), and a sleep under 20 ms in every course (in 2 courses with 1 peer, at 25.7 and 26.4 ms). After a second look, before the run, 100 copies were added to `many`, and predictions 2, 3, 6 and 7 were reworded: 2, 3 and 7 made more exact, and 6 weakened, from "these wakes find their pages in the system's cache" to "most of them", not measured apart. The first predictions, with their thresholds, are in the first commit of this experiment.

### Question

In [experiment 33](#33-can-peers-find-by-their-own-surprise-which-of-them-should-read), every peer kept all its memories in RAM, though only one reads at a time and the others are asked only now and then. In [experiment 34](#34-can-a-body-that-reads-keep-its-memory-on-disk-and-read-as-fast), a body kept its links in a file mapped in memory, read as fast as in RAM, and woke from it in milliseconds. Here, can each peer keep its memory in files of its own, sleep while it does not read, holding nothing in RAM, wake when asked, and the peers read exactly as in RAM? What does a wake cost, and how many sleeping peers can a program hold?

### Setup

**A body that sleeps** (`Sleeps` in `src/texts/sleeping.rs`):
- Awake, it is the body of experiment 34: its links in a file mapped in memory, the contexts of its memories in RAM.
- Asleep, its links are written to their file (the mapping is flushed and let go) and the contexts, written as bits, go to a second file. It then holds no mapping and no open file. In RAM it keeps only its file's name, how many records it has, and three counts that cannot change while it sleeps: the numbers it holds, and the products to expect then learn, or only to expect, the next letter.
- It wakes when asked to expect or read a letter: it reads its contexts back and maps its file again.
- A copy is made in files of its own: from a sleeping body, by copying both files; from one awake, by writing what is mapped. Each body removes its files when it is dropped.

**Peers** (`src/texts/peers.rs`) are those of experiment 33, with one change: once peers have compared themselves, every peer but the one reading is told to sleep. So a peer asked to taste wakes, tastes, then sleeps; and a peer that gives the text away sleeps. A peer born as a newborn and learning beside the reading peer is sent every letter and stays awake. Peers on bodies in RAM ignore the call: their numbers do not change. Peers that all taste every letter are not run, as they would never sleep.

**Runs**: the 8 official books of experiment 33, its four courses, 4 pairs each (16 pairs), with body peers from a copy and from a newborn, each on bodies in RAM and on bodies that sleep (64 courses), and the control below (32 more).
- Peers on bodies **in files that never sleep** are run too: the same bodies, told to sleep, stay awake, their files mapped. A copy is made asleep and wakes once when first asked, then never sleeps. They are the control for what sleeping saves.
- First, all 96 courses, 18 at a time, to compare their numbers bit for bit: every bit per letter of the curves, the parts kept apart, numbers held, products, peers, messages, and when and how often the reader changed.
- Then each course alone in a program of its own, 6 programs at a time, a course in RAM beside the same course in files and in files awake, so that they share the same load. While it runs, the program's memory is read every 5 ms. Two readings are kept: its resident pages, which count pages of a mapped file, and its footprint, which leaves them out (see the control below). Wakes and sleeps are counted and timed.
- A control first: 44.7 MB of numbers in RAM, then a file of 44.7 MB mapped and written, then let go, then mapped and read, to check what each reading sees. On practice, numbers in RAM count in both. A mapped file counts only in resident pages, and leaves them once let go. And numbers freed in RAM were kept by the program's allocator, so a program's footprint does not go down when it frees memory.
- Last, **many sleeping peers**: one body reads the first 160,000 letters of *Vingt mille lieues sous les mers* (5097), and sleeps; 1,000 copies of it are made, asleep; then each in turn wakes, tastes the next 500 letters, and sleeps; then all of this a second time. Then the same with 100 copies, few enough for the system's cache to keep their pages between the two times. Each must taste them exactly as the body does, each time. These peers are made for the measure: in the courses, there may be at most 4 peers, and there were at most 2. The copies share their blocks on the disk until they change (the disk is APFS), but not the system's cache: a copy's pages are read from the disk when it first wakes. The wake itself (its contexts read, its file mapped) is timed apart from the whole: wake, taste and sleep.

| Given | Learned |
|---|---|
| Everything of experiment 33; when a peer sleeps and wakes | Nothing more than in experiment 33: this is about where memory is kept |

Settings were not tuned: peers are those of experiment 33. The practice books of experiment 33 (one pair per course) were run three times as the setup changed (the control, the never-sleeping store, and the second round of `many` were added between runs), and these gave the predictions. In the last full practice run, the 1,000 copies of `many` came out not alike: the runner compared each copy's second tasting with the body's first, as the second round had just been added. This was fixed before the predictions were revised, and checked with 100 copies (alike), but the 1,000 were not run again in practice. Times and memory were read on one machine, an Apple laptop with an internal SSD. Each run was done once.

### Predictions

1. In each of the 32 courses, peers on bodies that sleep, and peers on bodies in files that never sleep, give the same numbers as peers on bodies in RAM, bit for bit, and each course run alone gives the same numbers as when run with the others. No file is left behind.
2. Peers on bodies in RAM give again the numbers of experiment 33: in each of the 32 courses, the part of book 1 kept apart is lost by the same amount, to 3 decimals, as in experiment 33's run. These were, pair by pair in the order of the books: from a copy, 0.054 0.050 0.061 0.061 (French adventure, then English children), 0.126 0.144 0.161 0.191 (then French children), 0.051 0.053 0.055 0.066 (then English adventure), 0.060 0.052 0.017 0.057 (English children, then French adventure); from a newborn, 0.054 0.057 0.125 0.066, 0.126 0.144 0.161 0.191, 0.150 1.143 0.176 1.234, 0.230 0.189 1.225 1.221.
3. The resident pages of a program whose peers sleep stay under 140 MB in each course. In each course (a pair of books and a way to make new peers) that ends with 2 peers, the program with peers in RAM holds at least 1.8 times as many, and the program whose peers never sleep at least 1.3 times as many. In each course that ends with 1 peer, sleeping and never sleeping are within 5% of each other.
4. Where the links live, not what sleeping saves: the footprint of a program whose peers are in files, asleep or not, stays under 15 MB in each course; with peers in RAM, it is at least 120 MB.
5. A course in files, asleep or not, takes 0.85 to 1.15 times as long as the same course in RAM.
6. In each course in files that ends with 2 peers, a wake (its contexts read, its file mapped) takes under 3 ms on average and a sleep under 20 ms; most of a sleep is the flush of its file to the disk. Most of these wakes then find their pages in the system's cache, as the peer read or tasted from the same file shortly before; a copy's peer, made for the part kept apart, reads them from the disk. This is not measured apart.
7. 1,000 sleeping peers add less than 2 MB to the program's resident pages. While each wakes, tastes and sleeps in turn, the resident pages stay under 50 MB, both times. Each tastes the 500 letters exactly as the body does, both times. The first time, a wake, tasting and sleep take 50 to 200 ms per peer. With 100 copies, the second time takes less than a fifth of the first. (With 1,000, the cache does not keep their pages, about 24 MB each, and the second time is not faster.)

### Results

The 8 official books, 16 pairs, each with body peers from a copy and from a newborn: 32 courses, each run in RAM, in files with sleep, and in files that never sleep. Each course run alone took 5.9 to 7.6 seconds. Memory is the most held at once, read every 5 ms, in MB.

| Courses | Peers at the end | Resident, RAM | Resident, files that sleep | Resident, files never sleeping | Footprint, RAM | Footprint, files | Wakes in a course | ms a wake, mean of a course | ms a sleep, mean of a course |
|---|---|---|---|---|---|---|---|---|---|
| 20 | 2 | 251 to 281 | 101 to 131 | 162 to 194 | 200 to 229 | 9 to 14 | 18 to 27 | 0.33 to 0.53 | 7.2 to 16.3 |
| 12 | 1 | 145 to 148 | 102 to 110 | 102 to 110 | 116 to 139 | 8 to 11 | 3 or 4 | 0.24 to 0.73 | 4.0 to 26.4 (one sleep) |

Control: 44.7 MB of numbers in RAM added 44.7 MB to both readings; a file of 44.7 MB mapped and written added 44.7 MB to the resident pages and nothing to the footprint, and they left the resident pages once let go; mapped and read again, the same.

**Many sleeping peers**: from a body of 2,217 records (about 50 MB of links) that read 160,000 letters of *Vingt mille lieues sous les mers*:

| | 1,000 copies | 100 copies |
|---|---|---|
| Made in | 0.19 s | 0.02 s |
| Resident pages added by the copies, asleep (bodies, not peers) | 0.48 MB | 0.08 MB |
| Most resident pages while each wakes, tastes 500 letters and sleeps, either time | 30 MB | 30 MB |
| A wake (contexts read, file mapped), first time | 0.52 ms | 0.21 ms |
| A wake, tasting and sleep, first time | 92 ms | 54 ms |
| The same, second time | 91 ms | 9.0 ms |
| A sleep | 4.2 ms | 4.1 ms |
| Tasted exactly as the body, both times | yes | yes |
| Free space of the whole disk, down by: once made; after both times | 0.8 MB; 1,191 MB | 0.1 MB; 116 MB |

The wake, tasting and sleep include the sleep, about 4.2 ms.

**Six predictions hold, one fails.**

1. Holds. In each of the 32 courses, peers in files, asleep or not, give the same numbers as peers in RAM, bit for bit; each of the 96 courses run alone gave the same numbers as when run with the others; no file was left behind.
2. Holds. Peers in RAM lose the part of book 1 kept apart by the same amount as in experiment 33, to 3 decimals, in each of the 32 courses.
3. Holds. Peers that sleep hold at most 131 MB of resident pages. In the 20 courses with 2 peers, peers in RAM hold 2.12 to 2.53 times as many, peers that never sleep 1.48 to 1.65 times as many; in the 12 courses with 1 peer, sleeping and never sleeping are within 1%.
4. **Fails in two courses.** The footprint of peers in files stays under 15 MB (at most 14.1), but with peers in RAM it was 116 and 117 MB, under the 120 predicted, in the two courses from a newborn that start with book 836 of the English children's books and end with 1 peer. Why these two hold less was not looked into: their resident pages (147 and 148 MB) are as high as in the other courses with 1 peer.
5. Holds. A course in files takes 0.94 to 1.06 times as long as in RAM. Where there are 2 peers, peers that sleep take 4.6 to 8.3% longer than those that never sleep: 0.28 to 0.56 s more, about twice the time counted in their wakes and sleeps, the rest most likely reading their pages again. With 1 peer, both are 3 to 6% faster than in RAM.
6. Holds. In the 20 courses with 2 peers, a wake takes 0.33 to 0.53 ms on average, a sleep 7.2 to 16.3 ms. Whether most of a sleep is the flush was not measured apart: in `many`, where nothing has been written, a sleep still takes about 4 ms.
7. Holds. 1,000 sleeping copies of a body add 0.48 MB of resident pages (about 480 bytes each); while each wakes in turn, resident pages stay under 30 MB; each tastes as the body, both times; the first time, a wake, tasting and sleep take 92 ms per peer (54 ms with 100). With 100 copies, the second time takes 9.0 ms, a sixth of the first; with 1,000, 91 ms, as said.

**What it shows**:
- **A peer that does not read can hold nearly nothing in RAM, and peers still read exactly as before.** Asleep, a body is its file's name and a few numbers, about 480 bytes; as a peer, it also keeps its surprise on its last letters, up to 500 numbers (about 2 KB), which does not sleep. With 2 peers, sleeping holds 1.48 to 1.65 times less than the same files never sleeping, and 2.1 to 2.5 times less than RAM. What remains is the bodies awake: the reading peer, a newborn on trial if there is one, and, while the part kept apart is asked, the copy that reads it.
- **Sleeping costs little here**: a sleep takes 7 to 16 ms on average in the courses with 2 peers (the single sleep of each course with 1 peer took 4 to 26 ms), part of it the flush of its file to the disk; a course is at most 8.3% slower than with files that never sleep, and at most 6% slower than in RAM.
- **What a wake costs depends on where its pages are.** Mapping the file and reading its contexts takes under 1 ms on average (in one course with files that never sleep, its 5 wakes averaged 7.3 ms). Its pages come as letters are asked: a wake, 500 letters tasted and a sleep took about 9 ms per copy when 100 copies were woken a second time, most likely from the system's cache, and 54 to 92 ms the first time, most likely from the disk. In the courses, wakes were cheap, most likely as the peer had read from the same file shortly before; this was not measured apart.
- **The program no longer grows much with the peers it has, only with those awake**: 1,000 sleeping bodies fit in half a megabyte; as peers, they would also keep about 2 KB each of their last surprises.

**What does not go as hoped**:
- Prediction 4 was set too close to practice: in two courses with peers in RAM, the footprint was 116 and 117 MB, for at least 120.
- **Copies share the disk only until they sleep once**: each sleep writes the contexts again (about 1.2 MB), so 1,000 copies woken twice took about 1.2 GB of the disk, about what their contexts weigh once. The links file stays shared as long as only tasting reads it.
- **Pages left in the system's cache are not counted**: the program holds less, but the machine may still hold the pages of files let go, until it needs the room. With 1,000 copies of about 22 MB each touched, the second time was as slow as the first, most likely as the cache did not keep them; this was judged from the times only.

### What this does not show

- That it holds on another machine or disk, under memory pressure, or after a cold start: each course was run once, on one laptop with an internal SSD, the system's cache warm. A true cold wake would need the cache emptied (`sudo purge`), not done here.
- That many peers can work together: the courses made at most 2 peers; the 1,000 were made only to be counted, and wake one at a time.
- Anything about learning: peers learn exactly as in experiment 33. This is only where memory is kept.
- That the copies' files are separate: in `many`, they only taste, so a fault making copies share one file would not show there; the courses, where copies are born and learn, would show it.

### Run it again

About 6 minutes, once the books are downloaded (5 min 51 s here). `target/sleeping.html` shows the tables, and is rewritten after each run; `practice` instead of `official` runs the practice books in about 4 minutes and writes `target/sleeping-practice.html`. Files go to `target/sleeping-files`, and are removed.

```sh
python3 examples/reading/texts.py
cargo run --release --example sleeping -- target/texts official
cargo run --release --example sleeping -- --many target/texts 5097 1000
```

## 37. Do peers still find which of them should read when their messages take time?

*Predictions written on 30 December 2026, before the official pairs were run; revised the same day after a review, still before.* The review found two faults that changed the numbers at long delays:
- A peer with no surprise known yet counted as surprised by 0 bits. A newborn could thus be given the text before any of its answers had come back.
- When every peer tastes every letter, peers compared windows that were not whole yet: the reading peer's, early on, and a new reader's, whose bits were pushed out by the letters it caught up on.

Both were fixed, along with smaller faults:
- A reading peer's surprise was compared with how surprised it usually is now, not then.
- Counts restarted when peers asked, not when the answers came.
- The young age of a reader just given the text was ignored on that letter.
- A copy asked on the part kept apart could have a peer born from a comparison it inherited.

The review also showed that "lost" mostly counts the letters read before peers give the text back to the first peer, so what the first peer alone loses is now scored too. Every threshold was taken again from a practice run on the fixed code. The predictions were renumbered:
- the first prediction 1 (no delay as in experiment 33) and the first prediction 2 (TCP as the queue) became checks, the second because the wire stops if a note read differs from the one sent;
- the first predictions 3 to 9 became 1 to 8, with 4 new and 5 to 8 rewritten.

The first predictions are in the first commit of this experiment. A second look, still before the run, found that a peer given the text read again the letters it had tasted while the text was on its way. That was fixed too; it changed no number on practice, only the work counted.

### Question

In [experiment 33](#33-can-peers-find-by-their-own-surprise-which-of-them-should-read), every message between peers arrived at once. Peers on several machines will wait for each other's answers. While a question or the text is on its way, the reading peer goes on reading. How much delay can peers bear before they no longer find which of them should read, and what does it cost?

### Setup

**A wire under the peers** (`src/texts/wire.rs`; `src/texts/peers.rs`):
- **Delays are in letters.** Each message arrives `delay` letters after it was sent. Delays are counted in letters, not in time, so that a run gives the same numbers on any machine and under any load. The reading peer goes on reading and learning meanwhile.
- **Comparing takes two delays.** The messages are those of experiment 33. When peers compare, the reading peer sends its last letters to each other peer. Each tastes them on arrival, and its answer comes back a delay later.
- **Handing the text takes one delay.** When the text is given to a peer, it arrives a delay later with the letters that peer has not seen. The peer first reads them without learning, skipping those it tasted meanwhile, then reads the letters read since, which the old reader forwards. Until then the old reader goes on.
- **A newborn learns a delay late.** A newborn learning beside the reading peer is sent each letter, so it learns a delay late, and its surprise is known a delay later still.
- **All tasting.** When every peer tastes every letter, each answer is known two delays after its letter, and the reading peer is compared with them on the same letters.
- **What counts.** A peer's surprise counts only once a whole window of it (500 letters) is known, and it is compared with how surprised the reading peer usually was when it read those letters.
- **One thing at a time.** Only one comparison or one hand-over is on its way at a time. While one is, peers do not compare again.
- **Copies are born apart.** A peer born from a copy is born on a machine of its own. Its body is counted in bytes moved (4 bytes a number), not sent on the wire, and it reaches the text a delay later.

**Two wires:**
- **A queue in memory.**
- **The same queue through TCP.** Its messages also go through a TCP connection on this machine, as the notes of `base::link` (8 bytes a number, a letter too). Each is read back when it is due and checked, and the message read is the one used.

TCP shows that the messages that are sent fit on a wire, and counts their notes and bytes. It is not a network between machines: all peers still live in one program.

**What is free, and should not be:**
- The answers to letters every peer tastes, and a newborn's, are not sent as notes: their lag is modelled by reading each peer's surprise as known a delay later.
- The letters a peer given the text catches up on, beyond those that came with it, are counted as messages, not as notes.
- A body copy of about 50 MB arrives in one delay. At 300 letters (about 4 ms) that would take some 13 GB/s.
- Tasting, catching up and reading take no letters of time: only messages do.

**With no delay, the new code gives the numbers of before.** Before the predictions, these rows of experiment 33 were run with the code of experiment 36 and the new code, letter by letter:
- body peers and counts peers, from a copy and from a newborn, all tasting, and pausing;
- on the 4 practice pairs, with the copies asked every 40,000 letters;
- with counts peers only, on 6 official pairs. Of the official pairs, only this equality was looked at.

Odds, work, messages, numbers held and peers were the same, bit for bit, on every letter. So were the courses of counts peers on the practice pairs.

**Two variants, made on practice**:
- *Pausing*: the reading peer learns nothing while it waits for answers it asked because it was surprised, or while the text it gave away is on its way. It runs only with a delay. It was tried because, with a delay, the reading peer learns the wrong text for longer.
- *Recent*: a peer that asks because it is surprised sends only the letters since it was (up to 500), not its last 500. When a known text comes back, the last 500 letters are partly of the text before, and the reading peer may be found not surprised enough to give the text away. This variant changes peers even with no delay.

**Runs**:
- **Books and pairs.** The 8 official books of experiment 33, its four courses, 4 pairs each (16 pairs).
- **Delays.** 0, 30, 300, 3,000 and 10,000 letters.
- **Rows.**
  - Body peers from a copy and counts peers from a newborn (as in experiment 33), each as before, recent, and (with a delay) pausing.
  - Body peers that all taste every letter.
  - Body peers and counts peers on TCP, at each delay but 0.
- **Compared with.** Each reader newborn and told, and the reader that sorts, which sends no messages.
- **Scores.** As in experiment 33, plus what the first peer alone lost on the part of book 1 kept apart.
- **Letters in time.** On this machine, body peers alone read about 72,000 letters per second. So a delay of 30 letters is about 0.4 ms, 300 about 4 ms, 3,000 about 40 ms and 10,000 about 140 ms. A note goes to the other end of a TCP connection on this machine and back in about 14 µs. On a slower reader, or one that reads a text as it comes, the same delay in time is fewer letters.

| Given | Learned |
|---|---|
| Everything of experiment 33; the delay; whether peers pause or send only recent letters | What each peer knows; how many peers there are; which one reads |

**Where the numbers come from:**
- Settings are those of experiment 33.
- The variants and the thresholds were made on the practice books of experiment 33 (one pair per course), after which these predictions were written.
- Nothing is drawn at random.
- The part of book 1 kept apart is asked, as in experiment 33, of a copy of the peers that learns nothing. Its messages in flight are copied with it, on a queue.

### Predictions

**Terms used below:**
- **Where the language changes:** the three courses where it does, 12 pairs.
- **Lost:** the part of book 1 kept apart, lost while reading book 2, by the peers.
- **Forgot:** the same, by the first peer alone.
- **Back:** how far book 1, when it comes back, is read from the told reader, as in experiment 33.
- **Body peers, counts peers:** the rows as before, not the variants.

**Checks, not predictions:**
- With no delay, body peers, counts peers from a newborn and body peers that all taste lose, in each of the 16 pairs, the same as in experiment 33's run, to 3 decimals.
- On TCP, peers give the same numbers as on the queue, bit for bit, in each course. The wire stops if a note read is not the one sent.

**Predictions:**
1. Where only the theme changes, body peers and counts peers, as before, recent and pausing, keep 1 peer at every delay, and the same numbers as with no delay. (With one peer nothing is sent, so for the rows as before and pausing this follows from how peers are built; only "recent" could fail.)
2. A delay of 30 letters costs little: in each pair where the language changes, body peers lose at most 0.02 more than with no delay, and counts peers at most 0.04 more.
3. A delay of 300 letters costs more: in each pair where the language changes, body peers lose 0.04 to 0.15 more than with no delay, and counts peers 0.10 to 0.30 more.
4. Most of that is the time taken to give the text back, not forgetting. Up to a delay of 300, in each pair where the language changes:
   - the first peer of counts peers forgets within 0.01 of what it forgets with no delay (counts forget little: on practice, read alone through all of book 2, the first peer forgot 0.09);
   - the first peer of body peers forgets at most 0.05 in all.
5. A delay of 3,000 letters makes the body forget. In each pair where the language changes, the first peer of body peers forgets more than 0.2, and body peers lose more than 0.5.
6. Recent letters help the body. With delays of 0, 30 and 300, body peers sending recent letters lose less than body peers in each pair where the language changes. With the same delays, counts peers sending recent letters lose within 0.01 of counts peers in each of them.
7. Pausing keeps the first peer from forgetting, and does not help the rest. At delays of 30 to 10,000, in each pair where the language changes, the first peer of body peers that pause forgets within 0.02 of what the first peer of body peers forgets with no delay. (It stops learning at its first surprised question, which comes at the same letter at any delay, so this mostly follows from how pausing is built.) With a delay of 300, they read book 1 back farther from the told body than body peers in at least 9 of the 12 pairs.
8. Up to a delay of 300, in each pair where the language changes:
   - body peers send at most 0.08 message per letter during book 2, and less than 1 byte per letter on the wire;
   - body peers that all taste every letter send 1.9 to 2.0 messages and 37 to 39 bytes per letter. (Two messages and one note per letter for each other peer: this mostly checks that there are 2 peers through book 2.)

**Not predicted:** when every peer tastes every letter, at delays of 3,000 and 10,000, the text went back and forth between peers on practice: 5 to 11 changes in a book, from decisions on windows two or three delays old, with no wait after a hand-over.

### Results

**The run.** The 8 official books, 16 pairs, 47 rows: 752 courses in 327 s on 18 cores. Body peers alone read 71,000 letters per second here, and a note's round trip on this machine took 13.5 µs. Each course's numbers are on `target/distant.html`.

On the 12 pairs where the language changes, ranges over the pairs, in bits per letter:

| Delay (letters) | Body peers: lost | Its first peer alone: forgot | Body peers: back | Counts peers: lost | Body that all taste: lost | Body, recent: lost | Letters before another peer reads |
|---|---|---|---|---|---|---|---|
| 0 | 0.017 to 0.066 | −0.008 to 0.005 | 0.046 to 0.114 | 0.045 to 0.078 | 0.015 to 0.026 | 0.014 to 0.027 | 298 to 323 |
| 30 | 0.021 to 0.072 | −0.009 to 0.004 | 0.057 to 0.135 | 0.055 to 0.099 | 0.019 to 0.034 | 0.021 to 0.033 | 328 to 353 |
| 300 | 0.072 to 0.158 | −0.006 to 0.008 | 0.119 to 0.308 | 0.193 to 0.278 | 0.078 to 0.104 | 0.067 to 0.111 | 598 to 623 |
| 3,000 | 0.699 to 1.056 | 0.334 to 0.409 | 0.424 to 0.486 | 0.029 to 3.119 | 0.619 to 0.754 | 0.611 to 0.782 | 3,298 to 3,323 |
| 10,000 | 0.977 to 1.165 | 0.977 to 1.165 | 0.403 to 0.461 | 0.031 to 4.251 | 0.878 to 1.183 | 0.977 to 1.207 | 10,298 to 10,323 |

The letters before another peer reads are those of body peers, in book 2.

**Both checks hold:**
- With no delay, the three rows of experiment 33 lose exactly what they lost there, in each of the 16 pairs.
- On TCP, the 8 rows of each course (128 courses) give the same numbers as on the queue, bit for bit.

**Five predictions hold, three fail.**

1. **Fails.** Where only the theme changes, body peers and counts peers as before, and pausing, keep 1 peer at every delay with the numbers of no delay. Body peers sending recent letters do too. Counts peers sending recent letters do not: they made a second peer in 3 of the 4 pairs with no delay, and in 2 of them at delays of 30 and 300. Their loss on book 1 stayed within 0.07 of before, and they read book 1 back up to 0.09 farther from the told counts.
2. **Holds.** At a delay of 30, body peers lose 0.004 to 0.012 more than with no delay, and counts peers 0.010 to 0.022 more.
3. **Fails in two pairs.** At a delay of 300, counts peers lose 0.146 to 0.212 more, inside 0.10 to 0.30. Body peers lose 0.017 to 0.097 more: in two pairs, under the 0.04 predicted. These are the fourth pair of French adventure, then English adventure (+0.018; with no delay its body peers lost 0.066, the most of the 12), and the fourth of English children, then French adventure (+0.017). Why these two were not looked into.
4. **Holds.** Up to a delay of 300, the first counts peer forgets within 0.006 of what it forgets with no delay, and the first body peer forgets at most 0.008.
5. **Holds.** At a delay of 3,000, the first body peer forgets 0.334 to 0.409, and body peers lose 0.699 to 1.056.
6. **Fails by ties.** Up to a delay of 300, body peers sending recent letters never lose more than body peers. They lose less in 11 of the 12 pairs with no delay and at 30, and in 9 of 12 at 300; in the rest, they lose the same to 3 decimals, most likely as their questions were the same (not looked into). Counts peers sending recent letters lose within 0.006 of counts peers. "Less in each pair" was too strong.
7. **Holds.** The first peer of body peers that pause forgets within 0.02 of what it forgets with no delay, at every delay from 30 to 10,000. At 300, body peers that pause read book 1 back farther than body peers in 11 of the 12 pairs.
8. **Holds.** Up to a delay of 300:
   - body peers send at most 0.063 message per letter during book 2, and at most 0.51 byte per letter on the wire;
   - body peers that all taste send 1.987 to 1.997 messages and 37.7 to 37.9 bytes per letter.

**Under the first wording** (the first commit of this experiment), 4 of the 9 predictions would have held (1, 2, 4 and 8) and 5 failed:
- 3 for the same reason as prediction 1 now;
- 5 in the two pairs of prediction 3 now (+0.018 and +0.017, for at least 0.03);
- 6, as counts peers lost 0.029 to 3.119 at 3,000, not always more than 1.0;
- 7, by the same ties, and since its counts half named no delay (at 3,000 and 10,000 counts peers sending recent letters lost up to 3.3 more);
- 9, as body peers sent up to 0.063 message per letter, for at most 0.05.

**What it shows**:
- **A short delay costs little.** At 30 letters (about 0.4 ms of this body's reading), peers find which of them should read as with no delay. They lose at most 0.012 more for the body and 0.022 more for counts.
- **Up to 300 letters, the first peer keeps its memory.** It forgets nothing more than with no delay (at most 0.008). What is lost then most likely comes from the time the text spends with the wrong peer. Each hand-over takes a delay, and each comparison two. In book 1 back, at 300, the first peer had the text again 298 to 3,343 letters later than with no delay (1 to 11 delays), exactly 5 delays in 5 of the 12 pairs. With the part kept apart only 20,000 letters long, those letters would show in "lost".
- **At 3,000 letters, the body forgets.** While the text is on its way, the old reader goes on learning the new language: the first body peer forgets 0.33 to 0.41, then 0.98 to 1.17 at 10,000. Counts barely forget anyway. At 3,000 and 10,000, where the text never left the first counts peer, or was back with it by the end of book 2, they lost only 0.03 to 0.08. Where book 2 ended with the newborn reading, they lost 1.6 to 4.3: most likely the copy asked on the part kept apart had to find the first peer again, two delays or more.
- **Pausing protects memory but not reading.** Body peers that pause keep the first peer as it was. But they read book 1 back worse, most likely as the reader learns nothing while it waits, and at 3,000 and more lose about as much as without pausing.
- **Recent letters help the body**, even with no delay: body peers lose 0.014 to 0.027 instead of 0.017 to 0.066, close to peers that all taste every letter (0.015 to 0.026), with 23 to 54 times fewer messages. It did not help counts, and on the books of one language made them split.
- **The messages fit on a wire, cheaply.** Up to a delay of 300, body peers sent under one byte per letter as notes, and peers that all taste about 38. The bodies copied to new machines were 42 to 53 MB each, the costliest part by far, and counted apart.

**What does not go as hoped**:
- **"Recent" makes peers that are not needed.** On books of one language, counts peers that send recent letters made a second peer in 3 of the 4 pairs with no delay (2 at 30 and 300), most likely as they asked on short windows and found a newcomer better on them. Body peers sending recent letters also made a third peer during book 1 in two pairs of English children, then French adventure, at every delay.
- **Prediction 3 was set too close to practice for the body**: in two pairs, a delay of 300 added under 0.02.
- **The text goes back and forth with every peer tasting, at long delays.** At 3,000 and 10,000 letters, body peers that all taste changed reader several times in a book: 3 to 9 times in book 1 back at 3,000, and 3 to 11 times in book 2 at 10,000. Their decisions rest on windows two or three delays old, with no wait after a hand-over.

### What this does not show

- **A network.** All peers live in one program, and the delay is simulated in letters. TCP ran on one machine, only to check that each message fits on a wire, and the round trip measured is that of the loopback.
- **The cost of what is free here:** answers to letters every peer tastes are not sent as notes; catch-up letters beyond the text are not on the wire; a 50 MB body copy arrives in one delay; tasting takes no time.
- **Delays that change, messages lost or out of order, or peers that fail.** Each delay is fixed, and every message arrives.
- **More than 3 peers, or more than two kinds of text.**
- **That "lost" at long delays measures memory.** It mixes what is forgotten with the letters read before the right peer has the text again; "forgot" separates them only for the first peer.

### Run it again

About 6 minutes once the books are downloaded (5 min 27 s here). `target/distant.html` shows every course, and is rewritten after each run. `practice` instead of `official` runs the practice books in about 1 min 20 s and writes `target/distant-practice.html`.

```sh
python3 examples/reading/texts.py
cargo run --release --example distant -- target/texts official
```

## 38. Can a reader find words by its own surprise, in a text without spaces, and read better with them?

*Predictions written on 30 December 2026, before the official books were read for this experiment. They were revised the same day after a review, still before.* The review found faults that changed the numbers on practice:
- **Codes that met.** The codes of chunks and of their letters could meet: `ad` had the code of `e`, `among` that of `long`. Counts of different chunks were thus mixed. Codes are now exact: 6 bits a letter, in 128 bits.
- **A wasted letter.** A cut was used one letter late, so the second letter of each chunk was expected as if no chunk had begun. Now:
  - a cut by the signal is still decided once the next letter is read, but that letter is expected both ways (see the setup);
  - cuts told, or drawn at random, are known as soon as the letter after them is read.
- **A mislabelled score.** "Whole words" was an F1, not the share of chunks that are a word, as the doc said. It is now the share.
- **A missing control for the body.** Counts of 5 laid over the body, with no chunks at all, read exactly as counts of 5 alone. So a gain over the body shows counts on top of it, not words. A row for this was added. Another row cuts where surprise cuts, but one letter later.

The settings were tried again on practice with the fixed code: a rise of 2 bits was still the best, within 0.005 bit. A second look, still before, found that expecting both ways changed the stage by less than 0.006 bit on practice, against a stage using cuts one letter late: the told row gains most because its cuts are now known at once. It also found that plain counts of orders 4 to 8, with discounts of 0.8, 0.9 and 0.95, beat counts of 5 (0.8) by at most 0.018 bit on practice, while the stage over counts of 5 beat the best of them by 0.043 to 0.058. Predictions 2 and 4 to 9 were rewritten from the new practice numbers. The first predictions are in the first commit of this experiment.

### Question

Every reader so far read letters, spaces included. A space tells where a word ends, so a reader that "finds words" in a text with spaces finds nothing: the text already says it. Children hear speech without spaces and still find the words. Can a reader of letters do the same, with the only signal SPIN has, its own surprise? And if it cuts what it reads into chunks, does a second stage that counts chunks read better than the reader of letters alone?

This is a first step from letters to words. It does not try to give words a meaning.

### Setup

**Text without spaces** (`src/texts/words.rs`). Each book is read with its spaces, full stops, commas and apostrophes removed: `l'homme est là.` is read as `lhommeestlà`. Where words began is kept apart, only to score. Every number below is bits per letter of this text, so it cannot be compared with the numbers of earlier experiments, which read spaces too.

**Readers of letters.** The body and counts of 5 letters, as in experiment 33. Counts of 8 letters are read alone, to see what a longer context gives without words. Each reader reads one book from its start, learning, and each letter is scored before it is learned. Bits and the scores of cuts are taken after the first 50,000 letters; cells are counted from the start.

**Cuts.** A chunk begins before a letter whose surprise rose by more than 2 bits over the letter before, and does not rise again at the next letter. A variant cuts by how unsure the reader was before the letter came (the entropy of its odds), rising by more than 1 bit. Cuts are scored against where words began:
- **precision**: share of cuts at the start of a word;
- **recall**: share of word starts that were cut;
- **F1**: both together (twice their product over their sum);
- **chunks that are a word**: share of chunks that are exactly a word, cut at both ends and nowhere inside;
- **against random cuts**, drawn before each letter with the same rate as the rule's cuts in that book.

**A second stage of words.** It reads over a reader of letters and gives its own odds for each letter, scored as any reader:
- It cuts what it reads by the reader of letters' surprise, with the rule above.
- When a chunk ends, it counts what came after each of its first letters (the next letter, or the end of the chunk). It counts this alone, and after the chunk before, if that chunk is a **cell**: a chunk met at least twice.
- To expect the next letter, it takes the letters of the chunk begun so far. It mixes the counts that followed them, alone then after the cell before, over the odds of the reader of letters, as counts of letters do (a discount of 0.8). Where the chunk may end, the odds of the first letter of the next chunk are added, counted after this chunk.
- Chunks longer than 16 letters are not counted.
- **Expected both ways.** If the last letter rose enough, whether a chunk began at it depends on the next letter: it does if that letter does not rise again. So each letter that may come is expected as if the chunk began at the last letter, if that letter would not rise again, and as if it did not otherwise. Their odds are then made to add up to 1. With the variant, how unsure the reader is about the next letter is known before it comes, so the chunk is known.
- **Mixing over the reader of letters gives it little weight where the counts have seen much.** As with counts of letters, what is left to the odds below shrinks as the counts grow.

**Rows of the second stage**, over the body and over counts of 5:
- cut by surprise;
- cut by surprise, with no cell before (only the letters of the chunk begun count), to see what the word before gives;
- cut by how unsure the reader was;
- cut at random, before each letter with a chance of 0.2, about as often as by surprise;
- cut where surprise cuts, but one letter later: as many cuts, as far apart, in the wrong place;
- **counts of 5 over it, no chunks**: the counts of the last 5 letters, mixed over the reader of letters in the same way;
- **told** where words began, known once the first letter of each word is read: about the best this stage could do.

**Real words.** A cell is a real word if it is a word of that book, taken between its spaces and signs. Cells of one letter are left out, as an apostrophe makes many letters words (`l`, `d`, `s`). Scored on the 100 and the 1,000 cells met most.

| Given | Learned |
|---|---|
| The rule of cuts; the stage's counting and mixing; the text without spaces | What follows each letter or context; which chunks are cells; what follows each cell |

**Where the numbers come from:**
- **Settings, chosen on practice.** The rule (surprise rising by 2 bits), the cells (met twice) and the discount were chosen on the 4 practice books of experiment 33:
  - rises of 0.5 to 3 bits, cells met 2 or 6 times, and discounts of 0.8 and 0.95 were tried there, and the best kept;
  - the rule for how unsure the reader was (1 bit) was set from the same tries of cuts;
  - the random chance (0.2) was set to the rate of cuts by surprise on practice.
- **Predictions.** Then the predictions below were written from a run on practice.
- **Official books.** The 8 official books of experiment 33, each read alone:
  - they were read in experiments 33 and 37, but never for words;
  - before the predictions, I measured surprise by place in a word on 2,000 letters of a practice book (2852), read by the mini chat;
  - nothing else of this experiment was looked at on any book but the practice ones, by me or by the reviewer.
- **Draws.** Nothing is drawn at random but the random cuts, from fixed seeds.

**On practice** (4 books; ranges over the books). The columns of the second stage give its bits per letter minus those of its reader of letters alone, in the same book.

| Reader | F1 by surprise | Random, same rate | Chunks that are a word | Random | Alone, bits |
|---|---|---|---|---|---|
| Body | 0.568 to 0.594 | 0.203 to 0.224 | 0.245 to 0.299 | 0.023 to 0.029 | 2.729 to 2.883 |
| Counts of 5 | 0.590 to 0.611 | 0.208 to 0.231 | 0.270 to 0.308 | 0.023 to 0.030 | 2.548 to 2.658 |

| Second stage over | By surprise | No cell before | Unsure | Random chunks | One letter later | Counts of 5, no chunks | Told |
|---|---|---|---|---|---|---|---|
| Body | −0.128 to −0.153 | −0.037 to −0.067 | −0.003 to −0.025 | +0.162 to +0.183 | +0.068 to +0.101 | −0.179 to −0.237 | −0.626 to −0.687 |
| Counts of 5 | −0.045 to −0.075 | +0.001 to +0.041 | −0.016 to −0.082 | +0.220 to +0.251 | +0.183 to +0.206 | 0.000 | −0.426 to −0.458 |

Counts of 5 over the body read as counts of 5 alone, to 3 decimals in each book: the body counts for almost nothing under them.

### Predictions

**Checks, not predictions:**
- The second stage cuts where the rule cuts (a test).
- Told where words begin, its cells are all real words (it follows from how it is built).
- Counts of 5 over the body, with no chunks, read within 0.005 bit of counts of 5 alone (it follows from the mixing, as on practice).

**Predictions**, in each of the 8 official books, for the body and for counts of 5:
1. **Surprise finds where words begin.** Cuts by surprise have an F1 of at least 0.52, and at least 2.3 times the F1 of random cuts at the same rate.
2. **Some chunks are words.** At least 0.20 of the chunks cut by surprise are exactly a word, at least 6 times the share for random cuts.
3. **How unsure helps counts, not the body.** Cutting by how unsure it was gives counts of 5 a higher F1 than cutting by surprise, and the body a lower one.
4. **Many cells are words.** Of the 1,000 cells met most (of 2 letters or more), by surprise, at least 0.28 are real words. That is at least twice the share among cells of random chunks, and at least 3 times the share among cells of cuts one letter later.
5. **The second stage reads better, but over the body this is not words.**
   - Cut by surprise, the stage over counts of 5 reads 0.025 to 0.11 bit per letter fewer than counts of 5 alone. Since counts of 5 over counts of 5 change nothing, this is the test of words.
   - The stage over the body reads 0.08 to 0.22 bit fewer than the body alone, but worse than counts of 5 over the body with no chunks.
6. **Where the cuts go matters.** With cuts one letter later, the stage reads worse than its reader of letters alone. (On random chunks it reads worse too; this mostly follows from the mixing, which trusts any context met often.)
7. **The word before matters.** Without the cell before, the stage over chunks cut by surprise reads at least 0.04 bit per letter worse than with it.
8. **Far from words told.** Told where words begin, the stage reads at least 0.35 bit per letter fewer than by surprise over the body, and at least 0.25 fewer over counts of 5.
9. **A longer context alone does not do it.** Counts of 8 read worse than counts of 5. This is about counts of letters, not words: counting a longer context of letters does not give the gain of prediction 5.

### Results

**The run.** The 8 official books, read in 51 s on 18 cores: 177,605 to 911,409 letters each without spaces, 3.80 to 4.62 letters a word. Every row is on `target/words.html`.

Ranges over the 8 books:

| Reader | F1 by surprise | Random, same rate | Chunks that are a word | Random | F1 by how unsure | Real words, 1,000 cells | Real words, random chunks | Real words, one letter later | Alone, bits |
|---|---|---|---|---|---|---|---|---|---|
| Body | 0.567 to 0.605 | 0.203 to 0.232 | 0.245 to 0.317 | 0.023 to 0.030 | 0.490 to 0.546 | 0.37 to 0.45 | 0.12 to 0.17 | 0.04 to 0.07 | 2.519 to 2.968 |
| Counts of 5 | 0.586 to 0.618 | 0.205 to 0.239 | 0.261 to 0.324 | 0.023 to 0.030 | 0.634 to 0.707 | 0.38 to 0.44 | 0.12 to 0.17 | 0.06 to 0.08 | 2.287 to 2.762 |

The second stage, in bits per letter minus its reader of letters alone:

| Second stage over | By surprise | No cell before | Unsure | Random chunks | One letter later | Counts of 5, no chunks | Told |
|---|---|---|---|---|---|---|---|
| Body | −0.129 to −0.155 | −0.080 to +0.013 | −0.008 to −0.038 | +0.140 to +0.248 | +0.062 to +0.089 | −0.180 to −0.231 | −0.623 to −0.677 |
| Counts of 5 | −0.022 to −0.078 | −0.017 to +0.110 | −0.011 to −0.081 | +0.193 to +0.346 | +0.176 to +0.230 | 0.000 | −0.381 to −0.458 |

The cells met most, by surprise over counts of 5, in a French book and an English one (13456, 244):
- `de et le re ma la vous que qu je un les co il en prudence se pas ce vo`
- `the in and he th you his re at be of was to is for ing ed with it an`

`prudence` is a name in 13456.

**The three checks hold**: positions are tested; told cells are all real words; counts of 5 over the body read as counts of 5 alone, to 3 decimals.

**Eight predictions hold, one fails in one case.**
1. **Holds.** F1 by surprise is 0.567 to 0.618, 2.58 to 2.92 times that of random cuts.
2. **Holds.** 0.245 to 0.324 of the chunks are exactly a word, 9.6 to 12.2 times the share for random cuts.
3. **Holds.** By how unsure it was, counts of 5 cut better than by surprise in each book (+0.046 to +0.089 of F1), and the body worse (−0.039 to −0.086).
4. **Holds.** 0.37 to 0.45 of the 1,000 cells met most are real words: 2.4 to 3.2 times the share for random chunks, and 4.8 to 8.5 times that for cuts one letter later.
5. **Fails in one case of 16.**
   - Over counts of 5, the stage reads 0.022 to 0.078 bit per letter fewer than counts alone. In the longest book (14287) it is 0.022, under the 0.025 predicted; in the second longest (5097), 0.033. Why the gain is smallest there was not looked into. A possible reason, not measured: in a long book, counts alone have seen more.
   - Over the body, it reads 0.129 to 0.155 fewer than the body alone, and 0.028 to 0.101 worse than counts of 5 over the body.
6. **Holds.** With cuts one letter later, the stage reads worse than alone: +0.062 to +0.089 over the body, +0.176 to +0.230 over counts of 5. On random chunks it reads worse too.
7. **Holds.** Without the cell before, the stage reads 0.075 to 0.144 bit per letter worse over the body, and 0.061 to 0.133 worse over counts of 5.
8. **Holds.** Told where words begin, the stage reads 0.492 to 0.528 fewer than by surprise over the body, 0.359 to 0.395 over counts of 5.
9. **Holds.** Counts of 8 read 0.097 to 0.126 worse than counts of 5.

**Under the first wording** (the first commit of this experiment), scored on the numbers of the fixed code, all 9 predictions would have held. Its prediction 5 allowed counts of 5 to gain from 0.015. Its "whole words" (at least 0.18) is read as the share it described. Its prediction 8 is scored on the told row known at once; told one letter late, as it was worded, was not run. The first code, with codes that met and a letter wasted, was not run on the official books.

**What it shows**:
- **Its own surprise tells a reader where words begin.** With no spaces, cutting where surprise rises puts 6 to 7 cuts in 10 at a word start (precision 0.61 to 0.69), and finds a little over half of all word starts (recall 0.53 to 0.58). That is 2.6 to 2.9 times the F1 of random cuts. A quarter to a third of the chunks are exactly a word, against 2 to 3 in 100 by chance.
- **Many of the chunks met most are words.** About 4 in 10 of the 1,000 cells met most are real words (0.37 to 0.45), against 0.12 to 0.17 for random chunks and 0.04 to 0.08 for cuts one letter later. The first ones are small words of each language (`de et le`, `the in and`), with pieces of words (`re`, `th`, `ing`) and, in 4 of the 8 books, names (`pencroff`, `prudence`, `phoenix`).
- **Counting chunks helps reading, a little.** Over counts of 5, a stage that counts what follows each chunk read 0.02 to 0.08 bit per letter better. Counts of 8 did not do this (0.10 to 0.13 worse); other orders and discounts were tried only on practice, at most 0.018 better than counts of 5. Placement matters: with the same number of cuts, one letter later, the same stage read 0.18 to 0.23 worse than counts alone.
- **Most of that gain is the chunk before.** Without the cell before, the stage over counts of 5 read from 0.017 better to 0.11 worse than counts alone, depending on the book. With it, it read better in every book. Knowing which chunk came before may be the first thing here that looks above letters; it is also a longer context of letters aligned on cuts; contexts of letters as long as these, but not aligned on cuts, were not tried.
- **Far from what words could give.** Told where words begin, the same stage over counts of 5 read 0.36 to 0.40 bit per letter better than with its own cuts. The cuts of counts of 5 miss 42 to 44 in 100 word starts, and 32 to 39 in 100 of its cuts are not at a word start.
- **How unsure cuts counts better, but does not read better.** Cut by how unsure counts of 5 were, the cuts were better (F1 0.63 to 0.71), and the stage read within 0.022 bit per letter of the stage cut by surprise: better in 3 books, worse in 5. For the body, surprise is the better signal.

**What does not go as hoped**:
- **Over the body, the stage shows counts, not words.** It read 0.13 to 0.16 bit per letter better than the body alone, but counts of 5 laid over the body with no chunks read 0.18 to 0.23 better. The way the stage mixes its counts over the reader of letters leaves the reader little weight where the counts have seen much, so over the body it most likely replaces the body. Told where words begin, the stage over the body and over counts of 5 read 0.005 to 0.019 bit apart (the body slightly better in each book), against 0.18 to 0.23 apart alone; cut by surprise they stay 0.10 to 0.13 apart, perhaps as their cuts differ (not measured).
- **Prediction 5 was set too close for the longest book** (14287): the gain over counts of 5 was 0.022.
- **Random chunks, and chunks one letter later, make reading worse**, probably because the stage trusts any context met often (not measured).

### What this does not show

- **Meaning.** Cells are chunks met often, and some are words; nothing says what any of them means.
- **A stage of words that reads words.** The second stage still expects letters. It counts chunks and the chunk before, but not sequences of words, and it does not cut better with what it learned: cuts come only from the reader of letters.
- **Peers.** One reader per book; no SPIN peers were used, and no change of language or theme.
- **Speech.** The text is written text without spaces, not sounds.
- **Why the gain is smallest in the two longest books**, both by Jules Verne: length is mixed with author and kind; nor whether it would vanish in longer books.
- **That no plain count of letters does as well** on the official books: only counts of 5 and 8 were run there.
- **That the mixing is the right one.** Other ways to weigh the stage against the reader of letters were not tried.

### Run it again

About a minute once the books are downloaded (51 s here). `target/words.html` shows every row; `practice` instead of `official` runs the practice books in about 16 s and writes `target/words-practice.html`.

```sh
python3 examples/reading/texts.py
cargo run --release --example words -- target/texts official
```

## 39. Can many peers find which of them should read by asking only a few neighbours?

*Predictions written on 30 December 2026, before the official books were read for this experiment. The text was revised the same day after a review, still before: the predictions and their numbers did not change.* The review found no fault in the code that changed a row. It found sentences that said more than the code or the runs:
- drawn neighbours were said never to change, but each peer drawn takes the newborn in place of one of its own;
- a newborn was said to start with the peer it came from: it starts with the peer that was reading, whose body may not be the one copied;
- experiment 33 was said to make 2 to 4 peers; births were said to be rare; peers were said to be close to one a kind.

It also asked for rules to judge the predictions, for the number of peers made, and for things to disclose: the cap on peers, messages that take no time, and courses and ciphers shared by practice and official books. The check that no peer is asked twice became an assert that also runs in the official run, and a run that only counts the courses (`DRY`) no longer writes the page. The first text is in the first commit of this experiment.

### Question

Until now, a peer that compared asked every other peer. With 4 peers this costs little. With thousands, on many machines, it cannot work: each comparison would send letters to all of them. In a network of people, one asks a few friends, who may pass the question on to theirs. Can peers do the same: ask only a few neighbours, chosen by who helped before, and pass the letters on by word of mouth? How much do they lose, and how much do they save, as peers double?

### Setup

**Kinds of text.** A kind is one part of a book written with its own cipher: each letter is swapped for another, the same way all along (spaces, full stops, commas and apostrophes stay as they are). No other kind has the same letters, but spaces, signs and the lengths of words stay those of its book, and the kinds from one book are parts of the same text in other ciphers. This stands in for many languages: with real books, experiment 33 made 2 peers for each pair of languages, and 1 where only the theme changed. There are 8 books, so 16 kinds take 2 parts of each book, and 32 kinds take 4. A visit is 4,000 letters of a kind, read on from where its last visit stopped.

**The course** (`examples/neighbours`). Every kind is first visited once, in order. Then come 6 times as many visits, each to another kind than the one before:
- **at random**, any kind;
- **with habits**: after each kind, 85% of the time one of two usual next kinds, drawn for each kind (never the kind after it in the first visits, whose peers met at birth); otherwise any kind.

No kind is visited more often than its part of its book allows, so no letter is read twice. The visits after the first are split in two halves: links form in the first, and only the second is scored.

**Peers.** Each peer is a body (`Reads`), born from a copy, as in experiment 33. Up to twice as many peers as kinds may be born. Settings differ from experiment 33's (`ASKING`), because visits here are short: a peer is young for 2,000 letters, not 20,000; compares every 1,000 letters while young, not 2,000; has a patience of 100 letters, not 300; and is born 1 bit above its usual, not 1.5. These were chosen on practice so that peers that ask all made about as many peers as kinds, or more: 0.6 to 1.1 a kind at 8 kinds, 1.0 to 1.7 at 16 and 32. A birth 1 bit above the usual is close to the rise of up to 0.91 bit measured for the body within a book in experiment 33; this may be why some kinds got a second peer (not measured). When a row reaches its cap, no peer is born and no one is asked all before a birth: on practice, rows with hops and no asking all before a birth reached 64 peers at 32 kinds in one seed. Messages take no time (no delay, as in experiment 33), so hops and asking all cost messages, not time.

**How peers ask** (`neighbours`, `hops`, `floods` and `drawn` in `Asking`):
- **all**: as before, every other peer is sent the last 500 letters.
- **neighbours**: each peer keeps 3 neighbours, the peers it handed the text to or was handed it by last. A newborn starts with the peer that was reading when it was born, and that peer's first neighbours (its body is a copy of the least surprised peer, which may be another). That reading peer takes the newborn as its first neighbour. Peers the text went to and peers it came from share the same 3 places. Only neighbours are asked.
- **with hops**: when no neighbour does better, the letters go on to the neighbours of those asked last, not asked yet, up to 2 times, or until no one is left ("any hops").
- **all before a birth**: when no one asked does better and a peer would be born, every peer not asked yet is asked first, so that a birth does not make a second peer for a kind one already knows.
- **drawn neighbours**: the control. A newborn's 3 neighbours are drawn at random, not by who helped, and each peer drawn takes the newborn in place of one of its own neighbours, drawn too. Nothing else changes them. With 2 hops and all before a birth. The draws use the same seed whatever the course.
- **told**: each kind is read by a body of its own, born as a copy of the body that read the kind before. It is told which kind each text is. It is a reference, not a proven best.

**Scores**, on the second half of the visits after the first:
- **bits per letter**, as always, each letter scored before it is learned;
- **peers asked per comparison**: peers sent letters, over comparisons;
- **messages per letter**: letters sent, answers and hand-overs;
- **the last reader**: whether the peer that read this kind last was already reading when the visit began (it read the kind before too), or was handed the text during the visit, and after how many letters. This is the same peer as last time, not the right peer: one peer reading several kinds keeps it often. It is reported, not predicted, and so are messages per letter.

| Given | Learned |
|---|---|
| How a peer asks, the number of neighbours and hops, the settings of births and comparisons | What each peer reads; which peers are born; which peers are neighbours |

**Where the numbers come from:**
- **Settings, chosen on practice.** 8 practice books: the 4 practice books of experiment 33 (4791, 12993, 2852, 1874) and 4 of its rehearsal books (799, 15059, 2097, 479). The settings of births and comparisons, the 3 neighbours, the 2 hops, the length of visits and the habits were tried there.
- **Predictions.** Then the predictions below were written from a run on practice, with 3 seeds (the course and the ciphers depend on the seed).
- **Official books.** The 8 official books of experiment 33 (5097, 14287, 13456, 12979, 244, 108, 770, 836), with the same 3 seeds:
  - they were read in experiments 33, 37 and 38, but never ciphered, and never by peers that ask neighbours;
  - before the predictions, only their lengths were used, to check that no letter would be read twice;
  - 16 of the 28 books downloaded for this project are used: none was downloaded for this experiment.
- **The same courses.** The ciphers and the order of kinds depend only on the seed, so the official run reads new books along the same courses as practice. One exception: at 32 kinds with habits, a kind whose part of its book is all read is not visited again, and another is drawn. This changes a few scored visits (2 and 6 of 96 for two practice seeds, 4 and 9 for two official ones, counted from the lengths of the books).
- **Draws.** The ciphers, the course and the drawn neighbours come from fixed seeds.

**On practice** (8 books, 3 seeds; `cargo run --release --example neighbours -- target/texts practice`, 772 s on 18 cores):

**At random.** Bits per letter, mean over 3 seeds; more than all: mean, then lowest and highest of the 3 seeds; peers asked per comparison, mean.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.109 |  | 5.7 | 3.146 |  | 16.3 | 3.153 |  | 35.8 |
| neighbours | 3.171 | +0.062 (+0.006 to +0.112) | 3.0 | 3.325 | +0.180 (+0.157 to +0.209) | 3.0 | 3.529 | +0.376 (+0.327 to +0.463) | 3.0 |
| neighbours, 2 hops | 3.128 | +0.019 (+0.006 to +0.043) | 4.8 | 3.261 | +0.116 (+0.068 to +0.187) | 6.1 | 3.497 | +0.344 (+0.300 to +0.369) | 7.1 |
| neighbours, any hops | 3.128 | +0.019 (+0.006 to +0.043) | 4.9 | 3.283 | +0.138 (+0.097 to +0.177) | 7.2 | 3.387 | +0.234 (+0.140 to +0.309) | 13.2 |
| neighbours, all before a birth | 3.153 | +0.043 (+0.006 to +0.112) | 3.1 | 3.304 | +0.158 (+0.126 to +0.196) | 3.9 | 3.410 | +0.256 (+0.231 to +0.271) | 5.9 |
| neighbours, 2 hops, all before a birth | 3.128 | +0.019 (+0.006 to +0.043) | 4.8 | 3.222 | +0.076 (+0.062 to +0.099) | 7.4 | 3.300 | +0.147 (+0.096 to +0.184) | 12.5 |
| drawn neighbours, 2 hops, all before a birth | 3.110 | +0.001 (+0.000 to +0.002) | 5.3 | 3.183 | +0.037 (+0.003 to +0.086) | 10.8 | 3.288 | +0.135 (+0.090 to +0.168) | 16.3 |
| told | 2.848 | −0.262 (−0.265 to −0.256) |  | 2.847 | −0.299 (−0.338 to −0.241) |  | 2.847 | −0.306 (−0.311 to −0.302) |  |

**With habits.** Bits per letter, mean over 3 seeds; more than all: mean, then lowest and highest of the 3 seeds; peers asked per comparison, mean.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.053 |  | 4.1 | 3.040 |  | 13.2 | 3.038 |  | 32.7 |
| neighbours | 3.087 | +0.034 (+0.000 to +0.103) | 3.0 | 3.167 | +0.127 (+0.074 to +0.159) | 3.0 | 3.445 | +0.407 (+0.376 to +0.457) | 3.0 |
| neighbours, 2 hops | 3.052 | −0.002 (−0.005 to +0.000) | 3.9 | 3.135 | +0.094 (+0.066 to +0.121) | 5.9 | 3.332 | +0.295 (+0.187 to +0.356) | 6.7 |
| neighbours, any hops | 3.052 | −0.002 (−0.005 to +0.000) | 3.9 | 3.129 | +0.089 (+0.066 to +0.115) | 7.7 | 3.204 | +0.166 (+0.075 to +0.269) | 11.0 |
| neighbours, all before a birth | 3.052 | −0.002 (−0.005 to +0.000) | 3.0 | 3.100 | +0.060 (+0.015 to +0.103) | 3.8 | 3.239 | +0.202 (+0.123 to +0.263) | 5.3 |
| neighbours, 2 hops, all before a birth | 3.052 | −0.002 (−0.005 to +0.000) | 3.9 | 3.076 | +0.036 (+0.015 to +0.062) | 7.1 | 3.137 | +0.099 (+0.089 to +0.116) | 9.8 |
| drawn neighbours, 2 hops, all before a birth | 3.053 | +0.000 (+0.000 to +0.000) | 3.9 | 3.075 | +0.035 (+0.013 to +0.048) | 9.7 | 3.136 | +0.099 (+0.072 to +0.130) | 16.5 |
| told | 2.810 | −0.243 (−0.244 to −0.242) |  | 2.766 | −0.274 (−0.280 to −0.269) |  | 2.759 | −0.279 (−0.282 to −0.276) |  |

**Peers made** on practice, by seed, at 32 kinds (cap 64): asking all, 49, 47 and 54 at random, 46, 34 and 46 with habits; 2 hops and all before a birth, 47, 46, 46 and 36, 31, 37; 2 hops alone, 57, 62, 64 and 50, 46, 61; drawn neighbours, 39, 39, 46 and 40, 33, 42. Every row is on the page.

Some margins on practice are thin: prediction 5 with habits at 16 kinds (3.100 against 3.076) and prediction 7 at random at 16 kinds (0.039 against 0.05). Prediction 1 mostly follows from how many peers are made, as asking all asks every other peer. With all before a birth, peers asked per comparison still grew 1.4 to 1.9 times at each doubling on practice: these numbers do not say what thousands of peers would ask.

### Predictions

**Checks, not predictions:**
- No letter is read twice, in any course (counted, for practice and official books).
- With `floods`, no peer is born before every peer was asked (an assert in the code).
- With `neighbours` at 0, peers read exactly as before: `examples/peers` on practice gives the same output and the same page as before the change.

**Predictions**, on the 8 official books, each a mean over the 3 seeds, in both courses (at random and with habits), unless said. A prediction holds only if it holds in every case it names (each number of kinds, each course). Ratios are of the printed means.
1. **Asking all costs more and more.** At 32 kinds, peers that ask all ask at least 4 times as many peers per comparison as at 8 kinds.
2. **Neighbours alone lose much.** At 32 kinds, peers that ask only their 3 neighbours read at least 0.2 bit per letter worse than peers that ask all.
3. **Word of mouth and asking all before a birth save most of the cost, not all the loss.** At 32 kinds, with 2 hops and all before a birth:
   - peers ask at most half as many peers per comparison as peers that ask all;
   - they read worse than peers that ask all, by 0.03 to 0.25 bit per letter.
4. **The loss grows as peers double.** With 2 hops and all before a birth, the loss against asking all is larger at 16 kinds than at 8, and at 32 than at 16.
5. **Word of mouth helps.** At 16 and 32 kinds, all before a birth with 2 hops reads better than all before a birth with no hops.
6. **Asking all before a birth helps.** At 16 and 32 kinds, 2 hops with all before a birth reads better than 2 hops alone.
7. **Learned neighbours read no better than drawn ones, but ask fewer.** At 16 and 32 kinds, with 2 hops and all before a birth:
   - learned and drawn neighbours read within 0.05 bit per letter of each other;
   - learned neighbours ask at most 0.9 times as many peers per comparison as drawn ones.
   - This would not show that learning neighbours helps. A newborn with learned neighbours is taken by one peer, but by up to 3 with drawn ones, so the two graphs differ in shape, and two hops may reach fewer peers in one. In the random course there is nothing to learn.
8. **Far from being told.** Told which kind each text is, a body per kind reads at least 0.15 bit per letter better than peers that ask all, at every number of kinds.

### Results

**The run.** The 8 official books, 3 seeds, 8 rows each for 8, 16 and 32 kinds, read in 839 s on 18 cores (`target/neighbours.html`). Rows ran in parallel, so the seconds of each row are not a measure of cost. No letter was read twice in any course, and no assert fired: no peer was asked twice, and with all before a birth no peer was born before every peer was asked. With `neighbours` at 0, `examples/peers` on practice gave byte-identical output and page, built from this branch and from main before it (df19229), checked in the final review.

**At random.** Bits per letter, mean over 3 seeds; more than all: mean, then lowest and highest of the 3 seeds; peers asked per comparison, mean.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.100 |  | 7.7 | 3.167 |  | 18.4 | 3.164 |  | 38.1 |
| neighbours | 3.202 | +0.102 (+0.043 to +0.210) | 3.0 | 3.353 | +0.187 (+0.117 to +0.223) | 3.0 | 3.524 | +0.360 (+0.297 to +0.415) | 3.0 |
| neighbours, 2 hops | 3.129 | +0.030 (+0.004 to +0.047) | 4.9 | 3.293 | +0.126 (+0.047 to +0.203) | 6.7 | 3.565 | +0.402 (+0.378 to +0.440) | 6.6 |
| neighbours, any hops | 3.117 | +0.017 (+0.000 to +0.047) | 5.9 | 3.269 | +0.102 (+0.039 to +0.144) | 8.2 | 3.482 | +0.318 (+0.298 to +0.352) | 9.8 |
| neighbours, all before a birth | 3.146 | +0.047 (+0.012 to +0.087) | 3.1 | 3.281 | +0.115 (+0.065 to +0.197) | 4.2 | 3.421 | +0.258 (+0.250 to +0.270) | 6.9 |
| neighbours, 2 hops, all before a birth | 3.117 | +0.017 (+0.000 to +0.047) | 5.2 | 3.203 | +0.037 (−0.003 to +0.083) | 7.6 | 3.328 | +0.164 (+0.140 to +0.178) | 12.1 |
| drawn neighbours, 2 hops, all before a birth | 3.156 | +0.056 (+0.027 to +0.077) | 6.6 | 3.230 | +0.063 (+0.054 to +0.079) | 12.0 | 3.323 | +0.160 (+0.140 to +0.189) | 17.2 |
| told | 2.811 | −0.288 (−0.310 to −0.254) |  | 2.860 | −0.307 (−0.352 to −0.284) |  | 2.876 | −0.287 (−0.290 to −0.285) |  |

**With habits.** Bits per letter, mean over 3 seeds; more than all: mean, then lowest and highest of the 3 seeds; peers asked per comparison, mean.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.076 |  | 7.6 | 3.042 |  | 15.8 | 3.082 |  | 36.0 |
| neighbours | 3.085 | +0.009 (−0.065 to +0.082) | 3.0 | 3.170 | +0.129 (+0.064 to +0.195) | 3.0 | 3.471 | +0.389 (+0.351 to +0.416) | 3.0 |
| neighbours, 2 hops | 3.080 | +0.004 (−0.001 to +0.012) | 5.4 | 3.081 | +0.039 (+0.002 to +0.084) | 6.3 | 3.455 | +0.372 (+0.320 to +0.430) | 6.6 |
| neighbours, any hops | 3.080 | +0.004 (−0.001 to +0.012) | 6.3 | 3.092 | +0.051 (+0.002 to +0.113) | 6.6 | 3.360 | +0.277 (+0.229 to +0.308) | 10.4 |
| neighbours, all before a birth | 3.066 | −0.010 (−0.065 to +0.026) | 3.2 | 3.131 | +0.090 (+0.065 to +0.134) | 3.6 | 3.276 | +0.194 (+0.153 to +0.216) | 5.6 |
| neighbours, 2 hops, all before a birth | 3.080 | +0.004 (−0.001 to +0.012) | 5.5 | 3.074 | +0.032 (+0.002 to +0.063) | 7.3 | 3.192 | +0.110 (+0.101 to +0.116) | 9.9 |
| drawn neighbours, 2 hops, all before a birth | 3.102 | +0.027 (−0.042 to +0.067) | 6.9 | 3.079 | +0.037 (+0.008 to +0.081) | 10.5 | 3.182 | +0.100 (+0.097 to +0.102) | 16.4 |
| told | 2.795 | −0.281 (−0.297 to −0.248) |  | 2.767 | −0.275 (−0.305 to −0.245) |  | 2.809 | −0.273 (−0.294 to −0.246) |  |

**Predictions: all 8 held.**

| # | Prediction | Official, at random / with habits | Held |
|---|---|---|---|
| 1 | Asking all, 32 kinds against 8: at least 4 times as many asked | 38.1 / 7.7 = 4.9; 36.0 / 7.6 = 4.7 | yes |
| 2 | Neighbours alone, 32 kinds: at least 0.2 bit worse than all | +0.360; +0.389 | yes |
| 3 | 2 hops and all before a birth, 32 kinds: at most half as many asked; 0.03 to 0.25 bit worse | 12.1 of 38.1 (0.32), +0.164; 9.9 of 36.0 (0.28), +0.110 | yes |
| 4 | Its loss grows: 8 < 16 < 32 kinds | +0.017 < +0.037 < +0.164; +0.004 < +0.032 < +0.110 | yes |
| 5 | With 2 hops better than without, all before a birth, 16 and 32 kinds | 16: 3.203 < 3.281, 3.074 < 3.131; 32: 3.328 < 3.421, 3.192 < 3.276 | yes |
| 6 | All before a birth better than without, 2 hops, 16 and 32 kinds | 16: 3.203 < 3.293, 3.074 < 3.081; 32: 3.328 < 3.565, 3.192 < 3.455 | yes |
| 7 | Learned and drawn within 0.05 bit; learned ask at most 0.9 times as many | 16: 0.027 and 0.63, 0.005 and 0.70; 32: 0.005 and 0.70, 0.010 and 0.60 | yes |
| 8 | Told at least 0.15 bit better than all, every size | 0.273 to 0.307 | yes |

The margin of prediction 6 with habits at 16 kinds was thin: 0.007 bit, from one seed: seed 1 read the same in both rows, seed 2 within 0.001 (2 hops alone 0.0003 better), seed 3 gave 0.021.

**Messages, peers made and the last reader**, at 32 kinds, sums or means over the 3 seeds:

| Peers ask | Course | Peers made | Messages per letter | Last reader already reading | Handed the text |
|---|---|---|---|---|---|
| all | at random | 46, 43, 57 | 15.14 | 1 of 288 | 226 |
| neighbours | at random | 64, 58, 53 | 1.60 | 21 | 27 |
| neighbours, 2 hops | at random | 50, 54, 64 | 3.59 | 13 | 86 |
| neighbours, 2 hops, all before a birth | at random | 46, 44, 54 | 5.85 | 12 | 154 |
| drawn neighbours, 2 hops, all before a birth | at random | 48, 40, 46 | 7.85 | 3 | 146 |
| all | with habits | 47, 46, 42 | 13.43 | 28 | 198 |
| neighbours | with habits | 49, 48, 51 | 1.31 | 55 | 25 |
| neighbours, 2 hops | with habits | 51, 52, 64 | 3.15 | 57 | 57 |
| neighbours, 2 hops, all before a birth | with habits | 37, 36, 35 | 3.65 | 50 | 149 |
| drawn neighbours, 2 hops, all before a birth | with habits | 40, 39, 37 | 6.69 | 31 | 163 |

**What it shows:**
- **Asking all costs more as peers grow.** At 32 kinds, peers that ask all sent about 15 messages per letter at random, and 13 with habits.
- **Three neighbours alone are not enough.** At 32 kinds, they read 0.36 to 0.39 bit per letter worse than asking all. The peer that read a kind last was reading at the end of only 46 and 76 of 288 visits, against 225 and 226 when asking all. They also made more peers on average (58 against 49 at random, 49 against 45 with habits; more in 5 of 6 seed and course pairs), up to the cap of 64.
- **Word of mouth alone does not fix it at 32 kinds.** With 2 hops and no asking all before a birth, peers read worse than with neighbours alone at random (3.565 against 3.524), and barely better with habits. They also made up to 64 peers. A likely cause, not measured: when 2 hops find no one, a second peer is born for a kind that another peer already knows.
- **The two together save most of the cost, not all the loss.** With 2 hops and all before a birth, at 32 kinds, peers asked 0.28 to 0.32 times as many peers as asking all, and sent 3.65 to 5.85 messages per letter against 13 to 15. They read 0.11 to 0.16 bit per letter worse, and the loss, on the means, grew each time the kinds doubled (in 5 of 6 seed and course pairs: at random, seed 1 went from +0.004 at 8 kinds to −0.003 at 16).
- **Learned neighbours read about as well as drawn ones.** At 16 and 32 kinds, the two read within 0.03 bit. Learned neighbours asked 0.60 to 0.70 times as many peers. This does not show that learning neighbours helps: the two graphs differ in shape (a learned newborn is taken by one peer, a drawn one by up to 3), and in the random course there is nothing to learn. At 8 kinds, learned neighbours read better (0.039 bit at random, in all 3 seeds; 0.022 with habits, in 2 of 3 seeds), which was not predicted.
- **With habits too**, learned and drawn read within 0.010 bit at 32 kinds, and 0.005 at 16.
- **Far from being told.** Every row read at least 0.27 bit per letter worse than a body per kind told which kind it reads, even asking all.

### What this does not show

- **Not many languages.** Kinds are ciphers of 8 books. They share spaces, signs, lengths of words, and the kinds of one book share their text.
- **Not thousands of peers.** At most 64 peers in one program, with no delay: hops and asking all cost messages here, not time. With 2 hops and all before a birth, peers asked per comparison still grew 1.3 to 1.6 times at each doubling.
- **Not why.** That the second peers for a kind come from a failed search is a likely cause, not measured. The shape of the graph was not measured either.
- **Not a better way to choose neighbours.** Neighbours were the last peers the text went to or came from. They were never scored by how much they helped: that is experiment 40.
- **Settings chosen on practice, for short visits.** They differ from experiment 33's, and a peer was born 1 bit above its usual, close to the rises within a book.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
cargo run --release --example neighbours -- target/texts official   # the 8 official books, 3 seeds, about 14 minutes
cargo run --release --example neighbours -- target/texts practice   # the 8 practice books
DRY=1 cargo run --release --example neighbours -- target/texts official   # only counts the courses
```

`KINDS=8,16` and `SEEDS=1` shorten the run. At 32 kinds, the peers of the 8 rows held 19.5 to 23.4 GB at once (the told row not counted).

## 40. Do neighbours scored by their help let peers ask fewer of them?

*Predictions written on 31 December 2026, before the official books were read for this experiment. They were rewritten the same day after a review, still before: the first text is in the first commit of this experiment (aa2849f).* The review found that the first build did not test the question:
- **Every neighbour was still asked at every comparison.** Scores only set the order in which they were sent the letters, which changed nothing, so they could not make peers ask fewer per comparison.
- **Help faded for every neighbour asked**, the one that took the text too, and before the decision: a neighbour could be replaced, then take the text and come back.
- **Weak neighbours were rarely replaced** (271 of 1,732 at 32 kinds, one seed) and went on being asked.
- **Every baseline had been published** in experiment 39, and the setting was chosen on the same 3 seeds as the predictions.

What changed, before any official book was read with scores:
- **The most helpful neighbour is asked alone first**; the other neighbours only if it does no better; then hops and all before a birth, as before.
- **Help fades only for the neighbours asked that did not take the text, after the decision.** A weak neighbour is then replaced, never by one just dropped.
- **Settings tried again on practice**, seeds 1 to 3: fading by 0.8 and replacing below 0.3 (kept); no fading (1.0); no replacement (0). Over the rows with all before a birth at 16 and 32 kinds, the rows predicted, the three settings read the same (3.210, 3.210 and 3.211 bits on average); with 2 hops, no replacement read best in all four cells (3.158 against 3.177). The kept setting read best mainly with neighbours alone (3.262 against 3.338 with no fading and 3.291 with no replacement, over 8, 16 and 32 kinds), a row not predicted. It was kept on that, though it was not the best in the rows predicted.
- **3 new seeds (4 to 6)**, run on practice untouched with the kept setting. On them, the small gains of seeds 1 to 3 mostly went away (see below). The official run uses all 6 seeds, so rows without scores are also read on 3 seeds never published.
- **A count of comparisons that changed nothing** (the same peer reads on, and no peer is born), in every row.
- **The predictions were rewritten** around the question asked: do scores let peers ask fewer, without reading worse?

### Question

In experiment 39, peers asked every one of their neighbours at each comparison. A neighbour asked again and again for nothing was asked as often as the one that always helped. People ask first the friend who usually knows, and the others only if that friend does not. Can peers do the same, and so ask fewer peers for the same reading?

### Setup

Everything is as in experiment 39 (`examples/neighbours`, run with `40` as third argument): the same 8 practice and 8 official books in ciphers, the same courses, the same settings of births and comparisons, 3 neighbours, up to twice as many peers as kinds. Seeds 1 to 3 are those of experiment 39; seeds 4 to 6 are new.

**Scored neighbours** (`scored`, `fades`, `weak` in `Asking`). Each neighbour of a peer has a help:
- it starts at 1 when the neighbour is first met (at birth, or when the text goes to it or comes from it), and rises by 1 each time the text goes to it or comes from it;
- a newcomer takes the place of the least helpful neighbour; neighbours are kept best first;
- **at a comparison, the most helpful neighbour is sent the letters alone.** If it does no better, the other neighbours are sent them; then the neighbours of all those asked, for 2 hops if the row has hops; then every peer, before a birth, if the row asks all before a birth;
- once the comparison is decided, the help of each neighbour of the reading peer that was asked and did not take the text is multiplied by 0.8 (`fades`);
- a neighbour whose help is then below 0.3 (`weak`) is replaced by the first neighbour of the best neighbour that is not already one, nor a weak one dropped in the same fading, with a help of 0.6. The best neighbour itself is never replaced, and a weak one with no one to take its place stays. Most weak neighbours stay: in a review's count on one seed (32 kinds, all before a birth, at random), 838 were weak, 116 replaced, 182 kept as the best, 540 kept with no one to take their place. A neighbour pushed out by a newcomer in the same comparison can come back as the replacement (1 to 5 times a row in that count).

These rules work with no delay, as here: who took the text is known once the comparison is decided.

**Rows**, each scored against the same row without scores:
- all (as in experiment 39);
- neighbours, and scored neighbours;
- neighbours with all before a birth, and scored;
- neighbours with 2 hops and all before a birth, and scored;
- drawn neighbours with 2 hops and all before a birth (as in experiment 39);
- told (as in experiment 39).

**A comparison that changed nothing**: after it, the same peer reads on and no peer is born. Counted on the scored half, in every row, with the neighbours replaced on the scored half. Over the seeds, its share is the sum of those comparisons over the sum of all comparisons, printed under each summary line with peers asked per comparison to 3 decimals.

| Given | Learned |
|---|---|
| How help rises and fades, who is asked first, when a neighbour is replaced and by whom | Each neighbour's help and who the neighbours are (not printed; only replacements are counted); what each peer reads |

**Where the numbers come from:**
- **Settings, chosen on practice**, seeds 1 to 3, among the 3 settings above. Nothing else was tuned for this experiment.
- **Predictions**, written from practice on 6 seeds (`SEEDS=1,2,3,4,5,6 cargo run --release --example neighbours -- target/texts practice 40`, 1,516 s on 18 cores).
- **Official books**: the 8 official books of experiment 39, 6 seeds. Rows without scores were read on seeds 1 to 3 in experiment 39, with these same courses; on seeds 4 to 6 they were never read. No row with scores has read them. Before the predictions, only their lengths were used, to check that no letter is read twice with seeds 4 to 6.
- **Draws.** The ciphers, the courses and the drawn neighbours are those of experiment 39; seeds 4 to 6 draw new ciphers and courses.

**On practice:**

**At random.** Bits per letter, mean over 6 seeds; more than all: mean, then lowest and highest of the 6 seeds; peers asked per comparison, mean.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.141 |  | 6.4 | 3.166 |  | 15.1 | 3.160 |  | 35.9 |
| neighbours | 3.180 | +0.039 (+0.006 to +0.112) | 3.0 | 3.377 | +0.211 (+0.157 to +0.319) | 3.0 | 3.545 | +0.385 (+0.315 to +0.463) | 3.0 |
| scored neighbours | 3.165 | +0.023 (−0.020 to +0.064) | 2.8 | 3.376 | +0.210 (+0.131 to +0.282) | 2.9 | 3.514 | +0.355 (+0.312 to +0.463) | 3.0 |
| neighbours, all before a birth | 3.167 | +0.026 (+0.000 to +0.112) | 3.1 | 3.305 | +0.139 (+0.086 to +0.196) | 4.0 | 3.407 | +0.247 (+0.226 to +0.271) | 5.8 |
| scored neighbours, all before a birth | 3.163 | +0.021 (−0.020 to +0.064) | 2.9 | 3.306 | +0.140 (+0.079 to +0.208) | 3.4 | 3.402 | +0.242 (+0.210 to +0.274) | 6.0 |
| neighbours, 2 hops, all before a birth | 3.145 | +0.004 (−0.017 to +0.043) | 5.1 | 3.239 | +0.073 (+0.038 to +0.130) | 7.3 | 3.302 | +0.142 (+0.070 to +0.199) | 11.7 |
| scored neighbours, 2 hops, all before a birth | 3.151 | +0.009 (−0.023 to +0.034) | 4.6 | 3.232 | +0.066 (+0.019 to +0.158) | 7.4 | 3.278 | +0.119 (+0.084 to +0.155) | 11.5 |
| drawn neighbours, 2 hops, all before a birth | 3.143 | +0.002 (+0.000 to +0.006) | 5.9 | 3.207 | +0.041 (+0.003 to +0.086) | 10.7 | 3.267 | +0.107 (+0.068 to +0.168) | 17.5 |
| told | 2.856 | −0.286 (−0.350 to −0.253) |  | 2.855 | −0.311 (−0.338 to −0.241) |  | 2.853 | −0.307 (−0.320 to −0.294) |  |

**With habits.** Bits per letter, mean over 6 seeds; more than all: mean, then lowest and highest of the 6 seeds; peers asked per comparison, mean.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.075 |  | 4.3 | 3.072 |  | 13.7 | 3.073 |  | 32.5 |
| neighbours | 3.103 | +0.028 (+0.000 to +0.103) | 3.0 | 3.234 | +0.162 (+0.074 to +0.234) | 3.0 | 3.444 | +0.371 (+0.238 to +0.457) | 3.0 |
| scored neighbours | 3.076 | +0.001 (−0.015 to +0.021) | 2.8 | 3.261 | +0.188 (+0.074 to +0.292) | 3.0 | 3.401 | +0.328 (+0.292 to +0.394) | 2.9 |
| neighbours, all before a birth | 3.076 | +0.001 (−0.005 to +0.010) | 3.0 | 3.165 | +0.093 (+0.015 to +0.158) | 4.0 | 3.253 | +0.180 (+0.123 to +0.263) | 5.4 |
| scored neighbours, all before a birth | 3.077 | +0.002 (−0.006 to +0.021) | 2.8 | 3.161 | +0.088 (+0.023 to +0.209) | 3.7 | 3.235 | +0.163 (+0.135 to +0.191) | 5.7 |
| neighbours, 2 hops, all before a birth | 3.076 | +0.001 (−0.005 to +0.010) | 3.9 | 3.118 | +0.046 (+0.012 to +0.089) | 7.1 | 3.181 | +0.108 (+0.089 to +0.124) | 10.6 |
| scored neighbours, 2 hops, all before a birth | 3.074 | −0.001 (−0.014 to +0.010) | 3.4 | 3.103 | +0.031 (+0.005 to +0.079) | 7.3 | 3.180 | +0.108 (+0.056 to +0.154) | 11.1 |
| drawn neighbours, 2 hops, all before a birth | 3.081 | +0.006 (+0.000 to +0.030) | 4.1 | 3.126 | +0.054 (+0.013 to +0.102) | 10.1 | 3.189 | +0.117 (+0.072 to +0.168) | 15.9 |
| told | 2.818 | −0.257 (−0.301 to −0.241) |  | 2.798 | −0.274 (−0.300 to −0.250) |  | 2.786 | −0.286 (−0.306 to −0.276) |  |

**Scores against no scores**, at 32 kinds, bits per letter (negative: scores read better), mean over seeds 1 to 3, then 4 to 6:
- all before a birth: −0.023 then +0.013 at random; −0.047 then +0.012 with habits;
- 2 hops and all before a birth: −0.025 then −0.022 at random; −0.014 then +0.012 with habits;
- neighbours alone: −0.047 then −0.014 at random; −0.083 then −0.003 with habits.

The gains on seeds 1 to 3, those the setting was chosen on, mostly went away on seeds 4 to 6. Peers asked per comparison changed little: 0.855 to 1.063 times as many with scores as without, in the rows with all before a birth at 16 and 32 kinds (ratios of the means of each seed's peers asked per comparison). The closest to a bound of prediction 1 is 0.855, at 16 kinds at random with all before a birth, whose seeds ranged from 0.74 to 0.94.

**Comparisons that changed nothing**, at 16 and 32 kinds, over 6 seeds: 0.68 to 0.74 of them when asking all, 0.71 to 0.79 with learned or scored neighbours and all before a birth, 0.68 to 0.75 with drawn ones, 0.85 to 0.91 with neighbours alone, scored or not. Most comparisons are false alarms: no peer asked did better by the margin (0.2 bit, or 1 bit while the reader is young). Asking the most helpful neighbour first cannot save those: as it does no better, the other neighbours are asked too, then hops, and every peer before a birth. This is likely why scores saved little; it was not measured which comparisons scores would have changed. In the review's count on two seeds, the text went to the best neighbour alone in only 13 to 55 comparisons a row (for example 55 of 912).

Rows without scores read exactly as in experiment 39 on practice, seeds 1 to 3.

### Predictions

**Checks, not predictions:**
- Rows without scores, on seeds 1 to 3, read exactly as in experiment 39 on the official books: the same peers, bits, messages, peers asked and comparisons, in every line.
- No letter is read twice (counted). No peer is asked twice, and with all before a birth no peer is born before every peer was asked (asserts in the code).
- Each peer's neighbours stay 3 at most, never the peer itself, sorted by help (a test on toy texts with 2 neighbours; a review also checked it after every comparison on practice with 3).

**Predictions**, on the 8 official books, means over the 6 seeds. A prediction holds only if it holds in every case it names. Differences and ratios are of the printed means (peers asked per comparison to 3 decimals); a bound counts as within it; a difference of 0.000 does not count as better.
1. **Scores save no asking.** At 16 and 32 kinds, in both rows with all before a birth, at random and with habits, scored neighbours ask 0.8 to 1.2 times as many peers per comparison as the same row without scores.
2. **Scores change reading little.** In the same cases, scored neighbours read within 0.04 bit per letter of the same row without scores.
3. **Most comparisons change nothing.** At 16 and 32 kinds, in every row but told, at random and with habits, at least 0.6 of the comparisons change nothing (summed over the 6 seeds), asking all included.
4. **Scored neighbours read about as well as drawn ones, and ask fewer** (this mostly repeats experiment 39, where neighbours without scores already asked 0.6 to 0.7 times as many as drawn ones). At 16 and 32 kinds, with 2 hops and all before a birth, scored and drawn neighbours read within 0.05 bit per letter of each other, and scored neighbours ask at most 0.85 times as many peers per comparison.
5. **Still not as good as asking all.** At 32 kinds, every row with all before a birth, scored or not, learned or drawn, reads at least 0.05 bit per letter worse than asking all.

Neighbours alone, scored or not, are reported but not predicted: on practice they swung by up to 0.22 bit between seeds.

### Results

**The run.** The 8 official books, 6 seeds, 9 rows each for 8, 16 and 32 kinds, read in 1,584 s on 18 cores (`target/neighbours-40.html`). The first line printed was "help fades by 0.8, weak below 0.3". No letter was read twice in any course, and no assert fired.

**The check held.** On seeds 1 to 3, all 108 lines of the rows without scores are the same as in experiment 39's official run: peers, bits, messages, peers kept and found, peers asked, comparisons and GB. Experiment 39 also ran two rows that are not run here; their 36 lines were left out of the check.

**At random.** Bits per letter, mean over 6 seeds; more than all: mean, then lowest and highest of the 6 seeds; peers asked per comparison, mean of the seeds.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.128 |  | 7.678 | 3.159 |  | 18.529 | 3.168 |  | 36.878 |
| neighbours | 3.200 | +0.073 (−0.019 to +0.210) | 3.000 | 3.389 | +0.230 (+0.117 to +0.288) | 3.000 | 3.519 | +0.352 (+0.282 to +0.415) | 3.000 |
| scored neighbours | 3.175 | +0.048 (−0.034 to +0.104) | 2.778 | 3.404 | +0.246 (+0.161 to +0.427) | 2.889 | 3.557 | +0.390 (+0.361 to +0.431) | 2.941 |
| neighbours, all before a birth | 3.159 | +0.031 (−0.001 to +0.087) | 3.165 | 3.279 | +0.120 (+0.065 to +0.240) | 4.192 | 3.417 | +0.249 (+0.227 to +0.270) | 6.558 |
| scored neighbours, all before a birth | 3.156 | +0.028 (−0.034 to +0.091) | 2.994 | 3.306 | +0.148 (+0.115 to +0.199) | 3.617 | 3.408 | +0.240 (+0.166 to +0.315) | 6.458 |
| neighbours, 2 hops, all before a birth | 3.139 | +0.012 (+0.000 to +0.047) | 4.743 | 3.213 | +0.054 (−0.003 to +0.091) | 7.391 | 3.309 | +0.141 (+0.108 to +0.178) | 12.341 |
| scored neighbours, 2 hops, all before a birth | 3.144 | +0.016 (−0.034 to +0.032) | 4.954 | 3.235 | +0.076 (+0.009 to +0.134) | 7.020 | 3.320 | +0.152 (+0.129 to +0.180) | 11.726 |
| drawn neighbours, 2 hops, all before a birth | 3.187 | +0.059 (+0.008 to +0.089) | 6.743 | 3.230 | +0.071 (+0.054 to +0.108) | 11.956 | 3.331 | +0.163 (+0.099 to +0.245) | 17.803 |
| told | 2.833 | −0.294 (−0.386 to −0.254) |  | 2.856 | −0.303 (−0.352 to −0.279) |  | 2.877 | −0.291 (−0.314 to −0.272) |  |

**With habits.** Bits per letter, mean over 6 seeds; more than all: mean, then lowest and highest of the 6 seeds; peers asked per comparison, mean of the seeds.

| Peers ask | 8 kinds: bits | more than all | asked | 16 kinds: bits | more than all | asked | 32 kinds: bits | more than all | asked |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.074 |  | 7.161 | 3.072 |  | 17.342 | 3.085 |  | 36.876 |
| neighbours | 3.081 | +0.007 (−0.065 to +0.082) | 3.000 | 3.236 | +0.164 (+0.064 to +0.284) | 3.000 | 3.431 | +0.347 (+0.251 to +0.416) | 3.000 |
| scored neighbours | 3.112 | +0.038 (−0.041 to +0.218) | 2.812 | 3.249 | +0.176 (+0.083 to +0.408) | 2.917 | 3.432 | +0.347 (+0.278 to +0.416) | 2.972 |
| neighbours, all before a birth | 3.067 | −0.007 (−0.065 to +0.026) | 3.109 | 3.196 | +0.124 (+0.065 to +0.212) | 3.903 | 3.277 | +0.192 (+0.126 to +0.273) | 5.750 |
| scored neighbours, all before a birth | 3.062 | −0.013 (−0.041 to +0.005) | 2.964 | 3.183 | +0.111 (+0.055 to +0.190) | 3.691 | 3.267 | +0.182 (+0.150 to +0.229) | 5.600 |
| neighbours, 2 hops, all before a birth | 3.072 | −0.002 (−0.024 to +0.012) | 5.541 | 3.123 | +0.051 (+0.002 to +0.104) | 7.512 | 3.195 | +0.110 (+0.081 to +0.132) | 9.834 |
| scored neighbours, 2 hops, all before a birth | 3.076 | +0.002 (−0.010 to +0.016) | 5.085 | 3.122 | +0.050 (+0.026 to +0.075) | 6.496 | 3.177 | +0.092 (+0.064 to +0.111) | 10.562 |
| drawn neighbours, 2 hops, all before a birth | 3.094 | +0.020 (−0.042 to +0.067) | 6.566 | 3.134 | +0.062 (+0.008 to +0.125) | 11.815 | 3.184 | +0.100 (+0.086 to +0.111) | 16.915 |
| told | 2.799 | −0.275 (−0.297 to −0.246) |  | 2.801 | −0.271 (−0.305 to −0.245) |  | 2.807 | −0.278 (−0.308 to −0.246) |  |

**Comparisons that changed nothing**, share summed over the 6 seeds (scored half), and neighbours replaced on the scored half, summed over the 6 seeds:

| Peers ask | 8 random | 8 habits | 16 random | 16 habits | 32 random | 32 habits |
|---|---|---|---|---|---|---|
| all | 0.719 | 0.752 | 0.669 | 0.691 | 0.664 | 0.695 |
| neighbours | 0.810 | 0.816 | 0.843 | 0.872 | 0.887 | 0.896 |
| scored neighbours | 0.792 (27 replaced) | 0.866 (10 replaced) | 0.845 (85 replaced) | 0.887 (62 replaced) | 0.894 (117 replaced) | 0.917 (98 replaced) |
| neighbours, all before a birth | 0.798 | 0.838 | 0.754 | 0.804 | 0.763 | 0.798 |
| scored neighbours, all before a birth | 0.803 (22 replaced) | 0.865 (6 replaced) | 0.769 (80 replaced) | 0.794 (145 replaced) | 0.758 (341 replaced) | 0.787 (277 replaced) |
| neighbours, 2 hops, all before a birth | 0.744 | 0.781 | 0.683 | 0.739 | 0.716 | 0.725 |
| scored neighbours, 2 hops, all before a birth | 0.737 (28 replaced) | 0.766 (37 replaced) | 0.705 (102 replaced) | 0.739 (98 replaced) | 0.718 (222 replaced) | 0.733 (252 replaced) |
| drawn neighbours, 2 hops, all before a birth | 0.736 | 0.737 | 0.668 | 0.715 | 0.686 | 0.719 |

The told row makes no comparisons; the program still prints a line of zeros under it.

**Predictions: all 5 held.** For predictions 1 and 2, each cell gives all before a birth first, then 2 hops and all before a birth.

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Scores save no asking: 0.8 to 1.2 times as many peers asked, scored against not | 16 kinds: 0.863 and 0.950 at random, 0.946 and 0.865 with habits; 32 kinds: 0.985 and 0.950 at random, 0.974 and 1.074 with habits | yes |
| 2 | Scores change reading little: within 0.04 bit | 16 kinds: +0.027 and +0.022 at random, −0.013 and −0.001 with habits; 32 kinds: −0.009 and +0.011 at random, −0.010 and −0.018 with habits | yes |
| 3 | At least 0.6 of comparisons change nothing, 16 and 32 kinds, every row but told | lowest 0.664 (asking all, 32 kinds at random) | yes |
| 4 | Scored and drawn neighbours within 0.05 bit; scored ask at most 0.85 times as many | 16 kinds: 0.005 and 0.587 at random, 0.012 and 0.550 with habits; 32 kinds: 0.011 and 0.659 at random, 0.007 and 0.624 with habits | yes |
| 5 | Every row with all before a birth at least 0.05 bit worse than asking all, 32 kinds | lowest +0.092 (scored neighbours, 2 hops, with habits) | yes |

The closest calls were prediction 1 at 16 kinds at random with all before a birth (0.863, against a bound of 0.8) and prediction 3 (0.664, against 0.6). For prediction 2 it was +0.027, against 0.04.

**Messages and peers made**, at 32 kinds: messages per letter, mean over the 6 seeds; then peers made, seeds 1 to 6.

| Peers ask | At random: messages | peers made | With habits: messages | peers made |
|---|---|---|---|---|
| all | 14.86 | 46, 43, 57, 54, 47, 51 | 13.95 | 47, 46, 42, 52, 46, 46 |
| neighbours, all before a birth | 3.19 | 44, 39, 43, 42, 39, 37 | 2.42 | 37, 40, 36, 37, 44, 39 |
| scored neighbours, all before a birth | 3.23 | 41, 37, 41, 39, 43, 39 | 2.24 | 35, 36, 36, 38, 38, 37 |
| neighbours, 2 hops, all before a birth | 5.82 | 46, 44, 54, 46, 56, 51 | 3.82 | 37, 36, 35, 43, 42, 36 |
| scored neighbours, 2 hops, all before a birth | 5.37 | 48, 40, 49, 45, 46, 44 | 4.13 | 39, 37, 35, 44, 48, 45 |
| drawn neighbours, 2 hops, all before a birth | 8.33 | 48, 40, 46, 49, 48, 47 | 7.15 | 40, 39, 37, 44, 41, 46 |

**What it shows:**
- **Scores did not let peers ask clearly fewer.** In the rows predicted, scored neighbours asked 0.863 to 1.074 times as many peers per comparison as without scores: fewer in 7 of the 8 cases, more in 1 (1.074, at 32 kinds with habits, with 2 hops). In all, over the scored half, they asked 0.870 to 1.082 times as many peers, as they sometimes compared more often. At 16 kinds at random with all before a birth, the case with the fewest per comparison (0.863), they made 1.195 times as many comparisons and asked 1.038 times as many peers in all.
- **Nor did they make peers read clearly better or worse.** On the means, scored neighbours read within 0.027 bit per letter of the same rows without scores: better in 5 of the 8 cases, worse in 3. Seed by seed (the courses are the same with and without scores), the differences went both ways in 7 of the 8 cases. The exception: at 16 kinds at random with 2 hops, scores read worse in all 6 seeds (+0.010 to +0.043). At 32 kinds with habits with 2 hops, they read better in 5 of 6.
- **Most comparisons change nothing.** At 16 and 32 kinds, 0.664 to 0.695 of them changed nothing even when asking all, and up to 0.917 with neighbours alone. This count holds false alarms, and can also hold hand-overs missed because the peer that would do better was not asked.
- **Where the asking went.** In the rows with all before a birth and no hops, a comparison that changes nothing asks only neighbours, 3 at most: every peer is asked only when a peer would be born, and such a comparison then ends in a hand-over or a birth. So, summed over the seeds, comparisons that changed nothing took at most 0.349 to 0.422 of the peers asked at 32 kinds, and asking every peer before a birth at least 0.463 to 0.542 (counting at most 3 neighbours asked in every comparison). At 16 kinds the bounds are at most 0.544 to 0.646, and at least 0.171 to 0.279. Scores can save asking only in comparisons that the best neighbour wins alone; in all the others they ask as many, for the same neighbours. How often it won alone was not measured on the official books (13 to 55 comparisons a row in the review's count on practice).
- **The fewer peers asked, broadly, the more comparisons change nothing.** At 32 kinds, the share went from 0.664 to 0.695 when asking all, to 0.887 to 0.917 with neighbours alone, though not in every pair of rows (at 32 kinds with habits, with 2 hops, scored neighbours asked more and changed nothing more often). A likely cause, not measured here: with fewer peers asked, the one that would do better is more often missed, as in experiment 39.
- **Scored neighbours compare with drawn ones as learned ones did in experiment 39.** At 16 and 32 kinds they read within 0.012 bit of drawn ones and asked 0.55 to 0.66 times as many peers. This repeats experiment 39: it is not a gain from scores.
- **Neighbours alone, not predicted, mostly read worse with scores.** Worse in 4 of the 6 cases (+0.013 to +0.038), the same in 1 (+0.001, 32 kinds with habits), better in 1 (−0.025, 8 kinds at random). The setting was kept on practice for this row, where it read best: that advantage did not carry over to the official books.
- **The answer to the question, here: no.** Remembering which neighbour helped, and asking it alone first, did not make peers ask clearly fewer. Scores can only save asking in comparisons the best neighbour wins alone, while at 32 kinds without hops about half of the peers asked or more went to asking every peer before a birth, and many comparisons changed nothing. Leads, not tested: a cheaper search before a birth; a peer that learns when its surprise is a false alarm, so that it compares less often; and a peer that learns from the neighbour it asks (experiment 41).

### What this does not show

- **Not that scores cannot help.** Only one rule and one setting were tried (fading by 0.8, replacing below 0.3), with 3 neighbours. On practice, the three settings tried read the same on average in the rows predicted, but with 2 hops no replacement read best (3.158 against 3.177).
- **Not small effects.** These predictions said there would be no effect, and noise makes such predictions easy to hold. Seed by seed, the differences between scored and unscored rows spread with a standard deviation of 0.014 to 0.095 bit per letter, depending on the case: an effect of a few hundredths of a bit is not ruled out.
- **Not why.** That most comparisons change nothing is measured, not how many of them are false alarms and how many missed hand-overs. Where the asking went is bounded, not counted, and how often the best neighbour won alone was not measured on the official books.
- **Not many machines, nor thousands of peers.** At most 64 peers in one program, with no delay.
- **Not many languages.** As in experiment 39, the kinds are ciphers of 8 books.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
SEEDS=1,2,3,4,5,6 cargo run --release --example neighbours -- target/texts official 40   # about 26 minutes
SEEDS=1,2,3,4,5,6 cargo run --release --example neighbours -- target/texts practice 40   # the 8 practice books
FADES=1 ONLY=scored cargo run --release --example neighbours -- target/texts practice 40   # a setting tried: no fading (asking all is always run)
```

`WEAK=0` was the other setting tried: no neighbour is replaced. `KINDS=8,16` and `SEEDS=1` shorten the run. At 32 kinds, the peers of the 8 rows (the told row not counted) held 20.2 to 24.7 GB at once.

## 41. Do peers read better when they learn from the neighbour they asked?

*Predictions written on 31 December 2026, before the official books were read for this experiment. They were revised the same day after a review, still before: the first text is in commit 94d2e3d.* The review found no error in the code, but:
- **At a share of 0.25, taught is mostly rehearsal**: three quarters of what it aims at is the letter itself. So prediction 3, that taught and rehearsed read alike, was nearly sure to hold. The telling contrast was on practice at a share of 1, where the neighbour took most of the gain away, and no official row tested it.
- **The step was not matched**: aiming at 0.75 of the letter, taught moves less towards the letter than rehearsed.
- **The bound of 53 of 96 seed pairs** in predictions 1 and 2 would hold by chance about once in six times, with no effect at all.
- **Which seed pairs count as better** was ambiguous: the program counts differences below 0 before rounding.
- **Asking all better by 0.10 bit at 32 kinds** (prediction 6) could hardly fail: rows without learning again were known from experiment 40 to be 0.19 to 0.35 bit worse.

What changed, before any official book was read with these rows: two rows, **taught fully** (a share of 1) and **rehearsed softly** (rehearsed with taught's steps), with all before a birth; predictions 1 and 2 at 58 of 96; two predictions on the new rows; the old prediction 6 moved to the checks; the printed "lower in" counts decide; and the caveats below on the measures and on the power of the seeds.

### Question

Until now, asking changed no one. A peer asked tasted the letters without learning and answered one number, how surprised it was. The person behind the project asked whether a peer that asks its neighbour could learn from it, as people learn from those they ask, so as not to have to ask again.

In experiments 39 and 40 there was a moment for it. Sometimes a peer asked did better than the reading peer on the letters compared, but not by enough to be given the text, so the reading peer read on. Counted on practice before anything was built (seeds 7 to 9, 16 and 32 kinds, the half scored, in the rows all, neighbours, and neighbours with all before a birth), these **near misses** were 0.08 to 0.19 of the comparisons, and the peer asked did better by 0.21 to 0.42 bit per letter on average. Can the reading peer learn from that peer then, and read better? And should it learn everything, or choose?

### Setup

Everything is as in experiments 39 and 40 (`examples/neighbours`, run with `41` as third argument): the same 8 practice and 8 official books in ciphers, the same courses, the same settings of births and comparisons, 3 neighbours, up to twice as many peers as kinds, no delay. **Seeds 7 to 12 are new**: no row had read them before this experiment.

**Learning again** (`teaches`, `mixes`, `rehearses`, `chooses`, `shared` and `softly` in `Asking`). At a near miss, if no peer is born, the reading peer may learn the 500 letters compared again:
- **taught**: the reading peer and the peer asked that did best both go back to where the 500 letters begin and read them again. They keep all they learned, only the letters before are forgotten. At each letter, the peer asked tells what it expects (43 numbers), learning nothing. The reading peer learns the letter, aiming at 0.25 × what the peer asked expected + 0.75 × the letter itself, instead of the letter alone. At the end both are where they were, as where a body is depends only on its last letters (a test checks it);
- **rehearsed**, the control: at the same moments, the reading peer learns the 500 letters again from the letters alone. Without it, learning from the neighbour and learning the same letters twice would be confused;
- **rehearsed softly**, a control with taught's steps: as rehearsed, but aiming at 0.25 × what the reading peer expected itself + 0.75 × the letter. That is about rehearsed with steps 0.75 as large (not exactly when a memory is made), as taught moves 0.75 of the way towards the letter. Only the 0.25 differs from taught: its own expectation, not the neighbour's;
- **taught fully**: as taught, with a share of 1: the reading peer aims at what the peer asked expected alone;
- **taught in its field**: as taught, but the reading peer takes the lesson only while it is young (its first 2,000 letters), or if it was at most 0.5 bit per letter (`worse`) above its usual surprise on the letters compared. A text far from what it knows is left to others;
- **taught what others know**: as taught, but only if at least two of the peers asked did better than the reading peer on the letters compared. What only one peer knows is left to that one.

The last two rules come from the person behind the project, during this experiment: a peer should choose whether to learn according to what it is good at, and tell a skill everyone needs (everyone walks and adds) from a speciality (not everyone becomes a mathematician). In these texts, spaces and signs are the same in every cipher; letters are not.

**Cost.** The work of both peers is counted in the code, but not printed here. Each lesson from a peer sends 500 answers of 43 numbers (21,500 numbers), counted apart; messages count one answer per letter.

**Going back.** After going back, the reading peer learns the first 3 or 4 letters in a made-up context, as if a text began there. In the review's count on one trained body, that made 2 more memories in 93 lessons, the same for taught and rehearsed. Both peers end exactly where they were because what a body remembers of the letters before fades by half at each letter, to nothing after about 150 letters.

**Rows**, each scored seed by seed against the same row without learning again:
- all (as in experiments 39 and 40);
- neighbours; taught; taught in its field; taught what others know; rehearsed;
- neighbours with all before a birth; and the same four; taught fully; rehearsed softly;
- told (as in experiments 39 and 40).

**Measures**, on the half scored:
- bits per letter, and the same seed by seed against the row without learning again;
- **after the lessons**: bits per letter on the 2,000 letters after each lesson (lessons at least 2,000 letters apart), against the row without learning again on the same letters. Every row reads the same letters in the same order. Seeds with no lesson are left out. This measure is biased: the letters are chosen at the learning row's own near misses, when its reader had just done worse than a peer asked, while the row it is set against was not in trouble there. Doing worse after the lessons is expected from that alone. Only taught set against rehearsed, both chosen the same way, can be compared on it;
- **start of visits**: bits per letter on the first 2,000 letters of each visit, where a peer that lost its own kind would show it, against the row without learning again;
- lessons and near misses, numbers sent, messages per letter, peers.

| Given | Learned |
|---|---|
| When a peer learns again (a near miss), from whom (the peer asked that did best), how much of what that peer expected it aims at (0.25, or 1), and the two rules that let it refuse | What each peer expects and learns, as before |

**Where the numbers come from:**
- **The share, chosen on practice**, seeds 7 to 9, among 0.25, 0.5 and 1 (`MIXES`). The **8 cases** are 16 and 32 kinds, at random and with habits, in the rows with neighbours and with neighbours and all before a birth. Against the same row without learning again, the means of the 8 cases were −0.032 (0.25), −0.021 (0.5) and −0.007 (1) bit per letter; rehearsed, −0.038. The less the reading peer aimed at what the peer asked expected, the better it read; at 0 it would be the same as rehearsed. 0.25 was kept, as the best of the three. The two rules were added while that run went on, and were run only with 1 on those seeds (−0.004 in its field, −0.011 what others know, −0.007 taught). They have no setting of their own: they use `worse` (0.5) and 2 peers. Taught fully and rehearsed softly have none either.
- **Predictions**, written from practice on seeds 10 to 12, never read before, with 0.25 (`SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 41`, 955 s on 18 cores with the 14 rows).
- **Official books**: the 8 official books of experiments 39 and 40, **12 seeds, 1 to 12**. Rows without learning again were read on seeds 1 to 6 in experiment 40, with these same courses; on seeds 7 to 12 no row has read them. No row that learns again has read any official book. Before the predictions, only their lengths were used, to check that no letter is read twice with seeds 1 to 12.
- **Why 12 seeds.** On practice, seeds 10 to 12, at 16 and 32 kinds, the difference to the row without learning again spread between seeds with a standard deviation of 0.009 to 0.18 bit per letter, depending on the case. With 12 seeds, a mean over the 8 cases moves by about 0.01 by chance. The contrast of taught against rehearsed spreads less, 0.04 to 0.05 per seed pair (0.037 to 0.058 for the contrasts with the two new rows), about 0.005 over 96 seed pairs and 0.007 over 48.

**Lessons taken**, on practice, seeds 10 to 12, summed over the seeds (printed under each row): taught, rehearsed and the two new rows learned again at every near miss; in its field took 0.48 to 0.79 of its near misses, depending on the case; what others know took 0.05 to 0.27.

**On practice:**

**At random.** Bits per letter, mean over seeds 10 to 12; against the same row without learning again: mean, then lowest and highest of the 3 seeds.

| Peers ask | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.070 |  | 3.192 |  | 3.161 |  |
| neighbours | 3.065 |  | 3.379 |  | 3.448 |  |
| neighbours, taught | 3.060 | −0.005 (−0.024 to +0.017) | 3.355 | −0.023 (−0.067 to +0.013) | 3.406 | −0.041 (−0.109 to −0.001) |
| neighbours, taught in its field | 3.085 | +0.020 (−0.007 to +0.049) | 3.390 | +0.012 (−0.064 to +0.099) | 3.434 | −0.014 (−0.067 to +0.019) |
| neighbours, taught what others know | 3.072 | +0.007 (−0.002 to +0.024) | 3.394 | +0.015 (−0.014 to +0.035) | 3.441 | −0.007 (−0.018 to −0.001) |
| neighbours, rehearsed | 3.059 | −0.005 (−0.024 to +0.017) | 3.368 | −0.010 (−0.072 to +0.073) | 3.422 | −0.026 (−0.087 to +0.012) |
| neighbours, all before a birth | 3.065 |  | 3.315 |  | 3.358 |  |
| neighbours, all before a birth, taught | 3.054 | −0.011 (−0.024 to −0.000) | 3.271 | −0.044 (−0.078 to −0.018) | 3.347 | −0.011 (−0.057 to +0.028) |
| neighbours, all before a birth, taught in its field | 3.085 | +0.020 (−0.007 to +0.049) | 3.264 | −0.051 (−0.073 to −0.019) | 3.360 | +0.002 (−0.045 to +0.046) |
| neighbours, all before a birth, taught what others know | 3.072 | +0.007 (−0.002 to +0.024) | 3.292 | −0.023 (−0.066 to +0.004) | 3.356 | −0.002 (−0.017 to +0.013) |
| neighbours, all before a birth, rehearsed | 3.054 | −0.011 (−0.024 to +0.001) | 3.310 | −0.004 (−0.015 to +0.017) | 3.372 | +0.014 (−0.019 to +0.037) |
| neighbours, all before a birth, taught fully | 3.072 | +0.007 (−0.002 to +0.014) | 3.349 | +0.034 (−0.008 to +0.063) | 3.408 | +0.050 (+0.020 to +0.088) |
| neighbours, all before a birth, rehearsed softly | 3.074 | +0.009 (−0.004 to +0.030) | 3.289 | −0.025 (−0.077 to +0.016) | 3.345 | −0.013 (−0.037 to +0.022) |
| told | 2.795 |  | 2.871 |  | 2.840 |  |

**With habits.** Bits per letter, mean over seeds 10 to 12; against the same row without learning again: mean, then lowest and highest of the 3 seeds.

| Peers ask | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.029 |  | 3.045 |  | 3.087 |  |
| neighbours | 3.146 |  | 3.195 |  | 3.431 |  |
| neighbours, taught | 3.027 | −0.119 (−0.247 to −0.007) | 3.242 | +0.047 (−0.146 to +0.215) | 3.411 | −0.020 (−0.089 to +0.073) |
| neighbours, taught in its field | 3.188 | +0.041 (−0.101 to +0.233) | 3.240 | +0.046 (−0.146 to +0.216) | 3.399 | −0.032 (−0.070 to +0.027) |
| neighbours, taught what others know | 3.142 | −0.004 (−0.007 to −0.001) | 3.123 | −0.072 (−0.207 to −0.003) | 3.417 | −0.014 (−0.038 to −0.000) |
| neighbours, rehearsed | 3.079 | −0.068 (−0.249 to +0.051) | 3.202 | +0.007 (−0.148 to +0.136) | 3.386 | −0.045 (−0.093 to −0.018) |
| neighbours, all before a birth | 3.070 |  | 3.123 |  | 3.274 |  |
| neighbours, all before a birth, taught | 3.026 | −0.045 (−0.088 to −0.009) | 3.083 | −0.040 (−0.056 to −0.027) | 3.270 | −0.005 (−0.075 to +0.076) |
| neighbours, all before a birth, taught in its field | 3.050 | −0.020 (−0.037 to −0.007) | 3.146 | +0.023 (−0.040 to +0.062) | 3.242 | −0.032 (−0.143 to +0.113) |
| neighbours, all before a birth, taught what others know | 3.069 | −0.002 (−0.003 to +0.000) | 3.143 | +0.020 (−0.003 to +0.050) | 3.267 | −0.008 (−0.064 to +0.044) |
| neighbours, all before a birth, rehearsed | 3.041 | −0.029 (−0.089 to +0.011) | 3.131 | +0.008 (−0.058 to +0.089) | 3.278 | +0.004 (−0.043 to +0.097) |
| neighbours, all before a birth, taught fully | 3.053 | −0.017 (−0.042 to +0.002) | 3.128 | +0.005 (−0.008 to +0.014) | 3.288 | +0.013 (−0.013 to +0.055) |
| neighbours, all before a birth, rehearsed softly | 3.043 | −0.027 (−0.088 to +0.014) | 3.064 | −0.059 (−0.100 to −0.022) | 3.244 | −0.030 (−0.170 to +0.076) |
| told | 2.779 |  | 2.765 |  | 2.794 |  |

Over the 8 cases at 16 and 32 kinds (the mean of the 8 means; seed pairs where the row read better, of 24, as printed), on seeds 10 to 12: taught −0.017 (18 of 24), in its field −0.006 (12), what others know −0.011 (17), rehearsed −0.006 (15). On seeds 7 to 9, those the share was chosen on: taught −0.032 (16), rehearsed −0.038 (18). Learning again, either way, read a little better on average, with large swings between seeds; taught and rehearsed changed places between the two sets of seeds.

Over the 4 cases with all before a birth, seeds 10 to 12: taught fully +0.026 against the row without learning again (4 of 12 seed pairs better) and +0.020 against rehearsed; on seeds 7 to 9, with a share of 1, taught was +0.029 against rehearsed. Rehearsed softly −0.032 (8 of 12); taught +0.007 against it. Aiming at what the neighbour expected alone took the gain of learning again away; at 0.25 it read as learning again with the same steps.

After the lessons and at the start of visits, the differences swung even more (standard deviations up to 0.38 and 0.19 bit), and are not predicted.

Rows without learning again read exactly as in experiment 40 on practice: seed 1 at 8 kinds, and in the review, seed 7 at 8 and 16 kinds.

### Predictions

**Checks, not predictions:**
- Rows without learning again, on seeds 1 to 6, read exactly as in experiment 40 on the official books: the same peers, bits, messages, peers kept and found, peers asked, comparisons and GB, in every line.
- No letter is read twice (counted). No peer is asked twice, and with all before a birth no peer is born before every peer was asked (asserts in the code).
- Taught, rehearsed, taught fully and rehearsed softly learn again at every near miss, the two rules at most as often (printed sums). Each lesson from a peer sends 21,500 numbers.
- Asking all still reads best: at 32 kinds, every row with neighbours reads at least 0.10 bit per letter worse than asking all (means over the 12 seeds). Rows without learning again were known from experiment 40 to be 0.19 to 0.35 bit worse there, and learning again moved bits by a few hundredths on practice.

**Predictions**, on the 8 official books, 12 seeds. For each row that learns again, a case's difference is the mean over the 12 seeds of the bits of the row minus those of the same row without learning again, as printed ("bits against"); **over the cases** means the mean of these printed differences. Seed pairs are those printed as "lower in", counted over the cases: 96 over the 8 cases, 48 over the 4 cases with all before a birth. A contrast between two rows that learn again is the difference of their means over the cases. A bound counts as within it; a printed mean of 0.000 does not count as below 0.
1. **Learning the same letters again helps a little.** Rehearsed: over the 8 cases, below 0, and better in at least 58 of the 96 seed pairs. With no effect at all, at least 58 of 96 would come about 3 times in 100 if the pairs were independent; they are not quite, as rows of one seed share a course.
2. **Learning from the neighbour asked helps a little too.** Taught: over the 8 cases, below 0, and better in at least 58 of the 96 seed pairs.
3. **At a share of 0.25, the neighbour adds nothing beyond learning again.** Taught is within 0.02 bit per letter of rehearsed over the 8 cases, and of rehearsed softly over the 4 cases with all before a birth. An effect of 0.02 would stand about three to four times above the chance shifts of these contrasts; a smaller one is not ruled out.
4. **What the neighbour expected, alone, reads worse than learning again.** Over the 4 cases with all before a birth, taught fully reads at least 0.01 bit per letter worse than rehearsed.
5. **Choosing changes little.** Over the 8 cases, in its field and what others know are each within 0.02 bit per letter of taught. As they take only part of the lessons, they should fall between taught and the row without learning again; this holding would not show that choosing is neutral, only that it changes too little to see here.
6. **The rules refuse lessons.** Summed over the 12 seeds, in each of the 8 cases: in its field takes 0.4 to 0.9 of its near misses; what others know takes at most 0.35.

Not predicted, but reported: 8 kinds; each case alone (on practice, the 3 seeds of a case spread over 0.05 bit per letter or more in 26 of the 32 cases at 16 and 32 kinds); bits after the lessons and at the start of visits; messages and peers.

### Results

**The run.** The 8 official books, 12 seeds, 14 rows each for 8, 16 and 32 kinds, read in 3,693 s on 18 cores (`target/neighbours-41.html`). The first line printed was "what the peer asked expected weighs 0.25". No assert fired; that no letter is read twice was counted before the predictions, from the lengths of the books, in all 72 courses.

**The checks held:**
- On seeds 1 to 6, all 144 lines of the rows without learning again (all, neighbours, neighbours with all before a birth, told) are the same as in experiment 40's official run: peers, bits, messages, peers kept and found, median, peers asked, comparisons, GB and peers that read again, the seconds aside. Experiment 40 also ran five rows that are not run here; they were left out of the check.
- Taught, rehearsed, taught fully and rehearsed softly learned again at every near miss, summed over the seeds; the two rules less often (below). In all 936 lines of the rows that ask, the numbers sent were 21,500 per lesson from a peer, and none for the others.
- At 32 kinds, every row with neighbours read at least 0.159 bit per letter worse than asking all (the closest: with habits, all before a birth, rehearsed).

**At random.** Bits per letter, mean over 12 seeds; against the same row without learning again: mean, then lowest and highest of the 12 seeds.

| Peers ask | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.108 |  | 3.170 |  | 3.171 |  |
| neighbours | 3.153 |  | 3.404 |  | 3.516 |  |
| neighbours, taught | 3.135 | −0.018 (−0.106 to +0.050) | 3.354 | −0.050 (−0.187 to +0.063) | 3.517 | +0.001 (−0.084 to +0.071) |
| neighbours, taught in its field | 3.148 | −0.005 (−0.047 to +0.082) | 3.347 | −0.057 (−0.176 to +0.060) | 3.512 | −0.004 (−0.106 to +0.068) |
| neighbours, taught what others know | 3.146 | −0.007 (−0.061 to +0.014) | 3.402 | −0.002 (−0.085 to +0.103) | 3.519 | +0.003 (−0.075 to +0.096) |
| neighbours, rehearsed | 3.128 | −0.025 (−0.136 to +0.048) | 3.350 | −0.054 (−0.237 to +0.073) | 3.504 | −0.012 (−0.081 to +0.046) |
| neighbours, all before a birth | 3.148 |  | 3.296 |  | 3.409 |  |
| neighbours, all before a birth, taught | 3.118 | −0.030 (−0.134 to +0.012) | 3.276 | −0.020 (−0.085 to +0.046) | 3.394 | −0.015 (−0.074 to +0.029) |
| neighbours, all before a birth, taught in its field | 3.125 | −0.023 (−0.102 to +0.005) | 3.283 | −0.012 (−0.104 to +0.078) | 3.426 | +0.017 (−0.041 to +0.109) |
| neighbours, all before a birth, taught what others know | 3.141 | −0.006 (−0.061 to +0.014) | 3.293 | −0.003 (−0.096 to +0.114) | 3.438 | +0.029 (−0.029 to +0.160) |
| neighbours, all before a birth, rehearsed | 3.116 | −0.032 (−0.136 to +0.013) | 3.277 | −0.019 (−0.073 to +0.037) | 3.403 | −0.006 (−0.109 to +0.062) |
| neighbours, all before a birth, taught fully | 3.154 | +0.006 (−0.061 to +0.114) | 3.311 | +0.015 (−0.092 to +0.076) | 3.414 | +0.006 (−0.058 to +0.096) |
| neighbours, all before a birth, rehearsed softly | 3.118 | −0.029 (−0.134 to +0.020) | 3.276 | −0.020 (−0.085 to +0.047) | 3.407 | −0.002 (−0.059 to +0.102) |
| told | 2.826 |  | 2.863 |  | 2.870 |  |

**With habits.** Bits per letter, mean over 12 seeds; against the same row without learning again: mean, then lowest and highest of the 12 seeds.

| Peers ask | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.065 |  | 3.060 |  | 3.103 |  |
| neighbours | 3.076 |  | 3.223 |  | 3.430 |  |
| neighbours, taught | 3.049 | −0.026 (−0.198 to +0.046) | 3.216 | −0.006 (−0.118 to +0.107) | 3.433 | +0.003 (−0.079 to +0.085) |
| neighbours, taught in its field | 3.053 | −0.023 (−0.195 to +0.094) | 3.217 | −0.006 (−0.194 to +0.098) | 3.430 | −0.001 (−0.101 to +0.101) |
| neighbours, taught what others know | 3.067 | −0.009 (−0.101 to +0.015) | 3.241 | +0.018 (−0.008 to +0.136) | 3.451 | +0.020 (−0.049 to +0.107) |
| neighbours, rehearsed | 3.058 | −0.018 (−0.199 to +0.112) | 3.194 | −0.029 (−0.126 to +0.098) | 3.421 | −0.009 (−0.111 to +0.085) |
| neighbours, all before a birth | 3.053 |  | 3.162 |  | 3.280 |  |
| neighbours, all before a birth, taught | 3.050 | −0.003 (−0.044 to +0.049) | 3.148 | −0.014 (−0.143 to +0.065) | 3.281 | +0.001 (−0.110 to +0.069) |
| neighbours, all before a birth, taught in its field | 3.051 | −0.002 (−0.042 to +0.080) | 3.159 | −0.003 (−0.103 to +0.118) | 3.267 | −0.013 (−0.104 to +0.049) |
| neighbours, all before a birth, taught what others know | 3.057 | +0.004 (−0.011 to +0.059) | 3.161 | −0.001 (−0.054 to +0.057) | 3.283 | +0.003 (−0.091 to +0.085) |
| neighbours, all before a birth, rehearsed | 3.049 | −0.004 (−0.025 to +0.043) | 3.146 | −0.017 (−0.123 to +0.067) | 3.262 | −0.017 (−0.132 to +0.070) |
| neighbours, all before a birth, taught fully | 3.068 | +0.015 (−0.001 to +0.061) | 3.160 | −0.003 (−0.054 to +0.041) | 3.304 | +0.024 (−0.080 to +0.149) |
| neighbours, all before a birth, rehearsed softly | 3.050 | −0.003 (−0.044 to +0.038) | 3.161 | −0.002 (−0.101 to +0.112) | 3.285 | +0.006 (−0.104 to +0.175) |
| told | 2.793 |  | 2.789 |  | 2.816 |  |

**Lessons the two rules took**, of their near misses, summed over the 12 seeds:

| Case | In its field | What others know |
|---|---|---|
| 16 kinds at random, neighbours | 231 of 368 (0.628) | 76 of 333 (0.228) |
| 16 kinds at random, all before a birth | 91 of 200 (0.455) | 19 of 182 (0.104) |
| 16 kinds with habits, neighbours | 212 of 311 (0.682) | 69 of 324 (0.213) |
| 16 kinds with habits, all before a birth | 118 of 209 (0.565) | 41 of 210 (0.195) |
| 32 kinds at random, neighbours | 450 of 699 (0.644) | 98 of 644 (0.152) |
| 32 kinds at random, all before a birth | 233 of 425 (0.548) | 67 of 419 (0.160) |
| 32 kinds with habits, neighbours | 442 of 646 (0.684) | 75 of 658 (0.114) |
| 32 kinds with habits, all before a birth | 208 of 331 (0.628) | 50 of 356 (0.140) |

**Predictions: 5 of 6 held.** Means over the cases are means of the printed differences.

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Rehearsed: over the 8 cases below 0, better in at least 58 of 96 seed pairs | −0.0204, better in 62 of 96 | yes |
| 2 | Taught: the same | −0.0125, better in 58 of 96 | yes, at the bound |
| 3 | Taught within 0.02 bit of rehearsed (8 cases), and of rehearsed softly (4 cases) | +0.0079 and −0.0075 | yes |
| 4 | Taught fully at least 0.01 bit worse than rehearsed (4 cases) | +0.0253 | yes |
| 5 | In its field and what others know each within 0.02 bit of taught (8 cases) | +0.0026 and +0.0209 | no: what others know, by 0.0009 |
| 6 | In its field takes 0.4 to 0.9 of its near misses, what others know at most 0.35, in each of the 8 cases | 0.455 to 0.684, and 0.104 to 0.228 | yes |

The closest calls were prediction 2 (58 seed pairs, the bound itself), prediction 5, which failed by 0.0009 bit, and the lowest share in prediction 6 (0.455, against 0.4).

**How much chance moves these numbers**, from the spread printed seed by seed on the official books, as if seeds were independent: a mean over the 8 cases against the row without learning again, by about 0.005 to 0.006 bit per letter; the contrasts, seed pair by seed pair, by 0.0045 (taught against rehearsed, 8 cases) to 0.0072 (the contrasts over the 4 cases). With no effect at all, 62 of 96 seed pairs or more would come about 3 times in 1,000, and 58 or more about 3 times in 100.

**What it shows:**
- **Learning the same letters again at a near miss helped a little.** Rehearsed read 0.020 bit per letter better than the same rows without learning again, over the 8 cases, and better in 62 of 96 seed pairs. Its mean was below 0 in each of the 8 cases, and at 8 kinds too (not predicted: −0.004 to −0.032). The gain is small, under 1 % of the bits, and swings much seed by seed (−0.237 to +0.098 in the 8 cases).
- **Learning from the neighbour asked helped a little too, slightly less than learning again, within chance.** Taught read 0.0125 better than the rows without learning again (58 of 96). Against rehearsed it read 0.008 worse: rehearsed read better in 57 of the 96 seed pairs, taught in 39. Against rehearsed softly, which learns with taught's steps but aims at its own expectation, taught read 0.0075 better (better in 30 of 48 seed pairs, worse in 18). Rehearsed softly read 0.010 worse than rehearsed. None of these three differences stands clearly above chance (under 2 of the shifts above). They fit a simple reading, not measured as such: at a share of 0.25, taught is mostly learning again with smaller steps, and what the neighbour expected added nothing that could be seen here.
- **Aiming at what the neighbour expected alone read worse.** Taught fully read 0.025 worse than rehearsed over the 4 cases (worse in 36 of 48 seed pairs, better in 12), about 3.5 times the chance shift of that contrast. Against not learning again at all it read 0.0105 worse (better in 21 of 48), under twice the chance shift of such a mean. A possible cause, not measured: peers here read at 3.0 to 3.5 bits per letter on average, so even a neighbour that did better expects each letter with much doubt, and a peer aiming at those doubts, not at the letter, learns them too.
- **Choosing by its field read about as well as taught, with fewer lessons.** In its field took 0.455 to 0.684 of its near misses and read within 0.003 bit of taught, well within chance (about 0.0055): a cost of about 0.01 is not ruled out. Against the rows without learning again it read 0.0099 better (55 of 96), under twice the chance shift of such a mean (0.006). Its lessons sent 0.60 to 0.68 times the numbers taught sent (31.2 against 46.1 million with neighbours, 15.6 against 26.0 million with all before a birth, all seeds and kinds). Taught gave little to keep: this shows no cost of choosing by field that could be seen here, not that it helps.
- **Choosing by what others know read worse.** It took 0.104 to 0.228 of its near misses, read 0.021 worse than taught (worse in 60 of 96 seed pairs, better in 36), and 0.008 worse than not learning again (better in 53 of 96), though it learned again at only 1 in 4 to 1 in 10 of its near misses. The 0.008 is under twice the chance shift of this row's mean (0.005), so it may be chance. Why it read worse than taught is not known: when two peers asked do better, the text may more often be of a kind far from the reading peer's, but that was not measured.
- **At the start of visits, no sign that a peer lost its own kind.** There, the differences followed the bits: rehearsed −0.023 (better in 64 of 96), taught −0.015 (62 of 96), in its field −0.013, what others know +0.009, and taught fully +0.0105 over its 4 cases (21 of 48).
- **After the lessons, on the means over the cases, every row read worse than the row without learning again on the same letters**, as the bias of this measure makes expected (+0.032 to +0.115 bit per letter); 12 of the 40 means of a case at 16 and 32 kinds were at or below 0. Taught and rehearsed, chosen the same way, can be compared: +0.041 against +0.032 over the 8 cases. Over the 4 cases with all before a birth: taught +0.073, rehearsed +0.065, rehearsed softly +0.088, taught fully +0.115, ranked as the bits were: rehearsed best, then taught, rehearsed softly, taught fully.
- **Cost.** Each lesson from a peer sent 21,500 numbers. Messages per letter rose a little with learning again, over the 8 cases: 1.762 without, 1.790 rehearsed, 1.824 taught (a lesson from a peer counts its 500 answers). Taught, rehearsed and in its field ended with a few more peers on average (35.2 to 35.6 against 33.3, mean of the 8 cases); why was not measured.
- **The answer to the question, here: not yet.** A peer that learns the letters again at a near miss reads a little better, but learning from the neighbour it asked did not add to that: at a share of 0.25 it read as learning again, and aiming at what the neighbour expected alone read worse. Of the two rules from the person behind the project, choosing by field read about as well as taking every lesson, sending 0.60 to 0.68 times the numbers; choosing by what others know lost it. Leads, not tested: learning from the neighbour only the letters it expected well; handing over a part of a text, not all of it; and peers that deliberate on a text before one acts (experiment 42).

### What this does not show

- **Not that a neighbour cannot teach.** Only one way was tried: aiming at a mix of what the neighbour expected and the letter, at a share of 0.25 or 1 (0.5 on practice only), with 3 neighbours, at near misses only, on the 500 letters compared.
- **Not small effects.** Means over the 8 cases move by about 0.005 to 0.006 bit by chance, and the contrasts by 0.0045 to 0.0072. Taught against rehearsed (+0.008) and against rehearsed softly (−0.0075) are under 2 of those: a neighbour adding or taking away a few thousandths of a bit is not ruled out.
- **Not why.** Why taught fully and what others know read worse, and why taught, rehearsed and in its field made a few more peers, was not measured. The work of the peers in the lessons is counted in the code, not printed.
- **Not many machines, nor thousands of peers.** At most 64 peers in one program, with no delay.
- **Not many languages.** As in experiments 39 and 40, the kinds are ciphers of 8 books.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12 cargo run --release --example neighbours -- target/texts official 41   # about 62 minutes
SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 41   # the practice the predictions come from
MIXES=1 SEEDS=7,8,9 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 41   # a share tried
```

`MIXES` must not be set for the official run: its first line reads "weighs 0.25". The summary is printed at the end only. At 32 kinds, the peers of the 14 rows held 26 to 35 GB at once on practice, seeds 10 to 12.

## 42. Do peers read better when they expect the next letters together?

*Predictions written on 31 December 2026, before the official books were read for this experiment. They were revised the same day after a review, still before: the first text is in commit d6e1e60.* The review found no error in the code; a stress test on practice books, with every variant, found the reading peer's odds and every decision as alone at every letter. But:
- **Two numbers were wrong**: deliberating read better in 48 of 48 seed pairs over seeds 7 to 12, as printed, not 47; and one drawn was within 0.0005 of deliberating, not 0.0004. Means are now given exactly, as means of the printed case means.
- **The chance shifts were given as bounds**: they are one standard error of a mean, and the seed pairs are not independent.
- **A blank barely weighs at this share of voices**: its voice soon falls to about the floor (0.001 shared by 2), so prediction 4 nearly holds by construction. It now says so, with the blank rows at other shares.
- **Widely deliberates with the same peers as always**, the reading peer's neighbours; they differ in the letters read together, and in voices starting again at each comparison. Prediction 3 now speaks of letters, and peers, read together.
- **Prediction 6 compared 8 cases to 4**, and its band is more than half the effect; it is now on the same 4 cases, with a caveat.
- **A member that was not just asked** reads along from older letters, which may handicap one drawn and always a little.

What changed, before any official book was read with these rows: the numbers above, the wording of predictions 3, 4 and 6 (not their bounds, but prediction 6 is now against deliberating with neighbours), "end" and near misses added to the checks, and in the code a share of voices above 0 and a test that checks the reading peer's odds at every letter and the messages exactly.

### Question

Until now, one peer foresaw each letter, alone. The others were asked only how surprised they were on letters already read. The person behind the project asked for peers that deliberate together before one acts. Here the act is to foresee the next letter: can peers foresee it better together than the reading peer alone, and when is it worth the messages?

### Setup

Everything is as in experiments 39 to 41 (`examples/neighbours`, run with `42` as third argument): the same 8 practice and 8 official books in ciphers, the same courses, the same settings of births and comparisons, 3 neighbours, up to twice as many peers as kinds, no delay.

**Deliberating** (`deliberates`, `voice`, `widely`, `blindly`, `always` and `blank` in `Asking`). A few peers form a council around the reading peer. For each letter, each says what it expects (43 numbers), and the odds the council gives are what each said, weighed by its **voice**. All start with the same voice. Once the letter is known, each voice is multiplied by the odds its peer gave that letter, so a peer that foresaw well is heard more. Then a share of all voices (`voice`, 0.001) is spread evenly, so that no peer is silenced for good.

Only the reading peer learns, from the letter itself. The others read along without learning, from a place they marked, and go back to it before they are asked anything else and when the council ends. So peers decide exactly as they would alone: the same peer reads every letter, the same peers are asked and born, and the reading peer learns the same. Only the odds given for the letters read together change. A test checks it, and the program prints what lets it be checked.

A member reads along from where it last read. The peer asked that did best, and every peer asked with widely, have just read the last 500 letters, but a peer drawn at random, or a neighbour with always, may start from older letters, and its first expectations then come from them. Catching it up would cost messages not counted here. This may handicap one drawn and always a little; it was not measured.

When peers deliberate, and with whom:
- **deliberating**: at a near miss (a peer asked did better on the letters compared, but not by enough to be given the text, as in experiment 41), the reading peer and the peer asked that did best, for the next 4,000 letters (`deliberates`), or until the text changes hands. A new near miss starts a new council, with equal voices;
- **with one drawn**, a control: the same, with a peer drawn at random among the others in place of the one that did best;
- **with a blank**, a control: the same, with a blank in place of a peer, which gives every letter the same odds. Mixing in other odds could help by itself, where the reading peer was too sure of a wrong letter;
- **with equal voices**, a control: voices stay equal (`voice` 1);
- **widely**: after every comparison that leaves the text where it is, with every peer asked, for the next 4,000 letters. Here the peers asked are the reading peer's neighbours, as in the row alone. Each such comparison starts a new council, with equal voices;
- **always**: the reading peer and its neighbours (up to 3, once it has some), at every letter. Voices start equal again when the neighbours change;
- **always with a blank**, a control for always: the reading peer and a blank, from the first letter.

**Cost.** Each peer other than the reading one is sent each letter and answers what it expects of the next: 2 messages per letter, the answer of 43 numbers. A blank sends nothing. The work of the peers that read along is counted in the code, not printed here.

**Rows**, each scored seed by seed against the same row alone, which makes the same decisions:
- all (as in experiments 39 to 41);
- neighbours; deliberating; with one drawn; with a blank; with equal voices; widely; always; always with a blank;
- neighbours with all before a birth; deliberating; always;
- told (as in experiments 39 to 41).

**Measures**, on the half scored:
- bits per letter, and the same seed by seed against the row alone;
- **on the letters read together**: bits per letter on the letters the council foresaw, against the row alone on the same letters. As decisions are the same, the letters are the same moments for both rows;
- **start of visits**: bits per letter on the first 2,000 letters of each visit;
- letters read together, near misses, numbers sent, messages per letter.

| Given | Learned |
|---|---|
| When peers deliberate (a near miss, every comparison that changes nothing, or always), with whom (the peer asked that did best, every peer asked, or the neighbours), for how long (4,000 letters), and the share of voices spread evenly (0.001) | What each peer expects, as before; each peer's voice in the council, from how well it foresaw |

**Where the numbers come from:**
- **A first try**, seed 7 at 8 kinds, only checked that the code ran and decided as alone.
- **First run on practice**, seeds 7 to 9, at 16 and 32 kinds, with 1,000 letters and a share of 0.01. A peer drawn at random helped about as much as the peer asked that did best (−0.002 to −0.009 bit per letter against the row alone in the 4 cases, and −0.002 to −0.010 for the best). So the blank rows were added, before any setting was chosen.
- **The share of voices spread evenly**, chosen on seeds 7 to 9 among 0.001, 0.01 and 0.1, at 1,000 letters. Means of the printed differences to the row alone in the 4 cases at 16 and 32 kinds, at random and with habits: always −0.0365, −0.03075 and +0.02875; widely −0.018, −0.01575 and +0.0085; deliberating −0.00525, −0.00525 and −0.00325; with one drawn −0.0055, −0.00575 and −0.0035; with all before a birth, always −0.05825, −0.052 and +0.019, and deliberating −0.006, −0.00625 and −0.0055. 0.001 was kept: the best for always, with and without all before a birth, and for widely; as good as 0.01 for deliberating; 0.00025 short of 0.01 for one drawn and for deliberating with all before a birth. Smaller was not tried. The blank rows depend on it: with a blank +0.000, +0.001 and +0.00525, always with a blank +0.001, +0.007 and +0.05925. At larger shares, mixing in odds that know nothing read worse.
- **How long a council lasts**, chosen on seeds 7 to 9 among 250, 1,000 and 4,000 letters, with 0.001. Deliberating −0.00325, −0.00525 and −0.00775; widely −0.01275, −0.018 and −0.02625; with one drawn −0.00275, −0.0055 and −0.01125; with all before a birth, deliberating −0.0035, −0.006 and −0.00875. 4,000 was kept, the best for each. Always does not depend on it. Longer was not tried. Per letter read together, the gain fell as councils grew longer (deliberating: −0.08325, −0.04775, −0.02475), but more letters were read together. With equal voices, longer councils read worse (−0.00175, +0.00125, +0.028).
- **Messages** were counted once per answer in these runs, and in a first run of the practice on seeds 10 to 12; then twice (the letter sent, and the answer), and that practice was run again. Bits, start of visits and letters read together were the same in all 234 lines; messages changed in the 126 lines of rows that deliberate with peers.
- **Predictions**, written from practice on seeds 10 to 12, never read before by rows that deliberate (`SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 42`, 821 s on 18 cores).
- **Official books**: the 8 official books of experiments 39 to 41, **12 seeds, 1 to 12**. The rows alone read them in experiment 41, with these same courses. No row that deliberates has read any official book. Before the predictions, only their lengths were used, to check that no letter is read twice.
- **Why 12 seeds**: as in experiment 41, so that the rows alone can be checked against it line by line. As decisions are the same, differences to the row alone spread little between seeds on practice (seeds 7 to 12, 16 and 32 kinds): a standard deviation of 0.0054 for deliberating and 0.020 for always over the 48 seed pairs of the 8 cases, counting the spread between cases with it. With 12 seeds, a mean over the 8 cases then moves by about 0.001 for deliberating and 0.004 for always by chance (twice the standard deviation over the root of 96; a rough guide, as seed pairs of a case share their books). How much the official books differ from the practice ones may matter more.

**On practice:**

**At random.** Bits per letter, mean over seeds 10 to 12; against the same row alone: mean, then lowest and highest of the seeds.

| Peers | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.070 |  | 3.192 |  | 3.161 |  |
| neighbours | 3.065 |  | 3.379 |  | 3.448 |  |
| neighbours, deliberating | 3.050 | −0.015 (−0.027 to −0.004) | 3.366 | −0.013 (−0.019 to −0.003) | 3.443 | −0.005 (−0.005 to −0.003) |
| neighbours, deliberating with one drawn | 3.061 | −0.004 (−0.008 to −0.001) | 3.371 | −0.008 (−0.014 to −0.003) | 3.442 | −0.006 (−0.010 to −0.002) |
| neighbours, deliberating with a blank | 3.065 | +0.000 (+0.000 to +0.000) | 3.379 | +0.000 (+0.000 to +0.000) | 3.448 | +0.000 (+0.000 to +0.000) |
| neighbours, deliberating with equal voices | 3.059 | −0.006 (−0.015 to −0.001) | 3.406 | +0.028 (+0.004 to +0.048) | 3.478 | +0.030 (+0.026 to +0.033) |
| neighbours, deliberating widely | 3.017 | −0.047 (−0.058 to −0.042) | 3.337 | −0.041 (−0.062 to −0.008) | 3.432 | −0.016 (−0.017 to −0.015) |
| neighbours, deliberating always | 3.008 | −0.057 (−0.068 to −0.046) | 3.327 | −0.051 (−0.073 to −0.012) | 3.425 | −0.023 (−0.026 to −0.019) |
| neighbours, deliberating always with a blank | 3.066 | +0.001 (+0.001 to +0.001) | 3.379 | +0.001 (+0.001 to +0.001) | 3.449 | +0.001 (+0.001 to +0.001) |
| neighbours, all before a birth | 3.065 |  | 3.315 |  | 3.358 |  |
| neighbours, all before a birth, deliberating | 3.050 | −0.015 (−0.027 to −0.004) | 3.302 | −0.013 (−0.017 to −0.010) | 3.350 | −0.008 (−0.009 to −0.007) |
| neighbours, all before a birth, deliberating always | 3.008 | −0.057 (−0.068 to −0.046) | 3.242 | −0.073 (−0.084 to −0.066) | 3.303 | −0.055 (−0.058 to −0.050) |
| told | 2.795 |  | 2.871 |  | 2.840 |  |

**With habits.** Bits per letter, mean over seeds 10 to 12; against the same row alone: mean, then lowest and highest of the seeds.

| Peers | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.029 |  | 3.045 |  | 3.087 |  |
| neighbours | 3.146 |  | 3.195 |  | 3.431 |  |
| neighbours, deliberating | 3.144 | −0.003 (−0.005 to −0.002) | 3.181 | −0.013 (−0.015 to −0.012) | 3.427 | −0.004 (−0.006 to −0.003) |
| neighbours, deliberating with one drawn | 3.115 | −0.032 (−0.055 to −0.001) | 3.179 | −0.016 (−0.026 to −0.010) | 3.424 | −0.007 (−0.009 to −0.006) |
| neighbours, deliberating with a blank | 3.147 | +0.000 (+0.000 to +0.001) | 3.195 | +0.000 (+0.000 to +0.000) | 3.431 | +0.000 (+0.000 to +0.000) |
| neighbours, deliberating with equal voices | 3.168 | +0.022 (+0.014 to +0.028) | 3.208 | +0.013 (−0.001 to +0.027) | 3.463 | +0.032 (+0.026 to +0.037) |
| neighbours, deliberating widely | 3.116 | −0.030 (−0.044 to −0.022) | 3.141 | −0.054 (−0.058 to −0.050) | 3.414 | −0.017 (−0.023 to −0.009) |
| neighbours, deliberating always | 3.104 | −0.042 (−0.058 to −0.032) | 3.131 | −0.064 (−0.074 to −0.059) | 3.408 | −0.023 (−0.030 to −0.014) |
| neighbours, deliberating always with a blank | 3.147 | +0.001 (+0.001 to +0.001) | 3.196 | +0.001 (+0.001 to +0.001) | 3.432 | +0.001 (+0.001 to +0.001) |
| neighbours, all before a birth | 3.070 |  | 3.123 |  | 3.274 |  |
| neighbours, all before a birth, deliberating | 3.062 | −0.008 (−0.015 to −0.003) | 3.110 | −0.013 (−0.018 to −0.011) | 3.271 | −0.003 (−0.005 to −0.002) |
| neighbours, all before a birth, deliberating always | 3.013 | −0.058 (−0.096 to −0.015) | 3.048 | −0.075 (−0.086 to −0.069) | 3.227 | −0.048 (−0.056 to −0.031) |
| told | 2.779 |  | 2.765 |  | 2.794 |  |

Over the cases at 16 and 32 kinds, on seeds 10 to 12 (the mean of the printed case means; seed pairs where the row read better, as printed):
- **always** −0.04025 with neighbours (12 of 12) and −0.06275 with all before a birth (12 of 12): over its 8 cases −0.0515 (24 of 24). At the start of visits −0.078 and −0.12: 1.92 times as much over its 8 cases (−0.099 against −0.0515);
- **widely** −0.032 (12 of 12), and **deliberating** −0.00875 (12 of 12) with neighbours and −0.00925 (12 of 12) with all before a birth: over its 8 cases −0.009 (24 of 24). Over seeds 7 to 12, deliberating read better in 48 of 48 seed pairs;
- **with one drawn** −0.00925 (12 of 12), 0.0005 better than deliberating with neighbours; on seeds 7 to 9 with these settings, −0.01125 against −0.00775, 0.0035 better;
- **with a blank** +0.000 (0 of 12), and **always with a blank** +0.001 (0 of 12);
- **with equal voices** +0.02575 (1 of 12).

On the letters read together, deliberating read 0.03325 better with neighbours and 0.06175 with all before a birth (means of the 4 cases), widely 0.0495, always 0.04025 and 0.06275. Messages per letter, means of the 4 cases with neighbours: 1.469 alone, 2.093 deliberating, 5.744 widely, 7.469 always (6 more: 3 neighbours, 2 messages each); a blank adds none. Asking all sent 4.5 to 16.1 per letter in the same 4 cases. Of all the scored letters at 16 and 32 kinds, deliberating read 0.32 together, widely 0.73, and deliberating with all before a birth 0.14.

At 8 kinds, not predicted, always read better than asking all at random (−0.062, with and without all before a birth), and with habits with all before a birth (−0.016).

Rows alone read exactly as in experiment 41 on practice: 72 of 72 lines, seeds 10 to 12 at 8, 16 and 32 kinds. In every line on practice, rows that deliberate made the same decisions as the row alone: the same peers, peers kept and found, end, median, peers asked, comparisons, GB and near misses (seeds 7 to 12, every run).

### Predictions

**Checks, not predictions:**
- Rows that deliberate decide as the row alone: in every line, the same peers, peers kept and found, end, median, peers asked, comparisons, GB and near misses as the same row alone.
- Rows alone (all, neighbours, neighbours with all before a birth, told) read exactly as in experiment 41 on the official books: the same peers, bits, messages, peers kept and found, median, peers asked, comparisons and GB, in every line of the 12 seeds.
- No letter is read twice (counted). Rows with a blank send the same messages as the row alone, in every line.

**Predictions**, on the 8 official books, 12 seeds. For each row that deliberates, a case's difference is the mean over the 12 seeds of the bits of the row minus those of the same row alone, as printed ("bits against"). **Over the cases** means the mean of these printed differences: over the 8 cases (16 and 32 kinds, at random and with habits, with neighbours and with all before a birth) for deliberating and always, over the 4 cases with neighbours for the others. Seed pairs are those printed as "lower in", counted over the cases: 96 over 8 cases. A contrast between two rows that deliberate is the difference of their means over the cases. A bound counts as within it; a printed mean of 0.000 does not count as below 0.
1. **Deliberating always helps.** Always: over its 8 cases, at most −0.02 bit per letter, and better in at least 90 of the 96 seed pairs.
2. **Deliberating at near misses helps a little.** Deliberating: over its 8 cases, at most −0.003, and better in at least 80 of the 96 seed pairs.
3. **The more letters, and peers, read together, the more it helps.** Over the 4 cases with neighbours, always reads at least 0.003 better than widely, and widely at least 0.003 better than deliberating.
4. **Under this voice rule, odds that know nothing do not help.** With a blank and always with a blank: each, over its 4 cases, between −0.002 and +0.005.
5. **Voices matter.** With equal voices: over its 4 cases, at least 0.01 worse than the row alone.
6. **A peer drawn at random helps about as much as the peer asked that did best.** Over the same 4 cases with neighbours, with one drawn is within 0.005 of deliberating. The band is more than half the effect of deliberating on practice: this would show that the peer that did best adds at most 0.005 beyond a peer drawn at random, not that it adds nothing.
7. **Deliberating always helps most at the start of visits.** Over its 8 cases, the start of visits against the row alone ("start against") is at least 1.5 times the bits against it, both below 0.

Not predicted, but reported: 8 kinds; each case alone; the letters read together; the start of visits but for always; messages and letters read together.

### Results

**The run.** The 8 official books, 12 seeds, 13 rows each for 8, 16 and 32 kinds, read in 3,809 s on 18 cores as the program counts it (`target/neighbours-42.html`). The machine went to sleep for part of the night, and the run ended about 2 h 15 min after it started. The first line printed was "experiment 42: peers deliberate for 4000 letters, 0.001 of the voices spread evenly". No assert fired, and no letter was read twice in any of the 936 lines.

**The checks held:**
- In all 648 lines of the rows that deliberate, the same peers, peers kept and found, end, median, peers asked, comparisons, GB and near misses as the same row alone.
- All 288 lines of the rows alone (all, neighbours, neighbours with all before a birth, told) are the same as in experiment 41's official run: peers, bits, messages, peers kept and found, end, median, peers asked, comparisons and GB, the seconds aside.
- The 144 lines with a blank sent no number, and the same messages as the row alone.

**At random.** Bits per letter, mean over the 12 seeds; against the same row alone: mean, then lowest and highest of the seeds.

| Peers | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.108 |  | 3.170 |  | 3.171 |  |
| neighbours | 3.153 |  | 3.404 |  | 3.516 |  |
| neighbours, deliberating | 3.141 | −0.012 (−0.037 to −0.002) | 3.392 | −0.012 (−0.029 to −0.005) | 3.508 | −0.008 (−0.017 to −0.002) |
| neighbours, deliberating with one drawn | 3.144 | −0.009 (−0.039 to −0.000) | 3.389 | −0.015 (−0.022 to −0.006) | 3.508 | −0.007 (−0.023 to −0.002) |
| neighbours, deliberating with a blank | 3.153 | +0.000 (+0.000 to +0.000) | 3.404 | +0.000 (+0.000 to +0.000) | 3.516 | +0.000 (+0.000 to +0.000) |
| neighbours, deliberating with equal voices | 3.154 | +0.001 (−0.033 to +0.033) | 3.427 | +0.023 (+0.007 to +0.039) | 3.543 | +0.028 (+0.015 to +0.037) |
| neighbours, deliberating widely | 3.101 | −0.052 (−0.075 to −0.032) | 3.359 | −0.045 (−0.068 to −0.017) | 3.490 | −0.026 (−0.050 to −0.008) |
| neighbours, deliberating always | 3.081 | −0.072 (−0.099 to −0.048) | 3.347 | −0.057 (−0.081 to −0.024) | 3.482 | −0.033 (−0.062 to −0.012) |
| neighbours, deliberating always with a blank | 3.154 | +0.001 (−0.000 to +0.001) | 3.405 | +0.001 (+0.000 to +0.001) | 3.516 | +0.001 (+0.001 to +0.001) |
| neighbours, all before a birth | 3.148 |  | 3.296 |  | 3.409 |  |
| neighbours, all before a birth, deliberating | 3.137 | −0.010 (−0.037 to −0.002) | 3.286 | −0.010 (−0.019 to −0.003) | 3.400 | −0.008 (−0.015 to −0.003) |
| neighbours, all before a birth, deliberating always | 3.071 | −0.077 (−0.118 to −0.043) | 3.223 | −0.073 (−0.097 to −0.054) | 3.352 | −0.057 (−0.066 to −0.042) |
| told | 2.826 |  | 2.863 |  | 2.870 |  |

**With habits.** Bits per letter, mean over the 12 seeds; against the same row alone: mean, then lowest and highest of the seeds.

| Peers | 8 kinds: bits | against | 16 kinds: bits | against | 32 kinds: bits | against |
|---|---|---|---|---|---|---|
| all | 3.065 |  | 3.060 |  | 3.103 |  |
| neighbours | 3.076 |  | 3.223 |  | 3.430 |  |
| neighbours, deliberating | 3.070 | −0.006 (−0.023 to −0.000) | 3.216 | −0.007 (−0.017 to −0.001) | 3.425 | −0.005 (−0.012 to −0.002) |
| neighbours, deliberating with one drawn | 3.071 | −0.005 (−0.039 to +0.000) | 3.215 | −0.008 (−0.029 to +0.000) | 3.422 | −0.008 (−0.018 to −0.003) |
| neighbours, deliberating with a blank | 3.076 | +0.000 (+0.000 to +0.000) | 3.223 | +0.000 (+0.000 to +0.000) | 3.431 | +0.000 (+0.000 to +0.000) |
| neighbours, deliberating with equal voices | 3.079 | +0.003 (−0.019 to +0.026) | 3.242 | +0.019 (+0.004 to +0.030) | 3.458 | +0.027 (+0.006 to +0.038) |
| neighbours, deliberating widely | 3.044 | −0.032 (−0.059 to −0.006) | 3.195 | −0.028 (−0.051 to −0.009) | 3.414 | −0.016 (−0.028 to −0.009) |
| neighbours, deliberating always | 3.028 | −0.048 (−0.098 to −0.009) | 3.185 | −0.038 (−0.064 to −0.018) | 3.404 | −0.026 (−0.038 to −0.015) |
| neighbours, deliberating always with a blank | 3.077 | +0.001 (+0.001 to +0.001) | 3.224 | +0.001 (+0.001 to +0.001) | 3.431 | +0.001 (+0.001 to +0.001) |
| neighbours, all before a birth | 3.053 |  | 3.162 |  | 3.280 |  |
| neighbours, all before a birth, deliberating | 3.048 | −0.005 (−0.009 to −0.001) | 3.155 | −0.007 (−0.012 to −0.003) | 3.272 | −0.008 (−0.011 to −0.005) |
| neighbours, all before a birth, deliberating always | 3.005 | −0.048 (−0.078 to −0.009) | 3.108 | −0.054 (−0.072 to −0.027) | 3.227 | −0.052 (−0.065 to −0.042) |
| told | 2.793 |  | 2.789 |  | 2.816 |  |

**Predictions: 7 of 7 held.** Means over the cases are means of the printed differences.

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Always: over the 8 cases at most −0.02, better in at least 90 of 96 seed pairs | −0.04875, better in 96 of 96 | yes |
| 2 | Deliberating: over the 8 cases at most −0.003, better in at least 80 of 96 | −0.008125, better in 96 of 96 | yes |
| 3 | Over the 4 cases with neighbours, always at least 0.003 better than widely, widely at least 0.003 better than deliberating | −0.00975 and −0.02075 | yes |
| 4 | With a blank and always with a blank each between −0.002 and +0.005 (4 cases) | +0.000 and +0.001 | yes |
| 5 | With equal voices at least 0.01 worse (4 cases) | +0.02425, worse in 48 of 48 | yes |
| 6 | With one drawn within 0.005 of deliberating with neighbours (4 cases) | −0.0095 against −0.008: −0.0015 | yes |
| 7 | Always: at the start of visits at least 1.5 times the bits against, both below 0 (8 cases) | −0.093875 against −0.04875: 1.93 times | yes |

None was close: the means of predictions 1 to 3, 5 and 6 stood at least 0.0035 bit from their bounds, about 4 chance shifts or more (below); the blanks of prediction 4 barely moved, no seed beyond +0.001; and prediction 7 stood at 1.93 against 1.5. The official means stayed near practice: always −0.04875 (practice −0.0515), deliberating −0.008125 (−0.009), widely −0.02875 (−0.032), equal voices +0.02425 (+0.02575), one drawn −0.0095 (−0.00925).

**How much chance moves these numbers**, from the spread printed seed by seed on the official books, as if seeds were independent (one standard error): a mean over the 8 cases by about 0.0005 bit per letter for deliberating and 0.0012 for always; over the 4 cases, 0.0018 for widely and 0.0012 for equal voices; the contrasts, seed pair by seed pair, by 0.0005 (always against widely), 0.0009 (one drawn against deliberating) and 0.0013 (widely against deliberating).

**What it shows:**
- **Foreseeing together, with voices weighed, helped in every seed pair.** Always read 0.04875 bit per letter better than the reading peer alone over the 8 cases, better in 96 of 96 seed pairs: 0.8 % to 2.2 % of the bits, depending on the case. At 8 kinds too (not predicted: −0.048 to −0.077). Deliberating at near misses only read 0.008125 better, also in 96 of 96.
- **The more letters, and peers, read together, the more it helped.** With neighbours, deliberating read 0.28 of all the scored letters together, with one peer, and read 0.008 better; widely 0.69 of them, with the neighbours asked, 0.02875 better; always all of them, 0.0385 better. On the letters read together, the gain was 0.02975 for deliberating, 0.044 for widely and 0.0385 for always. Widely's councils begin just after its peers tasted the last 500 letters; a possible cause of its larger gain per letter, not measured.
- **The gain was about twice as large at the start of visits**: always −0.0735 with neighbours and −0.11425 with all before a birth (1.93 times its bits over the 8 cases), deliberating −0.01475 in both. A possible cause, not measured: at the start of a visit the reading peer often knows the text least, and the others' odds weigh most then.
- **Voices that follow how well each peer foresaw are needed.** With equal voices, the same councils read 0.02425 worse than the reading peer alone, worse in 48 of 48 seed pairs, where weighed voices read 0.008 better.
- **A blank changed nothing.** A blank, which knows nothing, changed nothing (+0.000, and +0.001 with always). At this share of voices a blank's voice soon falls to the floor, so this only shows that the share spread evenly does not make the gain; on practice, at larger shares, mixing in a blank read worse.
- **A peer drawn at random helped as much as the peer asked that did best.** With one drawn read 0.0095 better than alone, against 0.008 for deliberating: 0.0015 apart, under twice the chance shift of that contrast, with one drawn better in 26 of 48 seed pairs, worse in 19, and 3 equal as printed. Doing better on the 500 letters compared did not pick better company for the next letters, within about 0.002 bit (it read 0.0015 worse; two chance shifts leave it at most about 0.0003 better); why was not measured.
- **Cost.** Each peer in the council is sent each letter and answers: with neighbours, messages per letter rose from 1.394 alone to 1.948 deliberating (+0.554), 5.484 widely (+4.09) and 7.394 always (+6). Per message added, deliberating at near misses gained about twice as much as the others: 0.0145 bit per letter, against 0.0070 for widely and 0.0064 for always. With all before a birth, deliberating added 0.27 message for 0.00825. The work of the peers that read along is not printed; as a rough guide, at 16 and 32 kinds, the seconds of the lines, run many at once, were 1.11 times those of the row alone for deliberating, 1.63 for widely and 1.78 to 1.87 for always with neighbours, and 1.05 to 1.08 for deliberating and 1.60 to 1.83 for always with all before a birth.
- **Asking all still read better at 16 and 32 kinds, on the means.** The best row that deliberates, always with all before a birth, read 0.048 to 0.181 bit per letter worse than asking all, against 0.102 to 0.238 for the same row alone; at 16 kinds some seeds read better than asking all (down to −0.033 at random and −0.068 with habits). Asking all sent 6.5 to 15.5 messages per letter there, and always with all before a birth 7.5 to 9.1: at 16 kinds more than asking all (7.5 to 7.6 against 6.5 to 6.6), still reading worse. At 8 kinds, not predicted, always read better than asking all on the means (−0.027 to −0.060), but seeds swing widely; only with habits, with all before a birth, was it better in every seed (−0.155 to −0.018).
- **The answer to the question, here: yes, a little.** Peers that foresee the next letter together, each heard by how well it foresaw, foresee better than the reading peer alone, in every seed pair; the more letters read together, the more it helps, most at the start of visits, for 2 messages per peer and letter. It changes no decision, only the odds given, and the peer that did best was no better company, within about 0.002 bit, than a peer drawn at random. Leads, not tested: learning from what the council foresaw; deliberating only at the start of visits, where it helps most; choosing the company by how well it foresees, not by the letters compared.

### What this does not show

- **Not that peers learn by deliberating.** Only the odds given change: no peer learns from the council, and peers decide as alone.
- **Not other ways to weigh voices.** One rule only, a form of the "fixed share" mix of experts known from online learning (Herbster and Warmuth, 1998), here with voices starting equal at each new council, with one share (0.001; 0.01 and 0.1 on practice) and one length of council (4,000 letters; 250 and 1,000 on practice).
- **Not why.** Why any peer helped as much as the best one, why the gain is larger at the start of visits, and how much members that read along from older letters were handicapped, were not measured.
- **Not the cost in time.** The work of the peers that read along is counted in the code, not printed; the seconds of lines run many at once are only a rough guide.
- **Not many machines, nor thousands of peers.** At most 64 peers in one program, with no delay; a member costs 2 messages per letter (the letter sent to it, and its answer), which a network would have to carry at the pace of reading.
- **Not many languages.** As in experiments 39 to 41, the kinds are ciphers of 8 books.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12 cargo run --release --example neighbours -- target/texts official 42   # about 64 minutes
SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 42   # the practice the predictions come from
DELIBERATES=1000 VOICE=0.01 SEEDS=7,8,9 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 42   # settings tried
```

`DELIBERATES` and `VOICE` must not be set for the official run: its first line reads "peers deliberate for 4000 letters, 0.001 of the voices spread evenly". The summary is printed at the end only.

## 43. Does the reading peer read better when it learns from what its council foresaw?

*Predictions written on 1 January 2027, before the official books were read for this experiment. They were revised the same day after a review, still before: the first text is in commit fa81fee.* The review found no error in the numbers, and no bug that changes results in the code, but:
- **The rows as in experiment 42 were listed wrong**: "the first five" included deliberating, dwelling.
- **Prediction 1 was tight**: at the rate of seeds 10 to 12 (8 of 12 seed pairs), 60 of 96 would be missed about 1 time in 6 even if that rate held. It is now 56, which would come by chance, with no effect, about 6 times in 100.
- **Which "lower in" counts** was ambiguous, both the bits and the own bits lines print one; and the tables gave the count of the bits given next to the own bits.
- **Prediction 2's title was stronger than the data**: both controls also read better than always alone, so learning twice helps by itself; the prediction is on what the council's choice adds to it.
- **Prediction 4's band** is twice what prediction 2 counts as an effect; it now says what a result inside it shows.
- **The spread was given for dwelling only**, and for own bits only; **the command of the settings tried** was one never run; and in the code, the flag of `late` was read only on letters learned (all letters are learned here), and a printed label said "without deliberating" for rows that do.

What changed, before any official book was read with these rows: the wording above, prediction 1 at 56 of 96, the commands, and the two code nits, which change no number (practice seed 10 at 8 kinds, every line the same).

### Question

In experiment 42, a council of peers foresaw each next letter better than the reading peer alone, but no peer learned from it, and no decision changed. Can the reading peer learn from what the council foresaw, and so foresee better by itself?

### Setup

Everything is as in experiment 42 (`examples/neighbours`, run with `43` as third argument): the same books in ciphers, courses and settings, and the same councils (at near misses for 4,000 letters, or always with the neighbours; a share of 0.001 of the voices spread evenly). What changes is how the reading peer learns each letter read together (`heeds`, `echoes`, `dwells`, `late` and `surprised` in `Asking`):
- **heeding the council**: it aims at 0.05 of the odds the council gave and 0.95 of the letter, instead of the letter alone;
- **heeding itself**, a control: it aims at 0.05 of its own odds instead; the same steps, nothing from the council;
- **dwelling**: it learns twice, at the same place, each letter to which the council gave at least 0.2 bit less surprise than it did itself: the letters where the others knew better;
- **dwelling a letter late**, a control: it learns twice the letter after each such letter instead, as many times, at nearly the same moments;
- **dwelling where surprised**, a control: it learns twice the letters read together that surprised it by at least 6.4 bits, whatever the council gave; the threshold was chosen so that about as many letters are learned twice.

Now the reading peer learns otherwise, so peers no longer decide as alone: later surprises, comparisons and hand-overs change, and rows spread much more from seed to seed than in experiment 42.

**Rows**: all; neighbours; deliberating (at near misses); deliberating, dwelling; deliberating always; always, heeding the council; always, heeding itself; always, dwelling; always, dwelling a letter late; always, dwelling where surprised; told. All, neighbours, deliberating, deliberating always and told are as in experiment 42.

**Measures**, on the half scored:
- bits per letter of the odds given (the council's, when there is one);
- **own bits**: bits per letter of what the reading peer itself expected, before any council. This is what tells whether it learned;
- both against the same row without learning from its council (deliberating, or always), seed by seed;
- letters learned twice.

**Cost.** Learning a letter twice costs the reading peer one more step of learning (counted in the code, not printed). No message is added: the council's odds are already sent.

| Given | Learned |
|---|---|
| The councils of experiment 42; how the reading peer uses what the council gave: a share of 0.05 of its odds, or learning twice the letters where it gave 0.2 bit less surprise | What each peer expects, as before, now also from the letters where the council knew better |

**Where the numbers come from:**
- **A first try**, seed 7 at 8 kinds, with a share of 0.25 and 0.1 bit. Heeding read much worse in own bits, and heeding itself as much: 3.162 and 3.156 against 3.063 for always alone at random, 3.020 and 3.021 against 2.948 with habits. So smaller shares were tried.
- **The share**, among 0.02, 0.05 and 0.1, on seeds 7 to 9 at 16 and 32 kinds, with always: means of the printed differences in own bits to always alone in the 4 cases, heeding the council +0.0045, +0.01125 and +0.00925, heeding itself +0.00875, +0.02425 and +0.016. Every share read worse than not heeding, heeding the council a little less worse than heeding itself. 0.05 was kept, a middle value.
- **How much better the council must have known**, among 0.05, 0.2 and 0.5 bit, on seeds 7 to 9: dwelling −0.064, −0.064 and −0.01875 in own bits against always alone; dwelling a letter late −0.0215, −0.03075 and −0.0025. 0.2 was kept: as good as 0.05 in own bits, better in the bits given (−0.06375 against −0.05375).
- **The threshold of surprise**, on seed 7 only, at 16 and 32 kinds: 6, 7 and 8 bits had it learn 128,757, 43,657 and 11,678 letters twice, against 84,374 for dwelling; 6.4 was kept. On seeds 7 to 9 with every row, dwelling learned 244,598 letters twice, dwelling a letter late 244,151, and dwelling where surprised 261,389.
- **Predictions**, written from practice on seeds 10 to 12, never read before by these rows (`SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 43`, 820 s on 18 cores).
- **Official books**: the 8 official books of experiments 39 to 42, **24 seeds, 1 to 24**. Seeds 1 to 12 are those of experiments 41 and 42, so the rows as in experiment 42 can be checked line by line; seeds 13 to 24 are new courses of the same books. No row that learns from its council has read any official book. Before the predictions, only the lengths of the books were used, to check that no letter is read twice, in all 144 courses.
- **Why 24 seeds**: on practice (seeds 7 to 9, and 10 to 12), dwelling's differences in own bits to always alone spread with a standard deviation of 0.066 to 0.071 per seed pair, and in bits given 0.069 to 0.080; the other rows that learn from the council 0.032 to 0.075 in own bits, and 0.042 to 0.079 in bits given; the contrasts in own bits between them 0.026 to 0.091. With 24 seeds, dwelling's mean over the 4 cases moves by about 0.014 in own bits and 0.016 in bits given by chance, and a contrast by about 0.005 to 0.019 (twice the standard deviation over the root of 96; a rough guide). With 12 seeds these would be about 1.4 times as large.

**On practice:**

**At random.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over seeds 10 to 12; against the same row without learning from its council: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.070 | 3.070 |  | 3.192 | 3.192 |  | 3.161 | 3.161 |  |
| neighbours | 3.065 | 3.065 |  | 3.379 | 3.379 |  | 3.448 | 3.448 |  |
| neighbours, deliberating | 3.050 | 3.065 |  | 3.366 | 3.379 |  | 3.443 | 3.448 |  |
| neighbours, deliberating, dwelling | 3.047 | 3.058 | −0.002 (3 of 3), own −0.007 (3 of 3) | 3.356 | 3.361 | −0.010 (1 of 3), own −0.018 (1 of 3) | 3.448 | 3.450 | +0.004 (1 of 3), own +0.002 (1 of 3) |
| neighbours, deliberating always | 3.008 | 3.065 |  | 3.327 | 3.379 |  | 3.425 | 3.448 |  |
| neighbours, deliberating always, heeding the council | 3.029 | 3.080 | +0.021 (1 of 3), own +0.015 (1 of 3) | 3.344 | 3.403 | +0.017 (1 of 3), own +0.024 (1 of 3) | 3.409 | 3.436 | −0.016 (1 of 3), own −0.012 (1 of 3) |
| neighbours, deliberating always, heeding itself | 3.025 | 3.088 | +0.017 (1 of 3), own +0.023 (1 of 3) | 3.335 | 3.387 | +0.007 (1 of 3), own +0.009 (1 of 3) | 3.433 | 3.456 | +0.007 (1 of 3), own +0.009 (1 of 3) |
| neighbours, deliberating always, dwelling | 3.050 | 3.078 | +0.042 (0 of 3), own +0.013 (2 of 3) | 3.299 | 3.358 | −0.029 (1 of 3), own −0.020 (1 of 3) | 3.395 | 3.414 | −0.030 (2 of 3), own −0.033 (2 of 3) |
| neighbours, deliberating always, dwelling a letter late | 3.007 | 3.084 | −0.001 (1 of 3), own +0.019 (1 of 3) | 3.307 | 3.356 | −0.020 (1 of 3), own −0.023 (3 of 3) | 3.425 | 3.444 | +0.000 (1 of 3), own −0.004 (1 of 3) |
| neighbours, deliberating always, dwelling where surprised | 3.000 | 3.048 | −0.008 (2 of 3), own −0.017 (3 of 3) | 3.361 | 3.401 | +0.034 (1 of 3), own +0.022 (1 of 3) | 3.424 | 3.447 | −0.001 (1 of 3), own −0.001 (1 of 3) |
| told | 2.795 | 2.795 |  | 2.871 | 2.871 |  | 2.840 | 2.840 |  |

**With habits.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over seeds 10 to 12; against the same row without learning from its council: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.029 | 3.029 |  | 3.045 | 3.045 |  | 3.087 | 3.087 |  |
| neighbours | 3.146 | 3.146 |  | 3.195 | 3.195 |  | 3.431 | 3.431 |  |
| neighbours, deliberating | 3.144 | 3.146 |  | 3.181 | 3.195 |  | 3.427 | 3.431 |  |
| neighbours, deliberating, dwelling | 3.040 | 3.050 | −0.104 (3 of 3), own −0.096 (3 of 3) | 3.170 | 3.184 | −0.011 (3 of 3), own −0.011 (3 of 3) | 3.433 | 3.436 | +0.006 (2 of 3), own +0.005 (2 of 3) |
| neighbours, deliberating always | 3.104 | 3.146 |  | 3.131 | 3.195 |  | 3.408 | 3.431 |  |
| neighbours, deliberating always, heeding the council | 3.086 | 3.125 | −0.018 (1 of 3), own −0.021 (1 of 3) | 3.091 | 3.147 | −0.040 (1 of 3), own −0.048 (2 of 3) | 3.410 | 3.430 | +0.002 (1 of 3), own −0.001 (1 of 3) |
| neighbours, deliberating always, heeding itself | 3.087 | 3.126 | −0.017 (1 of 3), own −0.020 (1 of 3) | 3.086 | 3.145 | −0.045 (2 of 3), own −0.050 (2 of 3) | 3.410 | 3.431 | +0.003 (1 of 3), own −0.000 (1 of 3) |
| neighbours, deliberating always, dwelling | 3.037 | 3.082 | −0.067 (2 of 3), own −0.064 (2 of 3) | 3.131 | 3.185 | +0.000 (2 of 3), own −0.010 (2 of 3) | 3.335 | 3.356 | −0.072 (3 of 3), own −0.075 (3 of 3) |
| neighbours, deliberating always, dwelling a letter late | 3.024 | 3.066 | −0.080 (2 of 3), own −0.080 (3 of 3) | 3.120 | 3.164 | −0.011 (2 of 3), own −0.031 (2 of 3) | 3.419 | 3.438 | +0.011 (1 of 3), own +0.007 (0 of 3) |
| neighbours, deliberating always, dwelling where surprised | 3.058 | 3.104 | −0.046 (3 of 3), own −0.043 (3 of 3) | 3.130 | 3.177 | −0.000 (2 of 3), own −0.018 (2 of 3) | 3.360 | 3.384 | −0.048 (3 of 3), own −0.047 (3 of 3) |
| told | 2.779 | 2.779 |  | 2.765 | 2.765 |  | 2.794 | 2.794 |  |

Over the 4 cases at 16 and 32 kinds (the mean of the printed case means; seed pairs where the row read better, as printed), seeds 10 to 12, and in brackets seeds 7 to 9:
- **dwelling**: own bits −0.0345 against always alone, better in 8 of 12 seed pairs (−0.064, 11 of 12); bits given −0.03275 (−0.06375);
- **dwelling a letter late**: own −0.01275, 6 of 12 (−0.03075, 7 of 12); **dwelling where surprised**: own −0.011, 7 of 12 (−0.02025, 10 of 12). So dwelling read 0.02175 better in own bits than dwelling a letter late and 0.0235 better than dwelling where surprised (0.03325 and 0.04375);
- **heeding the council**: own −0.00925 (+0.01125); **heeding itself**: own −0.008 (+0.02425): heeding the council 0.00125 better (0.013);
- **deliberating, dwelling**, at near misses only: own −0.0055 against deliberating alone, 7 of 12 (−0.00975, 8 of 12).

Letters learned twice on seeds 10 to 12, summed over the 4 cases: dwelling 237,177, dwelling a letter late 226,149, dwelling where surprised 263,526 (1.11 times dwelling's).

Rows as in experiment 42 read exactly as there on practice: 90 of 90 lines, seeds 10 to 12 at 8, 16 and 32 kinds.

### Predictions

**Checks, not predictions:**
- Rows as in experiment 42 (all, neighbours, deliberating, deliberating always, told) read exactly as there on seeds 1 to 12 of the official books: the same peers, bits, messages, peers kept and found, end, median, peers asked, comparisons and GB, in every line.
- The own bits of deliberating and of deliberating always are those of neighbours (the reading peer decides and learns as alone), in every case.
- No letter is read twice (counted). Heeding rows learn no letter twice.

**Predictions**, on the 8 official books, 24 seeds, at 16 and 32 kinds. For each row that learns from its council, a case's difference is the mean over the 24 seeds of its bits minus those of the same row without learning from its council, as printed ("bits against", and "own against" for own bits). **Over the cases** means the mean of these printed differences over the 4 cases (16 and 32 kinds, at random and with habits). Seed pairs are those printed as "lower in" on the line of the measure ("own against" for own bits, "bits against" for bits given): 96 over the 4 cases. A contrast between two rows is the difference of their means over the cases. A bound counts as within it; a printed mean of 0.000 does not count as below 0.
1. **Dwelling on the letters where the council knew better makes the reading peer foresee better by itself.** Always, dwelling: own bits over the cases at most −0.015, and better in at least 56 of the 96 seed pairs.
2. **What the council knew counts, beyond learning twice.** In own bits, dwelling is at least 0.01 better than dwelling a letter late, and at least 0.01 better than dwelling where surprised.
3. **The odds given are better too.** Always, dwelling: bits given over the cases at most −0.015.
4. **Heeding a small share of the council adds nothing that can be seen.** In own bits, heeding the council is within 0.02 of heeding itself. This would show that heeding the council adds at most 0.02 beyond heeding itself, not that it adds nothing.
5. **The surprise control learns about as many letters twice.** Summed over the 4 cases and 24 seeds, dwelling where surprised learns 0.8 to 1.25 times as many letters twice as dwelling.

Not predicted, but reported: 8 kinds; each case alone; dwelling at near misses; heeding against always alone; the start of visits.

### Results

**The run.** The 8 official books, 24 seeds, 11 rows each for 8, 16 and 32 kinds, read in 7,149 s on 18 cores (`target/neighbours-43.html`), the machine kept awake. The first line printed was "experiment 43: peers deliberate for 4000 letters, 0.001 of the voices spread evenly; the reading peer heeds 0.05 of the council, or dwells on letters the council knew 0.2 bits better, or 6.4 bits surprising". No assert fired.

**The checks held:**
- All 360 lines of the rows as in experiment 42 (all, neighbours, deliberating, deliberating always, told), seeds 1 to 12, are the same as in experiment 42's official run: peers, bits, messages, peers kept and found, end, median, peers asked, comparisons and GB, the seconds aside.
- In all 288 lines of deliberating and deliberating always, their own bits are the bits of neighbours.
- No letter was read twice in any of the 1,584 lines. The 288 lines of the heeding rows learned no letter twice.

**At random.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over the 24 seeds; against the same row without learning from its council: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.122 | 3.122 |  | 3.164 | 3.164 |  | 3.179 | 3.179 |  |
| neighbours | 3.161 | 3.161 |  | 3.384 | 3.384 |  | 3.533 | 3.533 |  |
| neighbours, deliberating | 3.150 | 3.161 |  | 3.372 | 3.384 |  | 3.526 | 3.533 |  |
| neighbours, deliberating, dwelling | 3.140 | 3.147 | −0.011 (19 of 24), own −0.014 (18 of 24) | 3.367 | 3.378 | −0.004 (16 of 24), own −0.006 (16 of 24) | 3.527 | 3.533 | +0.001 (11 of 24), own −0.001 (12 of 24) |
| neighbours, deliberating always | 3.088 | 3.161 |  | 3.326 | 3.384 |  | 3.502 | 3.533 |  |
| neighbours, deliberating always, heeding the council | 3.102 | 3.167 | +0.014 (5 of 24), own +0.006 (8 of 24) | 3.351 | 3.406 | +0.024 (5 of 24), own +0.022 (6 of 24) | 3.520 | 3.548 | +0.018 (9 of 24), own +0.015 (9 of 24) |
| neighbours, deliberating always, heeding itself | 3.098 | 3.166 | +0.011 (5 of 24), own +0.005 (7 of 24) | 3.352 | 3.408 | +0.026 (6 of 24), own +0.024 (7 of 24) | 3.523 | 3.551 | +0.021 (8 of 24), own +0.018 (8 of 24) |
| neighbours, deliberating always, dwelling | 3.089 | 3.132 | +0.001 (11 of 24), own −0.029 (15 of 24) | 3.285 | 3.331 | −0.042 (16 of 24), own −0.053 (18 of 24) | 3.479 | 3.504 | −0.022 (14 of 24), own −0.029 (17 of 24) |
| neighbours, deliberating always, dwelling a letter late | 3.088 | 3.143 | −0.000 (9 of 24), own −0.018 (16 of 24) | 3.321 | 3.370 | −0.006 (15 of 24), own −0.014 (15 of 24) | 3.478 | 3.507 | −0.024 (15 of 24), own −0.027 (17 of 24) |
| neighbours, deliberating always, dwelling where surprised | 3.057 | 3.120 | −0.031 (20 of 24), own −0.041 (22 of 24) | 3.292 | 3.346 | −0.035 (19 of 24), own −0.038 (19 of 24) | 3.472 | 3.501 | −0.029 (17 of 24), own −0.032 (18 of 24) |
| told | 2.833 | 2.833 |  | 2.865 | 2.865 |  | 2.875 | 2.875 |  |

**With habits.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over the 24 seeds; against the same row without learning from its council: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.036 | 3.036 |  | 3.057 | 3.057 |  | 3.084 | 3.084 |  |
| neighbours | 3.050 | 3.050 |  | 3.245 | 3.245 |  | 3.426 | 3.426 |  |
| neighbours, deliberating | 3.042 | 3.050 |  | 3.237 | 3.245 |  | 3.421 | 3.426 |  |
| neighbours, deliberating, dwelling | 3.037 | 3.044 | −0.005 (16 of 24), own −0.005 (15 of 24) | 3.224 | 3.232 | −0.014 (14 of 24), own −0.013 (14 of 24) | 3.429 | 3.434 | +0.008 (13 of 24), own +0.008 (11 of 24) |
| neighbours, deliberating always | 2.998 | 3.050 |  | 3.207 | 3.245 |  | 3.401 | 3.426 |  |
| neighbours, deliberating always, heeding the council | 3.003 | 3.055 | +0.005 (2 of 24), own +0.005 (3 of 24) | 3.209 | 3.246 | +0.003 (6 of 24), own +0.001 (7 of 24) | 3.405 | 3.432 | +0.004 (9 of 24), own +0.006 (9 of 24) |
| neighbours, deliberating always, heeding itself | 3.009 | 3.060 | +0.011 (2 of 24), own +0.010 (3 of 24) | 3.205 | 3.244 | −0.001 (7 of 24), own −0.001 (8 of 24) | 3.406 | 3.432 | +0.005 (9 of 24), own +0.006 (9 of 24) |
| neighbours, deliberating always, dwelling | 3.007 | 3.043 | +0.009 (10 of 24), own −0.006 (13 of 24) | 3.173 | 3.213 | −0.033 (16 of 24), own −0.032 (17 of 24) | 3.362 | 3.387 | −0.039 (17 of 24), own −0.039 (16 of 24) |
| neighbours, deliberating always, dwelling a letter late | 2.997 | 3.039 | −0.000 (10 of 24), own −0.010 (13 of 24) | 3.185 | 3.227 | −0.021 (17 of 24), own −0.018 (19 of 24) | 3.393 | 3.416 | −0.008 (15 of 24), own −0.010 (14 of 24) |
| neighbours, deliberating always, dwelling where surprised | 2.977 | 3.029 | −0.020 (20 of 24), own −0.021 (20 of 24) | 3.184 | 3.226 | −0.023 (18 of 24), own −0.019 (15 of 24) | 3.361 | 3.389 | −0.040 (16 of 24), own −0.037 (16 of 24) |
| told | 2.780 | 2.780 |  | 2.789 | 2.789 |  | 2.800 | 2.800 |  |

**Predictions: 4 of 5 held; prediction 2 failed.** Over the 4 cases at 16 and 32 kinds; means over the cases are means of the printed differences.

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Always, dwelling: own bits at most −0.015, better in at least 56 of 96 seed pairs | −0.03825, better in 68 of 96 | yes |
| 2 | In own bits, dwelling at least 0.01 better than dwelling a letter late, and than dwelling where surprised | −0.03825 against −0.01725: −0.021; against −0.0315: −0.00675 | no |
| 3 | Always, dwelling: bits given at most −0.015 | −0.034, better in 63 of 96 | yes |
| 4 | In own bits, heeding the council within 0.02 of heeding itself | +0.011 against +0.01175: −0.00075 | yes |
| 5 | Dwelling where surprised learns 0.8 to 1.25 times as many letters twice as dwelling | 2,110,888 against 1,853,521: 1.14 times | yes |

Prediction 2 failed on its second half: dwelling read 0.021 better than dwelling a letter late, but only 0.00675 better than dwelling where surprised, short of 0.01. Practice had −0.0235.

**How much chance moves these numbers**, from the differences seed pair by seed pair on the official books, as if seeds were independent (one standard error, over 96 seed pairs): dwelling against always alone by about 0.0071 bit per letter in own bits and 0.0074 in bits given; dwelling against dwelling a letter late by 0.0062, against dwelling where surprised by 0.0071; heeding the council against heeding itself by 0.0017. The seeds differ much more than in experiment 42: on seeds 1 to 12 alone, dwelling read 0.028 better than always alone in own bits, and 0.007 better than dwelling a letter late; on seeds 13 to 24, 0.049 and 0.036 (computed from the lines seed by seed).

**What it shows:**
- **Learning twice the letters where its council knew better, the reading peer foresaw better by itself.** Learning them twice, it foresaw 0.03825 bit per letter better by itself than the same councils where it learns as alone, better in 68 of 96 seed pairs, about 5.4 standard errors; and the council with it gave odds 0.034 better. With the councils, always dwelling read 0.072 better than the neighbours alone, against 0.038 for always alone.
- **Which letters are learned twice counts.** Learning twice about as many letters, each one letter later, gained 0.01725 in own bits, and dwelling 0.021 more, better than it in 65 of 96 seed pairs (seed by seed, from the lines; 1 equal), about 3.4 standard errors.
- **But the letters that surprised the reading peer most did about as well, without looking at what the council gave.** Learning twice the letters that surprised it by 6.4 bits or more gained 0.0315 in own bits, better in 68 of 96 seed pairs; dwelling was 0.00675 better, about one standard error, better than it in 55 of 96 (seed by seed, from the lines). So it is not shown that what the council knew counts beyond the reading peer's own surprise. At 8 kinds, not predicted, dwelling where surprised read better than dwelling: −0.031 against −0.0175 in own bits, and in bits given −0.0255 against +0.005, where dwelling did not help.
- **Heeding a share of 0.05 of the council read worse, nearly as much as heeding itself.** Both read worse than always alone, +0.011 and +0.01175 in own bits over the 4 cases, better in only 31 and 32 of 96 seed pairs; heeding the council was 0.00075 better than heeding itself, under half a standard error of the mean, but steadily: its own bits were lower in 66 of 96 seed pairs, equal in 15 and higher in 15 (seed by seed, from the lines). So the share of the council may have taught a little (about 0.001 bit per letter, lower in 66 of 96 seed pairs, but under half a standard error on the means, and higher at 16 kinds with habits), far too little to make up for what heeding cost; a possible cause of that cost, the steps towards softer aims, was not measured.
- **At near misses only, dwelling changed little**: −0.003 in own bits against deliberating alone, better in 53 of 96 seed pairs, with 410,682 letters learned twice, about a fifth of always.
- **About the same gain at the start of visits.** Always dwelling read 0.0395 better than always alone at the start of visits, against 0.034 over all letters; dwelling a letter late 0.01725 against 0.01475, dwelling where surprised 0.02725 against 0.03175. In experiment 42 the council's own gain was about twice as large there.
- **Fewer peers.** Rows that learn from the council ended with fewer peers than always alone at 16 and 32 kinds: 33.1 for dwelling on the mean of the lines, 35.2 dwelling a letter late, 35.9 dwelling where surprised, 35.5 heeding, against 37.2. Whether fewer births came from a reading peer that foresees better was not measured.
- **Cost.** No message was added: with councils at every letter, 7.32 to 7.36 messages per letter for the rows that learn from the council at 16 and 32 kinds (means over the 4 cases), against 7.375 for always alone; at near misses, 1.887 for dwelling against 1.915. Learning a letter twice costs the reading peer one more step of learning, counted in the code, not printed: 1,853,521 letters for dwelling in the half scored of the 96 courses at 16 and 32 kinds, about 6.7 % of its 27.6 million letters. With councils at every letter, the seconds of the lines were within 1 % of always alone.
- **Asking all still read better at 16 and 32 kinds, on the means.** Always dwelling read 0.116 to 0.300 bit per letter worse than asking all, against 0.149 to 0.322 for always alone.
- **The answer to the question, here: partly.** Learning twice the letters where its council knew better, the reading peer foresees better by itself: 0.038 bit per letter, for no message more, more than learning as many letters twice one letter later. But its own surprise picked letters about as well, and better at 8 kinds, needing nothing from the council but the moments: so it is not shown that what the council foresaw is what taught. Heeding a share of the council's odds may have taught about 0.001 bit, far less than it cost. Leads, not tested: learning twice the most surprising letters for a peer reading alone, with no council; the two rules together.

### What this does not show

- **Not that the council's knowledge is what taught.** Dwelling where surprised did about as well, and it used no odds from the council. The surprise control was tested only with councils, at the letters read together; whether it helps a peer reading alone was not tested.
- **Not other shares, thresholds or ways.** One share (0.05; 0.02, 0.1 and 0.25 on practice), one threshold of knowing better (0.2 bit; 0.05, 0.1 and 0.5 on practice), one threshold of surprise (6.4 bits); learning a letter twice, not three times or with a larger step.
- **Not why.** Why heeding read worse, why the gain was smaller at 8 kinds, why fewer peers were born, and how much of the gain comes from other decisions that changed, were not measured.
- **Not the cost in time.** The second steps of learning are counted in the code, not printed; the seconds of lines run many at once are only a rough guide.
- **Not many machines, nor thousands of peers.** At most 64 peers in one program, with no delay.
- **Not many languages.** As in experiments 39 to 42, the kinds are ciphers of 8 books.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24 caffeinate -i cargo run --release --example neighbours -- target/texts official 43   # about 2 hours (7,149 s); caffeinate keeps the Mac awake
SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 43   # the practice the predictions come from
HEEDS=0.1 DWELLS=0.2 ONLY=deliberating SEEDS=7,8,9 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 43   # a setting tried (also 0.05 and 0.05, 0.02 and 0.5)
SURPRISED=6 ONLY=surprised SEEDS=7 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 43   # a threshold of surprise tried (also 7 and 8)
SEEDS=7,8,9 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 43   # every row, on the seeds of the settings
```

`HEEDS`, `DWELLS` and `SURPRISED` must not be set for the official run: its first line ends "heeds 0.05 of the council, or dwells on letters the council knew 0.2 bits better, or 6.4 bits surprising". The summary is printed at the end only.

## 44. Does a peer reading alone read better when it learns twice the letters that surprised it most?

*Predictions written on 1 January 2027, before the official books were read for this experiment. They were revised the same day after a review, still before: the first text is in commit ee7413d.* The review found no wrong number and no bug that changes results, but:
- **A near preview had been missed**: experiment 43's dwelling where surprised used the same rule, at 6.4 bits, on these official books and seeds, and the reading peer's own bits do not depend on its council. It gained 0.0315 in own bits there, in 68 of 96 seed pairs. Prediction 1 was written knowing that.
- **The late control does not learn as many letters twice**, but 1.11 to 1.24 times as many in each case on practice; and many of them may have surprised it too. That share is now counted and printed.
- **Nothing checked that drawn letters stay about as many** on the official books: it is now prediction 7, as experiment 43's prediction 5.
- **Prediction 2's title** claimed that surprise picks the letters, though the letter after did about as well; **prediction 6's band** of 0.04 was about 70 % of relearning's practice gain. Prediction 2 is retitled, and prediction 6 is at 0.025 with a plain title.
- Smaller points: the draws of the drawn control are the same in every course; some figures were seed by seed where the text said printed; the rows with no council printed empty lines on the letters read together (now left out); the first line and the commands of the settings tried were incomplete.

What changed, before any official book was read with these rows: the wording above, prediction 6 at 0.025, prediction 7, a count of the letters learned twice that had themselves surprised it, the empty lines left out, and the chat's default threshold at 5 bits. These change no number: practice seed 10 at 8 kinds, every seed line and own line the same.

### Question

In experiment 43, within a council, the reading peer foresaw better by itself when it learned twice the letters where the council knew better, but about as well when it learned twice the letters that surprised it most, which needs nothing from the council. Does that help a peer reading alone, with no council and no message more?

### Setup

Everything is as in experiments 42 and 43 (`examples/neighbours`, run with `44` as third argument): the same books in ciphers, courses and settings. What changes is a rule for the reading peer, with or without a council (`relearns`, `relearns_late` and `relearns_drawn` in `Asking`):
- **relearning**: it learns twice, at the same place, each letter that surprised it by at least 5 bits (its own surprise, before it learns the letter; a reader that knows nothing gives 5.43 bits);
- **relearning a letter late**, a control: it learns twice the letter after each such letter instead, at nearly the same moments; about as many letters, 1.11 to 1.24 times as many in each case on practice (a possible cause, not measured: it never learns the surprising letters twice, so more letters go on surprising it). The letters it learns twice that had themselves surprised it by 5 bits are counted (on one practice case, seed 10 at 8 kinds at random, 5,816 of 20,444);
- **relearning drawn letters**, a control: it learns twice each letter with a chance of 0.23, drawn whatever its surprise: about as many letters, not chosen. The draws are the same in every course (the same places in the course, not the same letters), so the spread across seeds leaves out the spread of the draws;
- **relearning every letter**, a control: it learns every letter twice. Is it surprise that counts, or learning more?

It differs from experiment 41's rehearsal, which learned the 500 letters compared again at near misses only; here a letter is learned twice at once, at any moment. As in experiment 43, the reading peer now learns otherwise, so later surprises, comparisons, hand-overs and births change, and rows spread much from seed to seed.

**Rows**: all; neighbours; neighbours, relearning; neighbours, relearning a letter late; neighbours, relearning drawn letters; neighbours, relearning every letter; all, relearning; neighbours, deliberating always; neighbours, deliberating always, relearning; neighbours, deliberating always, dwelling (as in experiment 43, 0.2 bit); told. All, neighbours, deliberating always and told are as in experiment 42, and deliberating always, dwelling as in experiment 43.

**Measures**, on the half scored, as in experiment 43: bits per letter given; own bits, what the reading peer itself expected (for a peer with no council, the same); both against the same row without learning twice (neighbours, all, or deliberating always), seed by seed; letters learned twice, and how many of them had themselves surprised it by 5 bits; the start of visits; peers at the end.

**Cost.** Learning a letter twice costs the reading peer one more step of learning, counted in the code, not printed. No message is added.

| Given | Learned |
|---|---|
| How much surprise makes a peer learn a letter twice (5 bits) | What each peer expects, as before, learning the letters that surprised it twice |

**Where the numbers come from:**
- **The threshold of surprise**, on seeds 7 to 9 at 16 and 32 kinds, against neighbours alone, from the lines seed by seed: 3, 4, 5, 6.4 and 8 bits read 0.16683, 0.13317, 0.11425, 0.0345 and 0.01567 bit per letter better, better in 12, 11, 11, 10 and 9 of 12 seed pairs, learning 1,742,412, 1,274,517, 788,583, 260,636 and 35,980 letters twice (of 3,456,000 in the halves scored). Learning the letter after instead read about as well: 0.15567, 0.12683, 0.11625, 0.04 and 0.00942 better. Learning every letter twice read 0.18417 better, in 12 of 12.
- **Drawn letters**: with a chance of 0.05, 172,566 letters learned twice, 0.00683 better (7 of 12); with 0.23, 793,494 letters, about as many as at 5 bits, 0.0405 better (8 of 12), against 0.11425 for the letters that surprised it by 5 bits.
- **5 bits was kept**: about a quarter of the letters (23 %), so that drawn letters can be matched, with a gain per letter learned twice larger than at 3 or 4 bits (smaller than at 8 bits, where few letters are learned twice); lower thresholds gained more with more letters, and every letter most.
- **With a council** (deliberating always), at 5 bits on the same seeds: the reading peer's own bits are exactly those of neighbours, relearning, since its surprise, and so what it learns, does not depend on the council; the council then gave odds 0.04008 better than relearning alone, in 12 of 12, about what it gives without relearning (0.03642).
- **Predictions**, written from practice on seeds 10 to 12, never read before by these rows (`SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 44`).
- **Official books**: the 8 official books of experiments 39 to 43, **24 seeds, 1 to 24**, as in experiment 43, so that the rows as there can be checked line by line. **A near preview**: experiment 43's dwelling where surprised learned twice, in its councils, the letters that surprised the reading peer by 6.4 bits, on these books and seeds; since its own surprise does not depend on the council, its own bits are nearly those a peer alone would have had with the same rule (it learned twice only while a council sat: 261,389 letters on seeds 7 to 9 at 16 and 32 kinds, against 260,636 alone at 6.4 bits), and they were 0.0315 better than always alone, in 68 of 96 seed pairs. The rule at 5 bits, peers with no council, asking all, and the late, drawn and every-letter controls have not read these books. Only the lengths of the books were used otherwise, in experiment 43: no part of a book is visited twice in the 144 courses.
- **Why 24 seeds**: on practice (seeds 10 to 12), the differences seed pair by seed pair spread with a standard deviation of 0.0945 for relearning against neighbours, 0.0675 for every letter against neighbours, 0.0575 for relearning against drawn letters, 0.073 for every letter against relearning, 0.098 for relearning against a letter late, and 0.018 for the council's odds against relearning alone. With 96 seed pairs, a mean over the 4 cases moves by about 0.019, 0.014, 0.012, 0.015, 0.020 and 0.004 by chance (twice the standard deviation over the root of 96; a rough guide). The two practices also differed much: relearning read 0.11425 better than neighbours on seeds 7 to 9, 0.05775 on seeds 10 to 12.

**On practice:**

**At random.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over seeds 10 to 12; against the same row without learning twice: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.070 | 3.070 |  | 3.192 | 3.192 |  | 3.161 | 3.161 |  |
| neighbours | 3.065 | 3.065 |  | 3.379 | 3.379 |  | 3.448 | 3.448 |  |
| neighbours, relearning | 2.990 | 2.990 | −0.075 (3 of 3), own −0.075 (3 of 3) | 3.329 | 3.329 | −0.050 (2 of 3), own −0.050 (2 of 3) | 3.365 | 3.365 | −0.083 (3 of 3), own −0.083 (3 of 3) |
| neighbours, relearning a letter late | 3.045 | 3.045 | −0.020 (2 of 3), own −0.020 (2 of 3) | 3.334 | 3.334 | −0.044 (2 of 3), own −0.044 (2 of 3) | 3.345 | 3.345 | −0.103 (3 of 3), own −0.103 (3 of 3) |
| neighbours, relearning drawn letters | 3.057 | 3.057 | −0.008 (3 of 3), own −0.008 (3 of 3) | 3.400 | 3.400 | +0.021 (2 of 3), own +0.021 (2 of 3) | 3.450 | 3.450 | +0.002 (1 of 3), own +0.002 (1 of 3) |
| neighbours, relearning every letter | 3.006 | 3.006 | −0.058 (3 of 3), own −0.058 (3 of 3) | 3.229 | 3.229 | −0.150 (3 of 3), own −0.150 (3 of 3) | 3.300 | 3.300 | −0.148 (3 of 3), own −0.148 (3 of 3) |
| all, relearning | 2.996 | 2.996 | −0.074 (3 of 3), own −0.074 (3 of 3) | 3.124 | 3.124 | −0.068 (3 of 3), own −0.068 (3 of 3) | 3.061 | 3.061 | −0.100 (3 of 3), own −0.100 (3 of 3) |
| neighbours, deliberating always | 3.008 | 3.065 |  | 3.327 | 3.379 |  | 3.425 | 3.448 |  |
| neighbours, deliberating always, relearning | 2.919 | 2.990 | −0.088 (3 of 3), own −0.075 (3 of 3) | 3.281 | 3.329 | −0.046 (2 of 3), own −0.050 (2 of 3) | 3.338 | 3.365 | −0.087 (3 of 3), own −0.083 (3 of 3) |
| neighbours, deliberating always, dwelling | 3.050 | 3.078 | +0.042 (0 of 3), own +0.013 (2 of 3) | 3.299 | 3.358 | −0.029 (1 of 3), own −0.020 (1 of 3) | 3.395 | 3.414 | −0.030 (2 of 3), own −0.033 (2 of 3) |
| told | 2.795 | 2.795 |  | 2.871 | 2.871 |  | 2.840 | 2.840 |  |

**With habits.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over seeds 10 to 12; against the same row without learning twice: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.029 | 3.029 |  | 3.045 | 3.045 |  | 3.087 | 3.087 |  |
| neighbours | 3.146 | 3.146 |  | 3.195 | 3.195 |  | 3.431 | 3.431 |  |
| neighbours, relearning | 2.999 | 2.999 | −0.148 (3 of 3), own −0.148 (3 of 3) | 3.162 | 3.162 | −0.033 (2 of 3), own −0.033 (2 of 3) | 3.366 | 3.366 | −0.065 (3 of 3), own −0.065 (3 of 3) |
| neighbours, relearning a letter late | 2.972 | 2.972 | −0.175 (3 of 3), own −0.175 (3 of 3) | 3.281 | 3.281 | +0.086 (0 of 3), own +0.086 (0 of 3) | 3.336 | 3.336 | −0.095 (3 of 3), own −0.095 (3 of 3) |
| neighbours, relearning drawn letters | 3.047 | 3.047 | −0.099 (2 of 3), own −0.099 (2 of 3) | 3.195 | 3.195 | −0.000 (2 of 3), own −0.000 (2 of 3) | 3.414 | 3.414 | −0.017 (2 of 3), own −0.017 (2 of 3) |
| neighbours, relearning every letter | 2.993 | 2.993 | −0.153 (3 of 3), own −0.153 (3 of 3) | 3.111 | 3.111 | −0.084 (3 of 3), own −0.084 (3 of 3) | 3.256 | 3.256 | −0.175 (3 of 3), own −0.175 (3 of 3) |
| all, relearning | 2.956 | 2.956 | −0.073 (3 of 3), own −0.073 (3 of 3) | 2.983 | 2.983 | −0.062 (3 of 3), own −0.062 (3 of 3) | 2.997 | 2.997 | −0.090 (3 of 3), own −0.090 (3 of 3) |
| neighbours, deliberating always | 3.104 | 3.146 |  | 3.131 | 3.195 |  | 3.408 | 3.431 |  |
| neighbours, deliberating always, relearning | 2.945 | 2.999 | −0.159 (3 of 3), own −0.148 (3 of 3) | 3.114 | 3.162 | −0.016 (2 of 3), own −0.033 (2 of 3) | 3.338 | 3.366 | −0.070 (3 of 3), own −0.065 (3 of 3) |
| neighbours, deliberating always, dwelling | 3.037 | 3.082 | −0.067 (2 of 3), own −0.064 (2 of 3) | 3.131 | 3.185 | +0.000 (2 of 3), own −0.010 (2 of 3) | 3.335 | 3.356 | −0.072 (3 of 3), own −0.075 (3 of 3) |
| told | 2.779 | 2.779 |  | 2.765 | 2.765 |  | 2.794 | 2.794 |  |

Over the 4 cases at 16 and 32 kinds (the mean of the printed case means; seed pairs where the row read better, as printed), seeds 10 to 12, and in brackets seeds 7 to 9 (from the lines seed by seed):
- **relearning**: −0.05775 against neighbours, better in 10 of 12 seed pairs (−0.11425, 11 of 12);
- **relearning a letter late**: −0.039, 8 of 12 (−0.11625, 12 of 12); so relearning read 0.01875 better than it (better in only 5 of 12 seed pairs, seed by seed; on seeds 7 to 9, 0.002 worse);
- **relearning drawn letters**: +0.0015, 7 of 12 (−0.0405, 8 of 12); so relearning read 0.059 better, in 10 of 12 (0.074);
- **relearning every letter**: −0.13925, 12 of 12 (−0.18417, 12 of 12); so it read 0.082 better than relearning, in 10 of 12 (0.070);
- **all, relearning**: −0.080 against all, 12 of 12 (−0.08033, 12 of 12);
- **deliberating always, relearning**: its own bits are those of neighbours, relearning; its odds given were 0.03775 better than neighbours, relearning, on the printed bits (in 12 of 12 seed pairs, seed by seed; on seeds 7 to 9, 0.040, 12 of 12), as the council alone gave 0.04025 better than neighbours (0.036).

Letters learned twice on seeds 10 to 12, summed over the 4 cases: relearning 798,512, a letter late 908,344, drawn letters 793,494, every letter 3,456,000 (all the letters of the halves scored). At 8 kinds, not predicted: relearning −0.1115, every letter −0.1055, drawn letters −0.0535.

Rows as in experiment 43 read exactly as there on practice: 90 of 90 lines, seeds 10 to 12 at 8, 16 and 32 kinds.

### Predictions

**Checks, not predictions:**
- Rows as in experiment 43 (all, neighbours, deliberating always, deliberating always, dwelling, told) read exactly as there, on all 24 seeds: the same peers, bits, messages, peers kept and found, end, median, peers asked, comparisons, GB, own bits and letters learned twice, in every line.
- The own bits of deliberating always, relearning are the bits of neighbours, relearning, in every line; the own bits of rows with no council are their bits.
- Relearning every letter learns twice all the letters of the half scored. No part of a book is visited twice in a course ("again 0").

**Predictions**, on the 8 official books, 24 seeds, at 16 and 32 kinds. A case's difference is the mean over the 24 seeds of a row's bits minus those of the same row without learning twice, as printed ("own against" for own bits; for rows with no council, own bits are the bits). **Over the cases** means the mean of these printed differences over the 4 cases (16 and 32 kinds, at random and with habits); seed pairs are those printed as "lower in" on the line of the measure, 96 over the 4 cases. A contrast between two rows is the difference of their means over the cases. A bound counts as within it; a printed mean of 0.000 does not count as below 0.
1. **A peer reading alone foresees better when it learns twice the letters that surprised it.** Neighbours, relearning: own bits over the cases at most −0.02 against neighbours, better in at least 56 of the 96 seed pairs.
2. **Surprise picks when to learn twice.** Relearning is at least 0.02 better than relearning drawn letters, which learns about as many letters twice. This would show that letters learned twice at surprising moments help more than letters drawn, not that the surprising letter itself is what counts (see prediction 6).
3. **But learning more counts more.** Relearning every letter is at least 0.03 better than relearning.
4. **The council still adds to it.** Deliberating always, relearning gives odds at least 0.02 better than neighbours, relearning: the mean over the 4 cases of the difference of their printed bits.
5. **It helps when asking all too.** All, relearning: bits over the cases at most −0.02 against all.
6. **Relearning a letter late reads about as relearning.** In own bits, relearning a letter late is within 0.025 of relearning. This would show that learning the surprising letter itself, rather than the one after, changes the gain by at most 0.025, not that it changes nothing; and the late control learns 1.1 to 1.2 times as many letters twice, about a quarter of them surprising too (28 % on one practice case). The bound lies within chance of the practice difference (0.019, with about 0.020 by chance), so a failure would say little.
7. **Drawn letters stay about as many.** Summed over the 4 cases and 24 seeds, relearning drawn letters learns 0.8 to 1.25 times as many letters twice as relearning. The same ratio for relearning a letter late is reported. Since the draws are the same in every course, the drawn total is known before the run (6,347,952 letters, 24 times that of one seed); this tests relearning's count.

Not predicted, but reported: 8 kinds; each case alone; the start of visits; peers at the end; dwelling against relearning.

### Results

**The run.** The 8 official books, 24 seeds, 11 rows each for 8, 16 and 32 kinds, read in 8,603 s on 18 cores (`target/neighbours-44.html`), the machine kept awake. The first line printed was "experiment 44: the reading peer learns twice the letters that surprised it by 5 bits or more, or letters drawn with a chance of 0.23; councils at every letter with 0.001 of the voices spread evenly, dwelling on letters the council knew 0.2 bits better"

**The checks held:**
- All 720 lines of the rows as in experiment 43 (all, neighbours, deliberating always, deliberating always, dwelling, told), seeds 1 to 24, are the same as in experiment 43's official run: peers, bits, messages, peers kept and found, end, median, peers asked, comparisons, GB, own bits and letters learned twice, the seconds aside.
- In all 144 lines of deliberating always, relearning, its own bits are the bits of neighbours, relearning; in all 1,008 lines of rows with no council, own bits are the bits.
- Relearning every letter learned twice all the letters of the half scored in each of its 144 lines (96,000, 192,000 and 384,000 at 8, 16 and 32 kinds). No part of a book was visited twice in any of the 1,584 lines ("again 0").

**At random.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over the 24 seeds; against the same row without learning twice: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.122 | 3.122 |  | 3.164 | 3.164 |  | 3.179 | 3.179 |  |
| neighbours | 3.161 | 3.161 |  | 3.384 | 3.384 |  | 3.533 | 3.533 |  |
| neighbours, relearning | 3.077 | 3.077 | −0.083 (22 of 24), own −0.083 (22 of 24) | 3.278 | 3.278 | −0.106 (23 of 24), own −0.106 (23 of 24) | 3.454 | 3.454 | −0.080 (23 of 24), own −0.080 (23 of 24) |
| neighbours, relearning a letter late | 3.087 | 3.087 | −0.074 (21 of 24), own −0.074 (21 of 24) | 3.269 | 3.269 | −0.115 (23 of 24), own −0.115 (23 of 24) | 3.433 | 3.433 | −0.101 (24 of 24), own −0.101 (24 of 24) |
| neighbours, relearning drawn letters | 3.112 | 3.112 | −0.049 (21 of 24), own −0.049 (21 of 24) | 3.337 | 3.337 | −0.047 (16 of 24), own −0.047 (16 of 24) | 3.506 | 3.506 | −0.028 (16 of 24), own −0.028 (16 of 24) |
| neighbours, relearning every letter | 3.041 | 3.041 | −0.120 (24 of 24), own −0.120 (24 of 24) | 3.221 | 3.221 | −0.163 (24 of 24), own −0.163 (24 of 24) | 3.344 | 3.344 | −0.189 (24 of 24), own −0.189 (24 of 24) |
| all, relearning | 3.040 | 3.040 | −0.082 (24 of 24), own −0.082 (24 of 24) | 3.090 | 3.090 | −0.074 (24 of 24), own −0.074 (24 of 24) | 3.100 | 3.100 | −0.079 (24 of 24), own −0.079 (24 of 24) |
| neighbours, deliberating always | 3.088 | 3.161 |  | 3.326 | 3.384 |  | 3.502 | 3.533 |  |
| neighbours, deliberating always, relearning | 3.011 | 3.077 | −0.076 (22 of 24), own −0.083 (22 of 24) | 3.222 | 3.278 | −0.104 (23 of 24), own −0.106 (23 of 24) | 3.425 | 3.454 | −0.077 (22 of 24), own −0.080 (23 of 24) |
| neighbours, deliberating always, dwelling | 3.089 | 3.132 | +0.001 (11 of 24), own −0.029 (15 of 24) | 3.285 | 3.331 | −0.042 (16 of 24), own −0.053 (18 of 24) | 3.479 | 3.504 | −0.022 (14 of 24), own −0.029 (17 of 24) |
| told | 2.833 | 2.833 |  | 2.865 | 2.865 |  | 2.875 | 2.875 |  |

**With habits.** Bits per letter given, then bits of what the reading peer itself expected (own), mean over the 24 seeds; against the same row without learning twice: mean of the bits given, with the seed pairs where they were lower, then the same for own bits.

| Peers | 8 kinds: bits | own | against | 16 kinds: bits | own | against | 32 kinds: bits | own | against |
|---|---|---|---|---|---|---|---|---|---|
| all | 3.036 | 3.036 |  | 3.057 | 3.057 |  | 3.084 | 3.084 |  |
| neighbours | 3.050 | 3.050 |  | 3.245 | 3.245 |  | 3.426 | 3.426 |  |
| neighbours, relearning | 2.989 | 2.989 | −0.061 (23 of 24), own −0.061 (23 of 24) | 3.154 | 3.154 | −0.091 (20 of 24), own −0.091 (20 of 24) | 3.352 | 3.352 | −0.074 (21 of 24), own −0.074 (21 of 24) |
| neighbours, relearning a letter late | 2.977 | 2.977 | −0.073 (24 of 24), own −0.073 (24 of 24) | 3.182 | 3.182 | −0.063 (19 of 24), own −0.063 (19 of 24) | 3.338 | 3.338 | −0.088 (22 of 24), own −0.088 (22 of 24) |
| neighbours, relearning drawn letters | 3.013 | 3.013 | −0.037 (21 of 24), own −0.037 (21 of 24) | 3.218 | 3.218 | −0.027 (17 of 24), own −0.027 (17 of 24) | 3.392 | 3.392 | −0.034 (15 of 24), own −0.034 (15 of 24) |
| neighbours, relearning every letter | 2.947 | 2.947 | −0.102 (23 of 24), own −0.102 (23 of 24) | 3.116 | 3.116 | −0.129 (23 of 24), own −0.129 (23 of 24) | 3.267 | 3.267 | −0.159 (24 of 24), own −0.159 (24 of 24) |
| all, relearning | 2.962 | 2.962 | −0.074 (24 of 24), own −0.074 (24 of 24) | 2.986 | 2.986 | −0.072 (24 of 24), own −0.072 (24 of 24) | 3.007 | 3.007 | −0.077 (24 of 24), own −0.077 (24 of 24) |
| neighbours, deliberating always | 2.998 | 3.050 |  | 3.207 | 3.245 |  | 3.401 | 3.426 |  |
| neighbours, deliberating always, relearning | 2.930 | 2.989 | −0.067 (24 of 24), own −0.061 (23 of 24) | 3.107 | 3.154 | −0.100 (22 of 24), own −0.091 (20 of 24) | 3.326 | 3.352 | −0.075 (23 of 24), own −0.074 (21 of 24) |
| neighbours, deliberating always, dwelling | 3.007 | 3.043 | +0.009 (10 of 24), own −0.006 (13 of 24) | 3.173 | 3.213 | −0.033 (16 of 24), own −0.032 (17 of 24) | 3.362 | 3.387 | −0.039 (17 of 24), own −0.039 (16 of 24) |
| told | 2.780 | 2.780 |  | 2.789 | 2.789 |  | 2.800 | 2.800 |  |

**Predictions: all 7 held.** Over the 4 cases at 16 and 32 kinds; means over the cases are means of the printed differences.

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Relearning: own bits at most −0.02 against neighbours, better in at least 56 of 96 seed pairs | −0.08775, better in 87 of 96 | yes |
| 2 | Relearning at least 0.02 better than relearning drawn letters | −0.08775 against −0.034: −0.05375 | yes |
| 3 | Relearning every letter at least 0.03 better than relearning | −0.160 against −0.08775: −0.07225 | yes |
| 4 | Deliberating always, relearning: bits given at least 0.02 better than neighbours, relearning | −0.0395 | yes |
| 5 | All, relearning: bits at most −0.02 against all | −0.0755, better in 96 of 96 | yes |
| 6 | In own bits, relearning a letter late within 0.025 of relearning | −0.09175 against −0.08775: −0.004 | yes |
| 7 | Relearning drawn letters learns 0.8 to 1.25 times as many letters twice as relearning | 6,347,952 against 6,470,011: 0.98 times | yes |

The drawn total was the one known before the run. Relearning a letter late learned 7,300,247 letters twice, 1.13 times as many as relearning; 2,482,479 of them (34 %) had themselves surprised it by 5 bits.

**How much chance moves these numbers**, from the differences seed pair by seed pair on the official books, as if seeds were independent (one standard error, over 96 seed pairs): relearning against neighbours by about 0.0072 bit per letter; against drawn letters by 0.0071; every letter against relearning by 0.0066; a letter late against relearning by 0.0061; the council's odds against relearning alone by 0.0018; all, relearning against all by 0.0025.

**What it shows:**
- **A peer reading alone foresaw better when it learned twice the letters that surprised it.** Learning twice each letter that surprised it by 5 bits or more, it read 0.08775 bit per letter better than alone, better in 87 of 96 seed pairs, about 12 standard errors; at each of the 4 cases by 0.074 to 0.106 (16 and 32 kinds), and by 0.072 at 8 kinds. It learned 6,470,011 letters twice, 23 % of the 27,648,000 letters of the halves scored.
- **Surprising moments helped more than drawn ones.** Learning twice about as many letters drawn at random gained 0.034, better than alone in 64 of 96 seed pairs; relearning was 0.05375 better than it, better in 78 of 96 seed pairs (1 equal; seed by seed, from the lines), about 7.6 standard errors (leaving out the spread of the draws, the same in every course). On practice, seeds 10 to 12, drawn letters had gained nothing (+0.0015), and 0.0405 on seeds 7 to 9.
- **But not the surprising letter itself: the letter after did as well.** Learning twice the letter after each surprising letter gained 0.09175, 0.004 more than relearning, under one standard error; it read better than relearning in 43 of 96 seed pairs, worse in 53. It learned 1.13 times as many letters twice, a third of them surprising too. So here the exact letter was not needed: learning twice near the moments of surprise did as well.
- **Learning every letter twice read better still, but gained less for each letter learned twice.** It read 0.160 better than alone, better in 95 of 96 seed pairs, and 0.07225 better than relearning, better in 85 of 96 (about 11 standard errors), for 4.3 times as many letters learned twice. For each million letters learned twice (summed over the 96 lines of the 4 cases), the gain over the 4 cases: 0.0136 bit per letter for relearning, 0.0126 a letter late, 0.0058 every letter, 0.0054 drawn letters. Learning every letter twice may act like a faster learner; whether a larger step of learning once would do as well was not tested.
- **The council still added as much.** With councils at every letter, relearning gave odds 0.0395 better than relearning alone, better in 96 of 96 seed pairs, as the council alone gave 0.03825 better than neighbours: the two gains added up. And relearning read 0.049 better in own bits than experiment 43's dwelling, which learns twice where the council knew better (better in 74 of 96 seed pairs), learning 3.5 times as many letters twice.
- **Asking all gained as much.** All, relearning read 0.0755 better than all, better in 96 of 96 seed pairs. Asking all still read better at 16 and 32 kinds, on the means: relearning read 0.097 to 0.274 bit per letter worse than asking all, every letter 0.056 to 0.184 worse, against 0.188 to 0.354 for neighbours alone.
- **About the same gain at the start of visits.** Relearning read 0.0765 better than alone at the start of visits, against 0.08775 over all letters; every letter 0.14625 against 0.160; drawn letters 0.03075 against 0.034.
- **More peers.** Rows that learn twice ended with more peers than alone at 16 and 32 kinds, on the mean of the lines: 39.7 for relearning, 42.4 a letter late, 41.2 drawn letters, 46.9 every letter, against 37.2; and 37.6 for all, relearning against 34.7. Why was not measured.
- **Cost.** The rule sends no message: 1.3722 messages per letter for relearning at 16 and 32 kinds (means over the 4 cases), against 1.3748 alone. Rows with more peers sent more: 1.517 for every letter, and 11.56 for all, relearning against 10.52 for all (a possible cause, the peers asked, not measured). Each letter learned twice costs one more step of learning, counted in the code, not printed. At 32 kinds a line took 42.9 s for relearning and 51.0 s for every letter, against 38.7 s alone, as a rough guide, many lines running at once; at 16 and 32 kinds the peers held 2.46 GB for relearning and 2.92 GB for every letter, against 2.31 GB alone (means of the lines).
- **The answer to the question, here: yes, with a limit.** A peer reading alone foresees better when it learns twice near the moments that surprised it: 0.088 bit per letter, for a quarter more learning and no message more, and more than learning as many letters drawn. But the letter after the surprise did as well as the surprising letter, and learning every letter twice did better, learning 4.3 times as many letters twice.

### What this does not show

- **Not that the surprising letter itself counts.** The letter after did as well; what the moments share, and why, was not measured.
- **Not that learning twice beats learning once with a larger step.** Learning every letter twice may act as a faster learner; no row learned once with a larger step.
- **Not other thresholds or ways.** One threshold (5 bits; 3, 4, 6.4 and 8 on practice), learning a letter twice, not three times; the draws the same in every course.
- **Not why.** Why more peers were born, why drawn letters gained so differently on the practices, and how much of the gain comes from other decisions that changed, were not measured.
- **Not the cost in time.** The second steps of learning are counted in the code, not printed; the seconds of lines run many at once are only a rough guide.
- **Not better answers in the chat.** The chat now learns this way by default, asking all peers, but its answers were not measured.
- **Not many machines, nor thousands of peers.** At most 64 peers in one program, with no delay.
- **Not many languages.** As in experiments 39 to 43, the kinds are ciphers of 8 books.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
SEEDS=1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24 caffeinate -i cargo run --release --example neighbours -- target/texts official 44   # about 2.4 hours (8,603 s); caffeinate keeps the Mac awake
SEEDS=10,11,12 cargo run --release --example neighbours -- target/texts practice 44   # the practice the predictions come from (887 s)
RELEARNS=6.4 DRAWN=0.05 SEEDS=7,8,9 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 44   # settings tried (also 5 and 8 bits)
RELEARNS=3 DRAWN=0.05 ONLY="neighbours, relearning" SEEDS=7,8,9 KINDS=16,32 cargo run --release --example neighbours -- target/texts practice 44   # lower thresholds tried (also 4; and 5 with DRAWN=0.23)
# The every-letter row was added after the first settings tried (6.4, 5 and 8 bits), and the count of surprising letters after all of them: reruns print those too.
```

`RELEARNS`, `DRAWN`, `VOICE` and `DWELLS` must not be set for the official run: its first line reads "experiment 44: the reading peer learns twice the letters that surprised it by 5 bits or more, or letters drawn with a chance of 0.23; councils at every letter with 0.001 of the voices spread evenly, dwelling on letters the council knew 0.2 bits better". The summary is printed at the end only.

## 45. Does a stage of words in each peer, in texts with spaces as in the chat, foresee letters better and make what SPIN says closer to words?

*Predictions written on 1 January 2027, before the official books were read for this experiment. They were revised the same evening after a review, still before: the first text is in commit 3a9ba4a.* The review found:
- **A told control that was not fair**: it cut after every sign, so ", " made a chunk of a lone space, which then became the word before the next word. The learned cut's edge over it (0.029 bit) came from the signs chosen. A row told to cut after the space alone was added: the learned cut reads 0.008 worse than it, in 32 of 32 courses. Prediction 6 is now against that row.
- **The signs of a stage in each peer can be read** through the reading peer: they are now printed, and prediction 5 is on the row tested. In 4 courses the reading peer also cuts after `x`.
- **Which surprise drives the peers was not said** (see the setup); the seconds of a course were wrong; the settings tried at 200,000 letters were not tagged as such; the first half of prediction 8 did not tell the rows apart, as letters alone also keep the last book's language; the check on seeds could not be read from the output; the claim on the official books was too strong; and the warmth of speech was not the chat page's.

What changed, before any official book was read: the wording, a row (words told after the space), the printing of the signs, predictions 5, 6 and 8, and the checks. The other rows gave the same means on the rehearsal books.

### Question

Experiments 39 to 44 read letters. In the chat, SPIN babbles letter by letter: on the rehearsal books, at warmth 1, about half of the words it says are words of the books it read. Experiment 38 found words in a text without spaces by the rise of surprise, and a second stage that counts chunks read a little better. This is the first step of stacking, letters into words, in texts with spaces as the chat reads them. Can each peer find words by its own surprise, by learning after which signs its surprise is usually higher? If it then counts what follows each word, after the word before, does it foresee better, and does what SPIN says hold more real words, and more pairs of words found in the books?

It does not try to give words a meaning, nor to stack a third stage.

### Setup

- **Courses**: two books, one French and one English, 150,000 letters each, as the chat reads them (`examples/stacking`). Each French book is paired with each English book, in both orders: 32 courses of 4 French and 4 English books. The last 75,000 letters of each book are scored, each letter before it is learned; a course's bits are the mean of its two books.
- **Peers**: as in the chat: they ask all, and learn twice the letters that surprised them by 5 bits (experiment 44); each peer reads with a body.
- **The stage of words** (`Words` in `src/texts/words.rs`, as in experiment 38) sits over the letters of a peer. It cuts what it reads into chunks, keeps a cell for each chunk met twice, and counts what follows the letters of the chunk begun, alone and after the cell before; it corrects the odds of the letters under it with these counts. A chunk keeps the sign after which it was cut.
- **A new way to cut, learned** (`Chunking::Usual`): the stage sums the surprise of the letters under it after each sign, from the letters it learns only. A sign cuts when the surprise after it is on average more than 1 bit higher than after all signs, once 50 letters were learned after it. It does not know which sign is a space: it learns it as it reads, and keeps learning. A cut after a sign is known as soon as the sign is read, so the next letter is expected as the first of a word.
- **Settings** (`STACKING`, `USUALLY`): cells born at 2 meetings, chunks of at most 16 letters, a discount of 0.6 on counts, 1 bit above the usual.
- **In each peer, born new**: each peer has its own stage, and a new peer is born new rather than as a copy of the reading peer (`copies` off), so that it keeps its own words. Born as a copy, a new peer is a clone of the reading peer, its words included. With a stage in each peer, the reading peer's surprise is that of its corrected odds: it decides which letters are learned twice, when peers compare, hand over and give birth. With one stage over all peers, the peers' surprise is that of their letters, and the stage only corrects the odds given.
- **Speaking**: after each course, SPIN draws 3,000 letters from a copy that learns nothing, at warmth 1, the default of the chat's completions (the chat page starts at 0.7). A word is a run of letters, the apostrophe kept inside; the first and last words are left out. Measures of what it says: **real words**, the share of words said that are words of the two books; **pairs seen**, the share of two words said in a row that follow each other somewhere in the two books; **last book**, of the words said that are words of only one of the books, the share from the book read last.

**Rows**:
- letters alone, born as copies: the chat before this experiment;
- words in each peer, born new: the way tested;
- words in each peer, not the word before, born new: counts after the letters of the word begun only, not after the word before (`before` off): is it the stacking, one word after another, that counts?
- words told after the space in each peer, born new: cut after the space, told: how good the learned cut is;
- words told after spaces and signs in each peer, born new: cut after the space, the full stop, the comma and the apostrophe, told;
- words at random in each peer, born new: cut before a letter with a chance of 0.18, about as often as the learned cut;
- counts of 5 letters in each peer, born new: counts over the last 5 letters, with no words: is it words, or only more counts?
- words over all peers, born as copies: one stage over all of SPIN, not in each peer;
- words in each peer, born as copies;
- letters alone, born new.

**Measures**: bits per letter, against letters alone born as copies, course by course (32 course pairs); real words, pairs seen and last book, the same way; the signs after which the reading peer's stage, or the stage over all peers, cuts at the end of each course; for the stage over all peers, where it cut against where words begin, after a space or a sign (F1, as in experiment 38; a letter after an apostrophe counts as a start there, while speech keeps the apostrophe inside a word); peers at the end, numbers held, seconds.

**Cost.** A stage counts what follows each chunk: on practice the peers with words held about a third more numbers. No message is added.

| Given | Learned |
|---|---|
| A stage of words, born with each peer; counting what follows chunks; 1 bit above the usual | After which signs to cut, the words, what follows each after the word before |

**Where the numbers come from**, on the practice books (4791, 12993, 2852, 1874; 8 courses):
- **At 200,000 letters a book, with an earlier version of this example** (one stage over all peers, a discount of 0.8, and other rows; its outputs were lost when the machine stopped, so these numbers cannot be rerun line for line):
  - experiment 38's rule on texts with spaces barely helped: cut where surprise rises by 2 bits, the stage read 0.020 bit per letter better than letters alone (F1 0.617), and 62 % of words said were real words against 61 % without it;
  - the learned cut found the space: in 8 of 8 courses it cut after the space and nothing else (F1 0.978), and read 0.286 better. At 0.5 bit above the usual it also cut after other signs (F1 0.952) and read 0.266 better; at 1.5 bits 0.281; at 2 and 3 bits no sign cut;
  - discounts of 0.5, 0.6, 0.7, 0.8 and 0.9 read 0.291, 0.296, 0.295, 0.286 and 0.267 better, with 92, 91, 91, 89 and 89 % of real words said; cells born at 1 or 3 meetings 0.293 and 0.281 (at 0.8), born at 1 with 0.7 0.302; chunks of at most 12 or 21 letters 0.276 and 0.287. 0.6 was kept, between the bits and what it says.
- **At 150,000 letters a book, with the present code** (`target/exp45/practice.txt` holds that run with earlier row names, and without the row told after the space):
  - one stage over all peers mixed the languages: of the words said that belong to one book only, 53 % were from the book read last, against 97 % for letters alone;
  - a stage in each peer did the same while peers were born as copies (53 %), and gave 99.9 % from the last book when they were born new;
  - words in each peer, born new, read 0.340 better than letters alone, with 89.9 % of real words said against 54.3 %, and 49.6 % of pairs seen against 12.1 %.
- **Rehearsal books**: 799, 5126, 15059, 12783 (French) and 2097, 3289, 479, 778 (English), 32 courses; the predictions are written from them.
- **Official books**: the official books of experiment 32, 800, 4548, 15058, 15057 (French) and 139, 903, 113, 146 (English), 32 courses. Peers of letters read courses of these books in experiments 32 and 33, of other lengths; none with a stage of words, nor 150,000 letters of each in both orders.
- **Why 32 courses**: on the rehearsal books, the differences course by course spread with a standard deviation of 0.0176 bit for words against letters alone, 2.9 points of real words and 3.6 of pairs seen; 0.0157 bit and 3.3 points of pairs for words against not the word before; 0.0116 against words told after the space; 0.0135 against counts of 5 letters. Over 32 courses, a mean moves by about 0.006, 1.0 and 1.3, 0.006 and 1.2, 0.004 and 0.005 by chance (twice the standard deviation over the root of 32; a rough guide; the courses share books, so they are not independent).

**On the rehearsal books:**

Mean over the 32 courses of the rehearsal books; against letters alone, born as copies: the mean difference course by course, and the courses where the row did better (fewer bits, more real words, more pairs seen).

| Row | Bits | against | Real words | against | Pairs seen | against | Last book | Peers at the end | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| letters alone, born as copies | 2.283 |  | 54.5 % |  | 11.9 % |  | 96.9 % | 1.91 | 23.7 M |
| words in each peer, born new | 1.946 | −0.337 (32 of 32) | 90.6 % | +36.1 points (32 of 32) | 49.7 % | +37.8 points (32 of 32) | 96.6 % | 1.94 | 32.3 M |
| words in each peer, not the word before, born new | 2.095 | −0.188 (32 of 32) | 88.4 % | +33.8 points (32 of 32) | 14.7 % | +2.8 points (27 of 32) | 98.1 % | 1.97 | 25.3 M |
| words told after the space in each peer, born new | 1.937 | −0.345 (32 of 32) | 90.7 % | +36.2 points (32 of 32) | 49.6 % | +37.8 points (32 of 32) | 99.9 % | 2.00 | 32.8 M |
| words told after spaces and signs in each peer, born new | 1.975 | −0.308 (32 of 32) | 91.4 % | +36.9 points (32 of 32) | 47.9 % | +36.0 points (32 of 32) | 99.9 % | 2.00 | 31.4 M |
| words at random in each peer, born new | 2.541 | +0.258 (0 of 32) | 47.4 % | −7.1 points (0 of 32) | 7.2 % | −4.7 points (0 of 32) | 88.7 % | 1.75 | 30.7 M |
| counts of 5 letters in each peer, born new | 2.141 | −0.142 (32 of 32) | 93.0 % | +38.5 points (32 of 32) | 45.7 % | +33.8 points (32 of 32) | 99.9 % | 2.00 | 28.4 M |
| words over all peers, born as copies | 1.988 | −0.295 (32 of 32) | 90.1 % | +35.6 points (32 of 32) | 46.4 % | +34.6 points (32 of 32) | 53.4 % | 1.91 | 33.2 M |
| words in each peer, born as copies | 1.988 | −0.295 (32 of 32) | 90.3 % | +35.7 points (32 of 32) | 46.4 % | +34.6 points (32 of 32) | 52.7 % | 2.00 | 39.0 M |
| letters alone, born new | 2.286 | +0.003 (0 of 32) | 54.7 % | +0.2 points (2 of 32) | 12.1 % | +0.2 points (3 of 32) | 97.1 % | 1.09 | 14.1 M |

- **Words in each peer, born new**, read 0.337 bit per letter better than letters alone, better in 32 of 32 courses; what it said held 36.1 points more real words and 37.8 more pairs seen, in 32 of 32.
- **The word before counts**: without it, words read 0.188 better, not 0.337, and pairs seen rose by 2.8 points, not 37.8; real words by 33.8 points, nearly as many.
- **The learned cut did nearly as well as a cut told after the space**: 0.008 worse, in 32 of 32 courses, with as many real words and pairs seen; and 0.029 better than a cut told after spaces and signs, in 30 of 32. The reading peer's stage cut after the space in 32 of 32 courses, after the space alone in 28: in 4 courses ending with book 2097 it also cut after `x`. The stage over all peers cut after the space alone in 32 of 32, with an F1 of 0.976 (0.961 to 0.983).
- **Words, not only more counts**: counts of 5 letters read 0.142 better than letters alone, 0.195 less well than words; they said 2.4 points more real words than words (more in 27 of 32 courses) and 4.0 points fewer pairs seen (fewer in 26). Words at random read 0.258 worse than letters alone, in 32 of 32 courses.
- **Each peer kept its language in 30 of 32 courses**: from the last book, 99.4 to 100 % of the words said that belong to one book only. In 2 courses (2097 then 5126, 3289 then 5126) no second peer was born, and 45 and 48 % were from the last book. One stage over all peers, born as copies, gave 53.4 % on the mean, and no course over 90 %; a stage in each peer born as copies the same (52.7 %). Letters alone also say words of the last book (96.9 %); a possible cause, not measured: the body that reads on weighs its recent letters more.
- **Born new or as copies, letters alone read the same**: in 29 of 32 courses no second peer was born new, and every number was the same as born as copies; in 3 a second peer was left at the end.
- **Cost**: words in each peer held 32.3 million numbers at the end, against 23.7 million for letters alone, 36 % more; a course took 7.7 s against 7.0 s, as a rough guide, 12 courses running at once; the run held at most 2.9 GB (`/usr/bin/time -l`).

### Predictions

**Checks, not predictions:** 320 lines, 10 rows for each of the 32 courses. In every course where letters alone, born new, ends with one peer, its bits of both books, real words and pairs seen are those of letters alone, born as copies.

**Predictions**, on the 8 official books, 32 courses. A row's difference is the mean over the courses of its value minus that of letters alone, born as copies, as printed on its summary lines ("against"), with the courses where it did better; a contrast between two rows is the difference of these means. Real words and pairs seen are shares, their differences in points. A bound counts as within it.
1. **Words in each peer foresee better.** Words in each peer, born new: bits at least 0.25 better than letters alone, better in at least 30 of 32 courses.
2. **What SPIN says holds more real words.** At least 25 points more, in at least 30 of 32 courses.
3. **And more pairs of words found in the books.** At least 25 points more pairs seen, in at least 30 of 32 courses.
4. **The word before counts.** Words in each peer at least 0.08 better than words in each peer, not the word before, in bits, and at least 20 points more pairs seen.
5. **It finds the space by itself.** Words in each peer, born new: the reading peer's stage cuts after the space in at least 30 of 32 courses (counted on the course lines), and after the space alone in at least 24 of 32; the stage over all peers after the space alone in at least 30 of 32.
6. **The learned cut does nearly as well as the told one.** Words in each peer at most 0.02 worse than words told after the space, in bits.
7. **It is words, not only more counts.** Words in each peer at least 0.10 better than counts of 5 letters, in bits; and words at random worse than letters alone in at least 30 of 32 courses.
8. **A stage in each peer, born new, keeps the last book's language; one over all peers does not.** Words in each peer, born new: a mean last book, as printed on each row's first summary line, at least 20 points higher than words over all peers, born as copies; and at least 90 % in at least 26 of 32 courses (counted on the course lines).

Predictions 2, 3 and the second half of 7 were far from their bounds on practice: they are nearly checks. Not predicted, but reported: each course; the courses with no second peer; the signs cut after; real words of counts of 5 letters; peers at the end; numbers held; what SPIN said.

### Results

**The run.** The 8 official books, 32 courses of 2 books, 10 rows each, read in 210 s on 18 cores, 12 runs at a time, holding at most 2.9 GB (`target/stacking.html`). The first line printed was "experiment 45: 32 courses of 2 books, 150000 letters each, the last 75000 of each scored; words cut where surprise is usually more than 1 bits higher; born 2, longest 16, discount 0.6; chance 0.18, counts of 5"

**The checks held:** 320 lines, 10 rows for each of the 32 courses. In all 29 courses where letters alone, born new, ended with one peer, its bits of both books, real words and pairs seen were those of letters alone, born as copies.

**On the official books.** Mean over the 32 courses, from the course lines, rounded (the prose and the predictions use the summary lines, and can differ in the last digit or by a course); against letters alone, born as copies: the mean difference course by course, and the courses where the row did better (fewer bits, more real words, more pairs seen).

| Row | Bits | against | Real words | against | Pairs seen | against | Last book | Peers at the end | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| letters alone, born as copies | 2.307 |  | 56.5 % |  | 12.6 % |  | 96.5 % | 1.84 | 23.0 M |
| words in each peer, born new | 1.966 | −0.341 (32 of 32) | 90.3 % | +33.9 points (32 of 32) | 49.0 % | +36.4 points (32 of 32) | 96.9 % | 1.94 | 32.3 M |
| words in each peer, not the word before, born new | 2.115 | −0.192 (32 of 32) | 88.5 % | +32.0 points (32 of 32) | 14.6 % | +1.9 points (21 of 32) | 96.6 % | 1.94 | 24.9 M |
| words told after the space in each peer, born new | 1.959 | −0.348 (32 of 32) | 90.8 % | +34.3 points (32 of 32) | 49.5 % | +36.8 points (32 of 32) | 99.9 % | 2.00 | 32.8 M |
| words told after spaces and signs in each peer, born new | 1.997 | −0.310 (32 of 32) | 91.0 % | +34.5 points (32 of 32) | 47.2 % | +34.6 points (32 of 32) | 99.8 % | 2.00 | 31.6 M |
| words at random in each peer, born new | 2.561 | +0.253 (0 of 32) | 48.1 % | −8.3 points (0 of 32) | 8.1 % | −4.5 points (1 of 32) | 86.6 % | 1.66 | 29.7 M |
| counts of 5 letters in each peer, born new | 2.164 | −0.143 (32 of 32) | 93.1 % | +36.6 points (32 of 32) | 45.9 % | +33.2 points (32 of 32) | 99.9 % | 2.00 | 28.4 M |
| words over all peers, born as copies | 2.011 | −0.296 (32 of 32) | 90.2 % | +33.7 points (32 of 32) | 46.2 % | +33.6 points (32 of 32) | 51.8 % | 1.84 | 32.5 M |
| words in each peer, born as copies | 2.011 | −0.296 (32 of 32) | 90.4 % | +34.0 points (32 of 32) | 45.9 % | +33.3 points (32 of 32) | 51.7 % | 2.00 | 39.0 M |
| letters alone, born new | 2.310 | +0.003 (0 of 32) | 56.5 % | +0.1 points (2 of 32) | 12.9 % | +0.2 points (2 of 32) | 96.7 % | 1.09 | 14.0 M |

**Predictions: all 8 held.** Means over the 32 courses, as printed on the summary lines (the table comes from the course lines, rounded, and can differ in the last digit, or by a course in the counts).

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Words in each peer: bits at least 0.25 better than letters alone, better in at least 30 of 32 courses | −0.3413, better in 32 of 32 | yes |
| 2 | At least 25 points more real words, in at least 30 of 32 | +33.9 points, 32 of 32 | yes |
| 3 | At least 25 points more pairs seen, in at least 30 of 32 | +36.3 points, 32 of 32 | yes |
| 4 | At least 0.08 bit better than not the word before, and at least 20 points more pairs seen | 0.1494 bit and 34.4 points | yes |
| 5 | The reading peer cuts after the space in at least 30 of 32 courses, after the space alone in at least 24; the stage over all peers after the space alone in at least 30 | 32, 32 and 32 of 32 | yes |
| 6 | At most 0.02 worse than words told after the space, in bits | 0.0071 worse | yes |
| 7 | At least 0.10 better than counts of 5 letters; words at random worse than letters alone in at least 30 of 32 | 0.1985; 32 of 32 | yes |
| 8 | A mean last book at least 20 points higher than words over all peers; at least 90 % in at least 26 of 32 courses | 96.9 against 51.8 %: 45.1 points; 30 of 32 | yes |

**How much chance moves these numbers**, from the differences course by course on the official books, as if courses were independent (one standard error, over 32 courses; the courses share books, so this is a rough guide): words against letters alone by about 0.0027 bit per letter, 0.6 point of real words and 0.8 of pairs seen; against not the word before by 0.0049 bit and 0.8 point of pairs; against words told after the space by 0.0020; against counts of 5 letters by 0.0020; against words over all peers by 0.0023.

**What it shows:**
- **The reading peer found the words by its own surprise.** Learning after which signs its surprise was usually higher, the stage of the peer reading at the end cut after the space, and after nothing else, in 32 of 32 courses; it was never told which sign is a space. The other peer's stage was not printed. The stage over all peers cut where words begin with an F1 of 0.982 (0.976 to 0.987), against 0.57 to 0.62 for experiment 38's rule in texts without spaces.
- **With words in each peer, SPIN foresaw much better.** Words in each peer, born new, read 0.341 bit per letter better than letters alone, better in 32 of 32 courses (by 0.309 in the worst), over a hundred standard errors.
- **What SPIN said held far more words of its books.** At warmth 1, 90.3 % of the words it said were words of the two books, against 56.5 %, and 49.0 % of two words said in a row followed each other somewhere in them, against 12.6 %.
- **Stacking, one word after another, made the pairs.** Without the word before, the stage read 0.192 better instead of 0.341, and said nearly as many real words (88.5 %), but its pairs seen rose by only 1.9 points (better than letters alone in 22 of 32 courses), against 36.3. The words themselves come from counting within a word; the pairs come from counting after the word before.
- **The learned cut did nearly as well as a cut told after the space**: 0.007 worse in bits, worse in 32 of 32 courses though by little, with as many real words and pairs seen; and 0.032 better than a cut told after spaces and signs, in 30 of 32. Nearly half of the gap (about 0.003) came from the 2 courses where no second peer was born with the learned cut, while the told rows had two: 0.052 and 0.045 worse there, 0.0043 over the other 30 courses, still worse in 30 of 30. Why it stays a little worse there was not measured.
- **It is words, not only more counts.** Counts of the last 5 letters read 0.143 better than letters alone, 0.199 less well than words (in 32 of 32 courses). They said 2.7 points more real words than words (more in 30 of 32), but 3.1 points fewer pairs seen (fewer in 24 of 32). Words cut at random read 0.253 worse than letters alone, in 32 of 32 courses.
- **Born new, each peer kept its own language.** In 30 of 32 courses, 99.5 to 100 % of the words said that belong to one book only were from the book read last. In 2 courses (139 then 4548, 800 then 139) no second peer was born, and 53 and 50 % were. One stage over all peers, born as copies, gave 51.8 % on the mean, no course over 90 %, and read 0.045 worse than words in each peer born new (worse in 31 of 32 courses); a stage in each peer born as copies did the same (51.7 %), as a peer born as a copy inherits the words of the other language. Letters alone also said words of the last book (96.6 %).
- **Born new without words changed neither what it foresaw nor what it said**: in 29 of 32 courses no second peer was born new, and its bits, real words, pairs seen and last book were the same as born as copies; born as copies, an exact copy was born in 24 of them, changing none of these but holding more numbers.
- **Cost.** Words in each peer held 32.3 million numbers at the end, against 23.0 million for letters alone, about 40 % more (letters alone kept an idle exact copy in 24 courses); a course took 7.5 s against 6.8 s, as a rough guide, 12 courses running at once. The stage sends nothing between peers, but a peer born new is sent the last letters read; messages were not printed.
- **The answer to the question, here: yes.** The reading peer finds the words by its own surprise, in texts with spaces. With a stage in each peer that counts what follows each word after the word before, SPIN foresees 0.34 bit per letter better, and 90 % of the words it says are words of its books, with nearly four times as many pairs of words found in them. Peers born new kept their own words, so their own language, in 30 of 32 courses; born as copies, they did not.

### What this does not show

- **Not sentences, nor meaning.** SPIN still babbles: half of the pairs of words it says are found in its books, and nothing was measured beyond two words. The samples on `target/stacking.html` come from the course 800 then 139, one of the 2 where no second peer was born: there the sample of words in each peer, born new, mixes the languages.
- **Not words without spaces.** The learned rule finds a sign after which surprise is usually higher; in a text without spaces, as in experiment 38, there is no such sign.
- **Not other alphabets or far languages.** French and English share most letters and the space.
- **Not why no second peer was born** in 2 courses, nor why the learned cut stays a little worse than the told one.
- **Not where the other peer cut.** Only the stage of the peer reading at the end was printed; the peer of the first book was not.
- **Not the chat's answers.** The measures are on letters drawn after a book at warmth 1; what it answers to a message, and at the page's warmth of 0.7, was not measured.
- **Not councils with words, nor many peers.** One or two peers a course; words and a council are not yet allowed together.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
caffeinate -i cargo run --release --example stacking -- target/texts official   # about 4 minutes (210 s), 12 runs at a time
cargo run --release --example stacking -- target/texts rehearsal   # the practice the predictions come from (about 3.5 minutes)
cargo run --release --example stacking -- target/texts practice   # the practice books, 8 courses
DISCOUNT=0.7 USUAL=0.5 ONLY="over all" cargo run --release --example stacking -- target/texts practice   # settings tried
```

`USUAL`, `DISCOUNT`, `BORN`, `LONGEST`, `CHANCE`, `SLIDING` and `ONLY` must not be set for the official run: its first line ends "words cut where surprise is usually more than 1 bits higher; born 2, longest 16, discount 0.6; chance 0.18, counts of 5". Memory stays under 3 GB at 12 runs at a time (`THREADS`); every run at once held 41.6 GB and stopped a 48 GB machine.

## 46. Do the two or three words before, within phrases cut by surprise, make what SPIN says hold together, and does it foresee better?

*Predictions written on 2 January 2027, before the official books were read for this experiment. They were revised the same day after a review, still before: the first text is in commit 8da4d48.* The review found:
- **An error in the learned phrases**: the help was credited to the last word of the phrase so far, which a phrase end clears; so a word that ended phrases was no longer measured, and stayed an end on its first samples, and words after an end were measured without the words before. The help is now measured with the word before only, whatever the phrases, and credited to a word that phrase ends do not clear. The learned phrases now end after fewer words, and change almost nothing.
- **Prediction 5 could hardly fail**, and said nothing of courses with no phrase end; it now also compares with the share of the reading peer's words that hold a full stop. **Prediction 4's** smaller gain in speech was not tested; it now is. **Prediction 3** now counts as printed.
- Smaller points: `DEEPER` was not printed nor listed; `ONLY` could drop the row compared against; numbers held left out what the phrases keep; causes stated as facts; a claim about the first try that its output cannot show; and experiments 33 to 37 had read the official books by letters.

What changed, before any official book was read: the learned phrases, the printing (`DEEPER`, each course's share of words holding a full stop), predictions 3 to 5, and the wording. Rows other than phrases learned read the same on the rehearsal books; numbers held changed a little.

### Question

In experiment 45 each peer found its words by its own surprise and counted what follows each word after the word before: 90 % of the words SPIN said were words of its books, and half of the pairs of words it said were found in them, but only 8 % of its runs of three words. This is the second step of stacking, from words towards phrases. If each peer also counts what follows after the two or three words before, does what SPIN says hold together over three words, and does it foresee better? And can it cut its text into phrases by its own surprise, so that the words before are counted only within a phrase, as a full stop would tell?

It does not try to give words or phrases a meaning.

### Setup

- **As in experiment 45** (`examples/stacking`, run with `46` as fourth argument): courses of a French and an English book, 150,000 letters each, in both orders, 32 courses; the last 75,000 letters of each book scored; peers as in the chat, each with a stage of words cut where its surprise usually rises, born new; speech at warmth 1 after each course.
- **The words before** (`further` in `Wording`): the stage also counts what follows the letters of the word begun after runs of the two or three words before, not only after the word before. A run counts only if each of its words is a cell, and only within a phrase. Each deeper count is mixed over the one before it, as in experiment 38, with a discount of 0.6 (`deeper`), or 0.9 in one row.
- **Phrases** (`Phrasing`): the runs of words before stop at the end of a phrase; the word before is always known.
  - **learned** (`Phrasing::Usual`): the stage measures, for each word, how many bits knowing it spared the letters of the next word, against knowing only the letters of that word begun, whatever the phrases; a phrase ends after the words after which this help is on average more than 1 bit lower than after all words, once 20 words were learned after them. It is learned as it reads, from its own surprise;
  - **told**: after the words that hold a full stop;
  - **at random**: after a word, with a chance of 0.08, about the share of words followed by a full stop in these books.
- **Speaking**: as in experiment 45, with one measure more: **three seen**, the share of three words said in a row that follow each other somewhere in the two books.

**Rows**:
- letters alone, born as copies: the chat before experiment 45;
- words in each peer, born new: the way of experiment 45, the row each other row is measured against;
- words in each peer, 2 words before, born new;
- words in each peer, 3 words before, born new: the way tested;
- words in each peer, 3 words before, discounted 0.9, born new: runs seen seldom trusted less;
- words in each peer, 3 words before, phrases learned, born new;
- words in each peer, 3 words before, phrases told, born new;
- words in each peer, 3 words before, phrases at random, born new.

**Measures**: bits per letter, real words, pairs seen, three seen and last book, against words in each peer, course by course; the words after which the reading peer's stage ends phrases at the end of each course, how many, how many of them hold a full stop, and the share of all its words that hold one; peers at the end, numbers held, seconds.

**Cost.** Counting after runs of words holds more numbers: on practice, the three words before held about half as many more. No message is added.

| Given | Learned |
|---|---|
| Up to three words before counted, within phrases; a discount; 1 bit below the usual help | What follows runs of words; where phrases end |

**Where the numbers come from**, on the practice books (4791, 12993, 2852, 1874; 8 courses; `target/exp46/`):
- **A first try** (`probe1.txt`, an earlier version of the code): with the discount of 0.6 after runs of words, 2 and 3 words before read 0.011 and 0.015 bit per letter worse than words, but three seen rose from 8.6 % to 21.8 and 24.6 %. Phrases learned from where the next word is usually more surprising, by 2 bits, ended after 53 to 88 words, 0 to 2 of them with a full stop, and three seen fell to 12.8 %; which words they were was not printed.
- **Discounts after runs of words** (`deeper-*.txt`; the "against" lines of these files compare with the wrong row, the means are right): with 0.8, 0.9 and 0.97, 3 words before read 1.9854, 1.9831 and 1.9838 bits per letter, against 1.9827 for words, with 17.0, 15.3 and 14.3 % three seen.
- **Phrases learned from the help of the words before** (`help-*.txt`, with the error found in review; their first lines still print the rule of the first try): 0.5, 1 and 2 bits below the usual help ended phrases after 50 to 87 words (3 to 10 with a full stop), 14 to 36 (1 to 6), and 1 word in 4 courses and none in 4; three seen 16.3, 21.2 and 24.4 %. 1 bit was kept.
- **The present code on the practice books** (`practice.txt`): words 1.9827 bits per letter and 8.6 % three seen; 3 words before 1.9980 and 24.6 %; discounted 0.9 1.9831 and 15.3 %; phrases learned 1.9975 and 24.3 %; phrases told 1.9951 and 21.6 %.
- **Rehearsal books**: the official books of experiment 45 (800, 4548, 15058, 15057; 139, 903, 113, 146), 32 courses; the predictions are written from them. Their rows letters alone and words read exactly as in experiment 45's official run, 64 of 64 lines.
- **Official books**: the official books of experiment 33, 5097, 14287, 13456, 12979 (French) and 244, 108, 770, 836 (English), 32 courses. Experiments 33 to 37 read them by letters, with spaces; experiment 38 without spaces, with a stage of words; experiments 39 to 44 in ciphers, by letters; no stage of words has read them with spaces.
- **Why 32 courses**: on the rehearsal books, the differences course by course against words spread with a standard deviation of 0.0107 bit and 5.2 points of three seen for 3 words before, 0.0113 bit and 3.2 points for discounted 0.9, and 2.9 points of three seen for phrases learned against 3 words before. Over 32 courses a mean moves by about 0.004 bit, 1.8, 0.004, 1.1 and 1.0 points by chance (twice the standard deviation over the root of 32; a rough guide; courses share books).

**On the rehearsal books:**

Mean over the 32 courses of the rehearsal books, from the course lines, rounded; against words in each peer, born new (the way of experiment 45): the mean difference course by course, and the courses where the row did better (fewer bits, more pairs or runs of three seen).

| Row | Bits | against | Real words | Pairs seen | against | Three seen | against | Last book | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| letters alone, born as copies | 2.307 | +0.341 (0 of 32) | 56.5 % | 12.6 % | −36.4 points (0 of 32) | 0.9 % | −7.2 points (0 of 32) | 96.5 % | 23.0 M |
| words in each peer, born new | 1.966 |  | 90.3 % | 49.0 % |  | 8.1 % |  | 96.9 % | 32.3 M |
| words in each peer, 2 words before, born new | 1.980 | +0.014 (0 of 32) | 91.1 % | 53.4 % | +4.4 points (30 of 32) | 20.8 % | +12.7 points (32 of 32) | 92.5 % | 41.1 M |
| words in each peer, 3 words before, born new | 1.984 | +0.018 (0 of 32) | 91.3 % | 55.4 % | +6.4 points (31 of 32) | 25.2 % | +17.1 points (32 of 32) | 93.9 % | 50.5 M |
| words in each peer, 3 words before, discounted 0.9, born new | 1.968 | +0.003 (16 of 32) | 90.9 % | 51.7 % | +2.7 points (24 of 32) | 15.6 % | +7.5 points (32 of 32) | 93.9 % | 50.5 M |
| words in each peer, 3 words before, phrases learned, born new | 1.983 | +0.017 (0 of 32) | 91.4 % | 55.5 % | +6.5 points (31 of 32) | 25.1 % | +17.0 points (32 of 32) | 93.9 % | 50.3 M |
| words in each peer, 3 words before, phrases told, born new | 1.981 | +0.015 (0 of 32) | 91.0 % | 53.8 % | +4.8 points (29 of 32) | 22.0 % | +13.9 points (32 of 32) | 94.2 % | 47.7 M |
| words in each peer, 3 words before, phrases at random, born new | 1.982 | +0.016 (0 of 32) | 91.0 % | 53.2 % | +4.2 points (28 of 32) | 20.5 % | +12.4 points (32 of 32) | 92.6 % | 46.8 M |

- **Three words before made what SPIN said hold together over three words**: 25.2 % of its runs of three words were found in its books, against 8.1 % for words, more in 32 of 32 courses; pairs seen rose by 6.4 points (31 of 32). Two words before gave 20.8 %.
- **But it foresaw a little worse**: 0.018 bit per letter worse than words, in 32 of 32 courses; two words before 0.014. Possible causes, not measured: with these books runs of two or three words are seen too seldom, and a run seen once weighs too much with a discount of 0.6.
- **Trusting runs seen seldom less kept the prediction, with less gain in speech**: discounted 0.9, 3 words before read 0.003 worse than words (better in 16 of 32 courses), with 15.6 % three seen; against 3 words before with a discount of 0.6, 0.015 better and 9.6 points fewer three seen, in 32 of 32.
- **Phrases learned did not find where sentences end**: the reading peer ended phrases after 0 to 24 words (none in 4 courses); of those words, 2.4 % held a full stop on the mean over the 28 courses with ends (at most 14 %), while 15.7 % of all its words held one. The words most often chosen were "been", "fait", "était", "sont", "pas", "aux", "être", "only": words after which the word before helps little to foresee the next one, not ends of sentences.
- **Phrases did not help what SPIN said**: against 3 words before with no phrases, phrases learned changed almost nothing (0.0004 bit better, 0.1 point fewer three seen); phrases told gave 3.2 points fewer runs of three seen (fewer in 27 of 32 courses), phrases at random 4.8 fewer (28). These two read 0.003 and 0.001 bit better, in 31 of 32 courses; a possible cause, not measured: they count fewer runs.
- **The last book's language held a little less**: 93.9 % for 3 words before against 96.9 % for words; in 4 courses of 32 no second peer was born, against 2.
- **Cost**: 3 words before held 50.5 million numbers at the end, against 32.3 million for words, 56 % more; a course took 8.8 s against 8.1 s, as a rough guide, 12 at a time; the run held at most 5.4 GB (`/usr/bin/time -l`).

### Predictions

**Checks, not predictions:** 256 lines, 8 rows for each of the 32 courses.

**Predictions**, on the 8 official books, 32 courses. A row's difference is the mean over the courses of its value minus that of words in each peer, born new, as printed on its summary lines ("against"), with the courses where it did better; a contrast between two rows is the difference of these means. Shares are in points. A bound counts as within it.
1. **Three words before make what SPIN says hold together over three words.** Words in each peer, 3 words before: three seen at least 10 points more than words, more in at least 30 of 32 courses.
2. **And over two.** Pairs seen at least 3 points more, more in at least 26 of 32 courses.
3. **But it does not foresee better.** Bits at least 0.005 worse than words, better in at most 6 of 32 courses.
4. **Trusting runs seen seldom less keeps the prediction, with a smaller gain in speech.** Discounted 0.9: bits within 0.01 of words, and three seen at least 4 points more; against 3 words before, at least 0.005 bit better and at least 4 points fewer three seen.
5. **Phrases learned do not find where sentences end.** In at least 30 of 32 courses, fewer than half of the words after which the reading peer ends phrases hold a full stop, a course with no phrase end counting as such; and over the courses with phrase ends, the mean share of those words that hold a full stop is at most the mean share of all the reading peer's words that hold one (counted on the course lines; if no course has a phrase end, this part holds).
6. **Phrases do not make what SPIN says hold together better.** Phrases learned and phrases told: three seen each at most 1 point higher than 3 words before with no phrases.
7. **It costs memory.** 3 words before hold at least 1.3 times as many numbers as words, on the mean (printed on the summary lines).

Prediction 6 is tight for phrases learned: the rehearsal gave 0.1 point fewer three seen against a bound of 1 point more, about two standard errors, so it could fail by chance. Not predicted, but reported: two words before; phrases at random; real words; last book and the courses with no second peer; the words that end phrases; what SPIN said.

### Results

**The run.** The 8 official books, 32 courses of 2 books, 8 rows each, read in 180 s on 18 cores, 12 runs at a time, holding at most 5.4 GB (`/usr/bin/time -l`; the page is `target/stacking-46.html`, whose title and columns were corrected after the run, the books read again: all 310 lines were the same, the seconds aside). The first line printed was "experiment 46: 32 courses of 2 books, 150000 letters each, the last 75000 of each scored; words cut where surprise is usually more than 1 bits higher; born 2, longest 16, discount 0.6; up to 3 words before; phrases end where the word before usually spares the next word more than 1 bits less, or at random with a chance of 0.08; a row discounted 0.9; deeper 0.6"

**The checks held:** 256 lines, 8 rows for each of the 32 courses.

**On the official books.** Mean over the 32 courses, from the course lines, rounded; against words in each peer, born new (the way of experiment 45): the mean difference course by course, and the courses where the row did better (fewer bits, more pairs or runs of three seen).

| Row | Bits | against | Real words | Pairs seen | against | Three seen | against | Last book | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| letters alone, born as copies | 2.292 | +0.333 (0 of 32) | 55.3 % | 12.1 % | −35.8 points (0 of 32) | 0.9 % | −7.4 points (0 of 32) | 96.8 % | 22.8 M |
| words in each peer, born new | 1.959 |  | 90.1 % | 47.9 % |  | 8.3 % |  | 98.3 % | 32.8 M |
| words in each peer, 2 words before, born new | 1.969 | +0.011 (0 of 32) | 90.8 % | 52.4 % | +4.6 points (27 of 32) | 20.6 % | +12.4 points (32 of 32) | 98.3 % | 42.5 M |
| words in each peer, 3 words before, born new | 1.974 | +0.015 (0 of 32) | 91.3 % | 54.5 % | +6.7 points (32 of 32) | 24.4 % | +16.2 points (32 of 32) | 98.1 % | 51.1 M |
| words in each peer, 3 words before, discounted 0.9, born new | 1.959 | +0.000 (11 of 32) | 90.9 % | 51.6 % | +3.7 points (26 of 32) | 15.3 % | +7.0 points (32 of 32) | 98.4 % | 51.1 M |
| words in each peer, 3 words before, phrases learned, born new | 1.974 | +0.015 (0 of 32) | 91.2 % | 54.4 % | +6.6 points (31 of 32) | 24.0 % | +15.7 points (32 of 32) | 98.1 % | 51.0 M |
| words in each peer, 3 words before, phrases told, born new | 1.972 | +0.013 (0 of 32) | 91.2 % | 53.3 % | +5.4 points (31 of 32) | 22.2 % | +14.0 points (32 of 32) | 98.1 % | 48.5 M |
| words in each peer, 3 words before, phrases at random, born new | 1.971 | +0.013 (0 of 32) | 91.0 % | 52.8 % | +5.0 points (30 of 32) | 20.3 % | +12.1 points (32 of 32) | 98.2 % | 47.9 M |

**Predictions: all 7 held.** Means over the 32 courses, as printed on the summary lines (the table comes from the course lines, rounded, and can differ in the last digit, or by a few courses in the counts, from ties after rounding).

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | 3 words before: three seen at least 10 points more than words, in at least 30 of 32 courses | +16.2 points, 32 of 32 | yes |
| 2 | Pairs seen at least 3 points more, in at least 26 of 32 | +6.7 points, 32 of 32 | yes |
| 3 | Bits at least 0.005 worse than words, better in at most 6 of 32 | +0.0151, better in 0 of 32 | yes |
| 4 | Discounted 0.9: bits within 0.01 of words and three seen at least 4 points more; against 3 words before, at least 0.005 bit better and 4 points fewer three seen | +0.0001 and +7.0 points; 0.0150 better and 9.2 points fewer | yes |
| 5 | In at least 30 of 32 courses, fewer than half of the words ending phrases hold a full stop; their mean share at most that of all the reading peer's words | 32 of 32; 5.4 % against 14.3 % | yes |
| 6 | Phrases learned and told: three seen at most 1 point higher than 3 words before | −0.5 and −2.2 points | yes |
| 7 | 3 words before hold at least 1.3 times as many numbers as words | 51.1 against 32.8 million: 1.56 times | yes |

**How much chance moves these numbers**, from the differences course by course on the official books, as if courses were independent (one standard error, over 32 courses; courses share books, so this is a rough guide): 3 words before against words by about 0.0003 bit per letter, 0.5 point of three seen and 0.6 of pairs seen; discounted 0.9 against words by 0.0001 bit and 0.4 point of three seen; phrases learned against 3 words before by 0.4 point of three seen.

**What it shows:**
- **Three words before made what SPIN said hold together over three words.** 24.4 % of its runs of three words were found in its books, against 8.3 % with the word before only, more in 32 of 32 courses (by 10.5 points in the worst); pairs seen rose from 47.9 to 54.5 %. Two words before gave 20.6 %.
- **But it did not foresee better: a little worse.** 3 words before read 0.015 bit per letter worse than the word before only, in 32 of 32 courses; 2 words before 0.011. The gain is in what it says, not in what it foresees. Possible causes, not measured: runs of two or three words are seen too seldom in 150,000 letters, and a run seen once weighs too much with a discount of 0.6.
- **Trusting runs seen seldom less kept the prediction, with less than half the gain in speech.** Discounted 0.9, 3 words before read as well as the word before only (+0.0001 bit, better in 13 of 32 courses), with 15.3 % three seen: 0.015 bit better than with 0.6, and 9.2 points fewer three seen.
- **Phrases learned by surprise did not find where sentences end.** The reading peer ended phrases after 1 to 19 words; 5.4 % of them held a full stop on the mean, against 14.3 % of all its words: fewer than by chance. The reading peer is born new on the last book and reads it alone, so the 4 courses ending with the same book give the same list, but one (244 then 5097, where no second peer was born): 9 lists differ. The words most often among each course's first eight were "faire", "même", "fait" and "long", then many tied: words after which the word before helps little, mostly not ends of sentences.
- **Phrases, learned or told, did not help what SPIN said**, though told and at random they foresaw a little better. Learned, they changed almost nothing against 3 words before (0.5 point fewer three seen, 0.0003 bit better); told after a full stop, 2.2 points fewer three seen (fewer in 24 of 32 courses), 0.002 bit better (in 32 of 32); at random, 4.1 points fewer. Whether a full stop told would help with more text was not tested.
- **The last book's language held** as with the word before only (98.1 against 98.3 %); in 1 course of 32 no second peer was born in every row with words.
- **Cost.** 3 words before held 51.1 million numbers at the end, against 32.8 million with the word before only, 56 % more; a course took 8.0 s against 7.8 s, as a rough guide, 12 at a time. No message is added.
- **What it said**, after the course 5097 then 244: with the word before only, "and that he had shared with the matter, mind when we shall"; with the three words before, "so got over them safe your four", "right with will findly been and the reckless, was himself". It still babbles.
- **The answer to the question, here: partly.** Counting after the three words before makes what SPIN says hold together over three words, nearly three times as often, but it does not foresee better, a little worse; trusting rare runs less keeps the prediction with less than half the gain. Phrases cut by its own surprise do not find where sentences end, and phrases, learned or told, do not help what SPIN says.

### What this does not show

- **Not sentences, nor meaning.** A run of three words found in the books may be copied from them; nothing was measured beyond three words, nor whether what SPIN says makes sense.
- **Not more text.** Each peer read 150,000 letters of a book; whether longer runs foresee better with more text was not tested.
- **Not a better rule for phrases.** Two rules from surprise were tried on practice, and the one kept found ends of sentences less often than chance (5.4 % of the words ending its phrases held a full stop, against 14.3 %); a rule that would find them, from surprise, is still to find.
- **Not the chat's answers.** The measures are on letters drawn after a book at warmth 1.
- **Not councils, nor many peers.** One or two peers a course; words are not yet allowed with a council.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
caffeinate -i cargo run --release --example stacking -- target/texts official 46   # about 3 minutes (180 s), 12 runs at a time
cargo run --release --example stacking -- target/texts rehearsal 46   # the practice the predictions come from (about 3.5 minutes)
cargo run --release --example stacking -- target/texts practice 46   # the practice books, 8 courses
TRUSTED=0.97 PHRASES=0.5 FURTHER=1 ONLY="phrases learned" cargo run --release --example stacking -- target/texts practice 46   # settings tried
```

`FURTHER`, `TRUSTED`, `DEEPER`, `PHRASES`, `PHRASE_CHANCE`, `USUAL`, `DISCOUNT`, `BORN`, `LONGEST` and `ONLY` must not be set for the official run: its first line ends "up to 3 words before; phrases end where the word before usually spares the next word more than 1 bits less, or at random with a chance of 0.08; a row discounted 0.9; deeper 0.6". The first try and the discounts tried ran earlier versions of the code, or compared with a wrong row, as said above.

## 47. Can SPIN find where sentences end by its own surprise, and does knowing where a phrase begins help it foresee?

*Predictions written on 2 January 2027, before the official books were read for this experiment. They were revised the same day after a review, still before: the first text is in commit 8e4c187.* The review found:
- **Last signs cut at eight**: each course printed only the first eight last signs of phrase ends, in the order of the alphabet, where the full stop comes late; it was hidden in some courses. All are printed now: the reading peer ended phrases after a full stop in 26 courses of 32, not 22.
- **Births carry much of the spread**: in 2 courses phrase starts let a second peer be born where the first row had none, and those courses moved by 0.04 to 0.06 bit. The bullets now give the gain without them.
- **F1 depends on the last book**: the reading peer at the end is born new on the last book, so the 4 courses ending with the same book give nearly the same F1: 8 values, not 32. Prediction 1 now also counts the last books.
- **Predictions 3 and 4 were too easy, 5 claimed too much** (a context for every last sign after every word is not the same as a last sign that ends phrases), 7 and 5 did not count as printed, and the history of the books was misstated; smaller points on the meaning of a last sign, the check, and costs.

What changed, before any official book was read: the printing of last signs, predictions 1, 3, 4, 5 and 7, the check, and the wording. The rows read the same on the rehearsal books, line for line, last signs aside.

### Question

In experiment 46, phrases cut by each peer's own surprise did not find where sentences end: the rule judged each word apart, and a word followed by a full stop ("mur.", "room.") is nearly always rare, so it was never measured enough; and the word before helps little after many words that end no sentence. This tries a rule that judges words by their last sign instead, and a reason for SPIN to find phrases: once a phrase ends, the next word may be foreseen after the start of a phrase, as the first words of sentences are. Can SPIN find where sentences end this way, with nothing told, and does knowing where a phrase begins help it foresee?

### Setup

- **As in experiment 46** (`examples/stacking`, run with `47` as fourth argument): courses of a French and an English book, 150,000 letters each, in both orders, 32 courses; peers as in the chat, each with a stage of words cut where its surprise usually rises, counting after the three words before (the chat's way after experiment 46), born new; speech at warmth 1.
- **Phrases learned by last sign** (`Phrasing::Signs`): the last sign of a chunk is its letter before the sign it was cut after: when chunks are cut after the space alone, as here in most courses, the last letter of a word ("." for "room. ", "e" for "the "); a chunk of a lone space has the space. The books turn ";", ":", "!" and "?" into full stops, so a full stop here ends a sentence, or an abbreviation ("mr."). For each last sign, the stage measures how many bits knowing only that the word before ended with this sign spares the letters of the next word, against knowing only the letters of that word begun; it counts what follows words of each last sign to measure it. A phrase ends after the words whose last sign spares the next word on average more than 0.6 bit more than all last signs, once 20 words ended with it. It is learned as it reads, from its own surprise, whatever the phrases, and it is never told which sign is a full stop.
- **Phrase starts known** (`starting`): a word that begins a phrase is also counted after the start of a phrase, one context for all phrases, between the letters of the word begun and the word before; so the first word of a phrase is foreseen as first words usually are. As in experiment 46, the runs of words before stop at the end of a phrase, and the word before is always known.
- **Phrase ends against full stops**: as it learns, the reading peer's stage counts, for each last sign, the chunks that ended with it and the phrases that ended after them. Precision is the share of phrase ends after a chunk ending with a full stop; recall, the share of such chunks after which a phrase ended; with their F1, for the stage of the peer reading at the end, over what it learned. That peer is mostly born new on the last book, so F1 mostly measures the last book: the 4 courses ending with the same book give nearly the same F1.

**Rows**, all words in each peer, 3 words before, born new:
- with no phrases: the chat's way, the row each other row is measured against;
- phrases learned by last sign, phrase starts known: the way tested;
- phrases learned by last sign: phrase starts not known;
- phrases told, phrase starts known: after a full stop, told;
- phrases told: as in experiment 46;
- phrases learned, phrase starts known: experiment 46's rule, by word;
- phrases at random, phrase starts known: after a word, with a chance of 0.08;
- what follows each last sign counted: no phrases, but what follows the last sign of the word before is counted and used to foresee after every word, between the letters of the word begun and the word before: does a context for every last sign help as much?

**Measures**: bits per letter, real words, pairs and three seen, last book, against the first row, course by course; precision, recall and F1 of phrase ends against full stops, by course and by last book; all the last signs after which the reading peer ends phrases; peers at the end, numbers held, seconds.

**Cost.** A stage with phrases by last sign also counts what follows each last sign, and after the start of a phrase: on practice it held 0.4 % more numbers. No message is added.

| Given | Learned |
|---|---|
| Phrases end after some last signs; a context for phrase starts; 0.6 bit above the usual | After which last signs phrases end; what follows them; how phrases begin |

**Where the numbers come from**, on the practice books (4791, 12993, 2852, 1874; 8 courses; `target/exp47/`):
- **Phrase starts help when phrases are told** (`probe1.txt`): with phrases after a full stop, told, knowing the start of a phrase read 0.0141 bit per letter better than no phrases, in 8 of 8 courses, against 0.0028 without it.
- **A first rule by last sign** (`signs-*.txt`, an earlier version of the code): phrases ended after the last signs after which the word before usually helps least, as in experiment 46 but by last sign. At 1 bit below the usual no sign ended a phrase (`probe1.txt`); at 0.5, 0.25 and 0.1 bit it found full stops with an F1 of 0.29, 0.32 and 0.29, together with rare last letters like "k", "m" or "c", and read 0.006, 0.0065 and 0.003 better. Words of rare last letters are rare, and the word before helps little after rare words.
- **The rule kept, by what the last sign tells** (`tells-*.txt`): at 0.25, 0.5, 0.6, 0.75 and 1 bit above the usual, F1 0.59, 0.65, 0.65, 0.26 and 0.00, and 0.0070, 0.0107, 0.0122, 0.0040 and 0.0008 bit better. 0.6 was kept.
- **The present code on the practice books** (`practice.txt`): the way tested read 0.0122 better than no phrases, F1 0.65 (precision 0.57, recall 0.83); phrases told with starts 0.0141; what follows each last sign counted 0.0395 worse.
- **Rehearsal books**: the official books of experiment 32 (800, 4548, 15058, 15057; 139, 903, 113, 146), which were experiment 45's official books and experiment 46's rehearsal books; 32 courses; the predictions are written from them.
- **Official books**: 799, 5126, 15059, 12783 (French) and 2097, 3289, 479, 778 (English), 32 courses: the rehearsal books of experiment 32, which experiments 32 and 33 read by letters, four of them in ciphers in the practice of experiments 39 to 44, and all of them as experiment 45's rehearsal books, whose predictions were written from them, by stages of words with the word before only. No stage with runs of words or with phrases has read them; their numbers for experiment 45's rows are published.
- **Why 32 courses**: on the rehearsal books, the differences course by course against the first row spread with a standard deviation of 0.0116 bit for the way tested, 0.0138 bit between it and phrases by last sign without starts, 0.0029 bit between it and phrases told with starts, and 0.0132 bit for what follows each last sign counted; most of the first, second and fourth comes from the few courses where a second peer is born in one row and not the other (without them, 0.0054, 0.0046 and 0.0037). Over 32 courses a mean moves by about 0.004, 0.005, 0.001 and 0.005 bit by chance (twice the standard deviation over the root of 32; a rough guide; courses share books). F1 has 8 last books, not 32 courses: with a standard deviation of 0.29 between last books, its mean moves by about 0.2.

**On the rehearsal books:**

Mean over the 32 courses of the rehearsal books, from the course lines, rounded (the prose uses the summary lines where it counts courses over all 32, and the course lines for counts over fewer courses and for F1 by last book); against words in each peer, 3 words before, born new (the chat's way after experiment 46): the mean difference course by course, and the courses where the row did better (fewer bits, more runs of three seen). Phrase ends against full stops: of the phrases the reading peer ended as it learned, the share after a word ending with a full stop (precision), the share of such words after which it ended one (recall), and their F1, mean of the courses.

| Row | Bits | against | Precision | Recall | F1 | Three seen | against | Last book | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| words in each peer, 3 words before, born new | 1.984 |  | 0.0 % | 0.0 % | 0.00 | 25.2 % |  | 93.9 % | 50.5 M |
| phrases learned by last sign, phrase starts known | 1.973 | −0.011 (31 of 32) | 50.1 % | 67.3 % | 0.56 | 22.1 % | −3.1 points (8 of 32) | 97.0 % | 52.3 M |
| phrases learned by last sign | 1.979 | −0.004 (31 of 32) | 47.6 % | 66.3 % | 0.54 | 21.2 % | −4.0 points (4 of 32) | 93.9 % | 51.2 M |
| phrases told, phrase starts known | 1.967 | −0.017 (32 of 32) | 99.6 % | 99.9 % | 1.00 | 23.9 % | −1.3 points (12 of 32) | 97.0 % | 48.5 M |
| phrases told | 1.981 | −0.003 (31 of 32) | 99.7 % | 99.9 % | 1.00 | 22.0 % | −3.2 points (5 of 32) | 94.2 % | 47.7 M |
| phrases learned, phrase starts known | 1.983 | −0.000 (18 of 32) | 10.8 % | 0.2 % | 0.00 | 24.8 % | −0.4 points (15 of 32) | 93.9 % | 50.4 M |
| phrases at random, phrase starts known | 1.983 | −0.000 (2 of 32) | 8.1 % | 8.4 % | 0.08 | 20.2 % | −5.0 points (1 of 32) | 96.8 % | 48.2 M |
| what follows each last sign counted | 2.018 | +0.034 (1 of 32) | 0.0 % | 0.0 % | 0.00 | 29.1 % | +3.9 points (26 of 32) | 100.0 % | 56.1 M |

- **The rule by last sign found where sentences end, though not always**: an F1 of 0.56 on the mean (precision 0.50, recall 0.67), against 0.08 for phrases at random and 0.004 for experiment 46's rule. The reading peer ended phrases after a full stop in 26 of 32 courses. By last book, F1 was 0.84 (146), 0.81 (15058), 0.68 (4548), 0.66 (113 and 139), 0.61 (903), 0.22 (800) and 0.01 (15057): at least 0.4 for 6 of 8 last books. Other last signs chosen often: "u" (18 courses), "i" (17), "f", "y" and "h" (12), "q" and "a" (9); a comma in 4.
- **Knowing where a phrase begins helped it foresee**: 0.011 bit per letter better than no phrases, in 31 of 32 courses. Part of it came with births: in 2 courses (800 then 139, 903 then 4548) a second peer was born with phrase starts known and not without, and those courses read 0.042 and 0.058 better; over the other 30 courses, 0.008 better, in 29 of 30. Without phrase starts known, phrases by last sign read 0.004 better than no phrases; phrase starts added 0.0042 over the 28 courses with the same peers, in 20 of 28. With a full stop told, phrase starts gave 0.017 better, in 32 of 32: the learned rule got 64 % of it.
- **Where phrases end matters**: phrases at random with phrase starts known read 0.0023 worse than no phrases in each of the 30 courses with the same peers.
- **A context for every last sign did not help**: counting what follows the last sign of every word and foreseeing with it, with no phrases, read 0.034 worse than no phrases (worse in 31 of 32 courses), though it said more runs of three seen (+3.9 points). A possible cause, not measured: one more context under the word before dilutes the letters of the word begun and the peer's own odds. It shows that such a context after every word hurts, not that a last sign tells nothing.
- **Phrases did not help what SPIN said**: phrases by last sign with starts gave 3.1 points fewer runs of three seen (fewer in 23 of 32 courses), phrases told with starts 1.3 fewer.
- **The last book held better with phrase starts**: 97.0 % against 93.9 %; with phrase starts known, in 2 courses of 32 no second peer was born, against 4. Why was not measured.
- **Cost**: the way tested held 52.3 million numbers at the end, against 50.5 million with no phrases, 4 % more, partly from the 2 more second peers; a course took 7.4 s against 7.3 s, as a rough guide, 12 at a time; the run held at most 7.1 GB (`/usr/bin/time -l`).

### Predictions

**Checks, not predictions:** 256 lines, 8 rows for each of the 32 courses. Both rows of phrases told find full stops with an F1 of at least 0.99 in every course.

**Predictions**, on the 8 official books, 32 courses. A row's difference is the mean over the courses of its value minus that of the first row (words in each peer, 3 words before, born new), as printed on its summary lines ("against"), with the courses where it did better; a contrast between two rows is the difference of these means. F1 is the mean printed on a row's summary lines. A bound counts as within it.
1. **SPIN finds where sentences end by its own surprise, often.** Phrases learned by last sign, phrase starts known: F1 against full stops at least 0.35, at least 0.25 above phrases at random, and at least 0.4 for at least 5 of the 8 last books (the mean of the 4 courses ending with each, from the course lines).
2. **Knowing where a phrase begins helps it foresee.** The same row: bits at least 0.004 better than no phrases, better in at least 24 of 32 courses.
3. **It gets at least half of what a full stop told gets.** Its difference in bits is at least half that of phrases told, phrase starts known.
4. **The phrase starts add to the gain.** At least 0.001 bit better than phrases learned by last sign without phrase starts, better in at least 20 of 32 courses (from the course lines, a tie counting as not better). The rehearsal gave 23, so this may fail by chance.
5. **A context for every last sign does not help.** What follows each last sign counted: at least 0.01 bit worse than no phrases, better in at most 6 of 32 courses.
6. **Experiment 46's rule still does not find them.** Phrases learned, phrase starts known: F1 under 0.1.
7. **Phrases do not make what SPIN says hold together better.** Phrases learned by last sign, phrase starts known: three seen at most 1 point higher than no phrases (0.01 as printed).

Not predicted, but reported: each course's F1 and last signs; real words and pairs seen; last book and second peers; phrases at random; what SPIN said.

### Results

**The run.** The 8 official books, 32 courses of 2 books, 8 rows each, read in 187 s on 18 cores, 12 runs at a time, holding at most 7.7 GB (`/usr/bin/time -l`; `target/stacking-47.html`). The first line printed ended "phrases end after the last signs that alone usually spare the next word more than 0.6 bits more than all last signs, or after the words after which the word before spares it 1 bits less, or at random with a chance of 0.08"

**The checks:** 256 lines, 8 rows for each of the 32 courses. **The check on phrases told failed in 4 courses**: both rows of phrases told found full stops with an F1 of 0.869 in the 4 courses ending with book 778, at least 0.990 in the 28 others. Book 778 puts its dialogue in single quotes, kept as apostrophes: in "hello.' " the last sign is the apostrophe, not the full stop. Phrases told end after any word that holds a full stop, but the measure counts only words whose last sign is one, so it took these ends for mistakes (precision 0.77). The measure, not the rule told, missed those full stops; the same measure also undercounts the rule learned on this book, by an amount not measured.

**On the official books.** Mean over the 32 courses, from the course lines, rounded (the prose uses the summary lines, or the course lines where the summary has no such number; counts can differ from ties after rounding); against words in each peer, 3 words before, born new (the chat's way after experiment 46): the mean difference course by course, and the courses where the row did better (fewer bits, more runs of three seen). Phrase ends against full stops: of the phrases the reading peer ended as it learned, the share after a word ending with a full stop (precision), the share of such words after which it ended one (recall), and their F1, mean of the courses.

| Row | Bits | against | Precision | Recall | F1 | Three seen | against | Last book | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| words in each peer, 3 words before, born new | 1.959 |  | 0.0 % | 0.0 % | 0.00 | 25.7 % |  | 96.2 % | 50.8 M |
| phrases learned by last sign, phrase starts known | 1.950 | −0.009 (32 of 32) | 54.2 % | 84.3 % | 0.64 | 21.0 % | −4.6 points (3 of 32) | 96.4 % | 50.7 M |
| phrases learned by last sign | 1.954 | −0.005 (32 of 32) | 54.2 % | 84.5 % | 0.64 | 21.3 % | −4.3 points (3 of 32) | 96.4 % | 50.4 M |
| phrases told, phrase starts known | 1.944 | −0.015 (32 of 32) | 96.6 % | 99.9 % | 0.98 | 24.6 % | −1.0 points (10 of 32) | 96.3 % | 48.1 M |
| phrases told | 1.956 | −0.003 (32 of 32) | 96.6 % | 99.9 % | 0.98 | 23.8 % | −1.9 points (12 of 32) | 96.3 % | 48.0 M |
| phrases learned, phrase starts known | 1.959 | +0.000 (4 of 32) | 8.3 % | 0.3 % | 0.01 | 25.1 % | −0.5 points (12 of 32) | 96.4 % | 50.7 M |
| phrases at random, phrase starts known | 1.962 | +0.003 (0 of 32) | 8.1 % | 8.2 % | 0.08 | 21.2 % | −4.4 points (3 of 32) | 96.5 % | 48.0 M |
| what follows each last sign counted | 1.993 | +0.033 (1 of 32) | 0.0 % | 0.0 % | 0.00 | 30.2 % | +4.5 points (29 of 32) | 100.0 % | 55.8 M |

**Predictions: all 7 held.** Means over the 32 courses, as printed on the summary lines, or from the course lines where said.

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Phrases learned by last sign, starts known: F1 at least 0.35, at least 0.25 above phrases at random, at least 0.4 for at least 5 of 8 last books | 0.639; 0.081 at random; 8 of 8 last books | yes |
| 2 | Bits at least 0.004 better than no phrases, better in at least 24 of 32 | −0.0093, 32 of 32 | yes |
| 3 | At least half the difference of phrases told, starts known | 0.0093 against 0.0148: 63 % | yes |
| 4 | At least 0.001 better than phrases by last sign without starts, better in at least 20 of 32 | 0.0040, 24 of 32 | yes |
| 5 | What follows each last sign counted: at least 0.01 worse than no phrases, better in at most 6 of 32 | +0.0334, better in 1 of 32 | yes |
| 6 | Phrases learned by word, starts known: F1 under 0.1 | 0.006 | yes |
| 7 | Phrases by last sign, starts known: three seen at most 1 point higher than no phrases | −4.7 points | yes |

**How much chance moves these numbers**, from the differences course by course on the official books (one standard error, over 32 courses; a rough guide): the way tested against no phrases by about 0.0009 bit per letter and 0.6 point of three seen; against no phrase starts by 0.0010; against phrases told with starts by 0.0007; what follows each last sign counted by 0.0017. On these books births did not differ between the rows with phrases and the first row: the same 2 courses ended with one peer in each; what follows each last sign counted had no course with one peer, and its one course better than the first row was one of those 2 (without them, it read 0.036 worse, in 30 of 30).

**What it shows:**
- **SPIN found where sentences end by its own surprise, among other places.** Judging words by their last sign, the reading peer ended phrases after a full stop in 30 of 32 courses (in the 2 others, with one peer, it had learned to at times: recall 0.73 and 0.83), with an F1 of 0.64 on the mean (precision 0.54, recall 0.84), from 0.42 to 0.82 by course, and at least 0.46 for each of the 8 last books; it was never told which sign is a full stop. Phrases at random gave 0.08, and experiment 46's rule, by word, 0.006. It also ended phrases after other last signs: "a" and "u" (18 courses), "i" (17), "l" and "y" (14), a comma (12), an apostrophe (8: full stops before a quote in the courses ending with book 778, "l'" before a space in those ending with 5126). It ended about 1.6 times as many phrases as there were full stops.
- **Phrases by last sign helped it foresee, and knowing where they begin more.** With phrase starts known, it read 0.0093 bit per letter better than no phrases, in 32 of 32 courses; without them, phrases by last sign read 0.0053 better: the starts added 0.0040, in 24 of 32 courses. With a full stop told, phrases and their starts gave 0.0148 better, the starts adding 0.012: the learned rule got 63 % of the whole, and its starts a third of what starts add when the full stop is told.
- **Where phrases end matters**, at least against phrases at random, which end far fewer (with a chance of 0.08): with phrase starts known they read 0.0028 worse than no phrases, in 32 of 32 courses.
- **A context for every last sign did not help**: counting what follows the last sign of every word and foreseeing with it read 0.033 worse than no phrases (better in 1 of 32 courses), though it said 4.5 points more runs of three seen. A possible cause, not measured: one more context under the word before dilutes the letters of the word begun and the peer's own odds.
- **Phrases did not help what SPIN said.** Phrases by last sign with starts gave 4.7 points fewer runs of three seen (fewer in 29 of 32 courses); phrases told with starts 1.0 fewer.
- **Cost.** The way tested held 50.7 million numbers at the end, against 50.8 million with no phrases; a course took 8.1 s against 7.9 s, as a rough guide, 12 at a time. No message is added.
- **The answer to the question, here: yes.** Judging words by what their last sign alone tells of the next word, SPIN finds where sentences end, among other places, with an F1 of 0.64 and nothing told in the run; with these phrases and their starts known it foresees 0.009 bit per letter better (the starts alone 0.004), 63 % of what a full stop told gives. What it says holds together less for it.

### What this does not show

- **Not sentences with a meaning.** The phrases end after full stops, and after some other last signs; nothing says what a sentence means, nor that what SPIN says is better for it.
- **Not texts without full stops.** The rule finds a last sign that tells much of the next word; a text with no such sign, or speech, would have none to find.
- **Not that the full stop measure is complete.** Full stops before a quote were counted as other last signs, in book 778 at least.
- **Not that the gain comes only from where phrases end.** The learned rule ended about 1.6 times as many phrases as there are full stops, so it cut runs of words before more often; without phrase starts, it read better than phrases told after a full stop (0.0053 against 0.0027), and in experiment 46 runs of three words cost 0.015. Part of the gain may come from cutting runs more often; this was not measured apart.
- **Not that nothing was told in choosing the rule.** Its setting of 0.6 bit was chosen on the practice books partly by its F1 against full stops; in the official run nothing was told.
- **Not why some last letters end phrases**, nor why the rule works less well on some books.
- **Not the chat's answers, nor councils or many peers.** One or two peers a course; words are not yet allowed with a council.

### Run it again

```sh
python3 examples/reading/texts.py   # the books, once
caffeinate -i cargo run --release --example stacking -- target/texts official 47   # about 3 minutes (187 s), 12 runs at a time
cargo run --release --example stacking -- target/texts rehearsal 47   # the practice the predictions come from (about 3 minutes)
cargo run --release --example stacking -- target/texts practice 47   # the practice books, 8 courses
SIGNS=0.5 ONLY="last sign, phrase starts" cargo run --release --example stacking -- target/texts practice 47   # a setting tried (also 0.25, 0.75, 1)
```

`SIGNS`, `PHRASES`, `PHRASE_CHANCE`, `FURTHER`, `DEEPER`, `USUAL`, `DISCOUNT`, `BORN`, `LONGEST` and `ONLY` must not be set for the official run: its first line ends "phrases end after the last signs that alone usually spare the next word more than 0.6 bits more than all last signs, or after the words after which the word before spares it 1 bits less, or at random with a chance of 0.08". The first rule by last sign ran an earlier version of the code.

## 48. Does SPIN learn to take turns from plays, and does what it says after a line answer it?

*Predictions written on 2 January 2027, before the official plays were read for this experiment. They were revised the same day after a review, still before: the first text is in commit a5708be.* The review found:
- **A scoring error**: with the marks taken out, the first play is shorter, and the row of turns unmarked was scored on the first letters of the second play, in the other language; its bits looked 0.065 worse than they were.
- **Plays badly cleaned**: names followed by a direction in underscores were not taken for speakers, so turns merged and names stayed in speech (41 % of the turns of Le Mariage de Figaro, 54 % of La Mère coupable); and prefaces became turns, so that two official plays, Le Mariage de Figaro and Le Barbier de Séville, had almost no dialogue in the letters read.
- **Bits counted the marks themselves**, easy to foresee, in the rows with marks; the claim "most at the start of turns" went against the rehearsal data; the measure of answers after their own line was easy to pass; and smaller points.

What changed, before any official play was read: the cleaning (each play begins at its first act, told for 6 plays whose table of contents or preface holds one; names before a direction in underscores or in a direction left open onto the next lines; lines wholly in underscores cut as directions; words in italics kept), 45,000 letters of each play instead of 50,000 (Le Médecin malgré lui is short), the scored letters, bits on letters that are not marks, a rehearsal of 32 courses, and all the predictions.

### Question

So far SPIN read novels, and in the chat it goes on with what it is told, in the same voice: it does not answer. A play is made of turns, each answering the one before. If each turn begins with the same mark, can SPIN learn where turns begin and end, so that after a line it speaks a turn of its own that ends as turns end? Do the marks help it foresee? And does what it says depend on the line, as an answer does?

It does not try to give lines a meaning, nor to tell who speaks.

### Setup

- **Plays** (`examples/reading/plays.py`): 16 public-domain plays from Project Gutenberg, 8 French and 8 English. Each play begins at its first act or scene. The name of the character who speaks is replaced by the same turn mark, "qq", a word none of the plays uses; directions in brackets, parentheses, or in underscores after a name or at the start of a turn, headings of acts and scenes, and Project Gutenberg's start and end are cut; the rest is cleaned as the books are. SPIN is never told who speaks, only that a turn begins. Some noise is left: directions written as plain prose (Shaw, Wilde), some names missed, most in Cyrano de Bergerac (rehearsal only), and some directions kept.
- **Courses** (`examples/dialogues`): a French play then an English one, or the other way round, the first 45,000 letters of each; the last half of each play, as the row shows it, is scored, each letter before it is learned.
- **Peers**: as in the chat: they ask all, learn twice the letters that surprised them by 5 bits, and each has a stage of words that cuts where its surprise usually rises and counts after the three words before; peers are born new.
- **Lines answered**: after each course, 40 turns of the last play that SPIN did not read (after its first 45,000 letters), each with the turn that follows it. A copy of SPIN reads the line, with its mark; with marks, how surprised it is by the mark that follows is measured, then the mark is given; and SPIN draws up to 200 letters at warmth 1, stopping when it says the mark, as a turn ends.

**Rows**:
- turns unmarked: the marks taken out, the turns running on;
- turns marked: the way tested, the row the others are measured against;
- marks at random places: as many marks, before words drawn at random, the true ones taken out;
- turns marked, each a phrase with its start known: a phrase ends after each mark (`Phrasing::Word`), so the first word of a turn is foreseen after the start of a phrase, and the words of the turn before are not counted as runs.

**Measures**:
- bits per letter on the letters of the plays, not the marks, the same letters in every row; bits of the first 20 letters of each turn (after its mark, where there is one); against turns marked, course by course;
- how surprised SPIN is by the mark after a line (bits of its 3 letters), and by the marks in the plays;
- answers that end by the mark, as turns do, and of these the share that end after a full stop, as the mean of the courses; their length against the true answers';
- whether the answer depends on the line: the bits SPIN needs to read the true answer after its own line, against after another of the 40 lines; and the share of the words SPIN says that are in the true answer, against in another answer.

**Cost.** Marks add about one word to each turn. No message is added.

| Given | Learned |
|---|---|
| Plays with each turn marked by "qq" | Where turns begin and end; what follows a mark |

**Where the numbers come from** (`target/exp48/`):
- **Practice plays** (L'Avare 6318, Don Juan 5130; The Importance of Being Earnest 844, Arms and the Man 3618; 8 courses; `practice.txt`): marks made the first 20 letters of turns 0.049 bit per letter easier to foresee (unmarked better in 1 of 8 courses), and letters that are not marks 0.005 harder (unmarked better in 7 of 8); marks at random places were 0.022 worse than true marks, and 0.060 at turn starts. With marks, 71 % of answers ended by saying the mark, 68 % of those after a full stop, against 12 % with marks at random places.
- **Earlier probes** (`probe1.txt` to `probe4.txt`): with the plays as first cleaned and the scoring error; not to be read for numbers.
- **Rehearsal**: the 8 plays that are not official, 4 French (L'Avare, Don Juan, La Mère coupable 34841, Cyrano de Bergerac 1256) and 4 English (The Importance of Being Earnest, Arms and the Man, An Ideal Husband 885, The Admirable Crichton 3490), 32 courses, the practice courses among them (`pred.txt`); the predictions are written from them.
- **Official plays**: Le Mariage de Figaro 20577, Le Barbier de Séville 36826, Musset's Comédies I 20246, Le Médecin malgré lui 20498; Pygmalion 3825, The Playboy of the Western World 1240, The Rivals 24761, She Stoops to Conquer 383; 32 courses. No experiment has read any of the 16 plays before.
- **Why these bounds**: on the rehearsal, the differences course by course spread with a standard deviation of 0.026 bit per letter for unmarked against marked, 0.033 at turn starts, 0.019 and 0.030 for marks at random places, and 0.014 for the bits of an answer after its own line against another; over 32 courses a mean moves by about 0.009, 0.012, 0.007, 0.010 and 0.005 by chance (twice the standard deviation over the root of 32; a rough guide; courses share plays). Much of the spread comes from births: with marks, 10 courses of 32 ended with one peer, against 4 unmarked. Prediction 2 leans on them most: over the 20 courses with two peers in both rows the cost of marks was 0.016, and on the practice plays, where every course had two peers, 0.005.

**On the rehearsal**, mean over the 32 courses, as printed on the summary lines:

| Row | Bits, letters not marks | against | Turn starts | against | Ended by the mark | after a full stop | Answer length (true 113) | One peer at the end |
|---|---|---|---|---|---|---|---|---|
| turns unmarked | 2.266 | −0.025 (30 of 32 better) | 2.125 | +0.020 (10 of 32 better) | 0 % | — | 200 | 4 of 32 |
| turns marked | 2.291 | | 2.105 | | 80 % | 67 % | 97 | 10 of 32 |
| marks at random places | 2.302 | +0.011 (7 of 32) | 2.144 | +0.038 (5 of 32) | 82 % | 12 % | 95 | 5 of 32 |
| turns marked, each a phrase with its start known | 2.289 | −0.003 (27 of 32) | 2.097 | −0.009 (27 of 32) | 80 % | 66 % | 97 | 9 of 32 |

- **Marks helped at the start of turns, and cost on the other letters**: the first 20 letters of turns were 0.020 bit per letter easier to foresee with marks (unmarked better in only 10 of 32 courses), but the letters that are not marks, turn starts included, 0.025 harder (unmarked better in 30 of 32). Over the 20 courses with two peers in both rows, 0.031 easier at turn starts (in 19 of 20) and 0.016 harder on the letters that are not marks (in 20 of 20). A possible cause of the cost, not measured: the mark takes the place of the word before, and of a word in the runs of three.
- **True marks, not any marks**: marks at random places were 0.038 worse at turn starts (5 of 32 courses better) and 0.011 worse on the letters that are not marks (7 of 32).
- **It took turns as turns end**: after a line, the mark that would begin the answer cost 3.1 bits over its 3 letters; given the mark, SPIN ended 80 % of its answers by saying it (60 % in the worst course), 67 % of those after a full stop (54 % in the worst), against 12 % with marks at random places, which end as often but anywhere. True turns end after a full stop nearly always, and about one word in ten is followed by one. Its answers were a little shorter than the true ones, 97 letters against 113.
- **The line helped its answer only a little**: the true answer cost 0.006 bit per letter less after its own line than after another (in 20 of 32 courses), 0.009 less without marks (28 of 32); SPIN's words were 0.5 point more often in the true answer than in another (21 of 32). A possible cause, not measured: the line and its answer share the words of a scene, and SPIN counts at most the three words before.
- **Knowing where a turn begins helped a little more**: 0.003 bit per letter, and 0.009 at turn starts (27 of 32 courses).
- **Births**: with marks, 10 courses of 32 ended with one peer, against 4 unmarked and 5 with marks at random places. Why was not measured.
- **Cost**: the run held at most 5.2 GB (`/usr/bin/time -l`) and took 95 s.

### Predictions

**Checks, not predictions:** 128 lines, 4 rows for each of the 32 courses; 40 lines answered in each.

**Predictions**, on the 8 official plays, 32 courses. A row's difference is the mean over the courses of its value minus that of turns marked, as printed on its summary lines ("against"), with the courses where it did better; shares are the means of the courses, as printed. A bound counts as within it.
1. **Marks help at the start of turns.** Over the first 20 letters of turns, turns unmarked at least 0.01 bit per letter worse than turns marked, better in at most 14 of 32 courses.
2. **But they cost on the letters that are not marks.** Turns unmarked at least 0.002 better than turns marked there, better in at least 20 of 32 courses.
3. **True marks, not any marks.** Marks at random places at least 0.02 worse at turn starts, and not better on letters that are not marks (a difference of at least 0).
4. **SPIN takes turns as turns end.** With turns marked, at least 60 % of its answers end by saying the mark, and at least 50 % of those after a full stop; with marks at random places, at most 25 % of those after a full stop.
5. **Its answers barely depend on the line.** With turns marked, the bits of the true answer after its own line are within 0.02 of those after another line; and the share of SPIN's words that are in the true answer is within 0.03 of that in another answer.

Prediction 5 is nearly a check: on the rehearsal the differences were a quarter of the bounds or less. Prediction 1 is the tightest: the rehearsal gave 0.020, and 10 courses better. Not predicted, but reported: each course; the surprise of the mark after a line; answer lengths; births; turns marked, each a phrase with its start known; samples of lines and answers.

### Results

**The run.** The 8 official plays, 32 courses of 2 plays, 4 rows each, read in 91 s on 18 cores, 12 runs at a time, holding at most 5.7 GB (`/usr/bin/time -l`; `target/dialogues.html`). The first line printed was "experiment 48: 32 courses of 2 plays, 45000 letters each, the last 22500 of each scored; the first 20 letters of each turn measured apart; 40 lines of the last play answered, 200 letters at most"

**The checks held:** 128 lines, 4 rows for each of the 32 courses; 40 lines answered in each.

**On the official plays**, mean over the 32 courses, as printed on the summary lines:

| Row | Bits, letters not marks | against | Turn starts | against | Ended by the mark | after a full stop | Answer length (true 109) | One peer at the end |
|---|---|---|---|---|---|---|---|---|
| turns unmarked | 2.254 | −0.007 (28 of 32 better) | 2.144 | +0.026 (2 of 32 better) | 0 % | — | 200 | 11 of 32 |
| turns marked | 2.261 | | 2.118 | | 76 % | 61 % | 104 | 11 of 32 |
| marks at random places | 2.285 | +0.023 (3 of 32) | 2.166 | +0.048 (2 of 32) | 80 % | 10 % | 97 | 12 of 32 |
| turns marked, each a phrase with its start known | 2.261 | −0.001 (25 of 32) | 2.115 | −0.003 (26 of 32) | 75 % | 61 % | 105 | 11 of 32 |

**Predictions: all 5 held.**

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Turn starts: unmarked at least 0.01 worse than marked, better in at most 14 of 32 | +0.0264, better in 2 of 32 | yes |
| 2 | Letters that are not marks: unmarked at least 0.002 better, better in at least 20 of 32 | −0.0074, 28 of 32 | yes |
| 3 | Marks at random places: at least 0.02 worse at turn starts, and not better on letters that are not marks | +0.0481 and +0.0234 | yes |
| 4 | Marked: at least 60 % of answers end by the mark, at least 50 % of those after a full stop; random: at most 25 % after a full stop | 76 %, 61 %; 10 % | yes |
| 5 | Marked: the true answer's bits after its own line within 0.02 of after another; word shares within 0.03 | −0.0009; +0.0008 | yes |

**How much chance moves these numbers**, from the differences course by course on the official plays (one standard error, over 32 courses; a rough guide): unmarked against marked by about 0.0027 bit per letter, and 0.0051 at turn starts; marks at random places by 0.0035 and 0.0053; the true answer after its own line against another by 0.0017, and the word shares by 0.0031.

**What it shows:**
- **SPIN learned to take turns.** Reading plays whose turns begin with a mark, then given a line it had not read and the mark of its answer, it ended 76 % of its answers by saying the mark (50 % in the worst course), 61 % of those after a full stop (36 % in the worst), as turns end; with marks at random places, which end as often, 10 % after a full stop. After a line, the mark that would begin the answer cost 3.7 bits over its 3 letters (3.1 on the rehearsal); the marks inside the plays, 1.2 bits per letter, about 3.5 over their 3 letters. Answers averaged 104 letters against 109 for true ones, but this counts those that never said the mark, cut at 200 letters; with marks at random places, 97.
- **Marks helped at the start of turns, and cost on the letters that are not marks.** The first 20 letters of turns were 0.026 bit per letter easier to foresee with marks (unmarked better in 2 of 32 courses), but the letters that are not marks, turn starts included, 0.007 harder (unmarked better in 28 of 32). Over the 18 courses with two peers in both rows: 0.032 easier at turn starts (in 18 of 18), 0.009 harder on the letters that are not marks (17 of 18). A possible cause of the cost, not measured: the mark takes the place of the word before, and of a word in the runs of three.
- **True marks, not any marks.** Marks at random places were 0.048 worse at turn starts and 0.023 worse on the letters that are not marks (better in 2 and 3 of 32 courses).
- **But its answers did not answer.** The true answer cost as many bits after its own line as after another (−0.0009 bit per letter, fewer in 15 of 32 courses), and SPIN's words were as often in the true answer as in another (+0.0008). On the rehearsal the line had helped a little (0.006, 0.009 without marks); here no measurable help in any row (−0.0009 with marks, standard error 0.0017). A possible cause, not measured: SPIN counts at most the three words before, so a line is soon out of reach; what it says after a line follows the last words and the mark, not the line.
- **Knowing where a turn begins helped a little more**: 0.001 bit per letter, and 0.003 at turn starts (26 of 32 courses).
- **Births**: as many courses ended with one peer with and without marks here, 11 of 32 (8 of them the same courses); on the rehearsal, 10 against 4.
- **What it said**, after the course 20577 then 3825, given the line "he'll make a bad use of it, i'm afraid.": "oh, don't be in the deliza"; and after "i suppose we must give him a fiver.": "you know, pickering, i never had the…", then garbled letters, then more words, up to 200 letters. It answers in the voice of a play, without answering.
- **Cost.** 27.0 million numbers held at the end with marks, against 26.6 million without; a course took 7.8 s against 7.5 s, as a rough guide, 12 at a time. No message is added.
- **The answer to the question, here: partly.** SPIN learns from plays to take turns: after a line it speaks a turn that ends as turns end, and true marks help it foresee how turns begin. But what it says after a line does not depend on the line: it takes its turn without answering.

### What this does not show

- **Not answers.** Nothing in SPIN links a line to its answer beyond the three words before; a question and its answer, or words with a meaning, are still to come.
- **Not who speaks, nor dialogue in novels.** The mark says only that a turn begins.
- **Not clean plays.** Some names and directions are left, most in Cyrano de Bergerac (rehearsal) and in the French official plays.
- **Not the chat.** The chat's way of dialogues reads two French plays and hears each message as a turn; its answers were not measured.

### Run it again

```sh
python3 examples/reading/plays.py   # downloads the 16 plays from Project Gutenberg (3.2 MB) and cleans them
caffeinate -i cargo run --release --example dialogues -- official   # about 2 minutes (91 s), 12 runs at a time
cargo run --release --example dialogues -- rehearsal   # the practice the predictions come from (95 s)
cargo run --release --example dialogues -- practice   # the practice plays, 8 courses
```

`THREADS` and `ONLY` must not be set for the official run: its first line ends "40 lines of the last play answered, 200 letters at most". The first official run stopped before reading any play: the cleaned Le Médecin malgré lui (49,807 letters) was under the 50,000 letters the code asked of each play (45,000 read, 5,000 for the lines answered); the code now asks for 4,000 after those read, and the check that 40 lines are answered in each course stands.

## 49. With attention made of counts, does what SPIN says after a line depend on the line?

*Predictions written on 2 January 2027, before the official conversations were read for this experiment. They were revised the same day after a review, still before: the first text is in commit abf7a95.* The review found:
- **One course skewed every interview number**: a second peer was born in it in the row without attention only, and its answers in interviews cost 2.76 bits per letter against 1.84 to 1.88 in the other rows.
- **The random control could not fail**: it answered with the same random notebook after the line and after another line, so its gap could only be the first row's.
- **Attention made the turn mark harder to foresee** (about 0.3 bit more on its first letter), so fewer answers ended by the mark, and this was not measured.
- **The reading scored was 95 % theatre**: scenes are short, and after the few interviews the course read scenes in a row. And smaller points: seconds, the count behind prediction 2, causes stated as facts, the titles of predictions 6 and 7, pairs across conversations, and credits.

What changed, before any official conversation was read: courses read pieces of about 3,000 letters, cut at turns, from interviews and theatre evenly (no second peer was then born on the rehearsal); the control learns its links from a line drawn at random but foresees the turn from the true line, with no copy; attention leaves the odds of going on with the mark as they were; the marks' bits are printed; the count of courses behind prediction 2 is printed; and the predictions were written again from the new rehearsal.

### Question

In experiment 48 SPIN took turns from plays, but what it said after a line did not depend on the line: it counts at most the three words before, and a line is soon out of reach. A large language model holds the whole line within reach by attention: for each word it writes, it weighs every word before and draws on the heaviest, with weights learned by gradients through many layers. This asks whether a much simpler attention, made of counts and surprise, makes answers depend on their line. After each turn, the words of the line are kept in a notebook, weighted by how surprising each was; while the answer is read or said, they lead to the words that usually come in an answer to them, and may be said again.

It does not try to give words a meaning, nor to reason.

### Setup

- **Conversations** (`examples/reading/claire.py`): two parts of Claire-Dialogue-French (OpenLLM-France, CC BY-NC-SA 4.0, downloaded with a Hugging Face account that accepted its terms): interviews recorded in Orléans (ESLO, 392 conversations) and scenes of classical theatre (25,184). Each turn begins with the turn mark "qq", in place of the speaker; tags such as [NOISE] or [PII] (a name taken out) are cut; the rest is cleaned as the plays of experiment 48. All in French.
- **Courses** (`examples/answers`): at most 150,000 letters of interviews and 150,000 of theatre, at most 4 interviews and 80 scenes, the last one cut at a turn, read in pieces of about 3,000 letters cut at turns, from whichever of the two was read least so far. Each course takes the next interviews and scenes (5 and 100 apart), so no two courses share one. The last half of what it reads is scored, each letter before it is learned, on letters that are not marks; the marks' letters are scored apart. Conversations follow each other with nothing between, and pieces of different conversations alternate, so at each change of piece a turn is learned as an answer to a turn of another conversation: noise, about 120 pairs a course. Interviews and theatre are about even on average (48 % of the scored half is interviews on the rehearsal); in 3 courses of the rehearsal, and 3 of the official conversations, the 4 interviews hold fewer than 150,000 letters (57,000 to 118,000).
- **Peers**: as in the chat's way of dialogues: they ask all, learn twice the letters that surprised them by 5 bits, and each has a stage of words that cuts where its surprise usually rises and counts after the three words before; peers are born new. On the rehearsal, every run ended with one peer.
- **Attention** (`src/texts/attention.rs`, in the stage of words): when the mark ends a turn, the words of that turn go into the notebook, each weighted by the bits the reader of letters needed for it, the weights summing to 1. The turn that follows is counted as an answer to them: for each word of the line (met at least twice), the answers in which each word came. While the next turn is read or said, each word gets a mass: for each word of the notebook, its weight times how much more often the word came in answers to it than in any answer (once the word of the line was in 3 lines answered, and the pair met twice), times 0.5; plus, for the words of the notebook themselves, their weight times 0.5 (copy). At each letter, the words that begin with the letters of the word begun give odds of the next letter, mixed into the stage's odds with a share of at most 0.3, 0.3·m/(m + 0.1) for a mass m; where the letters begun could begin the mark, the odds of going on with it are kept as they were. It learns as it reads, and keeps learning.
- **Lines answered**: after each course, 40 pairs of a turn and the turn that follows it, spread over the next interview it did not read, and 40 over the next 20 scenes. For each pair: the bits of the true answer, per letter, after its own line and after another line of the same 40 (the one 20 further); and, on a copy given the line and the mark, what SPIN says, up to 200 letters or until it says the mark.

**Rows**:
- turns marked, no attention: the chat's way of dialogues before this experiment, the row the others are measured against;
- attention: the way tested;
- links only: no copy;
- copy only: no links;
- all words of the line, equal weights: no surprise in the weights;
- links only, learned from lines drawn at random: each turn is learned as an answer to a line drawn among the last 50, not the line just before; it is still foreseen from the line just before, with no copy.

**Measures**, for interviews ("spoken") and theatre ("played") apart: bits of the true answer after its own line, against the first row; bits after its own line minus after another line (below zero: the line helps foresee its answer), and that gap against the first row's, course by course, as printed; the share of the words SPIN says that are in the true answer, minus in another, and in the line; answers ended by the mark; bits per letter of the reading, and of the marks, against the first row.

**Cost.** The links: about 1 million numbers more held, against about 43 million; no message is added.

| Given | Learned |
|---|---|
| Turns marked; a notebook weighted by surprise; how much more often a word comes in answers to a word; the shares 0.5 and 0.3 | Which words come in answers to which words |

Claire credits its sources: ESLO (Laboratoire Ligérien de Linguistique, Orléans, CNRS) and Théâtre Classique (Paul Fièvre). Nothing from Claire is in the repository: the files stay in `target/`, which git leaves out.

**Where the numbers come from** (`target/exp49/`):
- **A first try** (`probe1.txt`, an earlier version; practice: interviews 0 to 39, scenes 0 to 799; 8 courses): attention to the 8 most surprising words of the line made the true answer 0.146 bit per letter easier to foresee in interviews and 0.036 in theatre, against no attention; all words of the line with equal weights did as well or better (theatre 0.072).
- **Settings tried** (`tune-*.txt`, the same earlier version): keeping all the words of the line (surprise weights), 16, or 8: theatre 0.068, 0.052 and 0.036 easier; with all words, a share of 0.5 or 0.15 instead of 0.3, or a copy of 0.25 instead of 0.5, changed theatre by less than 0.02. All the words of the line were kept. Equal weights already read better than surprise weights on practice. (The first tunings with two settings at once ran without them, a shell quoting error; those were run again.)
- **Practice** (`practice.txt`, the present code, 8 courses): attention made the true answer 0.062 easier in theatre (8 of 8) and the gap 0.025 more negative (8 of 8).
- **Rehearsal** (`pred.txt`; interviews 40 to 199, scenes 1,000 to 4,199; 32 courses); the predictions are written from them.
- **Official**: interviews 200 to 359, scenes 5,000 to 8,199; 32 courses. No experiment has read Claire before.
- **Why these bounds**: on the rehearsal, the differences course by course spread, for attention against the first row, with a standard deviation of 0.0035 bit per letter of reading, 0.020 for the true answer in theatre and 0.057 in interviews, and 0.019 for the gap in theatre against the first row's; 0.010 for links only against links learned from lines drawn at random, in theatre. Over 32 courses a mean moves by about 0.0012, 0.007, 0.020, 0.007 and 0.004 by chance (twice the standard deviation over the root of 32; a rough guide). Interviews spread more: the interview held out after interviews 155 costs 2.5 bits per letter in every row.

**On the rehearsal**, mean over the 32 courses, as printed on the summary lines:

| Row | Bits | against | True answer, interviews | against | Gap, interviews | True answer, theatre | against | Gap, theatre | against |
|---|---|---|---|---|---|---|---|---|---|
| turns marked, no attention | 1.899 | | 1.850 | | −0.049 | 2.326 | | −0.005 | |
| attention | 1.869 | −0.030 (32 of 32) | 1.798 | −0.052 (26 of 32) | −0.080 | 2.268 | −0.057 (32 of 32) | −0.029 | −0.024 (30 of 32) |
| links only | 1.867 | −0.032 (32 of 32) | 1.830 | −0.020 (24 of 32) | −0.052 | 2.282 | −0.043 (32 of 32) | −0.006 | −0.001 (22 of 32) |
| copy only | 1.912 | +0.013 (0 of 32) | 1.847 | −0.003 (17 of 32) | −0.078 | 2.299 | −0.026 (28 of 32) | −0.038 | −0.033 (30 of 32) |
| all words of the line, equal weights | 1.866 | −0.032 (32 of 32) | 1.800 | −0.051 (26 of 32) | −0.076 | 2.265 | −0.061 (32 of 32) | −0.025 | −0.020 (30 of 32) |
| links only, learned from lines drawn at random | 1.874 | −0.025 (32 of 32) | 1.839 | −0.012 (21 of 32) | −0.043 | 2.297 | −0.029 (32 of 32) | −0.004 | +0.001 (14 of 32) |

The gap is the bits of the true answer after its own line minus after another line; "against" gives the mean difference with the first row and the courses where the row did better (fewer bits, or a more negative gap).

- **Attention made the true answer easier to foresee**: 0.057 bit per letter in theatre (32 of 32 courses) and 0.052 in interviews (26 of 32), against no attention; it read 0.030 better overall (32 of 32).
- **The answer depended more on its own line**: the gap went from −0.005 to −0.029 in theatre, more negative in 30 of 32 courses, and from −0.049 to −0.080 in interviews, in 22 of 32 (with a wider spread). Without attention, interviews already show a gap; a possible cause, not measured: an answer there often goes on from the last words of the line.
- **Copying made that dependence, the links did not**: links only left the gap where it was (theatre −0.006), yet made answers 0.043 easier in theatre and reading 0.032 better; copy only made the gap as large as attention did (theatre −0.038) but read 0.013 worse.
- **But links learned from the true lines helped more than links learned from lines drawn at random**: 0.015 bit per letter in theatre (better in 32 of 32 courses), 0.009 in interviews (28 of 32), and 0.007 in reading (32 of 32). Links from lines drawn at random still helped (0.029 in theatre). A possible reading, not measured: the links learn mostly what is said in such conversations, and a little what answers what.
- **Surprise in the weights did not help**: all words of the line with equal weights read 0.003 better than surprise weights (in 32 of 32 courses) and foresaw answers in theatre 0.003 better (26 of 32).
- **What SPIN says was not closer to the true answer**: its words were 0.8 point more often in the true answer than in another, with attention, in interviews, and 0.5 in theatre; without attention, 1.6 and 0.1.
- **Marks and turns**: attention leaves the odds of the marks as they were, so their bits stayed the same in every row (1.057 per letter; per course, within 0.0005, as learning twice differs a little); answers ended by the mark 88 % of the time with attention in interviews and 84 % in theatre, against 87 % and 86 % without.
- **Cost**: the run held at most 8.4 GB (`/usr/bin/time -l`) and took 337 s; a course 20.4 s with attention, 18.9 s without, as a rough guide, 12 at a time.

### Predictions

**Checks, not predictions:** 192 lines, 6 rows for each of the 32 courses; 40 lines of interviews and 40 of theatre answered in each.

**Predictions**, on the official conversations, 32 courses. A row's difference is the mean over the courses of its value minus that of turns marked, no attention, as printed on its summary lines ("against"), with the courses where it did better; a gap against the first row's is printed the same way ("own line against another, against"). A bound counts as within it.
1. **Attention makes the true answer easier to foresee.** In theatre, at least 0.03 bit per letter fewer than without attention, fewer in at least 28 of 32 courses; in interviews, fewer in at least 20 of 32.
2. **The answer depends more on its own line.** In theatre, the gap with attention at least 0.01 more negative than without, more negative in at least 24 of 32 courses.
3. **Links learned from the true lines help more than from lines drawn at random.** In theatre, the true answer with links only at least 0.005 bit per letter fewer than with links learned from lines drawn at random (the difference of their "against" values).
4. **Copying makes the dependence, the links do not.** In theatre, links only and links learned from lines drawn at random: gaps within 0.005 of the first row's; copy only: at least 0.01 more negative than the first row's.
5. **Attention helps reading.** At least 0.015 bit per letter better than without, better in at least 30 of 32 courses.
6. **Surprise in the weights does not help.** The bits of all words with equal weights minus those of attention between −0.01 and 0 (the difference of their "against" values).
7. **What SPIN says is not closer to the true answer by more than 3 points.** With attention, its words in the true answer minus in another within 0.03 of zero, in interviews and in theatre.

Prediction 7 is nearly a check. Not predicted, but reported: each course; the gaps in interviews; the marks' bits; the share of words said that are in the line; answers ended by the mark; samples.

### Results

**The run.** The official conversations, 32 courses, 6 rows each, read in 354 s on 18 cores, 12 runs at a time, holding at most 7.9 GB (`/usr/bin/time -l`; `target/answers.html`). The first line printed was "experiment 49: 32 courses, 150000 letters of interviews and 150000 of plays each; the last half scored; 40 lines of interviews and 40 of plays answered, 200 letters at most; attention to all the words of the line, weighted by surprise, copy 0.5, weight 0.3"

**The checks held:** 192 lines, 6 rows for each of the 32 courses. The lines answered are not printed; counted from the conversations held out, 40 of interviews and 40 of theatre in every course. (On the rehearsal, one course had only 37 lines of interviews; this was not seen before the official run.) Every run ended with one peer.

**On the official conversations**, mean over the 32 courses, as printed on the summary lines:

| Row | Bits | against | True answer, interviews | against | Gap, interviews | True answer, theatre | against | Gap, theatre | against |
|---|---|---|---|---|---|---|---|---|---|
| turns marked, no attention | 1.902 | | 1.876 | | −0.051 | 2.342 | | −0.000 | |
| attention | 1.872 | −0.030 (32 of 32) | 1.831 | −0.045 (29 of 32) | −0.070 | 2.284 | −0.058 (32 of 32) | −0.023 | −0.023 (30 of 32) |
| links only | 1.871 | −0.032 (32 of 32) | 1.854 | −0.021 (24 of 32) | −0.049 | 2.300 | −0.042 (32 of 32) | −0.001 | −0.001 (17 of 32) |
| copy only | 1.914 | +0.012 (1 of 32) | 1.879 | +0.004 (12 of 32) | −0.069 | 2.317 | −0.026 (26 of 32) | −0.028 | −0.028 (27 of 32) |
| all words of the line, equal weights | 1.870 | −0.032 (32 of 32) | 1.833 | −0.043 (27 of 32) | −0.065 | 2.281 | −0.062 (32 of 32) | −0.020 | −0.019 (29 of 32) |
| links only, learned from lines drawn at random | 1.877 | −0.026 (32 of 32) | 1.860 | −0.016 (24 of 32) | −0.043 | 2.312 | −0.030 (32 of 32) | −0.003 | −0.003 (20 of 32) |

**Predictions: all 7 held.**

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Theatre: at least 0.03 fewer bits for the true answer with attention, fewer in at least 28 of 32; interviews: fewer in at least 20 of 32 | −0.0579, 32 of 32; 29 of 32 | yes |
| 2 | Theatre: the gap with attention at least 0.01 more negative than without, in at least 24 of 32 | −0.0226, 30 of 32 | yes |
| 3 | Theatre: links only at least 0.005 fewer bits than links learned from lines drawn at random | 0.0118 fewer | yes |
| 4 | Theatre: gaps of links only and of links from random lines within 0.005 of the first row's; copy only at least 0.01 more negative | −0.0010, −0.0026; −0.0278 | yes |
| 5 | Reading: at least 0.015 better with attention, in at least 30 of 32 | −0.0299, 32 of 32 | yes |
| 6 | Bits of equal weights minus attention's between −0.01 and 0 | −0.0025 | yes |
| 7 | With attention, words in the true answer minus in another within 0.03 of zero | +0.0012 in interviews, +0.0027 in theatre | yes |

**How much chance moves these numbers**, from the differences course by course on the official conversations (one standard error, over 32 courses; a rough guide): attention against the first row by about 0.0007 bit per letter of reading, 0.0053 for the true answer in theatre and 0.0072 in interviews, 0.0049 for the gap in theatre and 0.0090 in interviews; links only against links from random lines, 0.0013 in theatre.

**What it shows:**
- **With attention made of counts, the true answer was easier to foresee**: 0.058 bit per letter in theatre (32 of 32 courses) and 0.045 in interviews (29 of 32), against no attention; it read 0.030 better overall (32 of 32).
- **The answer depended more on its own line**: in theatre the gap went from −0.000 to −0.023, more negative in 30 of 32 courses: without attention, the true answer cost as much after its own line as after another, with attention less. In interviews the row without attention already showed a gap (−0.051, fewer in 29 of 32 courses; a possible cause, not measured: an answer there often goes on from the last words of the line), and attention made it −0.070, more negative in 22 of 32, with a wider spread (standard error 0.009).
- **Copying made that dependence, the links did not**: links only left the gap where it was (theatre −0.001), yet made answers 0.042 easier in theatre and reading 0.032 better; copy only made the gap about as large as attention did (theatre −0.028) but read 0.012 worse. The rows with one part give it all the mass: links only runs the links at twice their weight in attention, copy only the copy.
- **Links learned from the true lines helped more than links learned from lines drawn at random**: 0.012 bit per letter in theatre (better in 31 of 32 courses), 0.006 in interviews (23 of 32), 0.006 in reading (32 of 32); links from lines drawn at random still helped (0.030 in theatre): they kept about 72 % of the gain of links learned from the true lines in theatre, 74 % in interviews and 80 % in reading. A possible reading, not measured: the links learn mostly what is said in such conversations, and a little what answers what.
- **Surprise in the weights did not help**: equal weights read 0.0025 better (32 of 32 courses) and foresaw answers in theatre 0.004 better (27 of 32).
- **What SPIN said was not closer to the true answer**: with attention, its words were 0.1 point more often in the true answer than in another in interviews, 0.3 in theatre. It said more words of the line: 10 % in interviews, against 7 % without attention. After "bien madame pour commencer est ce que vous pourriez me dire comment on fait une omelette chez vous .", it said "vous vous de larousse ." (copy only said the same); without attention, "une juste de la si comprendre me fais…". It still babbles.
- **Marks and turns**: attention leaves the odds of the marks as they were; their bits were 1.066 per letter in every row (per course within 0.001). Answers ended by the mark 88 % of the time with attention in interviews and 84 % in theatre, against 87 % and 87 % without.
- **Cost**: 43.3 million numbers held at the end with attention, against 42.0 million without, 3 % more; a course took 21.6 s against 19.9 s, as a rough guide, 12 at a time. No message is added.
- **Correction to the setup**: 3 courses of the rehearsal and 5 of the official conversations read fewer than 150,000 letters of interviews (57,000 to 141,000), not 3 and 3; the figures in the setup were counted against a lower threshold.
- **The answer to the question, here: yes, in part.** With attention made of counts, what SPIN foresees after a line depends more on the line, and the true answer is easier to foresee, with no gradient and no layer; but the added dependence comes from copying the words of the line, links learned from lines drawn at random keep most of the links' gain, surprise adds nothing as a weight, and what SPIN says is not yet closer to the answer.

### What this does not show

- **Not answers.** What SPIN says does not answer; what changed is how easily it foresees the true answer.
- **Not attention as in a transformer.** One notebook, the line before, weighed by surprise or equally, with counts; no layers, no learned weights, no attention to its own answer so far.
- **Not other data.** French interviews and classical theatre only; question-answer sets such as PIAF, downloaded, were not used.
- **Not what the links learn.** Links from lines drawn at random keep most of their gain; that they learn the subject of a conversation more than what answers what is a reading, not measured. A possible cause of little learned of what answers what: 300,000 letters hold a few thousand pairs.
- **Not the chat's answers.** The chat's way of dialogues now attends, and reads Claire's interviews and theatre; its answers were not measured.

### Run it again

```sh
hf download OpenLLM-France/Claire-Dialogue-French-0.1 --repo-type dataset --include "FR/ESLO_interview/train.txt" --include "FR/TheatreClassique/train.txt" --local-dir target/data/claire   # an account that accepted its terms
python3 examples/reading/claire.py ESLO_interview TheatreClassique
caffeinate -i cargo run --release --example answers -- official   # about 6 minutes (354 s), 12 runs at a time, 8 GB
cargo run --release --example answers -- rehearsal   # the practice the predictions come from (337 s)
TOP=8 ONLY="attention" cargo run --release --example answers -- practice   # a setting tried
```

`TOP`, `EQUAL`, `COPY`, `WEIGHT`, `THREADS` and `ONLY` must not be set for the official run: its first line ends "attention to all the words of the line, weighted by surprise, copy 0.5, weight 0.3".

## 50. Does a sense of words by their neighbours, made of counts, help SPIN foresee and answer?

*Predictions written on 2 January 2027, before the official conversations were read for this experiment. They were revised the same day after a review, still before: the first text is in commit ded389b.* The review found:
- **The official courses would have scored almost no spoken text**: their spoken conversations are mostly TCOF conversations, much shorter than the ESLO interviews, so a course read about half as much of them. Pieces were taken from the pool read least in letters, so spoken text ran out early, and in most official courses the scored half would have held none. Pieces are now taken from the pool of which the least share was read, so both are spread over the whole course, however much there is of each.
- **Some held-out conversations give fewer than 40 lines**, and nothing said it. Lines are now printed for each course, and a course's answers of a kind count in the summary only with at least 20 lines.
- **Three words of the lists could never be found**: "sœur", "œil" and "cœur", written "soeur", "oeil" and "coeur" in the cleaned parts. They are now spelled so.
- **The sense found came mostly from determiners and numbers**: it is now printed for each kind of words.
- **The gap between own line and another line shrank with nearest words** in theatre: on the first rehearsal it was more negative than attention's in only 7 of 32 courses, and the first text said only that it "did not grow". It is now a prediction.
- **Families change from one placing to the next**, so a family's counts keep what its former words learned: now measured and printed.
- Smaller points: a word's nearest words drawn at random could be the word itself (now never); a chunk read without learning counted as the neighbour of the next one learned (now not); the header now prints every setting; a prediction held by construction is now a check; sense values are printed with 4 decimals; a rule for births is set; the cost of placing was overstated; the credits were checked against Claire's card.

All the numbers below come from the code as revised.

### Question

In experiment 49 the links from the words of a line to the words of its answer served only the exact words met: a link learned after "lyon" did nothing after "orléans". A large language model would place both near each other in a space of meanings learned by gradients, and a link would carry over. This asks whether a space of meanings made of counts, words near each other when the same words come before and after them, is found by SPIN as it reads, and whether it helps foresee and answer: through families of words in what follows the word before, and through nearest words in attention's links.

It does not try to ground words in anything but other words.

### Setup

- **Conversations** (`examples/reading/claire.py`): parts of Claire-Dialogue-French (OpenLLM-France; Hunter et al., 2023, "The Claire French Dialogue Dataset", arXiv 2311.16840), cleaned as in experiment 49: spoken conversations (ESLO interviews, then TCOF conversations, then CFPP2000 conversations, in that order) and scenes of classical theatre. Claire credits its sources: ESLO (Laboratoire Ligérien de Linguistique, Orléans; CC BY-NC-SA 4.0), TCOF (ATILF, Nancy; CC BY-NC-SA 2.0), CFPP2000 (CLESTHIA, Sorbonne Nouvelle; CC BY-NC-SA 3.0) and Théâtre Classique (Paul Fièvre, through FreDraCor; CC BY-NC-SA 4.0). Nothing from Claire is in the repository.
- **Courses** (`examples/senses`): at most 200,000 letters of spoken conversations (at most 5) and 400,000 of theatre (at most 140 scenes), read in pieces of about 3,000 letters, cut at turns, each from the pool of which the least share was read so far, so that both are spread over the whole course; the last half scored on letters that are not marks. Each course takes the next conversations and scenes (6 and 160 apart); the next conversation and the next 20 scenes give at most 40 lines of each to answer, as in experiment 49. A course's answers of a kind count in the summary only if it had at least 20 lines of that kind.
- **Peers**: as in the chat's way of dialogues, with attention as in experiment 49 (`ATTENDING`) in every row.
- **The sense of words** (`src/texts/senses.rs`, `Words::sensing`): as it learns, the stage counts, for each word, the word just before it and the word just after it. Every 20,000 words learned it places its words: the 3,000 most met that were met at least 5 times each get counts over the 1,000 most met words, on the left and on the right, weighted by how much more often the two meet than by chance (positive pointwise mutual information); its 10 nearest words are those whose weighted counts have the highest cosine with its own. A word joins the family of the nearest more met word whose cosine is at least 0.3, families named after their most met word. Families change from one placing to the next, and what was counted after a family stays with the family named when it was counted.
- **Families of the word before**: what follows is also counted after the family of the word before, and foreseen with it, between the letters of the word begun and the word before, when the word before is in the family of another word (a word alone in its family would be counted twice).
- **Nearest words in attention's links**: each word of the line also lends its weight, times its cosine, times 0.5, to its nearest words, whose links to answer words are then used too.
- **Sense found**: lists of French words of a kind, given only to measure: numbers (deux to mille, 19), days (7), months (12), family (15), body (14), subject pronouns (9), determiners (21), forms of être and avoir (15), places (10). For each chunk of a listed word that is placed, the share of its 5 nearest words that are of its own kind; against what drawing them at random among the placed chunks would give ("by chance"). Chunks, not words: "est " and "est, " count apart, and as the same kind.

**Rows**, all with attention as in experiment 49:
- attention, no senses: the row the others are measured against;
- families of the word before;
- nearest words in attention's links;
- families and nearest words: the way tested;
- families and nearest words, drawn at random: the nearest words of each word drawn among the other placed words, with the same cosines, and families made from them.

**Measures**: the sense found and by chance, for all kinds and for each; how often words were placed and how many changed family; bits per letter of the reading; bits of the true answer after its own line, and the gap after another line, in spoken conversations and theatre, against the first row, as in experiment 49; numbers held.

**Cost.** Counting neighbours and families: about 8 million numbers more held, against about 74 million. Nearest words make attention look up links for up to eleven times as many words: each word of the line and its 10 nearest.

| Given | Learned |
|---|---|
| Counting the word before and after; cosine over weighted counts; 3,000 words, 1,000 features, 10 nearest, families at 0.3, every 20,000 words; the share 0.5 | Which words are near which; their families; what follows a family |

**Where the numbers come from** (`target/exp50/`):
- **A first try** (`probe1.txt`; practice: conversations 0 to 47, scenes 0 to 1,279; 8 courses; the first code, before the review): the sense found was 0.368 of nearest words of their kind, against 0.009 by chance. But families used for every word before read 0.025 bit per letter worse than attention alone; nearest words in the links 0.003 better.
- **Families tried** (`rare-*.txt`, `fam-*.txt`, `own-*.txt`; the first code): used only for words before met fewer than 20 or 100 times, 0.002 and 0.006 worse; at a cosine of 0.5 for words met fewer than 20 times, 0.002 worse; tighter families (cosine 0.7) for every word, 0.035 worse: a word alone in its family was counted twice. Not using the family of a word alone in it: 0.0003 better for every word, 0.0001 worse at a cosine of 0.5, 0.001 worse for those met fewer than 20 times. The first was kept.
- **Links tried** (`links-*.txt`; the first code): a share of 1.0 or 2.0 instead of 0.5, and 5 nearest words instead of 10 with a share of 1.0, read within 0.001 of 0.5's 0.003 better. 0.5 and 10 were kept.
- **Practice** (`practice.txt`, 8 courses) and **practice on TCOF** (`practice-tcof.txt`: conversations 552 to 599, all TCOF, which the official set does not read; scenes 0 to 1,279; 8 courses), the code as revised. On TCOF a course read 84,115 letters of spoken conversations on the mean, against 189,632 in practice, 18 % of the scored half against 33 %; 7 of 8 courses had at least 20 spoken lines. The sense found was 0.328 against 0.011 by chance; families and nearest words read 0.0029 better than attention alone (8 of 8), drawn at random 0.0014 worse; the gap in theatre grew less negative by 0.0017 (more negative in 3 of 8). Unlike on the rehearsal, the true spoken answer got harder to foresee: 0.0027 with families and nearest words (better in 3 of 7 courses), 0.0044 with families alone (1 of 7), 0.0069 drawn at random (1 of 7); and families alone read 0.0002 worse (better in 3 of 8).
- **Rehearsal** (`pred.txt`; conversations 48 to 239, scenes 1,280 to 6,399; 32 courses): the predictions are written from it. Experiment 49 read or held out all of these conversations (ESLO interviews) and most of these scenes.
- **Official**: conversations 360 to 551 (ESLO interviews 360 to 391, then TCOF conversations), scenes 10,000 to 15,119; 32 courses. No experiment has read them. Unlike the rehearsal, most of their spoken conversations are spontaneous conversations (TCOF): shorter, so less spoken text is read, and with almost no full stops.
- **Why these bounds**: on the rehearsal, the differences course by course spread with a standard deviation of 0.0009 bit per letter for families and nearest words against the first row, 0.0015 against nearest words drawn at random, 0.0011 for families alone; 0.0052 and 0.0067 for the true answer in theatre and in spoken conversations, 0.0032 for the gap in theatre; the sense found went from 0.312 to 0.405. Over 32 courses a mean moves by about 0.0003, 0.0005, 0.0004, 0.002, 0.002 and 0.001 by chance (twice the standard deviation over the root of 32; a rough guide).

**On the rehearsal**, mean over the 32 courses, as printed on the summary lines (spoken: over the 32 courses, each with at least 20 lines; 31 had 40 and one 35):

| Row | Sense found (by chance) | Bits | against | True answer, spoken | against | True answer, theatre | against | Gap in theatre, against | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| attention, no senses | — | 1.8464 | | 1.730 | | 2.016 | | (−0.0160) | 73.5 M |
| families of the word before | 0.3536 (0.0097) | 1.8458 | −0.0006 (19 of 32) | 1.730 | −0.0003 (15 of 32) | 2.018 | +0.0020 (13 of 32) | +0.0002 (17 of 32) | 81.3 M |
| nearest words in attention's links | 0.3536 (0.0097) | 1.8433 | −0.0031 (32 of 32) | 1.729 | −0.0013 (18 of 32) | 2.013 | −0.0027 (27 of 32) | +0.0017 (5 of 32) | 74.2 M |
| families and nearest words | 0.3536 (0.0097) | 1.8423 | −0.0041 (32 of 32) | 1.728 | −0.0019 (20 of 32) | 2.014 | −0.0012 (19 of 32) | +0.0020 (5 of 32) | 81.3 M |
| families and nearest words, drawn at random | 0.0082 (0.0097) | 1.8477 | +0.0013 (6 of 32) | 1.734 | +0.0042 (11 of 32) | 2.018 | +0.0023 (8 of 32) | +0.0014 (8 of 32) | 81.7 M |

In brackets: the courses where the row did better (fewer bits), or, for the gap, where it was more negative than attention's.

- **SPIN found a sense of words by itself**: of the 5 nearest words of each listed chunk placed (118 on the mean, spelling 88.7 words, among 1,773 placed), 35.4 % were of its kind, against 1.0 % by chance, from 31 % to 41 % by course. Most of it came from determiners (0.743 of their nearest words were determiners) and numbers (0.712); then pronouns 0.226, family 0.189, être and avoir 0.180, body 0.093, places 0.070, days 0.050 (26 courses placed one), months 0.013 (20 courses): words met seldom are placed seldom, and placed poorly. After one course, the nearest words of "trois" were "quelques, deux, cent, quatre, mille"; of "était", "est, sera, s'est, serait, t'aime,"; of "je", "ne, tu, j'y, j'en, te"; of "père", "zèle, époux, coeur, amant, coeur."; of "paris", met seldom, "l'école, vivre., l'horreur, nationale, hm". Drawn at random, 0.8 %.
- **Families changed a lot**: words were placed 4.8 times in a course on the mean, and of the words placed at two placings in a row, 40 % changed family; with nearest words drawn at random, 57 %.
- **Using the sense helped foresee only a little**: families and nearest words read 0.004 bit per letter better than attention alone, in 32 of 32 courses; nearest words in the links gave most of it (0.003); families alone 0.0006 (better in 19 of 32). Nearest words drawn at random read 0.0013 worse, and 0.0054 worse than the true ones (32 of 32).
- **Answers barely moved, and lost some of what was specific to their line**: the true answer in theatre was 0.003 easier with nearest words in the links (27 of 32), 0.001 with both; in spoken conversations, 0.002 or less. But the gap between own line and another line in theatre shrank: from −0.0160 by 0.0020 with both, more negative in only 5 of 32 courses; spoken, by 0.0029 (10 of 32). Lending a word's links to its nearest words makes the answer foreseen after a line a little less the answer to that line.
- **Cost**: families added about 8 million numbers held; a course took 24 s with attention alone, 25 s with families, 31 s with nearest words in the links, 8 at a time, as a rough guide; the run held at most 9.5 GB (`/usr/bin/time -l`) and took 577 s.

### Predictions

**Checks, not predictions:** 160 lines, 5 rows for each of the 32 courses; no second peer born in any course and row (if one is, it is reported, and predictions 2 to 6 are judged with and without that course, "without" computed from the lines of each course; a prediction holds only if it holds both ways); drawn at random, the sense found is at most twice its "by chance" value (it holds by construction).

**Predictions**, on the official conversations, 32 courses. A row's difference is the mean over the courses of its value minus that of attention, no senses, as printed on its summary lines ("against"), with the courses where it did better; spoken answers are over the courses with at least 20 spoken lines, as printed. A contrast between two rows is the difference of these means. A bound counts as within it.
1. **SPIN finds a sense of words by itself.** Families and nearest words: a sense found of at least 0.2, and at least 10 times its "by chance" value.
2. **The senses help foresee a little.** Families and nearest words: at least 0.001 bit per letter better than attention alone, better in at least 26 of 32 courses.
3. **Nearest words drawn at random do not.** Families and nearest words, drawn at random: not better than attention alone (a difference of at least −0.0005), and at least 0.002 worse than families and nearest words.
4. **Families alone change little.** Families of the word before: within 0.002 bit per letter of attention alone.
5. **Answers barely move.** Families and nearest words: the true answer, in spoken conversations and in theatre, within 0.01 of attention alone; the gap in theatre within 0.01 of attention's.
6. **Nearest words make the answer less specific to its line in theatre.** Families and nearest words: the gap in theatre, against attention's, above 0, and more negative in at most 12 of 32 courses.

Predictions 4 and 5 are nearly checks: on the rehearsal the differences were a third of the bounds or less. Not predicted, but reported: each course; the sense by kind; families changed; the nearest words of a few words; spoken answers and gap; numbers held.

### Results

**The run.** The official conversations, 32 courses, 5 rows each, read in 494 s on 18 cores, 8 runs at a time, holding at most 9.8 GB (`/usr/bin/time -l`; `target/senses.html`). The first line printed ended "10 nearest, families at 0.3 for words met fewer than 0 times (0: all), every 20000 words, links shared 0.5".

**The checks held:** 160 lines, 5 rows for each of the 32 courses; every run ended with one peer; drawn at random, the sense found was 0.0119, against 0.0111 by chance (at most twice). As foreseen, less spoken text was read than on the rehearsal: 92,893 letters on the mean (fewest 41,816), 19 % of the scored half (lowest 9 %). 28 courses had 40 spoken lines, one 38, one 29 and two only 2: spoken answers are over the 30 courses with at least 20 lines. Theatre had 40 lines in every course.

**On the official conversations**, mean over the courses, as printed on the summary lines:

| Row | Sense found (by chance) | Bits | against | True answer, spoken | against | True answer, theatre | against | Gap in theatre, against | Numbers held |
|---|---|---|---|---|---|---|---|---|---|
| attention, no senses | — | 1.9096 | | 1.975 | | 1.985 | | (−0.0167) | 63.6 M |
| families of the word before | 0.3382 (0.0111) | 1.9092 | −0.0004 (21 of 32) | 1.976 | +0.0012 (10 of 30) | 1.986 | +0.0004 (14 of 32) | −0.0000 (17 of 32) | 70.1 M |
| nearest words in attention's links | 0.3382 (0.0111) | 1.9068 | −0.0027 (31 of 32) | 1.972 | −0.0027 (22 of 30) | 1.983 | −0.0025 (26 of 32) | +0.0015 (11 of 32) | 64.2 M |
| families and nearest words | 0.3382 (0.0111) | 1.9061 | −0.0035 (32 of 32) | 1.973 | −0.0024 (20 of 30) | 1.983 | −0.0025 (24 of 32) | +0.0016 (11 of 32) | 70.1 M |
| families and nearest words, drawn at random | 0.0119 (0.0111) | 1.9111 | +0.0015 (4 of 32) | 1.980 | +0.0047 (8 of 30) | 1.988 | +0.0025 (8 of 32) | +0.0020 (12 of 32) | 70.4 M |

In brackets: the courses where the row did better (fewer bits), or, for the gap, where it was more negative than attention's.

**Predictions: all 6 held.**

| # | Prediction | Official | Held |
|---|---|---|---|
| 1 | Families and nearest words: a sense found of at least 0.2, and at least 10 times its "by chance" value | 0.3382, 30 times 0.0111 | yes |
| 2 | Families and nearest words: at least 0.001 bit per letter better than attention alone, in at least 26 of 32 | −0.0035, 32 of 32 | yes |
| 3 | Drawn at random: a difference of at least −0.0005, and at least 0.002 worse than families and nearest words | +0.0015; 0.0050 worse | yes |
| 4 | Families of the word before within 0.002 of attention alone | −0.0004 | yes |
| 5 | Families and nearest words: the true answer, spoken and in theatre, and the gap in theatre, within 0.01 of attention alone | −0.0024, −0.0025; +0.0016 | yes |
| 6 | Families and nearest words: the gap in theatre against attention's above 0, more negative in at most 12 of 32 | +0.0016, 11 of 32 | yes |

**How much chance moves these numbers**, from the differences course by course on the official conversations (one standard error, a rough guide): families and nearest words against attention alone by about 0.0002 bit per letter of reading, 0.0010 for the true answer in theatre and 0.0013 spoken, 0.0007 for the gap in theatre; against nearest words drawn at random by 0.0002 in reading.

**What it shows:**
- **SPIN finds a sense of words by itself, from counts**: of the 5 nearest words of each listed chunk placed (111 on the mean, spelling 82 words, among 1,545 placed), 33.8 % were of its kind, against 1.1 % by chance, from 26 % to 41 % by course; drawn at random, 1.2 %. As on the rehearsal, most of it came from determiners (0.715) and numbers (0.624); then pronouns 0.235, family 0.180, être and avoir 0.161, body 0.102; days (0.081, placed in 10 courses) and months (0.000, 10 courses) were met too seldom to be placed well; places were placed in 29 courses but poorly (0.025; why, not measured). After the first course, the nearest words of "trois" were "deux, neuf, douze, quatre, six"; of "je", "tu, ne, j'y, j'en, il"; of "était", "est, sait, voulait, allait, fut"; of "père", "père,, courage, frère, frère,, habit"; of "main", "gloire, mère., victoire, vengeance, valeur": words met in the same places, not always of the same meaning.
- **Families change a lot**: words were placed 3.9 times in a course on the mean, and 39 % of the words placed at two placings in a row changed family (54 % drawn at random).
- **The sense helps foresee, a little**: families and nearest words read 0.0035 bit per letter better than attention alone, in 32 of 32 courses, 0.0050 better than nearest words drawn at random (32 of 32), which read 0.0015 worse than attention alone. Nearest words in attention's links gave most of it (0.0027, 31 of 32); families of the word before, 0.0004 (21 of 32). It is about a tenth of what attention gave over no attention in experiment 49 (0.030, on other courses).
- **Answers were a little easier in theatre, and a little less the answers to their line**: with families and nearest words, the true answer was 0.0025 easier in theatre (24 of 32); spoken, 0.0024 (20 of 30), within about two standard errors (and on the TCOF practice it went the other way). In theatre the gap between own line and another line shrank from −0.0167 by 0.0016 (more negative in only 11 of 32 courses), as predicted; but nearest words drawn at random shrank it as much (+0.0020, 12 of 32), and families alone not at all (−0.0000). So the nearness of the words is not shown to matter here: a likely reading, not measured, is that lending links to other words, near or not, makes what is foreseen after a line a little less specific to that line. Spoken, the gap shrank by 0.0007 (14 of 30).
- **What SPIN said was not closer to the true answer**: with families and nearest words, its words were 0.5 point less often in the true answer than in another spoken, 0.05 point more in theatre. After "c'est une région très très belle et j'aime beaucoup", it said "révéne du toute l'objeœmdet douleurs sur tous leur n'est ce part toutes la salle."
- **Cost**: families add about 6.5 million numbers held, 10 % more (70.1 million against 63.6 million); nearest words in the links add almost none but time: a course took 21.0 s with attention alone, 22.2 s with families, 25.8 s with nearest words, as a rough guide, 8 at a time.

### What this does not show

- That SPIN knows what words mean. Words are near when they are met between the same words: "main" near "gloire" and "vengeance" in theatre, "père" near "courage". It is a sense of use, not of the world; words are grounded in nothing but other words.
- That the sense found would be as good with more text: each course read at most 600,000 letters, and words met seldom (days, months) were placed poorly or not at all. Much more French text is a later step, after the small world of experiment 51.
- That families are the right way to use the sense: 39 % of their words change family at each placing, and what a family counted stays under the family named when it was counted (a possible cause of their small help, not measured). Rebuilding a family's counts from its words at each placing is not tried.
- That the nearest words' help comes from meaning rather than from smoothing: nearest words drawn at random did worse than none, so the nearness matters, but lending links to words of the same use may help mostly by giving rare words the links of common ones (not measured).
- That the official spoken conversations compare with the rehearsal's: they are mostly spontaneous conversations (TCOF), shorter, with less of them read, and two courses had only 2 spoken lines.

### Run it again

```sh
hf download OpenLLM-France/Claire-Dialogue-French-0.1 --repo-type dataset --include "FR/ESLO_interview/train.txt" --include "FR/TCOF_adults/train.txt" --include "FR/CFPP/train.txt" --include "FR/TheatreClassique/train.txt" --local-dir target/data/claire   # an account that accepted its terms
python3 examples/reading/claire.py ESLO_interview TCOF_adults CFPP TheatreClassique
caffeinate -i cargo run --release --example senses -- official   # about 8 minutes, 8 runs at a time, 9.8 GB
cargo run --release --example senses -- rehearsal   # the practice the predictions come from (577 s)
cargo run --release --example senses -- practice-tcof   # practice on TCOF conversations the official set does not read
RARE=20 ONLY="families of the word before" cargo run --release --example senses -- practice   # a setting tried
```

`FAMILY`, `LINKS`, `NEAR`, `EVERY`, `RARE`, `THREADS` and `ONLY` must not be set for the official run: its first line ends "10 nearest, families at 0.3 for words met fewer than 0 times (0: all), every 20000 words, links shared 0.5".

## 51. In a small world of shapes and colours, does SPIN link French words to what it sees?

*Predictions written on 2 January 2027, before the official worlds were drawn for this experiment; first text in commit af49723, revised before the run (see "Revised before the run").*

### Question

Until now SPIN's words were grounded in nothing but other words (experiment 50). A world model needs words linked to what is seen. This asks, in the smallest world that can fail: when each scene is read as the marks a retina hands over, and followed by a French sentence naming one of its things, does attention made of counts (experiment 49) link the words to the marks? Is a sentence easier to foresee after its own scene? Does SPIN find which of four scenes a sentence fits? Does it name the colour, shape and place of what it sees? Does any of it carry over to a shape and a colour never seen together?

It is not a world of pixels, of movement or of physics. The marks are symbols that are not words, drawn again for each world, and the retina that makes them is given.

### Setup

- **The world** (`src/worlds/shapes.rs`): a grid of 6 by 6 cells holding one to three things, each in a quarter of its own. A thing is a shape (a square of 2 by 2 cells, a cross of 5, a bar of 3, a triangle of 4) of a colour (red, blue, green, yellow), its box placed at random in its quarter. A sentence names one of the things, in one of four ways: "il y a une croix verte en haut à gauche.", "je vois une croix verte en haut à gauche.", "en haut à gauche, une croix verte.", "regarde la croix verte en haut à gauche." Colours agree with the name: "vert" and "verte", "bleu" and "bleue".
- **The retina** (given, as genes): it reads the coloured cells row after row and hands over four marks for each: its colour, which of its eight neighbours have the same colour, its row, its column. Each mark is a pseudo-word of three consonants (no "q", the turn mark, and no "y", a word of the sentences), drawn at random for each world: 272 marks, none a word of the sentences or the beginning of another mark. The retina does not find shapes: it sees cells and their neighbours. Most patterns of neighbours belong to one shape only (the middle of a cross, a corner of a square); the top of a triangle and the top arm of a cross give the same one. Things of the same colour in quarters side by side may touch, and then give patterns of both. A scene of one thing is 12 to 20 marks; of three, up to 60.
- **Pairs held**: each world holds one colour for each shape, each colour once (so that every colour is still said of a masculine and of a feminine name). The scenes read never show them.
- **Courses** (`examples/world`): each world reads 3,000 scenes, each as "qq <marks> qq <sentence> qq ": the scene as a turn, the sentence as the turn after it, then a silence, a turn in which nothing is said. About 530,000 letters, of which about 115,000 are letters of sentences; the last half is scored on the letters of sentences. Worlds differ by their seed only: nothing is downloaded.
- **Peers**: as in the chat's way of dialogues (as in experiments 49 and 50), with no attention or with attention.
- **Attention**, two changes from experiment 49 (`src/texts/attention.rs`):
  - **A turn in which nothing was said answers nothing.** Attention learns each turn as an answer to the turn before. Without the silence, the next scene was learned as an answer to each sentence, so half the turns answered were scenes, and words said in every sentence ("en", "à") looked twice as likely after a scene as after any line: they took most of what attention foresaw. With the silence, the sentence before is answered by nothing, and the scene after it answers nothing. Both are needed: without the rule, each sentence would be learned as answered by an empty turn, doubling the turns that words are counted over (not tried). In all the conversations and plays cleaned for experiments 48 to 50, no turn is empty (0 of 1,007,315: `empty-turns.py`, `empty-turns.txt`); a turn whose only words are longer than 16 letters counts as empty too, since attention keeps no longer word (not counted).
  - **Odds multiplied rather than mixed** (`SEEING`: `times` 30). In experiment 49 attention mixed its own odds into the stage's, with a weight up to 0.3: on sentences this regular, where the stage is nearly sure of most letters, that cost more than it gave. Now the odds of each next letter are multiplied by one plus 30 times the share of the mass of the words attended to whose next letter it is (scaled down when that mass is small, as the weight was), then made to add up to one again. A letter the stage is sure of stays sure; where the stage leaves a choice open (which colour, which shape), attention moves it.
  - In both rows with attention, no word of the line is said again (copy 0): the marks never come in sentences.
- **In the chat** (`examples/chat`), the way of dialogues with attention now also reads, by default, 3,000 scenes of one world after the conversations and plays, and can be shown a scene. With the world on, it reads the conversations and plays too with attention multiplied and copy 0, a setting chosen on shapes and never measured on conversations; with the world off, attention is that of experiment 49.

**Rows**:
- no attention;
- attention mixed: with the weight of experiment 49 (up to 0.3), but copy 0 and the silence rule;
- attention multiplied (`SEEING`): the way tested;
- attention multiplied, sentences of other scenes: the same scenes and the same sentences, but each sentence names a thing of the scene 1,500 scenes away, so that nothing links a sentence to the scene before it: a control.

**Measures**, on copies after the course, with scenes drawn after the 3,000 of the course from the same world: 20 scenes of each count of things (one, two, three) of pairs seen, and 40 scenes of one thing of a pair held. Each comes with a sentence naming one of its things (the way drawn), three other scenes with as many things, none holding that shape of that colour in that quarter, and three more such scenes that each hold another thing in that quarter.
- **Scenes asked about are not all new.** There are only 120 scenes of one thing of pairs seen (10 places of a box in a quarter, over the four shapes, times 3 colours, times 4 quarters): on the rehearsal every scene of one thing asked about had been read during the course, 0.889 of them with the very same sentence; of two things, 0.236 (0.036 with the same sentence); of three things, 0.013 (0.003). These are printed for each world. Scenes of a pair held were never read; those of three things nearly never.
- **Own scene against another**: the bits per letter of the sentence after its own scene, minus after the first other scene.
- **Of four**: the share of scenes after which the sentence takes fewer bits than after each of the three others; when some cost exactly the same (the scene changed nothing), the credit is shared among them. By chance: 0.25. **Of four, same quarter**: the same against the three scenes with another thing in that quarter, so that the quarter alone cannot tell them apart.
- **Naming, by a choice among four**: the sentence as said, against the same with each of the three other colours (shapes, quarters), in the same way of saying; right when the true one takes the fewest bits after the scene, the credit shared as above. "Any present": when the one chosen is that of any thing of the scene. By chance: 0.25 for quarters; about 1/3 for colours and shapes of pairs seen, since one of the four makes a pair held, never read; for pairs held, 0: the true sentence holds a pair never read, and no row chose it on the rehearsal, in any world.
- **Naming, by what seeing adds**: each of the same four sentences is cut after the word named (the colour, the shape, or the words of the quarter); the bits of that part after the scene, minus its mean bits after the three other scenes; right when the true one drops the most, the credit shared as above. This asks which word the scene makes more likely than scenes in general do, whatever the habits of the sentences. The letters after the word named are left out: in a pair never read they start from odds so low that any lift lowers their bits much, whatever the scene. By chance about 0.25 for shapes and quarters (without attention, on the rehearsal: 0.251 to 0.268 for shapes, 0.247 to 0.251 for quarters, in each group). Not for colours: the colour comes after the shape in every way of saying, so the colour word of a pair never read is itself at such odds (without attention, the colour of a pair held was chosen 0.421 of the time, and that of pairs seen 0.19, where one of the four makes a pair held). For colours no row is a clean baseline: the bias favours the true colour of a pair held, so that colour named this way is, if anything, counted too often.
- **What it says**: after 20 scenes of one thing, up to 80 letters drawn from its odds (warmth 1), until it says the mark; whether its words hold the colour (either form), the shape, and both words of the quarter.
- Bits per letter of sentences; peers.

| Given | Learned |
|---|---|
| The retina: cells read row after row, four marks for each; marks drawn per world; the grid, the things, the sentences; the silence; attention's settings (`times` 30, copy 0) | Which marks go with which words; which words come after a scene |

**Where the numbers come from** (`target/exp51/`):
- **A first try** (`practice1.txt`; practice: worlds 0 to 7; the first code, with attention mixed with the weight of experiment 49 but copy 0, no silence): with attention, sentences were 0.1067 bit per letter harder to foresee than without (in 8 of 8 worlds). A sentence was still easier after its own scene of one thing than after another (8 of 8), and it found its own scene of four 0.531 of the time. But what it said after a scene named its colour 0.219, its shape 0.213 and its quarter 0.144 of the time, no better than without attention; and sentences of pairs held were harder after their own scene (0 of 8).
- **Odds multiplied** (`times3.txt`, `TIMES-*.txt`; still no silence): 3, 10 and 30 times, 0.0046, 0.0068 and 0.0077 bit per letter better than no attention. But after a scene, attention foresaw first "à" and "en" (0.500 each), words of every sentence, and most of what it said after a scene of one thing was only its quarter ("en bas à gauche."): at 30 times it named the shape 0.269 of the time.
- **With the silence** (`sil-*.txt`): 10, 30 and 100 times, 0.0206, 0.0220 and 0.0148 better than no attention; at 30 times, of four 0.956 for scenes of one thing, the shape said 0.613 of the time. After a green square at the bottom right, attention foresaw "carré" 0.180, "un" 0.088, "vert" 0.046, "le" 0.040, "bas" 0.040, "droite." 0.027, "croix" 0.025, "jaune" 0.022. Words of the line weighed equally rather than by their surprise, 30 times: 0.0239 better; the weights by surprise of experiment 49 were kept (within 0.002). Attention mixed, with the silence: 0.0828 worse than no attention. 30 times was kept.
- In all these tries, a scene that cost exactly as much as another was counted as not chosen "of four" (without attention, of four for one thing: 0.200 there, against 0.286 with the credit shared in `practice.txt`); the numbers quoted from them are of attention, where exact ties are rare. "Of four, same quarter" and "what seeing adds" came later.
- **Practice** (`practice.txt`) and **rehearsal** (`pred.txt`: worlds 100 to 131), the code as it is now: the predictions are written from the rehearsal. Its spreads, world by world: `res51.py` on `world-rehearsal.json`, in `res-rehearsal.txt`.
- **Official**: worlds 1,000 to 1,031. No run has drawn them.
- **Why these bounds**: a mean over 32 worlds moves by chance by about twice the standard deviation over the root of 32 (a rough guide). Each bound sits three times that beyond the rehearsal mean, about 1.06 standard deviations over the rehearsal's 32 worlds (for a difference between rows, the standard deviation of that difference; from `res-rehearsal.txt`), rounded the looser way to two decimals, three for bits, or kept where the first text's bound was already looser and the rule gave nearly the same (of four of the control, 0.40 against 0.394): the bounds test whether what the rehearsal showed holds on new worlds, not whether a smaller effect does.

**On the rehearsal**, mean over the 32 worlds, as printed on the summary lines (differences between rows: as printed on the lines "attention multiplied against"). Finding the scene:

| Row | Bits of sentences | against no attention | Own scene against another, 1 thing | Of four: 1, 2, 3 things | Of four, pair held | Of four, pair held, same quarter |
|---|---|---|---|---|---|---|
| no attention | 0.2216 | | −0.0007 | 0.282, 0.287, 0.277 | 0.274 | 0.270 |
| attention mixed | 0.3034 | +0.0818 (lower in 0 of 32) | −0.0139 | 0.698, 0.517, 0.397 | 0.166 | 0.158 |
| attention multiplied | 0.1979 | −0.0236 (32 of 32) | −0.1041 | 0.955, 0.655, 0.483 | 0.848 | 0.731 |
| attention multiplied, sentences of other scenes | 0.2364 | +0.0148 (0 of 32) | −0.0019 | 0.275, 0.256, 0.214 | 0.287 | 0.318 |

Naming what is seen (colour, shape, quarter):

| Row | By a choice among four, 1 thing | By what seeing adds, 1 thing | By what seeing adds, pair held | Said, 1 thing |
|---|---|---|---|---|
| no attention | 0.336, 0.362, 0.270 | 0.194, 0.265, 0.247 | 0.421, 0.251, 0.249 | 0.264, 0.220, 0.248 |
| attention mixed | 0.452, 0.820, 0.477 | 0.770, 0.914, 0.698 | 0.340, 0.974, 0.413 | 0.355, 0.425, 0.128 |
| attention multiplied | 0.692, 0.980, 0.631 | 0.744, 0.919, 0.687 | 0.290, 0.989, 0.479 | 0.438, 0.608, 0.413 |
| attention multiplied, sentences of other scenes | 0.378, 0.364, 0.244 | 0.291, 0.270, 0.256 | 0.253, 0.305, 0.262 | 0.283, 0.264, 0.250 |

Own scene against another, attention multiplied: −0.1041, −0.0452 and −0.0257 bit per letter for scenes of one, two and three things, −0.0898 for a pair held, lower in 32 of 32 each; its control −0.0019, +0.0003, +0.0016 and −0.0002. A pair held named by a choice among four: 0.000 for colour and shape in every row and world. No second peer was born in any world and row. 1,408 s, 2.4 GB, 8 runs at a time.

### Predictions

**Checks, not predictions:** 128 lines, 4 rows for each of the 32 worlds; no second peer born in any world and row (if one is, it is reported, and predictions 2 to 8 are judged with and without that world, "without" computed from the lines of each world; a prediction holds only if it holds both ways); no attention: own scene against another within 0.005 bit per letter of 0 for each count of things, and of four within 0.1 of 0.25 (without attention, SPIN sees of the scene at most its last marks before the mark); a pair held named by a choice among four, colour and shape: at most 0.1 in every row (chance 0); no attention, by what seeing adds: the shape and the quarter within 0.1 of 0.25 for each group.

**Predictions**, on the official worlds (1,000 to 1,031), 32 worlds. Values are means over the worlds, as printed on the summary lines; a difference between rows is the difference of these means, with the worlds where it went the way said, as printed. A bound counts as within it.
1. **Seeing helps foresee.** Attention multiplied: bits of sentences at least 0.021 lower than no attention, lower in at least 30 of 32 worlds.
2. **A sentence fits its own scene.** Attention multiplied: for scenes of one thing, own scene against another at least 0.088 bit per letter lower, lower in at least 30 of 32; of four at least 0.90, 0.53 and 0.36 for scenes of one, two and three things.
3. **It names what it sees**, scenes of one thing (all read during the course). Attention multiplied: by a choice among four, the shape at least 0.94, the colour at least 0.53, the quarter at least 0.50, above no attention by at least 0.51, 0.19 and 0.21; by what seeing adds, the shape at least 0.86, the colour at least 0.64, the quarter at least 0.56, above its control by at least 0.46, 0.28 and 0.24.
4. **The control sees nothing.** Attention multiplied, sentences of other scenes: for scenes of one thing, of four at most 0.40, and own scene against another within 0.013 bit per letter of 0; its bits of sentences at least 0.033 higher than attention multiplied's.
5. **Seeing carries over to pairs never seen, to foresee.** Attention multiplied, pairs held: own scene against another at least 0.075 bit per letter lower, lower in at least 30 of 32; of four at least 0.76; of four against scenes with a thing in the same quarter at least 0.64.
6. **And to name their shape, not their colour.** Attention multiplied, pairs held, by what seeing adds: the shape at least 0.96, at least 0.47 above its control, higher in at least 30 of 32; the colour at most 0.39 (the bias on colours never read works against this bound).
7. **Mixed, attention costs on such sentences.** Attention mixed: bits of sentences at least 0.081 higher than no attention, higher in at least 30 of 32.
8. **What it says names the shape it sees.** Attention multiplied, after a scene of one thing: the shape said at least 0.48 of the time, at least 0.19 more than its control.

Prediction 7 is nearly a check: on the rehearsal mixing cost 0.0818 with a standard deviation of 0.0005. Not predicted, but reported: each world; colours and quarters for scenes of two and three things, strictly, for any thing present and by what seeing adds; the colour and quarter said; the rest of the mixed row; bits of scenes; what attention foresees after the first scene of each world.

**Revised before the run.** The first text of these predictions is commit af49723. A review before the run, by a fresh agent reading the code and this text, found no error in the numbers printed, but:
- the scenes of one thing asked about were not new, as the first text implied ("scenes drawn after the 3,000 of the course"): now said, and counted for each world;
- naming a pair held by a choice among four could not fail (its chance is 0, not about 1/3: the first text's prediction 6 was decided by the habits of the sentences, not by seeing): it is now a check, and naming by what seeing adds was added, on which prediction 6 now stands (the reviewer, counting on four worlds of the rehearsal in a program of its own, against the first other scene only, had found the shape of a pair held named that way well above chance, the colour near chance);
- for pairs held, the three other scenes, drawn among pairs seen, never held both the colour and the shape, and shared the quarter only about a quarter of the time: of four against three scenes with a thing in the same quarter was added, and prediction 5 bounds it;
- the first text's bounds sat at least 2.7 times the chance movement from the rehearsal means: all were set again by the one rule above, some tighter, none looser than the rule gives;
- smaller: the printed first line now gives the settings it left out (the silence rule, the control's offset, peers' settings, warmth, the seed of the marks); the full stop glued to the last mark of each scene was dropped (it made six more words); the count of empty turns got its script and output; the tries where ties were not shared are named; attention mixed is no longer called "as in experiment 49"; the chat's default is stated; in the chat, the last silence after the world no longer holds a space, and a choice among four that ties is shown as such.
- A second look by the same reviewer at the revised text found that "what seeing adds", over the whole sentence, favoured a sentence never read not only by noise, as the revision then said, but always: its letters after the word named start from odds near the floor, where any lift lowers the bits much. It now counts only the letters up to the end of the word named, as described above; the reviewer, counting so in a program of its own on four worlds, had found the shape of a pair held named nearly always with attention multiplied and near chance without. Also: without the full stop, own scene against another without attention is now below 0 in all four groups (−0.0007 to −0.0003) and of four 0.274 to 0.287, against 0.232 to 0.273 in the first text's rehearsal (a little more of the scene may reach the stage; the checks hold with room); the count of empty turns had missed marks at the start of lines (977,779 then; 1,007,315 now, still none empty); and three wordings of the revision record were corrected.

Practice and rehearsal were run again with the code as it is now, and the tables and bounds above come from that run; the first text's table came from the code before these changes (the added scenes change which scenes are drawn, so every number moved a little: of four for one thing 0.953 then, 0.955 now); after the second look only the columns of what seeing adds changed. No run has drawn the official worlds.
