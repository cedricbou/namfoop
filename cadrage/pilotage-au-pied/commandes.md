# Les commandes de namfoop, et comment on les actionne

Table de référence du cadrage 476. Elle fait foi pour la phase 3 : la spécification dans
`docs/design/`, l'oracle des commandes et les stories en sortent. Elle se lit sans avoir suivi le
cadrage : un agent qui implémente doit y trouver, pour chaque chose que le bassiste peut faire, la
touche, le geste au pied et ce que l'écran répond.

## Le vocabulaire

| Mot | Ce qu'il veut dire |
|---|---|
| **Surface** | Ce qui a le clavier et le pédalier à un instant : un espace au jeu, la couche d'outils, une liste des outils, l'accordeur, une Question, une fenêtre restée au clavier. Une seule surface à la fois ; elle décide de tout. |
| **Commande** | Une chose que le bassiste fait, nommée par un verbe, propre à une surface. Le vocabulaire est fermé : cette table. |
| **Geste** | Ce qu'un appareil produit : une touche ; pour un switch, l'appui, le relâcher, la frappe (appui puis relâcher avant 600 ms) et le maintien (600 ms sans relâcher) ; plus tard un combo de deux switchs, la rotation d'un encodeur. Le détecteur de maintien fabrique des gestes, il ne connaît aucune commande. |
| **Liaison** | Geste vers commande, par surface, pour une famille d'appareil. Le clavier et l'Ampero Control sont les deux premières ; un autre pédalier ou le matériel maison en ajoutent une sans toucher aux commandes. Jamais « switch 4 » dans la logique : toujours une commande. |
| **Le jeu** | La surface où l'on joue : l'espace Set (et la scène `run --set`), l'espace Chaîne, l'espace Bibliothèque. |
| **Couche d'outils** | Ce qui n'a pas de switch, derrière 4 tenu : des entrées en pages de trois, dont certaines ouvrent une liste. Ne coupe jamais le son, n'expire jamais. |
| **Question** | La seule forme de ce que namfoop demande : un titre, deux ou trois réponses en verbes, une réponse sûre sous Échap et ④. |
| **Retour au jeu** | Tout refermer avec la réponse sûre, rendre le son : 4 tenu de partout, `j` au clavier. |

## Les trois couches

1. **Les commandes** : cette table, une par ligne, par surface. C'est le contrat ; la refonte de
   l'interface le garde.
2. **Les gestes** : une touche ; un switch donne appui, relâcher, frappe, maintien. Le maintien et
   la frappe sont détectés par namfoop à partir des CC d'appui et de relâcher (ADR à écrire).
3. **Les liaisons** : un fichier par famille d'appareil, comme les gabarits MIDI de l'ADR 0011.
   Le clavier est déclaré dans la table des touches (ADR 0009) ; l'Ampero Control dans un gabarit.

Esquisse du gabarit d'un pédalier, pour fixer la forme et rien d'autre (numéros décidés à
l'étape 6 de l'issue) :

```toml
name = "Hotone Ampero Control"
switches = 4                 # ce que l'appareil a
hold_ms = 600                # ce que namfoop détecte
cc_switch = [105, 106, 107, 108]   # un CC par switch : 127 à l'appui, 0 au relâcher (décidé)
# les liaisons par défaut sont celles de cette table ; un gabarit peut les redire
```

Un appareil qui ne sait qu'appuyer (un switch en mode Single, un CC au relâcher) ne passe pas par
les gestes : il lie un CC direct à une commande entière, comme aujourd'hui `cc_sound`, `cc_tap`,
`cc_tuner`, `cc_prev_song`, `cc_next_song`. Pas de maintien, donc ni visée ni outils, mais rien de
bloqué ; c'est aussi le chemin d'un pédalier à nombreux switchs. Pas de side-car : la couche des
gestes et les gabarits le remplacent.

Un appareil à trois switchs et deux encodeurs demandera `switches = 3`, un geste « rotation » et sa
page d'outils à deux entrées au lieu de trois : la mécanique ne change pas.

## Comment lire les tables

Colonnes : la **commande** (un verbe) · au **clavier** (touche de l'oracle `keyboard.ref.txt`,
« + » = à ajouter) · au **pied** sur l'Ampero (① ② ③ ④ frappe, « n tenu » maintien) · par les
**outils** quand la commande y passe (« outils › … ») · **ce que l'écran dit**, une ligne, ce
qui s'est passé ou ce qu'on peut faire ensuite, jamais le mécanisme · **quand ça part**.

