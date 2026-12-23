# Brief · les ateliers UX de namfoop

Ce que l'agent UX doit savoir pour inventer, avec celui qui joue, la logique de la future fenêtre de
namfoop. **On ne dessine pas de maquette avant l'étape 5** : on construit d'abord des mécanismes
solides, puis on les applique.

À lire avant tout : [`vision.md`](../../vision.md). Le reste se lit quand l'atelier en a besoin.

## 1. Ce qu'on cherche

**Une logique simple, assez forte pour accueillir ce qui n'existe pas encore.** Quelqu'un qui a
compris comment changer de son doit deviner comment régler son mix de retours, le jour où cette
fonction arrivera.

C'est réussi quand :

- la logique s'explique en une minute, sans écran ;
- une fonction nouvelle s'y range sans créer de geste ni de règle d'exception ;
- le même geste veut dire la même chose partout, au clavier, au pied et au doigt ;
- un débutant obtient un son seul, et un habitué joue un concert sans regarder ses pieds.

## 2. Pour qui, dans quelle situation

| Situation | Position | Mains | Ce qui compte |
|---|---|---|---|
| **Chercher un son** à la maison | assis, à 50-70 cm | libres | explorer, comparer, comprendre |
| **Préparer** un concert | assis | libres | aller vite, ne rien oublier |
| **Répéter** | debout, à 1-1,5 m | sur l'instrument | corriger sans casser |
| **Jouer** sur scène | debout, à 1,5-2 m, dans le noir | sur l'instrument | un coup d'œil, aucun doute |
| **Jouer piloté** par un séquenceur | debout | sur l'instrument | savoir que tout suit, reprendre la main |

Le premier utilisateur est bassiste. Il joue dans un spectacle piloté en MIDI et dans deux groupes
sans MIDI, et travaille chez lui. L'interface vaut aussi pour la guitare et les autres instruments.

## 3. Les contraintes

### Trois niveaux de commande, dans cet ordre

1. **Le clavier suffit à tout.** Celui qui débute n'a qu'un ordinateur.
2. **Le pédalier MIDI suffit pour jouer.** Quatre switchs sont la référence ; un concert entier se
   conduit sans toucher l'ordinateur.
3. **Le tactile et la souris sont en option.** Ils rendent plus confortable, jamais indispensable.

Chaque commande proposée passe donc par ces trois colonnes. Une case vide se justifie.

### Une seule application

**Tout se fait dans la fenêtre.** On ouvre namfoop, et on n'en sort jamais pour taper une commande.
Aujourd'hui `namfoop browse` sert à presque tout, et le reste oblige à revenir au terminal. La ligne
de commande n'impose donc ni son découpage, ni ses mots : partir de ce que le musicien veut faire.

| Commande actuelle | Ce qu'elle fait | Dans la fenêtre |
|---|---|---|
| `browse`, `run` | chercher, régler, jouer | le cœur de l'application |
| `setup`, `calibrate`, `instruments` | carte, niveaux, instruments | oui |
| `midi` | pédalier, canaux, fiche pour le groupe | oui |
| `import`, `export` | ajouter des sons, changer de machine | oui |
| `models`, `presets`, `sets`, `fx`, `meta` | lister, corriger une fiche | oui, là où l'objet se trouve |
| `latency`, `bench` | latence et charge de la machine | à étudier : « ma machine tient-elle ? » |
| `render` | traiter un fichier audio | ligne de commande |

Restent en ligne de commande quelques outils pour le développement et les manipulations
occasionnelles. Aucun n'est nécessaire pour installer ses sons, régler sa carte ou jouer.

### Les écrans

| Écran | Résolution | Rôle |
|---|---|---|
| Portable courant, 11 à 15 pouces | 1920 × 1080 | **nominal** |
| Tactile 11,6 pouces, type Waveshare | 1920 × 1080 | nominal, **cas le plus serré** en taille physique |
| Vieux portable | 1366 × 768 | compatibilité obligatoire |
| Écran de 10 pouces, déporté ou intégré | 1280 × 800, voire 1024 × 600 | compatibilité obligatoire |

**Raisonner en millimètres, pas en pixels.** La même image en 1920 × 1080 est plus petite d'un quart
sur 11,6 pouces que sur 15,6. Une hauteur de capitale de 20 minutes d'arc, point de départ à
vérifier sur de vrais écrans, donne :

| Hauteur | Lisible à | 15,6″ 1080p | 11,6″ 1080p | 15,6″ 768p | 10,1″ 800p | 10,1″ 600p |
|---|---|---|---|---|---|---|
| 4 mm | 70 cm | 22 px | 30 px | 16 px | 24 px | 19 px |
| 9 mm | 1,5 m | 50 px | 67 px | 36 px | 54 px | 42 px |
| 12 mm | 2 m | 67 px | 89 px | 48 px | 71 px | 55 px |

