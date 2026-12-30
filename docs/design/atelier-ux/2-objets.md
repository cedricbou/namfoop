# Étape 2 · Nommer les objets et les commandes

Ce que namfoop manipule, un seul mot par chose, et ce qu'on peut lui demander. Ni écran ni geste
ici : les gestes viennent à l'étape 3. Les points marqués **[à confirmer]** attendent celui qui joue.

**La règle des mots** : prendre le mot que les musiciens et les sondiers emploient déjà, en français et
en anglais. On n'invente un mot que s'il n'en existe aucun.

## 1. Les objets

| Famille | Français | Anglais | Ce que c'est |
|---|---|---|---|
| **Le son** | **Capture** | Capture | un ampli ou une pédale enregistrés (NAM) |
| | **IR** | IR | l'empreinte d'un matériel ou d'un lieu, seule ou en mélange ; le plus souvent celle d'un **baffle** (*cab*) |
| | **Effet** | Effect | un traitement réglable : gate, compresseur, delay… |
| | **Preset d'effet** | Effect preset | les réglages d'un effet, enregistrés sous un nom, à réutiliser **[à confirmer]** |
| | **Chaîne** | Signal chain | l'ordre dans lequel le signal traverse captures, IR et effets |
| | **Preset** | Preset | une chaîne et ses réglages, enregistrés sous un nom |
| **La musique** | **Section** | Section | un moment du morceau : couplet, refrain, solo, break |
| | **Note** | Note | ce qu'on veut lire à ce moment : accords, paroles, gamme, consigne |
| | **Morceau** | Song | des sections, un tempo, et les presets à jouer |
| | **Répertoire** | Repertoire | tous les morceaux d'un groupe, dans sa version à lui |
| | **Setlist** | Setlist | l'ordre d'un concert, choisi dans le répertoire |
| **Le matériel** | **Instrument** | Instrument | une basse, une guitare, avec sa calibration sur chaque carte |
| | **Carte son** | Audio interface | ses entrées et ses sorties |
| | **Sortie** | Output | où va le son : façade, retours, in-ears, casque |
| | **Source** | Source | ce qu'on mélange vers une sortie : ma basse, le mix de la console, un micro, le clic |
| | **Mix** | Mix | le dosage des sources dans une sortie |
| | **Branchement** | Live setup | une installation enregistrée pour une carte, avec ses prises, ses paires et son mix : « Maison », « Concert » |

**« Son » n'est pas un objet** : c'est ce qu'on entend. Il reste un mot courant, utile sur scène : « son 1,
son 2, son 3 » sont les presets du morceau, chacun avec son volume dans ce morceau.

## 2. Les liens

```
 Répertoire ── Morceau ─┬─ Section ── Note
      Setlist ─▶ Morceau └─ Son 1, 2, 3 ─▶ Preset ── Chaîne ─┬─▶ Capture
                                                             ├─▶ IR
                                                             └── Effet et ses réglages

 Instrument × Carte son ── calibration        Sortie ─▶ Preset d'effet (EQ)
```

Deux liens seulement, à montrer différemment :

- `──` **contient** : la chose est à lui. La changer ne touche rien d'autre.
- `─▶` **pointe vers** : la chose est partagée. La changer se voit partout où elle sert.

**La portée se lit sur ce dessin.** Régler un effet change le preset, donc tous les morceaux qui pointent
vers lui. Le volume d'un son dans un morceau, lui, n'appartient qu'à ce morceau.

## 3. Trois points de fond

### « Preset » et « chaîne » restent, chacun à sa place

