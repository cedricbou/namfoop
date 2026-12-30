# Le socle · ce que l'atelier design a acquis

À lire en premier par une session qui dessine un nouvel écran. Il dit les règles ; les raisons et l'histoire
des choix sont dans le [journal](journal.md), le besoin et les limites dans le [brief](brief.md).

## 1. L'univers

**Des ciels sur des boîtiers.** Chaque morceau a son ciel, un moment du jour, imprimé sur un boîtier de CD en
plastique teinté. Futur joyeux des années 90 et 2000, sans objet rétro : l'outil passe d'abord.

- **L'émotion est portée par** le ciel, le boîtier, le disque irisé et le lever du jour au lancement. Les
  réglages, eux, sont explicites.
- **Une image sert toujours à quelque chose.** Dans le prompteur, les reflets de la lune comptent les temps ;
  la lune elle-même, qui prenait la place du texte, est partie.
- **Les maquettes posent des éléments et des idées d'expérience**, pas un écran à recopier : l'assemblage se fait à
  la réalisation, avec l'UX.
- **Le disque irisé** marque ce qui joue, et rien d'autre. Il ne tourne pas.

## 2. Les règles

| Règle | Pourquoi |
|---|---|
| La couleur vient du **morceau** ; changer de son ne la change jamais | on reconnaît le morceau d'un coup d'œil |
| **L'anneau porte la valeur** d'un réglage et ne change jamais ; le centre peut changer avec un thème | une seule chose à apprendre |
| Un dessin si un musicien le nomme en une seconde, sinon le mot des pédales, en anglais ; le nom français est écrit dessous | un premier jeu d'icônes abstraites n'a pas été compris |
| Quatre familles de couleur pour les réglages : niveau, grain, timbre, temps ; jamais la couleur seule | repérer sans lire |
| Ce qu'on annonce s'affiche **là où l'on va agir** : le compte à rebours d'un son est sur ce son | l'œil et le pied vont au même endroit |
| La valeur, l'actif et le proche se disent par la **forme et le mot** autant que par la couleur | noir de scène, daltonisme |
| Toute la place utile va à ce qu'on lit de loin ; le texte rétrécit seul s'il ne tient pas | deux mètres, 1024 × 600 |
| La chaîne se lit **de gauche à droite et ne revient jamais au début** ; elle se dédouble et se rejoint comme une corde | on comprend sa chaîne d'un coup d'œil |
| On ajoute **là où l'on touche** ; tout geste se défait par Annuler, sans question avant | oser modifier en répétition |
| Les **niveaux se montrent à la demande**, au bord des blocs ; seule l'entrée saturée s'annonce toujours | un écran calme en jeu |
| Un **thème** change le sujet des images, la teinte du fond, la matière et la forme des blocs ; jamais la couleur d'un morceau, les mots, les signes ni l'anneau | on change d'habit sans perdre ses repères |
| Une **lumière de scène** assombrit le décor, pas le texte | salle noire |

## 3. Les pièces

| Pièce | Où la prendre | Ce qu'elle fait |
|---|---|---|
| Ciel, boîtier, disque, pile du morceau suivant | [`4-demo.html`](4-demo.html) : `sky`, `box`, `strip`, couleurs `H` et `T` | l'identité d'un morceau |
| Capsule d'effet, corde qui les relie, emplacement relié | [`4-demo.html`](4-demo.html) : `caps`, `.cap`, `.chain`, `.lk` | la chaîne ; un emplacement relie un réglage au tempo ou à la pédale |
| Anneau et icône | [`3-icones.html`](3-icones.html) : `orb`, `icon`, `IC`, `FC` ; règles dans [`3-icones-dessin.md`](3-icones-dessin.md) | un réglage |
| Fenêtre de réglage | [`4-demo.html`](4-demo.html) : `win` | valeur avant et après, − +, Annuler, OK |
| Corde qui se dédouble, tranche des bandes, carte de la chaîne, contrôle des niveaux | [`5-horizon.html`](5-horizon.html) ; règles dans [`5-maquette.md`](5-maquette.md) | une chaîne à plusieurs chemins |
| Les trois écrans réunis, les thèmes | [`6-demo.html`](6-demo.html) : `sea`, `space`, `party` pour les images, `.t1` à `.t3` pour la matière | tout le logiciel, avec un seul morceau, un seul son et une seule lumière |
| Logo, couleurs, polices et règles de l'identité | [`7-charte.md`](7-charte.md) | ce qui reste namfoop quand le thème et le morceau changent |
| Prompteur, frise du morceau, sons et compte à rebours | [`4-prompteur.html`](4-prompteur.html) | jouer |

**Polices** : Young Serif pour ce qui se chante ou se nomme, Rubik 900 pour les accords, les valeurs et les
nombres, Figtree pour le reste. **Fond** : bleu nuit `hsl(233 76% 17%)`, texte crème `#fdf6e6`.

## 4. La méthode

- Une maquette est **un seul fichier HTML**, à manipuler, au contenu inventé et sans marque. Elle se juge sur
  téléphone et sur ordinateur, au doigt et au clavier.
- Avant de la montrer : regarder les captures à 1920 × 1080, 1351 × 760, 1024 × 600, 768 × 1024 et 390 × 844,
  sans débordement ni texte coupé, de jour et en lumière de scène.
- L'adresse suivie de `#image` retire les commandes de démonstration, pour une capture propre.
- La **disposition des écrans revient aux ateliers UX** ; une maquette d'ici juge un langage visuel, pas une place.
- Un signe se teste **sans son nom et sans réponses au choix**, sur quelqu'un qui ne l'a jamais vu.
- Distinguer ce qui est **[lu]**, **[rapporté]**, **[mesuré]** ou **[supposé]**.