La hauteur manque avant la largeur : 768 et 600 pixels décident de ce qui tient. Un écran compact
**montre moins de choses**, il ne montre pas les mêmes en plus petit.

### La machine

L'interface tourne sur le même ordinateur que le son, parfois un vieux portable. Pas d'animation
permanente, pas d'effet coûteux : l'affichage passe après l'audio.

### Les langues

Français et anglais au moins. Les mots s'allongent : aucun dessin ne dépend de leur longueur.

## 4. Ce qui est acquis, ce qui est ouvert

namfoop existe et se joue. Il a déjà une grammaire, à connaître avant d'en proposer une autre.

| Sujet | Où | Statut |
|---|---|---|
| Clavier d'abord, puis pied, puis doigt | ce brief, § 3 | **acquis** |
| Ne jamais rester bloqué : un geste ramène toujours au jeu | [`pilotage-au-pied.md`](../pilotage-au-pied.md) § 1 | **acquis** |
| Un son change tout de suite, sans question | même endroit | **acquis** |
| Commande, geste et liaison séparés, indépendants de l'affichage | [ADR 0014](../../adr/0014-commandes-gestes-liaisons.md) | **acquis** |
| Un état se montre, un événement se dit ; jamais la couleur seule | [`regles-interface.md`](../regles-interface.md) § 1 | **acquis** |
| Un ton, une cible, un éclat | [ADR 0015](../../adr/0015-ton-cible-eclat.md) | principe acquis, forme ouverte |
| Tout dans la fenêtre, la ligne de commande pour le reste | ce brief, § 3 | **acquis** |
| Trois espaces : Bibliothèque, Chaîne, Set | [`browse-espaces.md`](../browse-espaces.md) | **ouvert** |
| Les liaisons des quatre switchs, frappe et maintien | [`pilotage-au-pied.md`](../pilotage-au-pied.md) § 4 | **ouvert**, à changer pour une bonne raison |
| Le choix des touches du clavier | [ADR 0009](../../adr/0009-clavier-de-browse.md) | **ouvert** |
| « Au pied, on ne crée pas » | [`pilotage-au-pied.md`](../pilotage-au-pied.md) § 1 | **ouvert** |
| Budgets en cellules, dessin du terminal | [`regles-interface.md`](../regles-interface.md) § 3 | **ne vaut pas** pour la fenêtre |
| Couleurs, logo, polices | [charte](../../identite/charte.md) | base de départ, ajustable |

Un acquis se rouvre seulement si un atelier montre qu'il gêne, et c'est celui qui joue qui tranche.

## 5. Les étapes

Les livrables sont des fichiers Markdown rangés à côté de ce brief. Chaque étape s'appuie sur la
précédente et finit par un accord explicite. **On n'enchaîne pas sans
lui.**

| Étape | Question | Livrable |
|---|---|---|
| **0. Écouter** | Que vit celui qui joue ? | **0-ecoute** : une répétition et un concert racontés, les irritants, les envies |
| **1. Observer** | Que font les autres, et qu'en disent leurs utilisateurs ? | **1-marche** : forces, faiblesses, mécanismes à reprendre ou à fuir |
| **2. Nommer** | Quels objets, quelles actions ? | **2-objets** : la carte des objets, leurs liens et leurs mots |
| **3. Inventer la logique** | Quelle grammaire tient tout ensemble ? | **3-grammaire** : trois pistes comparées, une retenue |
| **4. Poser le squelette** | Où vit chaque chose, sur chaque écran ? | **4-squelette** : zones et navigation, en schémas gris |
| **5. Ateliers par fonction** | Comment chaque fonction parle cette grammaire ? | un fichier par atelier (§ 7) |
| **6. Éprouver** | Est-ce que ça marche avec des gens ? | **6-essais** : prototype gris testé par 3 à 5 musiciens |
| **7. Transmettre** | De quoi a besoin l'agent de maquettes ? | **7-brief-maquettes** |

### Étape 1 : observer le marché

- **Pédaliers** : Quad Cortex, Helix et Helix Stadium, HX Stomp, Fractal FM3 / FM9, Darkglass
  Anagram, Kemper, Boss GT-1000 / GX-10, Hotone Ampero II, Valeton GP-150.
- **Logiciels** : PiPedal, MainStage, Gig Performer, AbleSet, et des applications de prompteur et de
  set list.
- **Au-delà de la musique**, pour les mécanismes : consoles de mixage numériques (retours),
  tableaux de bord, consoles de jeu pilotées à la manette, outils pilotés au clavier.

