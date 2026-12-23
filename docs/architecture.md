# Décisions d'architecture

| Module | Rôle |
|---|---|
| `signals.rs` | Types qui circulent : `Signal`, `CompoundId`, `CascadeId` |
| `body.rs` | Biologie d'un composé : calcul pur, sans acteur |
| `compound.rs` | Acteur Ractor autour d'un `Body` |
| `amibe.rs` | Naissance, réveil et sommeil d'un groupe de composés |
| `environment.rs` | Acteur qui fait avancer le temps, envoie les stimuli et reçoit les poussées |
| `world.rs` | Monde 2D : odeurs, nourriture, poison, déplacement |
| `lab.rs` | Simulateur sans acteurs, reproductible, pour les expériences |
| `persistence.rs` | Thread SQLite |

## 1. La biologie est séparée de l'acteur

`Body` reçoit un signal et renvoie des effets. Il ne connaît ni Ractor, ni SQLite, ni l'horloge
murale. Ses règles se testent donc de façon déterministe, ce que l'ordonnancement des acteurs interdit.

## 2. Le temps est logique

L'environnement numérote les pas de temps et chaque signal porte le sien. « S'activer ensemble »
veut dire « au même pas », quel que soit l'ordre d'arrivée des messages, y compris entre machines.

## 3. La règle hebbienne est locale

Un composé stimulé au pas `t` qui perçoit la cascade d'un autre composé née au même pas `t` renforce
son propre lien vers lui. Personne ne coordonne. Un lien non entretenu faiblit puis disparaît.
Limite : on ne se lie qu'à un composé dont la cascade nous parvient (TTL de 6 sauts).

## 4. Quatre freins contre les tempêtes de signaux

Un anneau avec des raccourcis boucle à l'infini si rien ne l'arrête :

- atténuation à chaque saut, avec un seuil de perception ;
- TTL ;
- un composé garde au plus 8 connexions apprises (`max_learned_links`) : une nouvelle ne prend une
  place que si une ancienne est devenue plus faible qu'elle. Sans cette limite, des composés stimulés
  tous ensemble se lient tous entre eux et chaque signal se démultiplie ;
- chaque cascade n'est perçue qu'une fois par composé. Une fenêtre de 64 cascades par émetteur le
  garantit : au-delà, un signal est refusé. Une première version gardait les 32 dernières cascades
  tous émetteurs confondus ; sous charge elle oubliait et laissait repartir les signaux.

## 5. Les identités sont stables

Les connexions sont enregistrées avec des `CompoundId` attribués par la base, pas avec l'`ActorId`
de Ractor, qui change à chaque lancement. Un annuaire (`Directory`) retrouve l'acteur vivant.

## 6. Un seul thread écrit dans SQLite

`rusqlite` est bloquant. Les composés déposent une copie de leur état ; le thread regroupe tout ce
qui attend en une transaction. Sauvegarde toutes les 2 secondes, à chaque nouvelle connexion, à
l'épuisement et à l'arrêt.

Après un arrêt brutal, on perd au plus les dernières secondes, et les composés peuvent se réveiller à
des pas légèrement différents. La mémoire à très court terme n'est jamais enregistrée.

## 7. Les expériences tournent hors des acteurs

L'ordre des messages entre acteurs change à chaque lancement. Pour comparer deux amibes à monde égal, le
laboratoire fait vivre les mêmes `Body` dans une simple boucle : la même graine donne la même vie.
`survie_acteurs` vérifie que les vrais acteurs donnent un résultat semblable.

## 8. L'énergie circule et peut devenir une dette

À chaque pas, un composé cède 10 % de son énergie à chacun de ses deux voisins : rien n'est créé. Une dette
fait taire le composé jusqu'à ce que ses voisins ou de la nourriture la comblent. Voir
[expériences](experiences.md) pour la raison.

## 9. L'évolution se fait au laboratoire, pas encore entre acteurs

`evolution.rs` fait évoluer des amibes entières par générations, hors des acteurs. Le superviseur, qui fera
naître et mourir des acteurs persistants, reste à écrire.

## À traiter avec le superviseur

- Un composé relancé seul reprendrait une numérotation de cascades en retard, et ses voisins restés
  vivants refuseraient ses premiers signaux. Il faudra avancer son compteur `fired`.
- L'annuaire est figé au réveil : une naissance devra le rediffuser.
- Un composé à zéro d'énergie se tait mais ne meurt pas encore.
