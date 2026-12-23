# Amibe intelligente

Une vie artificielle faite d'acteurs : pas de tenseurs, pas de rétropropagation. Chaque composé a sa
mémoire, son énergie et ses connexions, et n'apprend que de ce qu'il perçoit lui-même.

Vision et étapes : [PROJECT.md](PROJECT.md).
Décisions : [architecture](docs/architecture.md), [biologie](docs/biological-inspiration.md), [passage à l'échelle](docs/scaling.md), [expériences](docs/experiences.md).

## Lancer

Rust installé par Homebrew (`brew install rustup`) n'est pas dans le `PATH` par défaut :

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

```sh
cargo run --release                         # fait vivre l'amibe 1000 pas ; relancer poursuit sa vie
cargo run --release -- autre.db 5000        # autre base, autre durée
cargo run --release --example simple_amibe  # expérience d'apprentissage hebbien
cargo run --release --example survie        # apprendre aide-t-il à survivre ? (15 s)
cargo run --release --example survie_acteurs  # la même chose avec les vrais acteurs
cargo run --release --example throughput    # mesure du débit
cargo test
```

## Résultats

- **Survie** : dans un monde où une odeur annonce la nourriture et l'autre le poison, l'amibe qui apprend
  vit plus longtemps que la même qui n'apprend pas dans 561 mondes sur 600, et sa part de nourriture passe
  de 50 à 73 %. Si les odeurs ne veulent rien dire, l'avantage disparaît. Isolés les uns des autres, les
  composés n'y arrivent pas non plus. Protocole, limites et essais ratés : [expériences](docs/experiences.md).
- **Évolution** : partie d'un ancêtre qui n'apprend pas, la sélection retrouve en 5 lignées sur 5 des réglages
  aussi bons que ceux choisis à la main. Le problème est facile : le hasard y arrive 2 fois sur 3.
- **Association** : deux composés nourris au même instant se lient (0,81), deux témoins nourris à des
  instants différents ne se lient pas (0,00). Voir `examples/simple_amibe.rs`.
