# Projet « Amibe Intelligente » (Artificial Life + Actor Model)

> Texte fondateur du projet. Seule la mise en page a été remise en forme.
> Avancement : l'étape 1 (POC Ractor + SQLite) est faite, hors superviseur et évolution.

## Vision du projet

Construire un modèle d'intelligence artificielle inspiré de l'évolution biologique réelle,
partant d'une amibe (unicellulaire) jusqu'à des formes complexes (animal multicellulaire,
intelligence émergente).

**Principes fondateurs (non négociables) :**

- Pas de prédiction via tenseurs / backpropagation / réseaux de neurones classiques.
- L'intelligence émerge des interactions dynamiques entre une multitude de « composés organiques » numériques.
- Chaque composé possède un **récepteur** (qui reçoit des signaux) et un **émetteur** (qui envoie des signaux).
- La complexité naît d'un réseau d'acteurs (threads / actors) et non d'opérations matricielles massives.
- Objectif long terme : faire tourner cette intelligence sur un **réseau de machines** (cluster) et non sur un seul GPU.

## Concepts clés déjà validés

1. **Composé organique** = acteur autonome avec :
   - Mémoire locale (HashMap signal → force / compte)
   - Énergie
   - Habituation (ignore les stimuli neutres répétés)
   - Apprentissage Hebbian (« cells that fire together wire together ») → connexions dynamiques
2. **Amibe** = ensemble de composés connectés (anneau + connexions Hebbian dynamiques)
3. **Environnement** = producteur de stimuli externes (food, danger, neutral…)
4. **Corps multicellulaire** (prochaine étape) = plusieurs amibes spécialisées (cerveau, corps, sensors) qui communiquent via une « soupe » globale
5. **Évolution** = reproduction des composés à haute énergie + mutation de leur mémoire
6. **Persistence de l'intelligence** = chaque acteur doit pouvoir sauver/charger son état (mémoire, énergie, connexions) dans une base (SQLite pour commencer, Redis ou RocksDB pour le scale)

## Stack technique actuelle (cible)

- Langage : **Rust**
- Runtime acteurs : **Ractor** (sur Tokio)
- Persistence : SQLite (rusqlite + serde) pour le POC local → évoluer vers Redis / RocksDB
- Messaging inter-acteurs : messages typés (enum Signal)
- Objectif scaling : ractor_cluster + message bus (NATS / Kafka) pour des milliards d'interactions

## Architecture cible (à implémenter)

```
┌─────────────────────────────────────────────────────┐
│             Supervisor / Evolution Actor            │
│    (gère reproduction, mort, mutation, load/save)   │
└──────────────────────────┬──────────────────────────┘
                           │
           ┌───────────────┼───────────────┐
           ▼               ▼               ▼
      Amibe Brain     Amibe Body     Amibe Sensors
    (10-50 acteurs)     (5-20)          (3-10)
           │               │               │
           └───────────────┼───────────────┘
                           ▼
            Global Soup (broadcast / pub-sub)
                           │
                   Environment Actor
```

Chaque composé = Actor Ractor avec :

- State : memory, energy, habituated, connections (ActorRef ou ActorId)
- Messages : Signal::External(String) | Signal::Internal(String)
- Persistence asynchrone (toutes les X secondes + sur événements importants)

## Fonctionnalités déjà prouvées en POC (Python → Rust)

- Propagation de signaux en chaîne
- Habituation
- Gain/perte d'énergie selon le type de stimulus
- Apprentissage Hebbian (création dynamique de connexions)
- Mémoire distribuée (chaque composé a sa propre mémoire)

## Prochaines étapes prioritaires

1. Refaire un POC propre et proprement structuré avec **Ractor** + persistence SQLite
2. Ajouter un Supervisor Actor qui :
   - Lance / stoppe les composés
   - Gère l'évolution (reproduction + mutation)
   - Charge les états au démarrage
3. Implémenter le modèle multicellulaire (plusieurs Amibes + soupe globale)
4. Mesurer et optimiser les performances (objectif : millions d'interactions/s sur une machine, puis milliards sur cluster)
5. Préparer le passage à ractor_cluster

## Structure de dépôt GitHub recommandée

```
amibe-intelligente/
├── Cargo.toml
├── README.md
├── PROJECT.md                    ← ce prompt
├── docs/
│   ├── architecture.md
│   ├── biological-inspiration.md
│   └── scaling.md
├── src/
│   ├── main.rs
│   ├── compound.rs               # Actor composé
│   ├── amibe.rs
│   ├── environment.rs
│   ├── supervisor.rs
│   ├── persistence.rs            # SQLite / future Redis
│   └── signals.rs
├── examples/
│   └── simple_amibe.rs
└── tests/
```

## Instructions pour reprendre le projet maintenant

1. Créer un nouveau dépôt GitHub (privé ou public)
2. Initialiser un projet Rust (`cargo new amibe-intelligente`)
3. Ajouter les dépendances :
   - ractor
   - tokio (features full)
   - rand
   - serde + serde_json
   - rusqlite
4. Implémenter d'abord un POC minimal mais propre avec :
   - Actor Compound + persistence SQLite
   - Environnement qui envoie des stimuli
   - Habituation + Hebbian + énergie
5. Une fois le POC stable, ajouter le Supervisor et l'évolution
6. Documenter chaque décision d'architecture dans `/docs`

## Objectif de performance long terme

- Machine unique : plusieurs millions d'interactions / seconde
- Cluster : milliards d'interactions (intelligence distribuée sur réseau de machines)

Commence par créer la structure du projet, le Cargo.toml et un premier Actor Compound fonctionnel avec persistence SQLite. Ensuite on itère.
