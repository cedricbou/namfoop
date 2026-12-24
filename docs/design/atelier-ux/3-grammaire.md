# Étape 3 · Trois logiques, une recommandée

Trois façons **différentes** de conduire toute l'application, passées sur les mêmes situations. Les
mots sont ceux du [lexique](2-objets.md). Le premier essai, au doigt, est au § 8 ; rien n'a
encore été essayé avec le pied.

Dans ce fichier, ① ② ③ ④ sont les appuis brefs, « 4 tenu » un maintien.

## 1. Les trois en un coup d'œil

| | **A · Les pièces** | **B · Le zoom** | **C · Le menu** |
|---|---|---|---|
| La règle | je vais dans la bonne pièce, elle a ses commandes | précédent, suivant, OK, retour | ce qui joue continue ; le menu change une chose à la fois, sans quitter le morceau |
| La question qu'elle pose | où suis-je ? | à quel étage suis-je ? | qu'est-ce que je modifie ? |
| Ce qui est toujours pareil | la carte des pièces | les quatre gestes | ce qui joue, et la façon de changer une chose |
| Elle ressemble à | un appareil avec des modes | un plan qu'on agrandit | une table de mixage : je choisis une voie, mes boutons la règlent |

## 2. A · Les pièces

Quatre pièces : **Jouer**, **Répertoire**, **Sons**, **Branchements**. Chacune est faite pour son travail.

- **Clavier** : une touche par pièce, puis les touches de la pièce.
- **Pied** : 4 tenu change de pièce ; ① ② ③ prennent le sens de la pièce.
- **Doigt** : quatre onglets.
- **Facile** : découvrir l'application ; un grand travail, comme un import, a toute la place.
- **Pénible** : tous les passages d'une pièce à l'autre. Prendre un son ailleurs, c'est quitter son
  morceau. Le même switch veut dire autre chose dans chaque pièce.

C'est namfoop aujourd'hui, mieux rangé.

## 3. B · Le zoom

Tout est emboîté, et l'on se déplace dans un seul plan :

```
 Setlist ▸ Morceau ▸ Son ▸ Effet ▸ Réglage
```

- **Pied** : ① précédent · ② suivant · ③ OK · ④ retour. **Rien d'autre**, aucun maintien.
- **Clavier** : les quatre flèches.
- **Doigt** : toucher pour entrer, un bouton pour ressortir.
- **Facile** : s'apprend en dix secondes, tient sur n'importe quel pédalier, et tout part à l'appui.
- **Pénible** : le pied doit savoir à quel étage il est. Un appui de trop sur ④, et le switch du son
  change de morceau. Aller du son 1 au son 3 fait entendre le son 2. Les sorties et l'import n'ont pas de
  place naturelle dans l'emboîtement.

## 4. C · Le menu

**Ce qui joue continue, et reste à l'écran.** À côté, un menu : fermé, ou ouvert sur **une** chose à
modifier.

```
 menu fermé                             menu ouvert
┌──────────────────────────────┐       ┌───────────────────┬──────────┐
│  CE QUI JOUE                 │       │  CE QUI JOUE      │ MODIFIER │
│  morceau, son, ce qui vient  │ ◀───▶ │  toujours lisible │ une chose│
│                              │       │                   │ sa portée│
└──────────────────────────────┘       └───────────────────┴──────────┘
```

C'est la couche d'outils actuelle, poussée plus loin : elle modifie tout, et le morceau ne quitte jamais
l'écran.

### Une seule idée : une place, et ce qu'elle contient

Partout dans namfoop, il y a des **places**, et l'on change ce qu'elles contiennent. C'est la règle de
celui qui conçoit ; celui qui joue n'a pas à la connaître.

| La place | Ce qu'elle contient | La changer, c'est… |
|---|---|---|
| le volume d'un son | un nombre | l'augmenter, le baisser |
| le son 2 du morceau | un preset | en essayer un autre, venu d'un autre morceau par exemple |
| l'ampli d'une chaîne | une capture | passer à la capture voisine |
| l'EQ d'une sortie | un preset d'effet | passer de « À plat » à « PA répète » |
| l'instrument joué | une basse | prendre l'autre |

Choisir un ampli et tourner un bouton deviennent donc **le même geste**.

### Les mots à l'écran

