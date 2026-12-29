# How SPIN works

SPIN (*Surprise-routed Peer Intelligence Network*) is the kind of model this project aims at. Instead of one big model, it has many peers, each with what it has learned, and no one above them. Peers find among themselves which one should act, from nothing but how surprised each one is.

This page shows what exists in the code, and is updated with each step. **Last updated: experiment 33** (`src/texts/peers.rs`, settings in `ASKING`).

## What exists: peers that read

All peers live in one program. There is no network and no delay yet. Each peer wraps a reader (the body or counts of experiment 32) that foresees the next letter of a text.

```mermaid
flowchart LR
    T(["Text, one letter at a time"]) --> R
    subgraph Peers["Peers: 4 at most"]
        R["Reading peer<br/>expects, then learns each letter<br/>follows its surprise: lately, usual"]
        A["Peer A<br/>learns nothing<br/>reads nothing"]
        B["Peer B<br/>learns nothing<br/>reads nothing"]
        N["Newborn on trial<br/>learns beside the reading peer<br/>(from a newborn only)"]
    end
    R -- "when surprised or young:<br/>its last 500 letters" --> A
    R -- "its last 500 letters" --> B
    A -- "answer: bits per letter" --> R
    B -- "answer: bits per letter" --> R
    R -. "each letter, while on trial" .-> N
    R == "the text goes to the least surprised,<br/>if at least 0.2 bit better" ==> A
```

Only one peer reads at a time; the others keep what they know and spend nothing. A peer that is sent letters only tastes them (expects them without learning), so asking does not change it.

## What a peer does at each letter

```mermaid
flowchart TD
    L["A letter comes"] --> E["The reading peer expects it, is scored, then learns it"]
    E --> S{"Surprised?<br/>last ~100 letters more than<br/>0.5 bit above its usual"}
    S -- "no" --> E2["Count of surprise back to 0"]
    S -- "yes, for 300 letters in a row<br/>(twice as long after each useless ask)" --> C
    Y{"Young (first 20,000 letters)<br/>or a newborn on trial?"} -- "every 2,000 letters" --> C
    E --> Y
    C["Compare: send the last 500 letters<br/>to the others, who taste them<br/>and answer their bits per letter"]
    C --> H{"Another does at least 0.2 bit better?<br/>(1.5 bits if the reading peer is young)"}
    H -- "yes" --> G["Hand over: it reads from now on"]
    H -- "no" --> Bq{"Reading peer not young,<br/>and 1.5 bits above its usual<br/>on these letters?"}
    Bq -- "no" --> K["Keep reading"]
    Bq -- "yes" --> Born{"How is a peer born?"}
    Born -- "from a copy" --> Cp["Copy of the least surprised peer:<br/>reads at once"]
    Born -- "from a newborn" --> Nb["Newborn learns beside the reading peer;<br/>given the text once it does as well while<br/>the reader is surprised, given up after 20,000 letters"]
```

Numbers are the settings of experiment 33, chosen on practice books. Messages are counted: each letter sent, each answer, each hand-over.

## What it gave (experiment 33)

| | Peers that ask when surprised | Peers that all taste every letter | Reader given how to sort (exp. 32) |
|---|---|---|---|
| Find which one reads | by surprise only | by surprise only | by letter frequencies, given |
| New language handed to a new peer after | 298 to 617 letters | 230 to 495 letters | 859 to 1,383 letters |
| First language lost | 0.02 to 0.08 bit | 0.02 bit (body) | 0.03 to 0.07 bit (body) |
| Messages per letter | about 0.05 (up to 0.35) | 2 to 3.3 | none |
| Work per letter, body | 1.02 to 1.03 × | 1.6 × | 1 × |

A reader that sorts by letter frequencies faster, set in review, did better than peers that ask only when surprised. Details: [experiment 33](experiments.md#33-can-peers-find-by-their-own-surprise-which-of-them-should-read).

## Not yet

- Peers on several machines, with delays (the actors and TCP frames of `base/` exist, but peers do not use them yet).
- Peers that learn from each other, not only from what they read.
- More kinds of text, more peers, and peers that find skills, not only languages.
- Peers that act in a world, not only read.