« Quand ça part » prend trois valeurs. **Appui** : au premier CC. **Relâcher** : le switch porte un
maintien, l'action attend de savoir que ce n'en est pas un, soit le temps que le pied se lève,
100 ms environ. **Daté à l'appui** : l'action attend le relâcher mais compte avec la date de
l'appui, donc sans décalage ; c'est le cas du tap tempo. Un son ne peut pas être daté après coup :
les sons des switchs 1 à 3 partent au relâcher, prix des maintiens qu'ils portent.

La colonne **outils** est un chemin de commandes (« outils › preset › enregistrer »), jamais une
suite de switchs : les switchs sont la liaison de l'Ampero, pas la commande. La couche d'outils est
une surface comme les autres, avec ses commandes (entrée 1, 2, 3 ; sortir ; page suivante) : un
gabarit peut la lier à des touches. Par défaut le clavier n'en a pas besoin, chaque entrée a déjà la
sienne (`S`, `k`, `*`, `L`, `1` `2` `3`), et c'est la décision de l'issue.

« — » au pied : clavier seul, en attendant l'entrée « commandes ▸ » des outils (rubrique « Plus
tard » de l'issue), qui listera les touches de la surface courante.

## Partout au jeu

Les mêmes gestes dans les trois espaces et sur scène. C'est la ligne « ③ ④ ne changent jamais ».

| Commande | Clavier | Pied | Outils | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|---|
| Taper le tempo | `*` | ④ | outils › tempo · clic › taper | ♩ 118, puis le tempo au deuxième tap | daté à l'appui |
| Ouvrir l'accordeur (basse coupée) | `u` | 3 tenu | | « accordeur · basse coupée » | au maintien |
| Rendre le son | `u`, Échap | ④, ou tout geste de jeu | | « son rendu » | appui |
| Ouvrir les outils | la touche de chaque entrée | 4 tenu | | la page 1 sous les switchs | au maintien |
| Retour au jeu | `j` + | 4 tenu | | « tu joues … » | au maintien |
| Allumer / éteindre le clic | `k` | | outils › tempo · clic › clic | « clic » dans l'en-tête | appui |
| Changer d'espace | `1` `2` `3` | | outils › espace › choisir | l'onglet qui s'allume | appui |
| Enregistrer le preset | `S` | | outils › preset › enregistrer | « enregistré » et le ● qui s'éteint | appui |
| Revenir au preset enregistré | + | | outils › preset › revenir | Question « Revenir à « … » enregistré ? » | appui |
| Changer d'instrument | `namfoop` relancé aujourd'hui | | outils › instrument › choisir, deux fois | Question de calibration ou « instrument : … » | appui |
| Choisir le set | `L` | | outils › set › choisir | « set : … », premier morceau | appui |
| Quitter | `q` | — | | Question « Quitter ? » | appui |
| Aide | `h` `?` | — | | les touches de la surface | appui |

Le tap tempo quitte le switch 4 pour rien d'autre : une frappe de ④ par erreur affiche le tempo
deux secondes et ne change rien. Deux frappes dans les deux secondes fixent le tempo. Les frappes
s'oublient en entrant et en sortant de la surface tempo des outils.

## Le jeu · Set, et la scène `run --set`

| Commande | Clavier | Pied | Outils | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|---|
| Jouer le son 1, 2, 3 du morceau joué | PgUp PgDn (précédent / suivant) | ① ② ③ | | « 2 Le Phare · Fuzz » | relâcher |
| Viser le morceau précédent / suivant | ↑ ↓ | 1 tenu / 2 tenu | | « → 3 Néon » qui clignote, ses sons sous ① ② ③ | au maintien |
| Jouer le morceau visé | Entrée (son 1) | ① ② ③ (ce son-là) | | « 3 Néon · Clair » | relâcher |
| Oublier le morceau visé | Échap | ④ ; 6 s sans geste | | « tu joues toujours 2 Le Phare » | appui |
| Jouer le morceau suivant / précédent sans viser | → ← | — | | « 3 Néon · Clair » | appui |
| Voir le détail du morceau | `i` | — | | la fiche du morceau | appui |
| Donner le 1 de la mesure (battue) | Espace | — | | « mesure 1 » | appui |
| Section suivante / précédente du prompteur | Fin Début | — | | la section | appui |
| Écrire le prompteur | `t` | — | | l'éditeur | hors scène |
| Éditer le set | `e` | — | | « ✎ a morceau · + son · S enregistrer · Échap sortir » | hors scène |

Le Set ne boucle pas : au dernier morceau, 2 tenu dit « fin du set ». Sur scène, rien ne s'édite :
`t` `e` `S` `P` `n` et les autres touches d'édition disent « rien ne s'édite ici ».

## Le jeu · Chaîne (la banque de presets)