Pour chaque mécanisme : ce qu'il résout, ce qu'il coûte, ce que les utilisateurs en disent. Chaque
retour porte son lien, sa date et son poids : **un avis isolé, une plainte qui revient, ou une mesure**.
Une source qu'on n'a pas pu lire se dit. On reprend des idées, jamais un dessin ni une marque.

### Étape 3 : inventer la logique

Trois pistes **vraiment différentes**, pas trois variantes. Pour chacune : la règle en une phrase, les
gestes de base au clavier, au pied et au doigt, ce qu'elle rend facile, ce qu'elle rend pénible.

Partir de ce qui existe (surface, commande, geste, liaison) et chercher ce qui manque : le même
geste pour choisir, entrer, régler, comparer, revenir, quel que soit l'objet.

## 6. Le banc d'épreuve de la grammaire

La logique retenue doit passer ces cas **sans règle d'exception**. Les premiers existent, les
suivants servent à vérifier qu'elle peut grandir ; ils ne sont pas une liste de choses à livrer.

| Cas | Ce qu'il met à l'épreuve |
|---|---|
| Changer de son dans un morceau | l'immédiat, au pied |
| Viser un morceau puis le jouer | prévoir sans déranger |
| Régler la saturation pendant qu'on joue | régler une valeur au clavier, au pied, au doigt |
| Comparer deux modèles NAM, puis en mettre un dans la chaîne | essayer sans abîmer |
| Mélanger un son traité et un son direct | le parallèle, visible et simple |
| Corriger un volume entre deux morceaux | retoucher vite, enregistrer sans crainte |
| Le séquenceur change de morceau pendant un réglage | qui a la main, et comment on le voit |
| **Mixer ses retours in-ear**, des entrées de la carte vers les sorties | plusieurs sources, plusieurs destinations, plusieurs niveaux |
| Brancher une nouvelle carte juste avant de jouer | configurer sans quitter l'application |
| **Pédale d'expression** | un geste continu |
| **Deux instruments** joués en même temps | plusieurs signaux |
| **Boucleur** | un état qui change avec le temps |
| **Six switchs au lieu de quatre** | un autre matériel, la même logique |

## 7. Les ateliers par fonction

L'ordre proposé va du plus risqué au plus simple. Il se discute.

1. **Jouer** : la scène, le morceau, le son, ce qui vient, les alertes
2. **Le prompteur** : paroles, accords, structure, aide-mémoire
3. **Préparer** : set lists, morceaux, sons de chaque morceau
4. **La chaîne d'effets** : blocs, parallèle, réglages
5. **NAM et IR** : trouver, écouter, comparer, comprendre
6. **Les presets** : enregistrer, retrouver, modifier sans perdre
7. **Le premier lancement et la configuration** : langue, instrument, carte, calibration, import et
   export
8. **S'accorder, le tempo, le clic**
9. **Le MIDI** : brancher un pédalier, suivre un séquenceur
10. **Les sorties et les retours** : façade, in-ear, son direct

### Le déroulé d'un atelier

1. **Le vécu** : trois questions au plus à celui qui joue, sur une situation réelle.
2. **L'existant** : ce que namfoop fait, ce que le marché fait bien et mal.
3. **Diverger** : trois idées différentes, décrites en mots ou en schémas gris.
4. **Choisir** : une recommandation argumentée, et la décision de celui qui joue.
5. **Éprouver** : clavier, pied et doigt ; écran nominal, 768 et 600 pixels de haut ; machine lente ;
   erreur et retour en arrière.
6. **Consigner** : la décision, ses raisons, ce qu'on a écarté. Deux pages au plus.

## 8. La façon de travailler

- **Poser toutes les questions utiles**, par petits groupes de trois au plus, la plus décisive
  d'abord. Proposer une réponse par défaut quand il y en a une.
- **Partir d'une situation vécue**, jamais d'une liste de fonctions.
- **Contredire** quand une idée abîme la simplicité, y compris une idée de celui qui joue.
- **Distinguer** ce qui est observé, ce qui est rapporté et ce qui est supposé.
- **Retirer avant d'ajouter.** Une bonne sortie d'atelier est souvent une chose en moins.
- **Écrire simplement**, en français, dans les mots du musicien.
- **Capitaliser dans ce dossier** : un **journal** tient les décisions, leurs raisons et les questions
  ouvertes. Un atelier peut se mener dans une session neuve, qui commence par le lire.

## 9. Le calendrier qui s'impose

Un spectacle se joue en juin 2027, et le terminal actuel suffit à le jouer. Les ateliers ne doivent
jamais fragiliser la version de scène : la fenêtre n'y sera retenue que si elle a fait ses preuves en
filage à la mi-avril. Les étapes 0 à 4 passent en premier ; l'atelier « Jouer » ouvre l'étape 5.
