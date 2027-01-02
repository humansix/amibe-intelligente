# How SPIN works

SPIN (*Surprise-routed Peer Intelligence Network*) is the kind of model this project aims at. Instead of one big model, it has many peers, each with what it has learned, and no one above them. Peers find among themselves which one should act, from nothing but how surprised each one is.

This page shows what exists in the code. It is updated with each step. **Last updated: experiment 50** (`src/texts/peers.rs`, settings in `ASKING`, neighbours in `neighbours`, `hops`, `floods` and `drawn`, scored by their help in `scored`, `fades` and `weak`, lessons from the neighbour asked in `teaches`, `mixes`, `rehearses`, `chooses`, `shared` and `softly`, councils that foresee together in `deliberates`, `voice`, `widely`, `blindly`, `always` and `blank`, the reading peer learning from its council in `heeds`, `echoes`, `dwells`, `late` and `surprised`, and learning twice near its own surprise in `relearns`, `relearns_late` and `relearns_drawn`; the chat in `examples/chat`; words found by surprise in `src/texts/words.rs`, in each peer with `Chunking::Usual`, `STACKING` and `USUALLY`, after runs of words with `further` and `deeper`, in phrases with `Phrasing`, found by last sign with `Phrasing::Signs` and `TELLS`, their first words after `starting`, or after a mark of turns with `Phrasing::Word`; plays with turn marks in `examples/reading/plays.py` and `examples/dialogues`; attention made of counts in `src/texts/attention.rs` (`attending`, `ATTENDING`), French conversations in `examples/reading/claire.py` and `examples/answers`; a sense of words by their neighbours in `src/texts/senses.rs` (`sensing`, `SENSING`) and `examples/senses`; bodies that sleep in files in `src/texts/sleeping.rs`; messages and wires in `src/texts/wire.rs`).

## What exists: peers that read

All peers live in one program. There is no network and no delay yet. Each peer wraps a reader that foresees the next letter of a text: the body or counts of experiment 32. A new peer is born in one of two ways, and each suits one reader:

- **from a copy**, for the body: the copy reads at once. This is the default in the code (`copies: true`);
- **from a newborn**, for counts: the newborn learns beside the reading peer before it is given the text.

The other way round fails. Body peers from a newborn gave the new book to no one in 4 of 12 pairs. Counts peers from a copy read the new language 0.5 to 0.6 bit worse and never gave the first book back.

```mermaid
flowchart LR
    T(["Text, one letter at a time"]) --> R
    subgraph Peers["Peers: 4 at most"]
        R["Reading peer<br/>expects, then learns each letter<br/>follows its surprise: lately, usual"]
        A["Peer A<br/>learns nothing<br/>reads nothing"]
        B["Peer B<br/>learns nothing<br/>reads nothing"]
        N["Newborn on trial<br/>(from a newborn only)<br/>learns every letter beside the reading peer"]
    end
    R -- "when it compares:<br/>its last 500 letters" --> A
    R -- "its last 500 letters" --> B
    A -- "answer: bits per letter" --> R
    B -- "answer: bits per letter" --> R
    R -. "at birth its last 500 letters,<br/>then each letter" .-> N
    N -. "answer to each letter" .-> R
    R == "hand over: the text goes to<br/>the least surprised other peer" ==> A
```

Only one peer reads at a time. The other peers keep what they know and spend nothing until they are sent letters. A peer that is sent letters only tastes them: it expects them without learning, so asking does not change it. The newborn on trial is the exception: it learns every letter, at full cost. With the lessons of experiment 41, set apart, the reading peer may learn again from what a peer asked expected; the peer asked still learns nothing. In a council (experiment 42), set apart too, other peers say what they expect of each next letter, reading along from a place they go back to, and learn nothing; in experiment 43 the reading peer may learn twice the letters where its council knew better. In experiment 44, with or without a council, it may learn twice the letters that surprised it most.

## What happens at each letter

```mermaid
flowchart TD
    L["A letter comes"] --> E["The reading peer expects it, is scored, then learns it"]
    E --> S{"Surprised?<br/>last ~100 letters more than<br/>0.5 bit above its usual"}
    S -- "no" --> E2["Count of surprise back to 0,<br/>patience back to 300"]
    S -- "yes, for as many letters in a row as its patience<br/>(300; doubled after each comparison that changes nothing,<br/>back to 300 after one that does)" --> C
    E --> Y{"Young (its first 20,000 letters as reader;<br/>not the first peer) or a newborn on trial?"}
    Y -- "every 2,000 letters" --> C
    C["Compare: send the last 500 letters to the others,<br/>who taste them and answer their bits per letter;<br/>the reading peer knows its own on these letters"]
    C --> P{"A newborn on trial, older than 300 letters,<br/>did as well as the reading peer and every other,<br/>while the reading peer is 0.5 bit above its usual on these letters?"}
    P -- "yes" --> PG["The newborn reads from now on"]
    P -- "no" --> H{"Another peer more than 0.2 bit better?<br/>(more than 1.5 bits if the reading peer is young)"}
    H -- "yes" --> G["Hand over: it reads from now on;<br/>a newborn on trial is given up"]
    H -- "no" --> Bq{"May a peer be born? All of:<br/>learning (not a copy only asked), fewer than 4 peers,<br/>no newborn on trial, reading peer not young and knows its usual,<br/>and 1.5 bits above its usual on these letters"}
    Bq -- "no" --> K["Keep reading"]
    Bq -- "yes" --> Born{"Way of birth"}
    Born -- "from a copy (body)" --> Cp["Copy of the least surprised peer:<br/>reads at once"]
    Born -- "from a newborn (counts)" --> Nb["A newborn tastes the last 500 letters,<br/>then learns beside the reading peer;<br/>given up after 20,000 letters"]
```