| Commande | Clavier | Pied | Outils | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|---|
| Preset précédent / suivant, entendu tout de suite | PgUp PgDn | ① ② | | « 7/12 Grind » et le ● s'il a un brouillon | relâcher |
| Une page de presets en arrière / en avant | + | 1 tenu / 2 tenu | | « 11/12 … » | au maintien |
| Ouvrir la banque en liste | `P` | — | | la liste des presets | appui |
| Bloc précédent / suivant de la chaîne | ← → | — | | le bloc souligné | appui |
| Choisir le modèle d'un bloc sur place | Entrée | — | | le sélecteur | appui |
| Ajouter un bloc, un parallèle | `a` `i`, `s` | — | | le catalogue | appui |
| Couper / remettre un bloc | `b` | — | | « nam · 800D coupé » | appui |
| Retirer un bloc | `x`, Retour | — | | « nam · 800D retiré » | appui |
| Nouvelle chaîne vierge | `n` | — | | « chaîne vierge : a ajoute un bloc » | appui |
| Volume du preset ± 1 dB | `,` `.` | — | | « volume −1 dB » | appui |
| A/B sans effets | `r` | — | | « sans effets (r pour les remettre) » | appui |
| Réglages d'un effet | `e` | — | | le panneau | appui |

Le brouillon d'un preset est conservé jusqu'à l'extinction : changer de preset ne demande plus
rien, la fenêtre « non enregistré » disparaît, `Quitter ?` liste tout.

## Le jeu · Bibliothèque (Modèles, IR, Mélange)

| Commande | Clavier | Pied | Outils | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|---|
| Ligne précédente / suivante, entendue après le délai | ↑ ↓ | ① ② | | « 57/120 Mesa 400+ · écoute dans 400 ms » | relâcher |
| Une page en arrière / en avant | PgUp PgDn | 1 tenu / 2 tenu | | « 67/120 … » | au maintien |
| Changer d'onglet | Tab, Maj+Tab, ← → | | outils › espace (Modèles, IR, Mélange sont des lignes) | l'onglet | appui |
| Mettre dans la chaîne | Entrée | — (③ libre, réservé) | | « dans la chaîne : Mesa 400+ » | appui |
| Filtrer | `/` puis le texte | — (le filtre reste et s'affiche) | | « filtre « svt » · 10 lignes » | appui |
| Épingler une référence A/B, comparer | `c`, `r` | — | | « référence : … » | appui |
| Couper / remettre l'IR (A/B) | `b` | — | | « IR coupée » | appui |
| Éditer la fiche du modèle | `e` | — | | l'éditeur | appui |
| Afficher les bandes | `z` | — | | le panneau | appui |

## La couche d'outils

Page 1 : espace ▸, tempo · clic ▸, preset ▸. Page 2 : instrument ▸, set ▸. Jamais plus de deux
pages. Le son ne change pas, rien n'expire.

| Commande | Clavier | Pied | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|
| Entrée 1, 2, 3 de la page | la touche de l'entrée | ① ② ③ | la liste ou l'action | appui |
| Sortir des outils | Échap | ④ | « tu joues … » | appui |
| Page suivante (en boucle) | | 4 tenu | « outils 2/2 » | au maintien |
| Page précédente / suivante | | 1 tenu / 2 tenu | « outils 1/2 » | au maintien |

## Les listes des outils : espace, instrument, set

| Commande | Clavier | Pied | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|
| Ligne précédente / suivante (rien ne change) | ↑ ↓ | ① ② | la ligne surlignée | appui |
| Choisir | Entrée | ③ (instrument : ③ deux fois dans les 5 s) | « espace : Chaîne », « set : … », « instrument : … » | appui |
| Sortir | Échap | ④ | retour aux outils | appui |
| Retour au jeu | `j` | 4 tenu | « tu joues … » | au maintien |

La liste espace s'ouvre sur l'espace courant ; Modèles, IR et Mélange y sont trois lignes.

## Outils › preset, outils › tempo · clic

| Surface | Commande | Clavier | Pied | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|---|
| preset | Enregistrer | `S` | ① | « enregistré » | appui |
| preset | Revenir à l'enregistré | + | ② | Question « Revenir à « … » enregistré ? » | appui |
| preset | Sortir | Échap | ④ | retour aux outils | appui |
| tempo · clic | Taper | `*` | ① ② | ♩ 118 | daté à l'appui |
| tempo · clic | Clic allumé / éteint | `k` | ③ | « clic » dans l'en-tête | appui |
| tempo · clic | Sortir | Échap | ④ | retour au jeu | appui |

Dans les deux, 4 tenu ramène au jeu.

## L'accordeur

| Commande | Clavier | Pied | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|
| Rendre le son | `u`, Échap | ④ ; ou un son, une ligne, un preset, qui agit aussi | « son rendu » | appui |
| Retour au jeu | `j` | 4 tenu | « tu joues … » | au maintien |

L'accordeur est plein écran, la basse coupée partout, le clic continue.

## La Question

Une seule forme : « Quitter ? », « Quitter la scène ? », « Retirer « … » du set ? », « Revenir
au preset enregistré ? », la calibration avant de jouer.

| Commande | Clavier | Pied | Ce que l'écran dit | Quand ça part |
|---|---|---|---|---|
| Réponse précédente / suivante | ↑ ↓ | ① ② | la réponse surlignée | appui |
| Valider la réponse surlignée | Entrée, ou sa lettre | ③ | ce que la réponse a fait | appui |
| La réponse sûre | Échap | ④ | « on reste … » | appui |
| La réponse sûre puis retour au jeu | `j` | 4 tenu | « tu joues … » | au maintien |

Pendant une Question, les switchs répondent, ils ne jouent pas de son. Un Program Change d'Ableton
répond la sûre et agit. Rien n'expire. Au pied, une réponse n'écrit jamais rien de durable :
« ne plus demander » est au clavier seul.

## Les fenêtres restées au clavier

L'édition du set, les saisies (nom, filtre, champ d'une fiche), le sélecteur sur place, le
catalogue, l'éditeur de modèle, l'aide, la fenêtre L. Au pied, un seul geste : **4 tenu referme
avec « rester »** et ramène au jeu. Les autres switchs ne font rien, et l'écran le dit en une
ligne : « cette fenêtre se ferme au clavier, ou 4 tenu ».

