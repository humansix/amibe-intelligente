# Inspiration biologique

| Biologie | Dans le code (`src/body.rs`) | Simplification |
|---|---|---|
| Métabolisme | `energy`, `basal_cost`, `fire_cost` | Une seule réserve |
| Habituation | `Trace::habituation`, avec récupération | Seulement pour les stimuli neutres |
| Plasticité hebbienne | `strengthen`, `link_retention` | Simultanéité au pas près |
| Réflexes innés | `Physiology::valence` | food et danger codés en dur |
| Période réfractaire | `Seen` : une cascade, une seule perception | Par cascade, pas par durée |
| Conditionnement | `associate` : une odeur prend le sens de ce qui la suit | Pas d'extinction sans événement |
| Chimiotaxie | `Effect::Push` : chaque point de la membrane pousse | Vitesse constante |
| Cytoplasme | `Signal::Nutrient`, `diffusion` | Entre voisins de l'anneau |

L'habituation existe chez de vrais unicellulaires (*Stentor*, *Physarum*). L'apprentissage hebbien,
lui, a été décrit entre neurones : l'appliquer à une amibe est un choix du projet.