Ceux que tout le monde connaît déjà. Le Helix écrit OK, Cancel, Save et Edit ; le Stadium, Cancel et Play
([manuel 1.5](https://manuals.line6.com/en/helix-stadium/v1.5/performing-songs), lu).

| Français | Anglais | Ce qu'il fait | S'entend ? |
|---|---|---|---|
| **Menu** | Menu | ouvrir le menu | non |
| **◀ ▶** | ◀ ▶ | passer à la ligne ou à la valeur voisine | une valeur : **oui, tout de suite** |
| **− +** | − + | baisser, monter une valeur | **oui, tout de suite** |
| **OK** | OK | entrer dans la ligne ; sur une valeur, la conserver et fermer | — |
| **Annuler** | Cancel | remettre la valeur d'avant, et fermer | oui |
| **Retour** | Back | remonter d'un niveau dans le menu | non |
| **Fermer** | Close | refermer le menu ; le changement est conservé | — |
| **Jouer** | Play | lancer le morceau ou le son choisi | oui |
| **Prochain morceau** | Next song | le morceau choisi, pas encore joué | non |

**OK et Annuler ramènent au jeu**, d'un seul appui : le menu reste ouvert le moins longtemps possible, car
c'est là qu'est le risque. À la maison, on modifie une chaîne entière, on tourne dix boutons, et l'on
valide une seule fois.

### Les gestes

| | Clavier | 4 switchs | 3 switchs combinables | Doigt, souris |
|---|---|---|---|---|
| **Menu fermé** : jouer un son | une touche par son | ① ② ③ | ① ② ③ | le toucher |
| choisir le prochain morceau | ↑ ↓, puis Entrée | 1 tenu, 2 tenu, puis son switch | pareil | toucher, puis Jouer |
| s'accorder, couper | une touche | 3 tenu | 3 tenu | un bouton |
| taper le tempo | une touche | ④ | dans le menu | un bouton |
| ouvrir le menu | une touche, ou directement la chose | 4 tenu | ② et ③ ensemble | toucher la chose |
| **Menu ouvert** : ◀ ▶, − + | flèches | ① ② | ① ② | glisser |
| OK | Entrée | ③ | ③ | OK |
| Annuler, Retour | Échap | ④ | ① et ② ensemble | un bouton |
| Fermer, de partout | une touche | 4 tenu | ② et ③ ensemble | toucher ce qui joue |

- **4 tenu n'a qu'un sens** : ouvrir ou fermer le menu. Le défaut de la page qui tourne disparaît.
- **Un bouton rotatif** change ce que le menu modifie. **Une pédale d'expression** reste attachée à une
  place, menu ouvert ou fermé.

### Un menu rangé : l'essentiel d'abord

- **Des accès rapides**, six lignes au plus, choisis selon le **contexte**.
- **« Plus… »** contient tout, rangé par familles, pour les usages avancés.
- **Le contexte, c'est ce qu'on fait** : jouer, régler une chaîne, chercher une capture. Dans un même
  contexte, les lignes et leur ordre **ne bougent jamais**. namfoop ne les réarrange pas selon l'usage : le
  pied retient une place, pas un mot.
- Chacun peut choisir ses lignes ; namfoop en propose de bonnes.

### Deux chemins : le réflexe et le calme

| | Sous stress | Au calme |
|---|---|---|
| Le chemin | un geste direct, appui ou appui tenu | le menu |
| Sa qualité | rien à lire, même s'il est plus long | on voit tout, on choisit |
| Exemple | tenir 2 jusqu'au morceau | ouvrir la setlist |

**Ce qui sert dans l'urgence garde donc un geste direct**, même quand le menu le propose aussi. Le menu
s'ajoute, il ne remplace pas : un son, un morceau, couper.

### La portée se lit avant de changer

Choisir une chose affiche jusqu'où elle porte : « volume du son 2 · **ce morceau** », « aigus du preset
Fuzz · **6 morceaux** » à la maison, « EQ de la façade · **tout ce qui sort** ». Pour porter plus ou moins loin, on choisit
une autre ligne.

### Au pied, OK ne détruit rien

- Ce qu'on change **au pied** vaut **pour ce morceau**, et se range dans **« à revoir »**. Le preset
  d'origine reste intact.
- **À la maison**, la liste « à revoir » attend : garder pour ce morceau, pour tous, ou jeter.
- Une correction posée sur une **sortie** reste sur cette sortie.

C'est la réponse à « et après j'oublie de faire les ajustements ».

### Quand le séquenceur, ou le pied, change de son

**Il change ce qui joue, toujours.** Si le menu modifiait une chose qui ne joue plus, il se ferme, et
le changement en cours va dans « à revoir ». Rien n'est perdu, rien ne bloque. S'il modifiait une sortie, il
reste ouvert.

### Ce qu'elle rend pénible

- **Menu ouvert, ① ② ③ ne jouent plus les sons.** Il faut 4 tenu, puis le son : un geste de trop au pire
  moment. C'est son plus grand risque.
- **Les grands travaux** (importer cent captures) ne tiennent pas dans un menu. Il leur faut
  toute la largeur, avec ce qui joue réduit à une ligne.

## 5. Le banc d'épreuve

● passe · ◐ passe avec un défaut · ○ demande une exception.

| Cas | A | B | C | Ce qui fait la différence |
|---|---|---|---|---|
| Changer de son dans un morceau | ● | ◐ | ● | B traverse les sons voisins |
| Viser un morceau puis le jouer | ● | ● | ● | |
| L'ordre change avant que le batteur compte | ◐ | ◐ | ◐ | aucune n'est rapide vers un morceau lointain (§ 7) |
| Régler la saturation en jouant | ◐ | ◐ | ● | A change de pièce, B d'étage |
| Comparer deux captures, en mettre une | ◐ | ● | ● | dans A, écouter et poser sont deux pièces |
| Mélanger son traité et son direct | ● | ● | ● | un niveau par branche |
| Corriger un volume entre deux morceaux | ◐ | ● | ● | C le range dans « à revoir » |
| Prendre un son d'un autre morceau | ○ | ○ | ● | A et B font quitter le morceau, donc ses accords |
| Le séquenceur change de morceau pendant un réglage | ○ | ○ | ● | A et B doivent décider quoi faire de la pièce ou de l'étage |
| Mixer ses AUX | ● | ◐ | ● | hors de l'emboîtement de B |
| Corriger les aigus pour la sono | ◐ | ○ | ● | B ne descend que vers les réglages d'un son |
| Nouvelle carte juste avant de jouer | ● | ○ | ◐ | un vrai parcours guidé reste nécessaire dans C |
| Pédale d'expression | ● | ● | ● | attachée à une place |
| Deux instruments à la fois | ◐ | ◐ | ◐ | savoir lequel on règle |
| Boucleur | ○ | ○ | ○ | il veut un switch à lui, en rythme |
| Six switchs | ● | ◐ | ● | B ne sait qu'en faire |
| Le groupe saute ou répète une partie | ◐ | ● | ◐ | il manque un geste pour la section |
| Manche et gamme à cet instant | ● | ● | ● | c'est une façon d'afficher une note |
| Importer cent captures | ● | ○ | ◐ | un plan de travail large |

**Compter les gestes**, quatre switchs, en supposant la chose voulue placée en premier :

| Situation | A | B | C |
|---|---|---|---|
| Du son 1 au son 3 | 1 | 2 | 1 |
| Baisser le volume d'un son de deux crans, garder | 6 environ | 6 | 5 |
| Jouer le morceau suivant | 2 | 3 | 2 |
| Jouer un morceau cinq places plus loin | 6 | 7 | 6 |

Le compte de A et de B dépend du rangement choisi : l'ordre de grandeur seul est utile.

## 6. Logique retenue : C, le menu

**Pourquoi.** C'est la seule qui passe les deux irritants racontés à l'[écoute](0-ecoute.md) : prendre un son
ailleurs sans perdre ses accords, et ne pas oublier ce qu'on a corrigé en répétition. Elle garde les
gestes de jeu actuels. Une fonction nouvelle n'y demande que deux réponses : quelle est sa place, et que
contient-elle ?

**Ce qu'elle emprunte.** À B, le déplacement : précédent, suivant, OK, retour. À A, un plan de travail
large pour les travaux longs.

**Expliquée en une minute** : « Ce qui joue est toujours là. Tiens le switch 4 : le menu s'ouvre. Choisis une
ligne, OK, change-la en l'entendant. OK pour conserver, Annuler pour revenir. »

**Ce qui la ferait abandonner** : si, au pied et en jouant, on oublie que le menu est ouvert et qu'un appui
ne donne pas le son attendu.

### Les hypothèses de l'étape 0

| Hypothèse | Avec C |
|---|---|
| Plusieurs points de départ, un seul langage | tient : on modifie une chaîne, un répertoire ou une sortie de la même façon ; une pile de fichiers reste à éprouver |
| Prendre là-bas, poser ici | tient, en mieux : on ne va plus là-bas, on essaie ici ce qui vient de là-bas |
| Tout réglage a une portée | tient : la portée est celle de la ligne choisie |

## 7. Ce qui reste ouvert

| Question | Proposition |
|---|---|
| Le menu doit-il se fermer seul quand on l'oublie, sur scène ? | oui, après une dizaine de secondes sans geste, le changement allant dans « à revoir » ; à essayer |
| Aller vite à un morceau lointain | garder 2 tenu fait défiler, sans relever le pied ; ou la setlist, depuis le menu |
| Se recaler sur une section | une commande à part ; quel geste, sur quatre switchs, reste à trouver |
| Le boucleur | une commande qu'on attache à un switch, comme un son ; il survit au changement de son |
| Quelles lignes en premier, dans chaque contexte ? | à décider contexte par contexte, à partir de l'étape 4 |
| Marquer « à revoir » sans rien changer | la première chose de cette liste, ou un geste à elle |
| Comparer avant et après, au pied | au clavier et au doigt d'abord |

## 8. L'essai

Avant de retenir une logique, la jouer. Le prototype gris [`3-essai.html`](3-essai.html) fait passer les
trois sur les mêmes situations. **Il ne juge que les gestes** : ni ses formes ni ses couleurs ne préparent
l'écran final, et ses morceaux sont fictifs.

- On l'ouvre dans un navigateur. Les switchs se pressent au doigt, avec les touches 1 à 4, ou avec un
  pédalier MIDI (CC 105 à 108, 127 à l'appui, 0 au relâcher) quand le navigateur le permet.
- Huit situations : changer de son au refrain, baisser un volume, prendre un son d'un autre morceau,
  sauter à un morceau, adoucir les aigus de la sono, et un refrain qui arrive **pendant** un réglage. Celle-ci
  éprouve le plus grand risque de C. Les deux dernières comparent deux menus bien remplis.
- Chaque essai se note : naturel, hésité, perdu. **Une hésitation est un défaut de la logique, pas de
  celui qui joue.**
- Limites : A et B n'y sont qu'une version plausible de leur règle ; un doigt sur un téléphone n'est pas
  un pied, debout, une basse dans les mains.

### Premier essai, au doigt, par l'utilisateur

Les mots étaient alors « prendre, garder, lâcher, dedans, dehors ».

| Situation | A | B | C |
|---|---|---|---|
| Changer de son | naturel | hésité | naturel |
| Baisser un volume | perdu | hésité, 21 gestes | naturel, 9 gestes |
| Prendre un son d'un autre morceau | naturel, 10 gestes | hésité, son morceau quitté | naturel, 8 gestes |
| Sauter à un morceau | naturel | naturel | naturel |
| Adoucir les aigus de la sono | perdu | impossible | naturel |
| Le refrain pendant un réglage | perdu | hésité, 2,3 s | **hésité**, 2,3 s |

- **C l'emporte** : cinq situations naturelles sur six, aucune perdue. Son avis : « clairement le plus gros
  potentiel », et déjà dans l'esprit de namfoop.
- **Les mots ont le plus gêné**, dans les trois logiques : ils ne correspondaient à aucun usage connu. D'où
  ceux du § 4. Une part des échecs de A et de B vient peut-être de là.
- **Un biais** : comprendre B a aidé pour C.
- **Le risque n'est pas levé** : la seule hésitation dans C est celle qu'on craignait. Elle se rejuge debout,
  au pied, la basse dans les mains.

### Deuxième essai, au doigt : le menu bien rempli

- **Le menu rangé est préféré** à la longue liste, bien qu'il ne demande pas moins de gestes : des accès
  rapides d'abord, tout par familles ensuite.
- **Pour changer de morceau, les deux chemins servent** : les appuis tenus sous stress, « plus long mais pas
  besoin de réfléchir » ; la setlist du menu au calme.
- **C reprend ce qui plaisait dans B** : la façon de choisir une valeur.
