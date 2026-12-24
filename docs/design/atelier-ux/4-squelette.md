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
| **En-tête** | morceau, place dans la setlist, tempo, temps de la mesure | toujours en haut |
| **États et alertes** | l'EQ de sortie si elle n'est pas à plat, le nombre de « à revoir », ou une alerte | une seule ligne, place réservée : une alerte n'y déplace rien et ne cache jamais les accords |
| **Ce qu'on joue** | section, accords, gamme, et dans combien de mesures vient la suite | la plus grande ; sa forme se choisit parmi trois vues |
| **Les sons** | les sons du morceau, chacun au-dessus de son switch | même ordre à l'écran et sous le pied |

Menu ouvert, un écran large le met à droite. Un écran étroit garde l'en-tête, la section et les accords
en haut, et le menu dessous.

### Trois vues à comparer

| Vue | En grand | Son pari |
|---|---|---|
| **Accords** | les quatre accords de la section, la mesure en cours allumée | on lit surtout ce qu'il faut jouer |
| **Sons** | le nom du son qui joue | on doute surtout de son son |
| **Structure** | la section en cours, entourée de celles qui suivent | on doute surtout de l'endroit où l'on est |

### Le menu et les gestes à trancher

| Question | Proposition, à essayer |
|---|---|
| Les lignes du menu | volume, preset, section, morceau, EQ de sortie, « à revoir », puis « Plus… » ; l'utilisateur donne les siennes dans l'essai |
| Le menu oublié | il se ferme seul après six secondes sans geste, et le changement est conservé ; risque : il se ferme juste avant un appui |
| Se recaler sur une section | deux chemins comparés : par le menu, ou l'appui sur ④ qui passe à la section suivante à la place du tempo |
| Le boucleur | pas dans cet essai |

### L'essai

Le prototype gris [`4-jouer.html`](4-jouer.html) fait avancer un morceau fictif en temps réel ; la basse
suit les accords. Mêmes appareils que l'essai des contextes.

| | Situation | Ce qu'elle éprouve |
|---|---|---|
| 1 à 3 | suivre le morceau et changer de son au refrain, dans chaque vue | quelle vue annonce le mieux la suite ; le retard se mesure |
| 4 | le refrain arrive pendant un réglage | le plus grand risque de la logique du menu |
| 5 | le menu oublié ouvert | la fermeture seule |
| 6, 7 | le groupe saute une partie | les deux chemins vers une section |
| 8 | une alerte pendant qu'on lit les accords | la place des alertes |
| 9 | choisir ses six lignes | l'ordre du menu |
| 10 | essai libre | le reste |

- « Grand » ne laisse que l'écran de scène et les quatre switchs : c'est lui qu'on lit à deux mètres.
- **À faire debout, au pied, la basse en main**, au moins les situations 1 à 4, avant de figer cet écran.
- Biais : le morceau est le même partout, la troisième vue profite des deux premières.

## 4. Le mix : lui garder sa place

**Retenu par l'utilisateur** : le mix aura sa place, sans doute un sixième contexte, mais il ne se conçoit pas
dans ce chantier. Il viendra après la refonte, comme une nouveauté, ou avec l'atelier de la configuration si
cela s'y prête : `namfoop setup` en couvre déjà une petite part, le rôle des entrées et des sorties. D'ici là,
chaque étape vérifie qu'elle ne lui ferme pas la porte.

L'usage : namfoop reçoit des sources et les mélange vers ses sorties. Le cas principal est **« plus de moi »**
(*more me*) : le mix de la console entre dans la carte, le musicien y ajoute sa basse, et l'ensemble part dans
son retour. Viennent ensuite les micros d'ambiance, un traitement propre au retour, la stéréo.

**La limite, fixée par l'utilisateur** : un seul instrument, mono, un jour stéréo. Lui seul a la chaîne, les
presets et les sons. Les autres entrées se mélangent, avec quelques réglages de mix, sans chaîne d'effets.

### Ce qui tient sans rien changer

| Besoin | Mécanisme existant |
|---|---|
| doser une source dans une sortie | une place et un nombre ; − +, OK, Annuler |
| ajouter l'ambiance, le clic, un micro | une ligne de plus dans la sortie |
| corriger mon seul retour | l'EQ de cette sortie ; sa portée se lit : « mon retour » |
| « plus de moi » en jouant | une ligne du menu de Jouer, « Volume de ma basse (AUX) » |
| changer de son ou de morceau | le mix appartient à la sortie : il ne bouge pas |

### Ce qui manque

- **Un objet : la source** (*source*). Le mix de la console ou un micro : un niveau, quelques réglages de mix,
  pas de chaîne. L'instrument joué reste à part.
- **Un endroit pour bâtir le mix.** Proposition : un sixième contexte, **Mix** (*Mix*), avec une page par
  sortie et une ligne par source. Réglages garde le branchement : quelle prise est quoi. Mix garde le dosage.
- **La stéréo** : une source ou une sortie peut être une paire. L'écran ne doit pas supposer le contraire.

### Ce qu'il faudra garantir

- **S'accorder coupe ma basse, pas le groupe** dans mes oreilles.
- **Ma basse en double** : si le mix de la console la contient déjà, les deux copies arrivent décalées et le son
  peut se creuser **[supposé, à mesurer]**. Le plus sûr est de demander au sondier un mix sans elle.
- **Si namfoop s'arrête, le retour s'arrête.** Il faut une parade, et un plafond de niveau pour les oreilles.

### Ce que namfoop fait aujourd'hui

Chaque sortie reçoit **une** source (son traité, son direct ou micro), plus le clic. Mélanger plusieurs
sources avec chacune son niveau est à construire dans le moteur, qui est mono.

### À vérifier à chaque étape

1. Un sixième contexte entre sans rien déplacer : ni les onglets, ni « Aller à », ni les touches.
2. Une ligne « Volume de ma basse (AUX) » a sa place dans le menu de Jouer.
3. Une sortie peut recevoir plusieurs sources : aucun écran ne suppose « une sortie, un son ».
4. Une source ou une sortie peut être une paire stéréo.
5. « Mon instrument » reste un, et se distingue des sources qu'on mélange : aucun écran ne demande lequel on
   règle.
6. Accordeur, coupure et alertes disent ce qu'ils touchent : ma basse, ou toute la sortie.