The first peer is never young: it starts as if it had read 20,000 letters, so it does not compare every 2,000 letters unless a newborn is on trial. A copy, or a newborn given the text, starts its count of letters again; a peer handed the text back keeps its count. Numbers are the settings of experiment 33, chosen on practice books. Messages are counted: each letter sent, each answer, each hand-over.

**Peers that all taste every letter** are a variant, run for comparison. Every other peer is sent every letter, tastes it and answers (2 messages per letter for each peer), and peers compare at every letter on the last 500, with the same thresholds. The rules of surprise and patience are not used.

## Peers that sleep in files (experiment 36)

A body peer can keep its memory in files of its own instead of RAM. Once peers have compared themselves, every peer but the reading one is told to sleep; a newborn on trial, which learns every letter, stays awake. The peers' rules do not change, and they read exactly as in RAM, bit for bit.

```mermaid
flowchart LR
    subgraph RAM["In the program's memory"]
        R["Reading peer, awake<br/>links: file mapped in memory<br/>contexts: in RAM"]
        S1["Peer A, asleep<br/>its file's name and a few numbers<br/>(about 480 bytes), and its last<br/>surprises (up to about 2 KB)"]
        S2["Peer B, asleep"]
    end
    subgraph Disk["On the disk"]
        F0["Reading peer's links file"]
        F1["A: links file + contexts file"]
        F2["B: links file + contexts file"]
    end
    R --- F0
    S1 -. "asked to taste: wakes<br/>(contexts read, file mapped, under 1 ms on average;<br/>pages read as letters come)" .-> F1
    F1 -. "after comparing: sleeps<br/>(file flushed and let go,<br/>contexts written: 4 to 26 ms)" .-> S1
    S2 -.- F2
```

- **Asleep**, a peer's body holds no mapping and no open file: its file's name, how many records it has, and three counts that cannot change while it sleeps (numbers held, products to read or to taste a letter). The peer around it still keeps its surprise on its last letters, up to 500 numbers.
- **It wakes** when asked to expect or read a letter, and its pages come back as letters are asked: a wake, 500 letters tasted and a sleep took about 9 ms when the pages were most likely still in the system's cache, 54 to 92 ms when they most likely came from the disk.
- **A copy** (a peer born from a copy, or the copy that asks about a part kept apart) is made in files of its own, asleep; on this disk, copying a sleeping peer's files shares their blocks until they change.
- With 2 peers, a program holds 2.1 to 2.5 times less than with peers in RAM, and 1.48 to 1.65 times less than with the same files never sleeping; a course is at most 8.3% slower than never sleeping. 1,000 sleeping bodies fit in half a megabyte.

