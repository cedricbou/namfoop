# Étape 2 · Nommer les objets et les commandes

Ce que namfoop manipule, un seul mot par chose, et ce qu'on peut lui demander. Ni écran ni geste
ici : les gestes viennent à l'étape 3. Les points marqués **[à trancher]** attendent celui qui joue.

## 1. Les objets

Douze objets, en trois familles.

| Famille | Objet | Ce que c'est |
|---|---|---|
| **Le son** | **Capture** | un ampli ou une pédale enregistrés (NAM) |
| | **Baffle** | l'empreinte d'un baffle (IR), seule ou en mélange |
| | **Effet** | un traitement réglable : gate, compresseur, delay… |
| | **Son** | une chaîne de captures, de baffles et d'effets, qui a un nom et qu'on garde **[à trancher]** |
| **La musique** | **Section** | un moment du morceau : couplet, refrain, solo |
| | **Note** | ce qu'on veut lire à ce moment : accords, paroles, gamme, consigne |
| | **Morceau** | des sections dans un ordre, un tempo, et les sons à jouer **[à trancher]** |
| | **Set** | des morceaux dans l'ordre du concert |
| **Le branchement** | **Instrument** | une basse, une guitare, avec sa calibration sur chaque carte |
| | **Carte** | la carte son : ses entrées et ses sorties |
| | **Sortie** | un endroit où va le son : façade, retour, casque ; chacune a son mix |
| | **Lieu** | une correction pour une salle, à part des sons **[à trancher]** |

La **chaîne** n'est pas un objet de plus : c'est l'intérieur d'un son. Un **pédalier**, un clavier, un
doigt ou une souris ne sont pas des objets du musicien : ce sont des façons de commander (§ 5).

## 2. Les liens

```
 Set ─▶ Morceau ─┬─ Section ─── Note
                 │      └─────▶ Son ─┬─▶ Capture
                 └────────────▶ Son  ├─▶ Baffle
                                     └── Effet et ses réglages

 Instrument × Carte ── calibration        Lieu × Sortie ── correction
```

Deux liens seulement, à montrer différemment :

- `──` **contient** : la chose est à lui. La changer ne touche rien d'autre.
- `─▶` **pointe vers** : la chose est partagée. La changer se voit partout où elle sert.

**La portée se lit sur ce dessin.** Régler un effet change le son, donc tous les morceaux qui pointent
vers lui. Le volume d'un son dans un morceau, lui, n'appartient qu'à ce morceau.

## 3. Trois décisions à prendre

### « Son » remplace « preset » et « chaîne »

Trois mots désignent aujourd'hui presque la même chose : la **chaîne** qu'on règle, le **preset** qu'on
enregistre, le **son** qu'on joue dans un morceau.

- **Proposition** : un seul mot, « son ». On règle un son, on l'enregistre, on le joue.
- **Pour** : le mot du musicien, et il s'explique tout seul.
- **Contre** : « preset » est connu de tous ceux qui ont eu un multi-effet, et se dit pareil en
  anglais. « Son » a aussi un sens courant : « le son est coupé ».

### Un morceau existe sans set

Aujourd'hui un morceau est écrit **à l'intérieur** d'un set : le jouer dans deux sets, c'est l'écrire
deux fois, et corriger l'un laisse l'autre faux. C'est le défaut des copies relevé sur le Quad Cortex
([marché](1-marche.md) § 5).

- **Proposition** : le morceau vit seul, et les sets pointent vers lui.
- **Pour** : on travaille un morceau à la maison sans set ; une correction vaut partout ; c'est l'objet
  que d'autres logiciels peuvent fournir.
- **À garder dans le set** : l'ordre et le numéro MIDI qui appelle le morceau, propres à chaque concert.
- **Contre** : si deux groupes jouent le même titre différemment, il faut deux morceaux. Et les sets
  existants devront être convertis.

### Le lieu porte la correction de salle

Les aigus trop forts touchent tous les sons : le défaut n'est donc pas dans les sons.

- **Proposition** : une correction par sortie, rangée sous le nom d'un lieu, toujours visible quand elle
  agit. « Aucun lieu » est le cas normal.
- **Pour** : on corrige une fois, on ne touche à aucun son, et l'on retrouve la salle la fois d'après.
- **Contre** : un objet de plus. La version minimale est une seule correction, sans nom, qu'on remet à
  zéro.

## 4. Les mots qui se marchent dessus

| Aujourd'hui | Problème | Proposition |
|---|---|---|
| modèle, capture, NAM | trois mots, une chose | **capture**, avec la mention NAM |
| IR, baffle, cab | trois mots, une chose | **baffle**, avec la mention IR |
| mélange | mélange d'IR ; bientôt aussi mix des retours | **baffle composé** pour les IR, **mix** pour une sortie |
| banque, bibliothèque | où sont mes sons ? | **bibliothèque**, qui contient captures, baffles, sons et morceaux |
| trim, niveau, volume, master | quatre réglages de volume | **calibration** à l'entrée, **volume** d'un son, **niveau** d'une sortie |
| brouillon, non enregistré | un état, plusieurs mots | **retouche** : ce qui diffère de l'enregistré |
| set, set list | deux mots | **set** |