- **Preset** est le mot commun à Line 6, Neural DSP et bien d'autres ; il ne se traduit pas. Le manuel
  français du Helix LT le définit ainsi : « Chaque preset (mémoire) représente un son »
  ([manuel 3.0](https://line6.com/data/6/0a020a41c9b065565b389cafc/application/pdf/Helix%20LT%203.0%20Owner's%20Manual%20-%20French%20.pdf),
  lu). Boss et MainStage disent « patch », Kemper « rig ».
- **Chaîne** nomme l'intérieur ; l'anglais dit « signal chain »
  ([Quad Cortex](https://neuraldsp.com/manual/quad-cortex), lu).
- On **règle** une chaîne, on **enregistre** un preset, on **joue** un son.

### Un répertoire par groupe, des setlists pour l'ordre

D'un groupe à l'autre, le même titre change de tempo, de breaks, de style et de sons. D'un concert à
l'autre du même groupe, seul l'ordre change.

- **Le répertoire** porte les morceaux du groupe, dans sa version. Le même titre dans deux répertoires
  fait deux morceaux **indépendants**.
- **La setlist** ne porte que l'ordre. On corrige un morceau une fois, toutes les setlists du groupe
  suivent.
- **Sans setlist, le répertoire fait foi** : il a son propre ordre, qu'on range comme on veut, et se joue
  tel quel. Une setlist n'est jamais obligatoire.
- **Avec une setlist**, elle donne l'ordre, et le reste du répertoire demeure à portée : un rappel
  imprévu se joue sans rien modifier.
- **Le numéro MIDI** désigne le morceau, jamais sa place : réordonner ne dérègle pas le pilotage.
- **Déjà connu des musiciens** : BandHelper range les setlists sous « Repertoire », sépare les groupes,
  et conseille une copie quand un titre s'y joue autrement
  ([aide](https://bandhelper.com/tutorials/projects.html), extrait).

**Changer l'ordre au dernier moment** est un autre besoin : le batteur va compter, on n'édite rien.

- On **saute** à n'importe quel morceau : on le vise, on le joue. La setlist ne bouge pas.
- Reste à décider, à l'étape 3, ce que « suivant » veut dire après un saut. Proposition : le morceau qui
  suit celui qu'on joue, et ceux qu'on a sautés restent marqués « pas joués », pour n'en oublier aucun.

### Un même effet, deux places

Une EQ est la même partout, et ses réglages s'enregistrent partout de la même façon : c'est un **preset
d'effet**. Il n'y a donc pas d'objet « EQ de sortie ». Mais **la place change le sens**, et c'est elle que
l'écran doit montrer.

| | Dans la chaîne | Sur une sortie |
|---|---|---|
| Elle répond à | « quel son je veux ? » | « dans quoi je joue ? » |
| Quand on change de son | elle change avec lui | elle reste |
| Choisir un preset d'effet | **copie** ses réglages | **s'y relie** : son nom reste affiché |
| Le modifier ensuite | ne touche que ce preset | se retrouve partout où il est posé |

- **Pourquoi copier dans la chaîne** : adoucir « PA répète » un soir ne doit pas changer dix presets à
  l'insu de celui qui joue.
- **Sur une sortie, au départ** : **à plat** (*flat*). « PA répète » en répétition ; à plat en concert, et
  le sondier s'en charge. « In-ears » viendra quand cette sortie pourra avoir la sienne.
- **Une sortie est une place, pas une EQ.** Elle n'accepte d'abord qu'une EQ. Elle pourra recevoir d'autres
  traitements, comme une compensation de gain, avec les mêmes règles : rien à réapprendre.
- **La règle qui évite l'accident** : le nom de l'EQ d'une sortie reste visible dès qu'elle n'est pas à
  plat.
- **Les mots** : à l'écran, on lit « EQ de sortie » (*Output EQ*), le nom de la place. Line 6 et Neural
  disent « Global EQ », Kemper « Output EQ » (extrait) ; « global » trompe quand une seule sortie est
  corrigée. L'aide citera « Global EQ », pour qui le cherche.
- **Déjà connu des musiciens** : le Helix Stadium a une EQ par sortie, pour la scène, la façade et les
  in-ears ([manuel 1.5](https://manuals.line6.com/en/helix-stadium/v1.5/global-eq), lu). Le Quad Cortex
  enregistre de la même façon les réglages de ses effets et ceux de sa Global EQ
  ([manuel 4.2.0](https://neuraldsp.com/manual/quad-cortex), lu).

### Une IR n'est pas toujours un baffle

Une IR enregistre la réponse d'un matériel ou d'un espace : un baffle avec son micro, mais aussi une pièce,
une réverbe ou la caisse d'un instrument acoustique. L'objet s'appelle donc **IR**, le même mot en
français et en anglais. « Baffle » est son usage le plus courant : une étiquette, pas l'objet.

## 4. Lexique

### Les mots de la scène et du sondier

| Français | Anglais | Sens |
|---|---|---|
| façade | front of house (FOH), PA | ce que le public entend |
| retours, bains de pied | monitors, wedges | ce que le musicien entend sur scène |
| in-ears, ears | in-ears, IEM | le retour dans les oreilles |
| **AUX** | **AUX** | le mot qui regroupe retours, bains de pied et in-ears, du nom des départs de la console |
| mix de retour | monitor mix | le dosage propre à un musicien |
| balance | soundcheck | l'essai du son avant le concert |
| à plat | flat | sans correction |
| couper, muet | mute | plus aucun son |
| bypass | bypass | l'effet est contourné, le son passe |
| clic | click | le métronome qu'on entend seul |
| DI | DI | le signal direct de la basse |

### Les mots du morceau

| Français | Anglais |
|---|---|
| intro, couplet, refrain, pont, break, solo, fin | intro, verse, chorus, bridge, break, solo, outro |
| grille d'accords, paroles | chord chart, lyrics |
| gamme, manche, fill | scale, fretboard, fill |
| mesure, tempo, taper le tempo | time signature, tempo, tap tempo |

Le mot **AUX** a un autre avantage : en français, « retour » veut aussi dire « revenir en arrière ». Là où
les deux sens se croisent à l'écran, on écrit AUX pour les retours de scène.

Les équivalents façade, retours et in-ears viennent de glossaires (extraits) ; les autres sont l'usage
courant. **À faire relire par un sondier et un musicien anglophone** avant de les figer.

### Les mots à ne plus mélanger

| Aujourd'hui | Un seul mot |
|---|---|
| modèle, capture, NAM | **capture**, avec la mention NAM |
| IR, baffle, cab | **IR** pour l'objet ; **baffle** dit de quoi elle est l'empreinte |
| mélange | **mélange d'IR** pour les IR, **mix** pour une sortie |
| trim, niveau, volume, master | **calibration** à l'entrée, **volume** d'un preset, **niveau** d'une sortie |
| brouillon, non enregistré | **modifié**, comme partout ailleurs (*edited*) |
| set, set list | **setlist** : « set » désigne aussi une partie de concert (« on joue deux sets ») |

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
| lancer ou arrêter la battue (clavier seul) | emprunter un son d'un autre morceau |
| changer de répertoire ou de setlist, d'instrument, d'espace | signaler « à revoir » |
| enregistrer le preset, revenir à l'enregistré | régler une valeur : volume, aigus, saturation |

### Pour préparer : au clavier, au doigt ou à la souris

Bâtir et ranger une chaîne, comparer, importer, calibrer, écrire un morceau, composer une setlist, corriger une sortie, brancher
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
| Synthé, saturations réglables, boucleur | un effet dans une chaîne | non |
| Manche et improvisation | une note de section, affichée autrement | non |
| Pédale d'expression | une façon de régler une valeur | non |
| Mix des retours, micro traité | le mix d'une sortie | non |
| D'autres entrées à mélanger (console, micro d'ambiance) | des sources dans le mix d'une sortie, sans chaîne | oui, la source ; [squelette](4-squelette.md) § 4 |
| Chaîne écrite avec une IA | un preset qui entre dans la bibliothèque | non |
| Morceau préparé dans un autre logiciel | un morceau qui entre dans un répertoire | non |
| Son « à revoir » | une marque posée sur un preset, un morceau ou une section | non |

**Point faible** : le boucleur garde ce qu'on vient de jouer, et doit sans doute survivre à un
changement de son. Le ranger dans une chaîne ne suffira peut-être pas. À éprouver à l'étape 3.
