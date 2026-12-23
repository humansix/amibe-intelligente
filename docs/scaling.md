# Passage à l'échelle

## Mesures

`cargo run --release --example throughput`, 23 décembre 2026, Apple M5 Pro (18 cœurs), 3 secondes
par taille, une seule série. Signaux traités par les composés, biologie comprise :

| Composés | Signaux par seconde |
|---|---|
| 12 | 12,3 M |
| 100 | 12,6 M |
| 1 000 | 8,4 M |
| 10 000 | 2,5 M |

Réseau en simple anneau : chaque stimulus a son propre pas, donc aucune connexion n'est apprise.
Un signal compte même s'il est refusé comme doublon. La baisse à 10 000 composés n'est pas expliquée.

### Charge dense

Tous les composés stimulés au même pas, donc un maximum de connexions apprises (programme jetable,
non conservé dans le dépôt). Avec 1 000 composés et 20 pas envoyés d'un coup :

| | Résultat |
|---|---|
| Sans limite de connexions | Échec : plus de 10 s sans réponse, 9,7 Go de mémoire |
| 8 connexions apprises au plus | 42 M signaux/s, vague traitée en 0,25 s au pire, 0,4 Go |

Ce débit plus élevé n'est pas un progrès de l'intelligence : un stimulus y produit environ 470 signaux,
dont beaucoup de doublons refusés. Le nombre utile à suivre est le débit de *stimuli*.

## Pistes

- Profiler le cas à 10 000 composés avant toute optimisation.
- Réduire le nombre de signaux par stimulus : la plupart sont des doublons en réseau dense.
- Cluster : un message réseau coûte bien plus qu'un message local. Garder chaque amibe sur une seule
  machine et ne faire passer que la soupe globale par le réseau.
- Les boîtes aux lettres Ractor ne sont pas bornées : un environnement trop rapide remplit la mémoire.
