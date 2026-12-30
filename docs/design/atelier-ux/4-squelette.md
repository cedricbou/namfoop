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

**Retenu par l'utilisateur** : les cinq contextes et leur ordre, sous réserve de leur contenu ; et « Aller à » reste
dans « Plus… ». Au pied, changer de contexte doit être rare ; le tactile apporte le confort à qui en change souvent.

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

## 3. 4.2 · Jouer

L'écran de scène répond à deux questions de même rang : « où suis-je ? » et « que dois-je jouer ? ».

### Les zones

| Zone | Ce qu'elle porte | Règle |
|---|---|---|
| **En-tête** | morceau, place dans la setlist, tempo, temps de la mesure | toujours visible, sous la ligne du haut |
| **La ligne du haut** | le prochain morceau visé, en jaune ; sinon les états (EQ de la façade, « à revoir ») ; une alerte | au-dessus du morceau, place réservée : rien ne se déplace dessous, et les accords ne sont jamais cachés |
| **Ce qu'on joue** | section, accords, gamme, et dans combien de mesures vient la suite | la plus grande |
| **La frise** | toutes les sections du morceau, celle en cours allumée, et un repère qui avance | toujours visible, menu ouvert compris ; toucher une section s'y recale ; en étroit, les noms s'abrègent : C1, R1, Solo |
| **Les sons** | les sons du morceau, chacun au-dessus de son switch | même ordre à l'écran et sous le pied |

Menu ouvert, un écran large le met à droite. Un écran étroit garde l'en-tête, la section, les accords
et la frise en haut, et le menu dessous.

### La vue retenue : Accords, avec la frise

**Choix de l'utilisateur**, après l'essai sur l'ordinateur : les accords de la section en grand, la mesure en cours
allumée, et la frise du morceau toujours visible, comme dans l'écran « Horizon » de l'atelier design. Les vues
« Sons » et « Structure » sont écartées ; la frise reprend ce que « Structure » apportait.

### Quand un geste ne change rien

La règle est celle de l'[ADR 0015](../../adr/0015-ton-cible-eclat.md) : un éclat blanc d'un tiers de seconde sur la
chose concernée, sans phrase.

| Le geste | Ce qui s'allume |
|---|---|
| viser au-delà du premier ou du dernier morceau | le morceau visé ; à défaut, le titre du morceau |
| appuyer sur un son absent, ou sur celui qui joue déjà | la case de ce son |
| pousser une valeur au bout de sa course | la valeur |
| dépasser la première ou la dernière section, au clavier | cette section, dans la frise |

Ce qui est déjà blanc s'inverse, pour que l'éclat se voie. Un changement discret s'annonce de la même façon : le
tempo tapé, une note ajoutée à « à revoir ».

### Quand on vise un autre morceau

- **Le prochain morceau s'affiche en jaune au-dessus du morceau joué**, qui garde sa place, ses accords et sa frise.
- **Les cases des sons disent toujours ce que feront les switchs** : pendant la visée, elles passent en jaune et
  montrent les sons du prochain morceau. Le son qui joue se lit à côté du titre.

### Le menu et les gestes

L'utilisateur juge l'ensemble bon et l'affinera à l'usage. Ces réponses sont des **défauts**, qu'il n'a pas
commentés un par un.

| Question | Réponse par défaut |
|---|---|
| Les lignes du menu | volume, preset, section, morceau, EQ de la façade, « à revoir », puis « Plus… » |
| Le menu oublié | il se ferme seul après six secondes sans geste, et le changement est conservé ; risque : il se ferme juste avant un appui |
| Se recaler sur une section | par le menu, ou en touchant la frise ; ④ garde le tempo, et peut passer à la section suivante pour qui le préfère |
| Le boucleur | pas dans cet essai |

### L'essai

Le prototype gris [`4-jouer.html`](4-jouer.html) fait avancer un morceau fictif en temps réel ; la basse
suit les accords. Mêmes appareils que l'essai des contextes.

| | Situation | Ce qu'elle éprouve |
|---|---|---|
| 1 | viser un morceau, puis le jouer | distinguer ce qui joue de ce qui vient |
| 2 | viser au-delà du dernier morceau | l'éclat se voit-il là où l'on regarde ? |
| 3 | suivre le morceau et changer de son au refrain | la vue Accords et la frise ; le retard se mesure |
| 4 | le refrain arrive pendant un réglage | le plus grand risque de la logique du menu |
| 5 | le menu oublié ouvert | la fermeture seule |
| 6, 7 | le groupe saute une partie | les deux chemins vers une section |
| 8 | une alerte pendant qu'on lit les accords | la place des alertes |
| 9 | choisir ses six lignes | l'ordre du menu |
| 10 | essai libre | le reste |

- « Grand » ne laisse que l'écran de scène et les quatre switchs : c'est lui qu'on lit à deux mètres.
- **À faire debout, au pied, la basse en main**, au moins les situations 1 à 4, avant de figer cet écran.

## 4. Les fonctions d'après la refonte : leur garder la place

**Retenu par l'utilisateur** : le mix, le retour, la pédale d'expression et le looper ne se conçoivent pas dans
ce chantier. Chaque étape vérifie seulement qu'elle ne leur ferme pas la porte. Le mix viendra après la
refonte, ou avec l'atelier de la configuration si cela s'y prête : `namfoop setup` en couvre déjà une petite
part, le rôle des entrées et des sorties.

**La liste à vérifier vit dans les pré-études**, page « Ce que la refonte doit prévoir », sur la branche
`claude/jolly-hamilton-1z1252` (`git show origin/claude/jolly-hamilton-1z1252:docs/etudes/ux.md`). Elle se lit
avant chaque sous-étape, et chaque ligne y porte son statut : « posé » est décidé, « étudié » n'est que
recommandé. Ce dossier appartient aux pré-études : on n'y écrit pas d'ici.

### Ce que cela change à nos écrans

| Où | À prévoir |
|---|---|
| **Les onglets** | un sixième, **Mix**, entre sans déplacer les autres : une page par sortie, une ligne par source |
| **Jouer, les états** | l'EQ, le vumètre ou l'alerte **nomme sa sortie** ; la ligne pourra dire ce que tient la pédale, si « Moi devant » agit, si une boucle tourne, sans prendre la place d'une alerte |
| **Jouer, le menu** | « Volume de ma basse (AUX) » y a sa place ; l'accordeur dit que la basse seule est coupée |
| **« Modifié »** | l'écran dit lequel est modifié, le preset ou le mix ; tous deux s'enregistrent avec les mêmes gestes |
| **Presets** | la chaîne peut être stéréo : place pour une marque mono, stéréo ou « × 2 » sur un bloc |
| **Réglages** | quelle prise est quoi, seule ou en paire, dans un [branchement](2-objets.md) ; l'instrument peut occuper deux prises |
| **Entrées et sorties** | une tranche fixe chacune : coupe-bas, EQ, compresseur, et gate en entrée. Ce n'est pas une chaîne |
| **Les switchs** | une page peut les prendre et y supprimer les maintiens, pour que l'appui parte aussitôt |

Un instrument à la fois, et l'on passe de l'un à l'autre comme aujourd'hui.