Details: [experiment 36](experiments.md#36-can-peers-sleep-in-files-holding-nothing-in-ram-while-they-do-not-read).

## Peers whose messages take time (experiment 37)

Peers can send their messages on a wire that brings each one `delay` letters later, while the reading peer goes on reading and learning. The delay is counted in letters, so a run gives the same numbers anywhere.

```mermaid
sequenceDiagram
    participant R as Reading peer
    participant W as Wire (delay d)
    participant O as Other peer
    Note over R: surprised for long
    R->>W: Taste: its last letters (up to 500)
    Note over R: goes on reading
    W->>O: after d letters
    O->>W: Tasted: its surprise on them
    W->>R: after d more letters
    Note over R: decides: gives the text, or a peer is born
    R->>W: Text, with the letters O has not seen
    Note over R: goes on reading until it arrives
    W->>O: after d letters: O catches up and reads
```

- **One thing at a time**: while a comparison or a hand-over is on its way, peers do not compare again.
- **Surprise counts once a whole window of it is known**, and is compared with how surprised the reading peer usually was when it read those letters.
- **A copy is born on a machine of its own**: its body (42 to 53 MB here) is counted as moved, not sent on the wire.
- **Two wires**: a queue in memory, and the same through TCP on one machine, each note read back and checked. The two give the same numbers, bit for bit.
- **What it gave**, on 12 pairs where the language changes:
  - at 30 letters (about 0.4 ms of reading), peers lose at most 0.022 bit more than with no delay;
  - up to 300, the first peer forgets nothing more; what is lost most likely comes from the time the text spends with the wrong peer;
  - at 3,000, the first body peer forgets 0.33 to 0.41 bit while the text is on its way.
- **Body peers send under one byte per letter on the wire** up to 300. Sending only the letters since the reader was surprised ("recent") helps the body even with no delay, but made peers that were not needed: counts on one language, and a third body peer in two pairs.

Details: [experiment 37](experiments.md#37-do-peers-still-find-which-of-them-should-read-when-their-messages-take-time).

## What it gave (experiment 33)

On 12 pairs of books where the language changes. "Peers that ask when surprised" means body peers from a copy and counts peers from a newborn.

| | Peers that ask when surprised | Peers that all taste every letter | Reader given how to sort (exp. 32) |
|---|---|---|---|
| Find which one reads | by surprise only | by surprise only | by letter frequencies, given |
| New language handed to a new peer after | 298 to 617 letters | 230 to 495 letters | 859 to 1,383 letters |
| First language lost, body | 0.02 to 0.07 bit | 0.02 bit | 0.03 to 0.07 bit |
| Messages per letter | about 0.05 (up to 0.35) | 2 to 3.3 | none |
| Work per letter, body | 1.02 to 1.03 × | 1.6 × | 1 × |

A reader that sorts by letter frequencies faster, set in review, did better than peers that ask only when surprised. Details: [experiment 33](experiments.md#33-can-peers-find-by-their-own-surprise-which-of-them-should-read).

## Talking to it (a tool, not an experiment)

`cargo run --release --example chat` starts a small server on this machine only, at `http://127.0.0.1:8037`. It reads two practice books first (French adventure 4791, English children 1874, 150,000 letters each), which takes about 4 s and leaves 2 body peers. The page shows:

- how surprised SPIN is by each letter typed, in bits: 0 when it was sure, 5.43 (`log2 43`) when it knew nothing, up to about 15 for a letter it thought nearly impossible; what it expected, and which peer read it. A text can be read without learning: the peers still follow their surprise and may hand it over;
- its state: peers, the reading peer, its surprise lately and usually, surprised letters in a row against its patience (`Peers::mood`);
- letters it draws from its own odds, on a copy that reads them without learning, then is dropped: speaking teaches it nothing and changes nothing;
- a chat that goes through `/v1/chat/completions`, the usual chat completion format, streamed letter by letter. It learns only the last user message, never the system's words or its own (a client that sends the same message again teaches it again), then answers with letters it draws. `/v1/models` lists one model, `spin`. `temperature`, `max_tokens`, `seed` and `stream_options.include_usage` are read; `stop` and `n` are not. Only requests to this machine's own address (127.0.0.1 or localhost) are answered, and a POST must be sent as JSON, so a web page from elsewhere cannot write to SPIN.

A panel, Ways, starts SPIN again with the ways of the experiments: asking all peers or only 3 neighbours (experiment 39), a council at every letter (42), and learning a letter twice, never, where the council knew better (43) or where the reading peer was surprised by at least some bits (44). "Start again with these ways" reads the books again and forgets what it learned in the chat. A fourth way gives each peer a stage of words, with peers born new (45). By default it asks all peers, learns twice the letters that surprised it by 5 bits or more, and gives each peer a stage of words that counts after the three words before (with the body reader; not yet with a council; the Words way can also count after the word before only, and find phrases by last sign, off by default). Its state then shows how many words the reading peer knows, those it met most, and the signs after which it cuts. A way of dialogues (48), off by default, reads two French plays whose turns begin with a mark, and Claire's interviews and theatre when they are cleaned, hears each message as a turn, and answers with a turn that ends when it says the mark again; it attends to the line (49), and its state shows the words of your last message it attends to; it places its words by their neighbours (50), and its state shows the nearest words of words of your message. Each message is learned as an answer to the message before it, not to what SPIN said: what it says is never learned.

It is not an assistant: it babbles in the language of the reading peer. A short message does not change the reading peer by itself: peers compare only after more than 300 surprised letters in a row, though several surprising messages in a row add up. On a try before experiment 45, with letters alone, 6,000 letters of a French book not read before made the English peer hand the text to the French peer after 833 letters; SPIN then babbled in French. What it learns is lost when the server stops.

## From letters to words (experiment 38)

Not peers yet: one reader at a time. A reader of letters reads a book with its spaces and signs removed, and cuts it where its own surprise rises by more than 2 bits and does not rise again at the next letter. A second stage (`Words`, settings in `WORDING`) keeps a **cell** for each chunk met at least twice. It counts what follows the letters of each chunk, alone and after the cell before, and corrects the reader's odds with these counts.

```mermaid
flowchart LR
    T(["Text without spaces"]) --> L["Reader of letters<br/>its surprise at each letter"]
    L -- "surprise rises by more than 2 bits:<br/>a chunk begins" --> C["Chunks"]
    C -- "met at least twice" --> K["Cells"]
    K -- "the cell before,<br/>the letters of the chunk begun" --> W["Second stage<br/>counts what came next"]
    L -- "its odds" --> W
    W --> O(["Odds of the next letter"])
```

On 8 books:
- **Its cuts find where words begin.** F1 0.57 to 0.62, about 2.6 to 2.9 times random cuts; a quarter to a third of chunks are exactly a word.
- **The cells met most are often words.** About 4 in 10 of the 1,000 cells met most are real words: `de et le … vous que`, `the in and … you his`.
- **The second stage reads a little better.** Over counts of 5, it reads 0.02 to 0.08 bit per letter better, and most of the gain comes from knowing the cell before. Over the body, the gain shows counts on top of it, not words.
- **Far from words told.** Told where words begin, it would read 0.36 to 0.40 bit per letter better than with its own cuts, over counts of 5.

Details: [experiment 38](experiments.md#38-can-a-reader-find-words-by-its-own-surprise-in-a-text-without-spaces-and-read-better-with-them).

## Peers that ask only neighbours (experiment 39)

By default a peer that compares asks every other peer. With `neighbours` set, it asks only a few: the peers it last handed the text to or took it from. A newborn starts with the peer that was reading and that peer's first neighbours.

```mermaid
flowchart LR
    R["Reading peer, surprised"] -- "its last 500 letters" --> N1["Neighbour 1"]
    R --> N2["Neighbour 2"]
    R --> N3["Neighbour 3"]
    N1 -. "no one did better:<br/>word of mouth (hops)" .-> M["Neighbours of neighbours,<br/>not asked yet"]
    M -. "still no one,<br/>and a peer would be born" .-> All["Every peer not asked yet<br/>(floods)"]
    All -. "still no one" .-> B["A peer is born"]
    N1 == "one does better:<br/>hand over, and both become neighbours" ==> H["It reads"]
```

On 8 books in ciphers, as 8, 16 and 32 kinds of text, with up to twice as many peers as kinds:
- **Asking all costs more as peers grow**: 13 to 15 messages per letter at 32 kinds.
- **3 neighbours alone lose much**: 0.36 to 0.39 bit per letter worse than asking all at 32 kinds, and more peers are made on average for the same kinds.
- **Word of mouth and asking all before a birth together** ask 3.2 to 3.6 times fewer peers at 32 kinds, for 0.11 to 0.16 bit per letter lost; on the means, the loss grew each time the kinds doubled.
- **Neighbours learned from who took the text read about as well as neighbours drawn at random** at 16 and 32 kinds, though they asked fewer peers; this may come from the shape of the graph, not from learning.

Settings here differ from experiment 33's, for short visits. Details: [experiment 39](experiments.md#39-can-many-peers-find-which-of-them-should-read-by-asking-only-a-few-neighbours).

## Neighbours scored by their help (experiment 40)

With `scored` set, each neighbour has a help. It starts at 1, rises by 1 each time the text goes to it or comes from it, and is multiplied by `fades` (0.8) each time the neighbour was asked and did not take the text. A neighbour below `weak` (0.3) is replaced by a neighbour of the best neighbour, when there is one.

```mermaid
flowchart LR
    R["Reading peer, surprised"] -- "its last 500 letters" --> B["Most helpful neighbour, alone"]
    B == "does better: hand over,<br/>its help rises" ==> H["It reads"]
    B -. "does no better" .-> O["The other neighbours"]
    O -. "still no one" .-> M["Hops, then every peer before a birth,<br/>as in experiment 39"]
    R -. "after the decision: help of each neighbour<br/>asked for nothing × 0.8; below 0.3, replaced" .-> F["Neighbours renewed"]
```

On the same books in ciphers, at 16 and 32 kinds, with 6 seeds:
- **Scores did not make peers ask clearly fewer**: 0.86 to 1.07 times as many peers asked per comparison as without scores, with everyone asked before a birth (0.87 to 1.08 in all).
- **Nor read clearly better or worse there**: within 0.03 bit per letter on the means, with differences both ways seed by seed in 7 of 8 cases. With neighbours alone, scores read worse in 4 of 6 cases.
- **Scores can save asking only when the best neighbour alone does better.** At 32 kinds without hops, about half of the peers asked or more went to asking everyone before a birth, and 0.66 or more of the comparisons changed nothing, even when asking all.

Details: [experiment 40](experiments.md#40-do-neighbours-scored-by-their-help-let-peers-ask-fewer-of-them).

## Peers that learn again from the neighbour asked (experiment 41)

Sometimes a peer asked does better than the reading peer on the 500 letters compared, but not by enough to be given the text: a **near miss**. With `teaches` set, the reading peer then learns those letters again from that peer. Both go back to where the letters begin; at each letter the peer asked tells what it expects, learning nothing, and the reading peer learns the letter, aiming at 0.25 (`mixes`) of what the peer asked expected and 0.75 of the letter itself. At the end both are where they were. With `rehearses` set instead, the reading peer learns the same letters again from the letters alone, as a control; `softly` gives it taught's steps.

```mermaid
flowchart LR
    R["Reading peer, surprised"] -- "its last 500 letters" --> N["Neighbours asked"]
    N -- "answer: bits per letter" --> R
    N -. "the best did better,<br/>not by enough to take the text" .-> M{"Near miss:<br/>learn again?"}
    M -- "taught: the peer asked tells<br/>what it expects, learning nothing" --> T["Reading peer learns the 500 letters again,<br/>aiming at 0.25 × what was expected<br/>+ 0.75 × the letter"]
    M -- "rehearsed: the letters alone" --> L["Reading peer learns<br/>the 500 letters again"]
    M -. "in its field (chooses): only while young<br/>or near its usual surprise;<br/>what others know (shared): only if<br/>at least 2 peers asked did better" .-> T
```

On the same books in ciphers, at 16 and 32 kinds, with 12 seeds:
- **Learning the 500 letters again at a near miss helped a little**: 0.020 bit per letter better than not learning again, on the means, better in 62 of 96 seed pairs.
- **What the neighbour expected added nothing that could be seen**: at a share of 0.25, taught read 0.0125 better than not learning again, within 0.008 of learning the letters alone. Aiming at what the neighbour expected alone (a share of 1) read 0.025 worse than learning the letters again, with everyone asked before a birth.
- **Choosing which lessons to take**, two rules from the person behind the project: only in its field (while young, or when its surprise is near its usual one) read about as well as taking every lesson, for 0.62 to 0.68 times the numbers sent; only when at least two peers asked did better read 0.021 worse than taking every lesson.
- **Cost**: each lesson from a peer sends 500 answers of 43 numbers (21,500 numbers). All of this is off by default.

Details: [experiment 41](experiments.md#41-do-peers-read-better-when-they-learn-from-the-neighbour-they-asked).

## Peers that foresee the next letters together (experiment 42)

With `deliberates` set, a **council** forms around the reading peer: at a near miss, with the peer asked that did best, for the next `deliberates` letters (4,000 in experiment 42); with `widely`, after every comparison that changes nothing, with every peer asked; with `always`, at every letter, with its neighbours. For each letter, each member says what it expects, and the odds given are a mix of what each said, weighed by its **voice**. Voices start equal; once the letter is known, each is multiplied by the odds its peer gave that letter, and a share of them (`voice`, 0.001) is spread evenly, so that no one is silenced for good. Only the reading peer learns, from the letter itself; the others read along from a place they marked and go back to it before they are asked anything else. So peers decide exactly as alone: only the odds given change. Controls: `blindly` (a peer drawn at random), `blank` (odds that know nothing), `voice` 1 (equal voices).

```mermaid
flowchart LR
    L["Next letter"] --> R["Reading peer:<br/>what it expects"]
    L --> M["Members of the council:<br/>what each expects,<br/>learning nothing"]
    R -- "× its voice" --> O["Odds given:<br/>the mix, weighed by voices"]
    M -- "× their voices<br/>(2 messages each per letter)" --> O
    O --> V["Letter known: each voice ×<br/>the odds its peer gave it,<br/>then a share spread evenly"]
    V -. "next letter" .-> O
    R == "only the reading peer learns;<br/>decisions as alone" ==> K["Same hand-overs,<br/>same peers asked and born"]
```

On the same books in ciphers, at 16 and 32 kinds, with 12 seeds:
- **Foreseeing together, with voices weighed, helped in every seed pair**: at every letter, with its neighbours, 0.039 bit per letter better than the reading peer alone, on the means, and 0.059 with everyone asked before a birth (0.049 over both, 0.8 % to 2.2 % of the bits), about twice as much at the start of visits; at near misses only, 0.008 better.
- **The more letters, and peers, read together, the more it helped**, and **voices are needed**: with equal voices, councils at near misses read 0.024 worse than alone. A blank changed nothing, but at this share its voice soon falls to the floor, so this does not show where the gain comes from.
- **A peer drawn at random helped as much as the peer asked that did best**, within about 0.002 bit.
- **Cost**: each member is sent each letter and answers, 2 messages per letter; per message added, deliberating at near misses gained about twice as much as deliberating at every letter, with neighbours (about 3 times with everyone asked before a birth). Asking all still read better at 16 and 32 kinds. All of this is off by default.

Details: [experiment 42](experiments.md#42-do-peers-read-better-when-they-expect-the-next-letters-together).

## The reading peer learns from its council (experiment 43)

In a council, the reading peer may now learn from what the council foresaw, set apart, off by default. With `dwells` (0.2 bit in experiment 43), it learns twice, at the same place, each letter to which the council gave at least that much less surprise than it did itself: the letters where the others knew better. With `heeds` (0.05), it aims at that share of the council's odds and the rest at the letter, instead of the letter alone. The other members still learn nothing, and no message is added: the council's odds are already sent. Now the reading peer learns otherwise, so later decisions change. Controls: `late` (learn twice the letter after), `surprised` (learn twice the letters that surprised it by 6.4 bits or more, whatever the council gave), `echoes` (aim at its own odds).

```mermaid
flowchart LR
    L["Letter known"] --> C{"Council's surprise<br/>0.2 bit or more<br/>below its own?"}
    C -- "yes" --> T["Reading peer learns it twice,<br/>at the same place"]
    C -- "no" --> O["Reading peer learns it once"]
    T --> N["Later: what it foresees changes;<br/>so do decisions"]
    O --> N
```

On the same books in ciphers, at 16 and 32 kinds, with 24 seeds, councils at every letter with its neighbours:
- **Learning twice the letters where the council knew better**, the reading peer foresaw 0.038 bit per letter better by itself than when it learns as alone, better in 68 of 96 seed pairs, and the odds given were 0.034 better. Learning twice the letter after instead gained 0.017.
- **But learning twice the letters that surprised it most did about as well** (0.0315), using nothing the council gave but the moments, and better at 8 kinds. So it is not shown that the council's knowledge is what taught. Whether learning twice its most surprising letters helps a peer reading alone was not tested.
- **Heeding a share of 0.05 of the council read worse** (+0.011), nearly as much as heeding its own odds (perhaps 0.001 better: lower in 66 of 96 seed pairs, under half a standard error on the means).
- **Cost**: no message more; about one letter in 15 of the half scored is learned twice. Asking all still read better at 16 and 32 kinds.

Details: [experiment 43](experiments.md#43-does-the-reading-peer-read-better-when-it-learns-from-what-its-council-foresaw).

## A peer learns twice near its surprise (experiment 44)

The reading peer may now learn twice, at the same place, each letter that surprised it by `relearns` bits or more (5 in experiment 44; 5.43 is its surprise when it knows nothing), with or without a council, set apart, off by default. It needs nothing from the others and sends no message. Now it learns otherwise, so later decisions change. Controls: `relearns_late` (learn twice the letter after each such letter), `relearns_drawn` (learn twice letters drawn with a chance, 0.23 for about as many, 1 for every letter).

```mermaid
flowchart LR
    L["Letter known"] --> S{"Its own surprise<br/>5 bits or more?"}
    S -- "yes" --> T["Reading peer learns it twice,<br/>at the same place"]
    S -- "no" --> O["Reading peer learns it once"]
    T --> N["Later: what it foresees changes;<br/>so do decisions"]
    O --> N
```

On the same books in ciphers, at 16 and 32 kinds, with 24 seeds, asking only neighbours:
- **Learning twice the letters that surprised it**, a peer reading alone foresaw 0.088 bit per letter better, better in 87 of 96 seed pairs, learning about a quarter of the letters twice, for no message more. Asking all, it gained 0.0755; with a council, the council still added 0.0395.
- **Surprising moments helped more than drawn ones**: as many letters drawn at random gained 0.034.
- **But the letter after each surprising letter did as well** (0.092), and **learning every letter twice did better** (0.160), learning 4.3 times as many letters twice; for each letter learned twice, surprise gained over twice as much as every letter or drawn letters, and the letter after about as much.
- Rows that learn twice ended with more peers. Asking all still read better at 16 and 32 kinds.

Details: [experiment 44](experiments.md#44-does-a-peer-reading-alone-read-better-when-it-learns-twice-the-letters-that-surprised-it-most).

## Each peer finds its words (experiment 45)

A peer's reader may now be a stage of words over its body (`Words`), in texts with spaces. The stage sums its surprise after each sign and cuts after the signs after which it is on average more than 1 bit higher than after all signs (`Chunking::Usual`): it is never told which sign is a space. It keeps a cell for each word met twice and counts what follows the letters of the word begun, alone and after the word before, and corrects the body's odds with these counts. Peers are born new (`copies` off), so that each keeps its own words; the reading peer's surprise, which decides hand-overs and births, is that of its corrected odds. The stage sends no message; a peer born new is sent the last letters read.

```mermaid
flowchart LR
    L["Letter known"] --> B["Body of the peer<br/>its odds of the next letter"]
    B --> U["Surprise after each sign,<br/>on average"]
    U -- "more than 1 bit above the usual:<br/>a word ends after this sign" --> W["Words it met twice"]
    W -- "the word before,<br/>the letters of the word begun" --> C["Counts of what came next"]
    B -- "its odds" --> C
    C --> O(["Odds of the next letter"])
```

On 8 books, 32 courses of a French and an English book, 150,000 letters each, as the chat reads:
- **The reading peer found the space by itself**: its stage cut after the space and nothing else in 32 of 32 courses.
- **It foresaw 0.34 bit per letter better** than letters alone, in 32 of 32 courses, nearly as well as a stage told to cut after the space (0.007 worse).
- **90 % of the words SPIN said were words of its books**, at warmth 1 after a book, against 57 %, and 49 % of pairs of words said were found in them, against 13 %. Counting after the word before made the pairs: without it, the pairs rose by only 2 points. Counts of the last 5 letters, with no words, said a few more real words but fewer pairs, and foresaw 0.2 bit less well.
- **Peers born new kept their language** in 30 of 32 courses (in 2, no second peer was born); one stage over all peers mixed the two languages (52 % from the last book), as did a stage in each peer born as copies (52 %).
- **Cost**: about 40 % more numbers held.

Details: [experiment 45](experiments.md#45-does-a-stage-of-words-in-each-peer-in-texts-with-spaces-as-in-the-chat-foresee-letters-better-and-make-what-spin-says-closer-to-words).

## Runs of words, and phrases (experiment 46)

A peer's stage of words may also count what follows after runs of the two or three words before (`further`), each deeper count mixed over the one before with its own discount (`deeper`). The runs may stop at the end of a phrase (`Phrasing`): learned where the word before usually helps least to foresee the next word, told after a full stop, or at random. The word before is always known.

```mermaid
flowchart LR
    W1["Up to 2 more words before"] --> R["Runs of 2 or 3 words,<br/>within a phrase"]
    W2["Word before"] --> R
    W2 --> C["Counts of what came next"]
    R --> C
    B["Letters of the word begun"] --> C
    C --> O(["Odds of the next letter"])
```

On 8 books, 32 courses of a French and an English book, 150,000 letters each:
- **Counting after the three words before**, 24 % of the runs of three words SPIN said were found in its books, against 8 %, in 32 of 32 courses; pairs seen rose from 48 to 55 %.
- **But it foresaw 0.015 bit per letter worse**; trusting runs seen seldom less (a discount of 0.9) kept the prediction, with 15 % of runs of three seen.
- **Phrases learned by surprise did not find where sentences end** (5 % of the words ending them held a full stop, against 14 % of all words, fewer than by chance), and phrases, learned or told, did not help what it said.
- **Cost**: 56 % more numbers held.

Details: [experiment 46](experiments.md#46-do-the-two-or-three-words-before-within-phrases-cut-by-surprise-make-what-spin-says-hold-together-and-does-it-foresee-better).

## Phrases found by last sign (experiment 47)

A peer's stage of words may end its phrases after the words whose last sign (the letter before the space) alone usually tells most of the next word: for each last sign it measures how many bits knowing only that sign spares the next word, and a phrase ends after the signs that spare more than 0.6 bit more than all (`Phrasing::Signs`, `TELLS`). It is never told which sign is a full stop. With `starting`, the first word of a phrase is also foreseen after one context for all phrase starts.

```mermaid
flowchart LR
    W["Word ends; its last sign"] --> T{"Does this sign alone<br/>usually tell much<br/>of the next word?"}
    T -- "yes" --> P["A phrase ends:<br/>the next word is foreseen<br/>as first words are"]
    T -- "no" --> G["The phrase goes on:<br/>runs of words before"]
```

On 8 books, 32 courses of a French and an English book, 150,000 letters each:
- **The reading peer found the full stop by itself** in 30 of 32 courses (F1 0.64 against full stops, 0.08 at random), among other last signs.
- **With these phrases and their starts known, it foresaw 0.009 bit per letter better** (the starts alone 0.004), in 32 of 32 courses: 63 % of what a full stop told gives. Phrases at random read worse. The rule ends about 1.6 times as many phrases as there are full stops; part of the gain may come from cutting runs of words more often.
- **What it said held together less** (4.7 points fewer runs of three seen): the chat keeps it off by default.

Details: [experiment 47](experiments.md#47-can-spin-find-where-sentences-end-by-its-own-surprise-and-does-knowing-where-a-phrase-begins-help-it-foresee).

## Turns from plays (experiment 48)

Plays are cleaned so that each turn begins with the same mark, "qq", in place of the name of who speaks (`examples/reading/plays.py`). SPIN reads them as any text; to answer, it is given a line, then the mark, and speaks until it says the mark again.

```mermaid
flowchart LR
    L["A line, then the mark"] --> S["SPIN speaks,<br/>letter by letter"]
    S --> E{"It says the mark"}
    E -- "yes" --> T["Its turn ends"]
    E -- "not yet" --> S
```

On 8 public-domain plays, 32 courses of a French and an English play:
- **SPIN took turns**: 76 % of its answers ended by saying the mark, 61 % of those after a full stop, as turns end, against 10 % with marks at random places, which end as often.
- **Marks helped at the start of turns** (0.026 bit per letter) and cost a little on the letters that are not marks (0.007).
- **But its answers did not answer**: the true answer was no easier to foresee after its own line than after another, and its words were no closer to it. A possible cause, not measured: SPIN counts at most the three words before.

Details: [experiment 48](experiments.md#48-does-spin-learn-to-take-turns-from-plays-and-does-what-it-says-after-a-line-answer-it).

## Attention made of counts (experiment 49)

A stage of words may attend to the line before the turn it reads or says (`Words::attending`). When the mark ends a turn, the words of that turn go into a notebook, weighted by how many bits the reader of letters needed for each. The next turn is counted as an answer to them: which words come in answers after each word of a line. While the next turn goes on, the words that come more often in answers to the words of the notebook than in any answer, and the words of the notebook themselves (copy), move the odds of the next letter; the odds of going on with the mark are kept. No tensor, no gradient, no layer.

```mermaid
flowchart LR
    L["The line, word by word"] --> N["Notebook: its words,<br/>weighted by surprise"]
    N -- "links counted,<br/>line word → answer word" --> K["Words that usually answer"]
    N -- "copy" --> C["Words of the line"]
    K --> O(["Odds of the next letter<br/>of the answer"])
    C --> O
```

On French conversations, 32 courses of interviews recorded in Orléans and classical theatre:
- **The true answer was easier to foresee**: 0.058 bit per letter in theatre, 0.045 in interviews; reading 0.030 better.
- **It depended more on its own line** (in theatre, 0.023 bit per letter, 30 of 32 courses, where without attention it showed no measurable dependence); that came from copying the words of the line. Links learned from lines drawn at random kept most of the links' gain; a possible reading, not measured: they learn mostly the subject of a conversation.
- **Surprise as a weight did not help**: equal weights did a little better. What SPIN says was not closer to the answer.

Details: [experiment 49](experiments.md#49-with-attention-made-of-counts-does-what-spin-says-after-a-line-depend-on-the-line).

## A sense of words by their neighbours (experiment 50)

A stage of words may place its words (`Words::sensing`). As it learns, it counts the word just before and just after each word. Every 20,000 words it places the 3,000 most met: two words are near when the same words come before and after them, by cosine over counts weighted by how much more often they meet than by chance. Each word gets its 10 nearest words, and joins the family of the nearest more met word that is near enough. Families are counted as one more word before, for words that share a family; nearest words lend attention's links to each other. No tensor, no gradient, no layer.

```mermaid
flowchart LR
    W["Each word learned"] -- "counted" --> N["Words just before<br/>and just after it"]
    N -- "every 20,000 words:<br/>cosine over weighted counts" --> P["Nearest words<br/>and families"]
    P -- "family as a word before" --> O(["Odds of the next letter"])
    P -- "nearest words lend<br/>attention's links" --> A["Words that usually answer"]
    A --> O
```

On French conversations, 32 courses of spoken conversations and classical theatre:
- **SPIN found a sense of words by itself**: 34 % of the 5 nearest words of listed words were of the same kind (numbers, pronouns, determiners, family...), against 1 % by chance; "trois" near "deux, neuf, douze, quatre, six", "je" near "tu, ne, j'y, j'en, il". Mostly determiners and numbers; words met seldom were placed poorly.
- **It helped foresee, a little**: 0.0035 bit per letter with families and nearest words, in 32 of 32 courses, mostly from nearest words in the links; nearest words drawn at random did worse than none.
- **Answers were a little easier, and a little less specific to their line**: in theatre the gap between own line and another shrank. What SPIN says does not answer yet.

Details: [experiment 50](experiments.md#50-does-a-sense-of-words-by-their-neighbours-made-of-counts-help-spin-foresee-and-answer).

## Not yet

- Peers on several machines. Experiment 37 ran peers with delays in one program, every message also checked through TCP on one machine; still to do: separate programs, delays that change, lost messages, and the cost of moving body copies.
- Peers that learn from each other in a way that adds to learning again: in experiment 41, what the neighbour asked expected added nothing that could be seen beyond learning the same letters again.
- More kinds of text, more peers, and peers that find skills, not only languages. Experiment 39 reached 64 peers in one program. Neighbours scored by how much they helped did not make peers ask fewer (experiment 40); peers that learn when their surprise is a false alarm, and so compare less often, are still to try.
- Peers that act in a world, not only read.
- Words that peers share, and words with a meaning: in experiments 45 and 46 each peer finds its words and counts what follows runs of up to three words, but nothing beyond three words was measured; in experiment 47 phrases found by last sign end about half the time after full stops and help foresee, not speak; in experiment 48 SPIN takes turns from plays; in experiment 49, with attention made of counts, what it foresees after a line depends more on the line, mostly by copying it, and what it says does not yet answer; in experiment 50 it places its words by their neighbours, a sense of use found by counts, which helps foresee a little. Further on: words grounded in a small world, much more French text, answers that answer, sentences into themes, and words with a council.
- Peers that learn from what they foresaw together beyond their own surprise: in experiment 43, learning twice the letters where the council knew better helped the reading peer, but learning twice its most surprising letters did about as well; in experiment 44 that helped a peer alone too, though the letter after did as well and every letter twice did better. Whether learning once with a larger step would do as well is still to try.
- The test the project aims at: learn one language and theme, then another, without slowing down and without forgetting the first.
- Peers that sleep in files on several machines, woken cold, and many of them working together: the 1,000 sleeping peers of experiment 36 were made only to be counted.