## 5. Commander avec ce qu'on a

- **namfoop définit des commandes.** Chacun les relie à ce qu'il possède : clavier, pédalier, boutons
  rotatifs, doigt, souris. Les appareils **s'additionnent** : un pédalier à un switch et le clavier
  pour le reste, c'est permis.
- **namfoop propose, il n'interdit pas.** Chaque appareil connu arrive avec une configuration sûre.
  Celui qui la change est libre.
- **Une seule garantie.** Les commandes critiques ont toujours un chemin avec les appareils présents.
  S'il en manque un, par exemple sur un boîtier sans clavier, namfoop le dit et propose un geste ; il
  ne bloque pas.
- **Tout se fait au clavier.** Tout ce qui sert en jouant se fait aussi avec quatre switchs, et avec
  trois switchs combinables.

## 6. Les commandes

### Critiques : sans elles, on peut rester coincé, muet, ou ne pas finir le concert

| Commande | Pourquoi |
|---|---|
| **Précédent · Suivant** | atteindre n'importe quoi dans une liste |
| **Valider** | choisir |
| **Retour** | remonter d'un cran, sans rien abîmer |
| **Revenir au jeu** | tout refermer d'un coup |
| **Jouer un son** | changer de son dans le morceau |
| **Changer de morceau** | le viser, puis le jouer |
| **Couper et rendre le son** | s'accorder, changer d'instrument, arrêter un larsen |

Les cinq premières suffisent à parcourir toute l'application. Les trois suivantes suffisent à jouer un
concert.

### En jouant : utiles, joignables au pied

| Existe | Manque |
|---|---|
| taper le tempo, clic | se recaler sur une section, au pied |
| lancer ou arrêter la battue (clavier seul) | emprunter le son d'un autre morceau |
| changer de set, d'instrument, d'espace | signaler « à revoir » |
| enregistrer le son, revenir à l'enregistré | régler une valeur : volume, aigus, saturation |

### Pour préparer : au clavier, au doigt ou à la souris

Bâtir et ranger une chaîne, comparer, importer, calibrer, écrire un morceau, composer un set, brancher
une carte ou un pédalier, sauvegarder.

## 7. Est-ce que huit gestes suffisent ?

Vérification de faisabilité, **pas une proposition de réglage** : l'étape 3 décidera.

| Commande critique | Clavier | 4 switchs | 3 switchs combinables |
|---|---|---|---|
| Précédent · Suivant | flèches | appuis 1 et 2 | appuis 1 et 2 |
| Valider | Entrée | appui 3 | appui 3 |
| Retour | Échap | appui 4 | 1 et 2 ensemble |
| Revenir au jeu | `j` | 4 tenu | 2 et 3 ensemble |
| Jouer un son | le voisin : `PgUp`, `PgDn` | appuis 1 à 3 | appuis 1 à 3 |
| Changer de morceau | flèches puis Entrée | 1 et 2 tenus | 1 et 2 tenus |
| Couper et rendre le son | `u` | 3 tenu | 3 tenu |

- La colonne des quatre switchs est ce que namfoop fait déjà, à une exception près : dans les outils,
  « 4 tenu » tourne la page, et c'est l'appui 4 qui ramène au jeu. Un même geste y a deux sens.
- Avec trois switchs, les outils s'ouvrent aussi par « 2 et 3 ensemble », comme 4 tenu. Le tap tempo
  passe par les outils : un tempo ne se tape pas proprement avec deux switchs à la fois.
- Un **bouton rotatif** sait faire précédent, suivant et valider, et surtout régler une valeur. Il
  ajoute du confort ; rien de critique n'en dépend.
- **Le doigt et la souris** atteignent directement ce qu'ils voient. Tout ce qui se voit et se commande
  peut donc se toucher.

## 8. Les fonctions futures y trouvent-elles leur place ?

| Fonction | Où elle va | Objet nouveau ? |
|---|---|---|
| Synthé, saturations réglables, boucleur | un effet dans un son | non |
| Manche et improvisation | une note de section, affichée autrement | non |
| Pédale d'expression | une façon de régler une valeur | non |
| Mix des retours, micro traité | le mix d'une sortie | non |
| Deux instruments à la fois | deux entrées, un son chacune | non, mais le morceau devra le dire |
| Chaîne écrite avec une IA | un son qui entre dans la bibliothèque | non |
| Morceau préparé dans un autre logiciel | un morceau qui entre dans la bibliothèque | non |
| Son « à revoir » | une marque posée sur un son, un morceau ou une section | non |

**Point faible** : le boucleur garde ce qu'on vient de jouer, et doit sans doute survivre à un
changement de son. Le ranger dans un son ne suffira peut-être pas. À éprouver à l'étape 3.