## Ce que la table révèle (à reporter dans les stories)

- `*` dans la Bibliothèque dit aujourd'hui « le tempo se tape dans l'espace Chaîne » : avec ④
  partout, `*` tape partout.
- PgUp PgDn dans la Chaîne demandent aujourd'hui confirmation si la chaîne n'est pas enregistrée :
  la confirmation disparaît avec les brouillons.
- « Revenir au preset enregistré » n'a pas de touche : à ajouter (lettre libre : `d f g l w y`).
- `j` n'existe pas : à ajouter à l'étage 1 de l'ADR 0009 (la pédale), comme `q` et `*`.
- Les sons partent au relâcher : à mesurer avec le pédalier réel ; si c'est gênant, la seule
  issue est de retirer les maintiens des switchs 1 à 3, pas d'accélérer le relâcher.
- Au clavier, → ← jouent le morceau voisin sans viser ; au pied on vise toujours. Les deux
  commandes existent, ce n'est pas un écart.
- Changer d'instrument n'a pas de touche dans `browse` : l'entrée des outils est le premier chemin.

## De cette table au code (phase 3)

Cette table est écrite pour être lue. Elle ne s'interprète pas : elle se **déclare**. En phase 3,
elle devient trois choses, et cesse d'exister sous cette forme :

1. **Une déclaration dans le code**, une par surface : la commande, son verbe, son libellé, sa
   touche par défaut, son geste par défaut. C'est ce que fait déjà la table des touches de
   l'ADR 0009 ; elle gagne le geste et le chemin par les outils.
2. **Un oracle engendré** depuis cette déclaration, `commands.ref.txt` à côté de
   `keyboard.ref.txt`, relu dans le diff et refusé au commit s'il ment. C'est lui que la
   spécification de `docs/design/` cite, au lieu de recopier la table.
3. **Un gabarit par appareil**, en TOML comme les gabarits MIDI, qui redit ou change les liaisons
   par défaut. Le clavier et l'Ampero sont livrés ; le bassiste en copie un pour le sien.

Le déterminisme vient de là : la déclaration est la seule source, l'oracle la montre, le gabarit la
modifie. Rien ne s'interprète à la main.

## Les règles que l'oracle vérifiera

1. Toute commande d'une surface a une touche, ou est marquée « au pied seul » avec sa raison.
2. Toute commande du jeu a un geste au pied, direct ou par les outils, ou est marquée
   « clavier seul » : c'est la liste des « — », et elle doit raccourcir, pas s'allonger.
3. ③ ④ et leurs maintiens font la même chose dans tous les espaces au jeu ; dans toute liste des
   outils, ③ choisit et ④ sort ; dans toute Question, ④ est la réponse sûre.
4. 4 tenu n'est lié qu'à « outils » depuis le jeu et « retour au jeu » partout ailleurs.
5. Une touche ou un geste hors table n'existe pas : le test échoue, comme pour le clavier
   aujourd'hui.
6. Une story qui ajoute une commande dit, dans son cadrage technique, sa touche, son geste ou son
   entrée des outils, et ce que l'écran dit.
