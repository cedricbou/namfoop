# Étape 4 · Le squelette

Où vit chaque chose. La logique est celle de la [grammaire](3-grammaire.md) : ce qui joue reste à l'écran,
le menu change une chose à la fois, l'urgence a ses gestes directs.

## 1. Quatre sous-étapes

Chacune finit par l'accord de l'utilisateur. Chacune donne un squelette gris à manipuler,
y compris la première : les contextes se jugent en s'y déplaçant, pas en les lisant.

| | Question | Ce qui en sort |
|---|---|---|
| **4.1 Les contextes** | combien de grands moments, et comment passe-t-on de l'un à l'autre ? | leur liste, leurs noms, leurs passages |
| **4.2 Jouer** | que voit-on debout, à deux mètres ? | les zones, le menu, les alertes, les accès rapides |
| **4.3 Préparer** | où règle-t-on, range-t-on, importe-t-on ? | un plan de travail par contexte, avec ses accès rapides |
| **4.4 Tout assembler** | est-ce que ça tient sur un petit écran, et d'un bout à l'autre ? | les neuf parcours joués à la suite, en 1080, 768 et 600 pixels de haut |

## 2. 4.1 · Les contextes

### Cinq contextes

Un contexte est **ce qu'on est en train de faire**. Il décide des accès rapides du menu.

| Contexte | Anglais | On y vient pour | [Parcours](0-parcours.md) | Fréquence |
|---|---|---|---|---|
| **Jouer** | Play | jouer, avec ou sans morceau | D, E, F, H | tout le temps |
| **Presets** | Presets | trouver un preset, régler sa chaîne | A | souvent |
| **Répertoire** | Repertoire | écrire les morceaux, ordonner les setlists | C | avant une date |
| **Bibliothèque** | Library | importer, écouter, comparer captures et IR | B | rare, mais long |
| **Réglages** | Settings | carte son, instruments, pédalier, sauvegarde | G, I | rare |

Ils sont rangés du plus fréquent au plus rare. namfoop a aujourd'hui trois espaces : Bibliothèque, Chaîne
et Set. **Set se partage en deux**, Jouer et Répertoire : on ne modifie pas une setlist par erreur pendant
qu'on la joue. **Réglages** accueille ce qui oblige aujourd'hui à revenir au terminal.

### En quoi ce ne sont pas « les pièces »

La logique A est écartée parce qu'il fallait changer de pièce pour tout. Ici, trois choses l'évitent :

- **On ne quitte pas Jouer pour corriger.** Volume, preset, aigus et EQ de sortie se changent par le menu,
  sur place. Les autres contextes servent à **préparer**.
- **Ce qui joue reste visible et audible partout**, réduit à une ligne : morceau, son, tempo.
- **Les gestes sont les mêmes partout** : ◀ ▶, OK, Annuler, Menu. Seules les lignes du menu changent.

### Passer de l'un à l'autre

| | Clavier | Pied | Doigt, souris |
|---|---|---|---|
| Aller dans un contexte | une touche par contexte | Menu, « Plus… », « Aller à » | cinq onglets, cachés en concert |
| **Revenir à Jouer** | une touche, de partout | Menu, puis OK : « Jouer » y est **toujours** la première ligne | toucher la ligne de ce qui joue |

- **On arrive sur ce qui joue.** Aller dans Presets ouvre le preset qu'on entend ; dans Répertoire, le
  morceau en cours.
- **On revient là où l'on était** : même morceau, même son, même section.
- **Le séquenceur commande toujours ce qui joue.** S'il change de morceau pendant qu'on est ailleurs, la
  ligne de ce qui joue change, et l'on reste où l'on est.

### Jouer sans morceau

À la maison, on part en son direct, sans setlist. Jouer marche donc **sans morceau** : ① ② ③ portent trois
presets au choix, par exemple le son direct et deux textures. Rien d'autre ne change. C'est un morceau
sans titre, pas un mode de plus.

### À trancher

| Question | Proposition |
|---|---|
| Où s'ouvre namfoop ? | sur Jouer, là où l'on s'était arrêté ; sans question |
| Les trois presets de la maison sont-ils choisis d'avance ? | oui, et ils se changent par le menu comme n'importe quel son |
| Faut-il un contexte « Répéter » à part ? | non : répéter, c'est Jouer, avec « à revoir » dans les accès rapides |

Ces trois réponses sont des **défauts** : l'utilisateur ne s'est pas prononcé.

### L'essai

Le prototype gris [`4-contextes.html`](4-contextes.html) fait manipuler les cinq contextes. **Il juge le
rangement et les passages**, pas le dessin ; ses morceaux et ses sons sont fictifs.

- Il s'ouvre dans un navigateur : au doigt, au clavier (touches 1 à 4, flèches, Entrée, Échap, `m` pour le
  menu, `j` `p` `r` `b` `g` pour les contextes) ou au pédalier MIDI (CC 105 à 108). Un bouton passe à trois
  switchs combinables.
- Neuf situations, un verdict pour chacune :

| | Situation | Ce qu'elle éprouve |
|---|---|---|
| 1 | baisser un volume en plein morceau | corriger sans quitter Jouer |
| 2 | régler à fond le preset qu'on entend | arriver sur ce qui joue, revenir au même endroit |
| 3 | le séquenceur change de morceau pendant un réglage | la ligne de ce qui joue suffit-elle ? |
| 4 | changer l'ordre du concert en jouant | Jouer et Répertoire séparés |
| 5 | essayer des captures | Bibliothèque et Presets séparés |
| 6 | prendre l'autre basse, onglets cachés | passer d'un contexte à l'autre au pied |
| 7 | jouer à la maison | Jouer sans morceau |
| 8 | « Où irais-tu ? », huit envies à ranger | les noms, et leur nombre |
| 9 | essai libre | le reste |

- Trois choix du prototype, à juger aussi : en haut d'un contexte, ④ est « Retour à Jouer », plus court que le
  menu ; un preset ouvert dans Presets s'entend « à l'essai », et le morceau garde le sien ; un preset
  modifié le reste jusqu'à ce qu'on l'enregistre.
- Limite : un doigt sur un téléphone n'est pas un pied, debout, une basse dans les mains.

### Premier retour de l'utilisateur

- **Plutôt d'accord avec les onglets et leur ordre**, à condition que leur contenu reste à travailler. Il
  n'a pas donné de verdict par situation.
- Le contenu du prototype est un **remplissage** : il ne dit rien de ce que chaque contexte offrira.

Ce que la 4.3 doit donc résoudre :

| Contexte | Ce que l'utilisateur relève | Piste proposée, à essayer |
|---|---|---|
| **Presets** | régler le preset du morceau en cours est bien, mais on ne peut ni en créer, ni en chercher | on arrive sur le preset qu'on entend ; Retour remonte à la liste de tous : chercher, créer, dupliquer |
| **Bibliothèque** | captures et IR sont mélangées | deux listes séparées, chacune avec sa recherche |
| **Bibliothèque** | « Importer 100 captures » n'a pas de sens : parfois un seul fichier, parfois un pack énorme | une seule ligne « Importer », pour un fichier, plusieurs ou un pack |
