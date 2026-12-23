# Expériences

## 1. Apprendre aide-t-il à survivre ? (23 décembre 2026)

**Question.** Une amibe qui apprend vit-elle plus longtemps que la même qui n'apprend pas ?

**Monde.** Un plan sans bord, 8 nourritures et 8 poisons, deux odeurs. Dans chaque monde, un tirage
décide quelle odeur annonce la nourriture : aucune réponse innée ne peut convenir. Nourriture et
poison ont le même effet, en sens opposé (+30, −30). La vitesse est constante.

**Difficulté.** Le métabolisme a été choisi pour qu'une amibe qui cherche au hasard finisse toujours par
mourir. Le « 0 % » de survie des ignorantes est donc voulu : les chiffres à retenir sont les duels à monde
égal et la part de nourriture.

**Amibe.** 12 composés forment la membrane. Chacun sent l'odeur à sa place et pousse dans sa direction,
selon ce qu'il attend de cette odeur. La marche est la somme des poussées : aucun composé ne décide seul.

**Apprentissage.** Quand « food » ou « danger » arrive, par contact ou par le message d'un voisin, le
composé rapproche cet effet des odeurs qu'il vient de sentir (`Body::associate`).

### Résultat

200 mondes par série, vies limitées à 5 000 pas. Trois séries indépendantes (graines 2000, 3000, 4000) :

| Amibe | Âge médian | Vivantes à 5 000 pas | Part de nourriture après 5 prises |
|---|---|---|---|
| N'apprend pas | 940 / 955 / 1 000 | 0 % | 50 / 50 / 51 % |
| **Apprend** | **5 000** (limite) | **88 / 86 / 90 %** | **73 / 73 / 73 %** |
| Sait de naissance (oracle) | 5 000 (limite) | 100 % | 97 / 97 / 97 % |
| Apprend, sans liens hebbiens | 5 000 (limite) | 74 / 72 / 76 % | 72 / 72 / 72 % |
| Apprend, composés isolés | 1 158 / 1 195 / 1 151 | 0 % | 55 / 57 / 56 % |
| Odeurs sans sens, n'apprend pas | 940 / 955 / 1 000 | 0 % | 50 / 50 / 51 % |
| Odeurs sans sens, apprend | 881 / 866 / 876 | 0 % | 50 / 48 / 49 % |

Duels à monde égal, sur les 600 mondes :

| Duel | Victoires | Égalités |
|---|---|---|
| Apprend / n'apprend pas | 561 contre 39 | 0 |
| Composés reliés / isolés | 555 contre 45 | 0 |
| Avec / sans liens hebbiens | 142 contre 63 | 395 |
| Odeurs sans sens : apprend / n'apprend pas | 247 contre 352 | 1 |

### Ce que ça montre

- Apprendre aide, et seulement quand il y a quelque chose à apprendre. Sinon, c'est même un léger handicap.
- La communication entre composés est décisive. Isolé, un composé n'apprend que de ce qu'il touche
  lui-même, et l'amibe meurt presque aussi vite que celle qui n'apprend pas.
- Des liens en plus de l'anneau aident, plus modestement. **Mais leur choix hebbien ne sert à rien ici** :
  avec les mêmes liens redistribués au hasard à chaque pas, 539 amibes sur 600 sont vivantes à 5 000 pas,
  contre 519 avec les liens hebbiens et 425 sans aucun (graines 5000 à 5599, programme jetable). Les
  composés sentent presque tous une odeur en même temps, donc tout le monde se lie avec tout le monde.
- Ces chiffres viennent du simulateur. Les vrais acteurs s'accordent avec lui sur 30 mondes
  (`survie_acteurs`, limite de 3 000 pas) : 26 vivantes avec apprentissage contre 25 au labo, 73 % de
  nourriture contre 72 % ; aucune vivante sans apprentissage des deux côtés.

### Ce que ça ne montre pas

- C'est un conditionnement simple : deux odeurs, une règle qui ne change jamais. Pas une intelligence générale.
- L'effet de l'odeur sur le mouvement (attendu positif : avancer) est écrit dans le code, pas découvert.
- 73 % est loin des 97 % de l'oracle : les odeurs voisines se mélangent pendant l'apprentissage.
- La comparaison avec d'autres méthodes (apprentissage par renforcement classique) n'est pas faite.

### Deux essais ratés avant celui-ci

Ils comptent : les règles ont été corrigées deux fois après avoir vu un résultat, chaque fois suivi d'un
test sur des mondes neufs. Le protocole de départ (tout régler sur l'amibe qui n'apprend pas) n'a donc pas
été tenu jusqu'au bout.

1. **Graines 0 à 199 : apprendre tuait** (âge médian 871 contre 1 611). Les odeurs saturaient et n'avaient
   plus de direction ; même l'oracle mourait plus tôt que l'amibe ignorante. Le diagnostic a observé aussi l'amibe qui
   apprend, sur des mondes de calibrage. La portée, la compression de
   l'odeur et le poids des poussées ont été réglés sur l'oracle, sans regarder l'amibe qui apprend.
2. **Graines 1000 à 1199 : victoire trompeuse.** Celle qui apprend gagnait aussi quand les odeurs
   n'avaient aucun sens. L'énergie s'arrêtait à zéro : le poison ne coûtait presque rien à un composé
   affamé, et manger de tout était rentable. Depuis, l'énergie peut devenir une dette, et l'amibe meurt
   quand son énergie totale est épuisée. C'est une règle du corps, identique pour toutes les amibes.

### Refaire l'expérience

```sh
cargo run --release --example survie            # environ 15 s ; graine de départ en argument
cargo run --release --example survie_acteurs
```
