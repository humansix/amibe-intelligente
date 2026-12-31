# LUDRI project (Artificial Life + Actor Model)

> The project was first named "Amibe Intelligente" (*amibe* is French for amoeba). It was renamed LUDRI, *Linked Units Developing a Recursive Intelligence*, on 31 December 2026; the founding text below keeps its first name.

> Founding text of the project, translated from French.
> Progress: steps 1 and 3 have a first version (Ractor + SQLite, colonies that share a soup, bodies whose cells divide labour), and step 4 has begun on one machine. Evolution exists in the lab. The supervisor does not exist yet, nor the cluster: a soup links two programs, tried on one machine only.
> What was tried since, and what came out of it, is in the [experiments](docs/experiments.md).

## Project vision

Build an artificial intelligence model inspired by real biological evolution, starting from an amoeba
(single-celled) and moving up to complex forms (multicellular animal, emergent intelligence).

**Founding principles (non-negotiable):**

- No prediction through tensors / backpropagation / classic neural networks.
- Intelligence emerges from the dynamic interactions between a multitude of digital "organic compounds".
- Each compound has a **receptor** (which receives signals) and an **emitter** (which sends signals).
- Complexity comes from a network of actors (threads / actors), not from massive matrix operations.
- Long-term goal: run this intelligence on a **network of machines** (cluster), not on a single GPU.

## Key concepts already validated

1. **Organic compound** = autonomous actor with:
   - Local memory (HashMap signal → strength / count)
   - Energy
   - Habituation (ignores repeated neutral stimuli)
   - Hebbian learning ("cells that fire together wire together") → dynamic connections
2. **Amibe** = set of connected compounds (ring + dynamic Hebbian connections)
3. **Environment** = producer of external stimuli (food, danger, neutral…)
4. **Multicellular body** (next step) = several specialised amibes (brain, body, sensors) communicating through a global "soup"
5. **Evolution** = reproduction of high-energy compounds + mutation of their memory
6. **Persistence of intelligence** = each actor must be able to save/load its state (memory, energy, connections) in a database (SQLite to start with, Redis or RocksDB to scale)

## Current (target) tech stack

- Language: **Rust**
- Actor runtime: **Ractor** (on Tokio)
- Persistence: SQLite (rusqlite + serde) for the local POC → move to Redis / RocksDB
- Messaging between actors: typed messages (enum Signal)
- Scaling goal: ractor_cluster + message bus (NATS / Kafka) for billions of interactions

## Target architecture (to implement)

```
┌─────────────────────────────────────────────────────┐
│             Supervisor / Evolution Actor            │
│    (reproduction, death, mutation, load/save)     │
└──────────────────────────┬──────────────────────────┘
                           │
           ┌───────────────┼───────────────┐
           ▼               ▼               ▼
      Amibe Brain     Amibe Body     Amibe Sensors
    (10-50 actors)      (5-20)          (3-10)
           │               │               │
           └───────────────┼───────────────┘
                           ▼
            Global Soup (broadcast / pub-sub)
                           │
                   Environment Actor
```

Each compound = Ractor actor with:

- State: memory, energy, habituated, connections (ActorRef or ActorId)
- Messages: Signal::External(String) | Signal::Internal(String)
- Asynchronous persistence (every X seconds + on important events)

## Features already proven in the POC (Python → Rust)

- Chained signal propagation
- Habituation
- Energy gain/loss depending on the type of stimulus
- Hebbian learning (dynamic creation of connections)
- Distributed memory (each compound has its own memory)

## Next priority steps

1. Redo a clean, properly structured POC with **Ractor** + SQLite persistence
2. Add a Supervisor Actor that:
   - Starts / stops the compounds
   - Handles evolution (reproduction + mutation)
   - Loads the states at startup
3. Implement the multicellular model (several amibes + global soup)
4. Measure and optimise performance (goal: millions of interactions/s on one machine, then billions on a cluster)
5. Prepare the move to ractor_cluster

## Recommended GitHub repository structure

```
amibe-intelligente/
├── Cargo.toml
├── README.md
├── PROJECT.md                    ← this prompt
├── docs/
│   ├── architecture.md
│   ├── biological-inspiration.md
│   └── scaling.md
├── src/
│   ├── main.rs
│   ├── compound.rs               # Compound actor
│   ├── amibe.rs
│   ├── environment.rs
│   ├── supervisor.rs
│   ├── persistence.rs            # SQLite / future Redis
│   └── signals.rs
├── examples/
│   └── simple_amibe.rs
└── tests/
```

## Instructions for picking up the project now

1. Create a new GitHub repository (private or public)
2. Initialise a Rust project (`cargo new amibe-intelligente`)
3. Add the dependencies:
   - ractor
   - tokio (features full)
   - rand
   - serde + serde_json
   - rusqlite
4. First implement a minimal but clean POC with:
   - Compound actor + SQLite persistence
   - Environment that sends stimuli
   - Habituation + Hebbian + energy
5. Once the POC is stable, add the Supervisor and evolution
6. Document every architecture decision in `/docs`

## Long-term performance goal

- Single machine: several million interactions / second
- Cluster: billions of interactions (intelligence distributed over a network of machines)

Start by creating the project structure, the Cargo.toml and a first working Compound actor with SQLite persistence. Then we iterate.
