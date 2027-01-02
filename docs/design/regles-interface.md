# Spécification · règles d'interface : textes et signaux

**Ce que couvre ce fichier** : ce que les écrans de namfoop montrent, ce qu'ils disent et ce qu'ils
laissent à l'aide — les emplacements d'un écran et leur longueur, les tons d'un message et l'éclat
qui l'annonce, le vocabulaire fermé des signaux, les formes de phrase, l'écriture des nombres, et
ce qui prépare la traduction. Il vaut pour `namfoop browse`, la scène `namfoop run --set`,
`namfoop midi` et `namfoop setup`. Les couleurs et les polices sont dans la
[charte](../identite/charte.md) ; la forme de la Question et la barre des switchs dans
[`pilotage-au-pied.md`](pilotage-au-pied.md) § 4 et § 8 ; l'accordeur dans
[`accordeur.md`](accordeur.md) ; la vue scène dans [`set.md`](set.md) § 6 et § 9 ; la bande de
battue et le prompteur dans [`set.md`](set.md) § 10 et § 11 et dans [`prompteur.md`](prompteur.md).
Ce fichier dit comment ces écrans s'expriment, sans redire ce qu'ils font.

**État** : spécification **à livrer**, un écran à la fois (§ 10) : c'est la cible que suivent les
stories de l'épique « Lire l'écran d'un coup d'œil : des signaux plutôt que des phrases ». Ce qui a
un test est nommé au § 12 — l'écriture des nombres, la ligne de mesures, les états de l'en-tête, la
mise en page de la barre, et ce que l'écran répond : le ton, la cible, l'éclat et leurs durées
(§ 4), dont la vue de jeu — la scène et l'espace Set — se sert pour tout ce qu'elle répond (§ 8) ; le
reste se tient à la relecture et sur maquette. Les spécifications
d'écran citées plus haut montrent des
textes et des signes écrits avant ces règles ; chaque story aligne celle de son écran. À mesure que
les écrans sont livrés, le code, les oracles et les tests font foi, et ce paragraphe se retire.

La maquette [`regles-interface-scene.html`](regles-interface-scene.html) est une **illustration
actionnable** validée avec l'utilisateur, à ouvrir dans un navigateur : elle montre l'écran de
scène dans six vues, ses indicateurs, et ce que l'écran répond à onze gestes. Son réglage « Avec
les règles » est la décision ; « Aujourd'hui » sert à comparer. Le set, les sons, les paroles et
les valeurs y sont fictifs, et son JavaScript n'est pas à reprendre. Elle rend l'éclat par un
fondu ; le terminal le rend par un aplat tenu puis retiré (§ 4).

La maquette [`regles-interface-set.html`](regles-interface-set.html), validée de la même façon,
montre ce que l'espace Set a de plus que la scène : l'édition, ses fenêtres, le choix d'un set, les
écrans vides (§ 13).

La maquette [`regles-interface-chaine.html`](regles-interface-chaine.html), validée de la même façon,
montre l'espace Chaîne : le synoptique, les réglages, le catalogue, le sélecteur, la banque de
presets et leurs fenêtres (§ 14).

**Couleurs** : « vert », « ambre », « rouge », « violet », « gris » et « blanc » désignent le vert
signal, le jaune ambre, le rouge clip, le violet UV, le gris acier et le blanc pur de la charte.
Une couleur dit un espace ou un état, jamais une famille d'effet.

## 1. Le besoin et les règles

Lire l'écran d'un coup d'œil, au bureau comme debout sur scène, la basse dans les mains. Trois
couches, et chaque chose n'en occupe qu'une :

- **Montrer** : un état qui dure a un signal, toujours à la même place. Pas de phrase.
- **Dire** : un événement qu'on ne voit pas se dit en quelques mots, puis s'efface.
- **Expliquer** : le pourquoi et le comment vivent dans l'aide et le guide, pas dans l'écran de jeu.

Sept principes, numérotés pour y renvoyer :

1. **Un état se montre, un événement se dit.** Ce qui dure (non enregistré, coupé, ce qui sonne, le
   mode) a un signal et une place fixe. Une phrase ne sert qu'à ce qui vient d'arriver et ne se
   voit pas.
2. **Le normal se tait.** Si le résultat d'un geste est visible, pas de message. Si rien n'a
   changé, pas de message non plus. Une mesure nominale reste lisible, en gris ; elle passe en
   aplat quand elle sort du normal (§ 7).
3. **Un signal, un sens, une place.** Un glyphe ou une couleur veut dire une seule chose sur tous
   les écrans. Le vocabulaire est fermé (§ 5).
4. **Jamais la couleur seule.** Un état se lit par deux moyens au moins, trois pour une alerte :
   couleur, forme, place, mot. Il survit à la console du Pi, à `NO_COLOR` et au daltonisme.
5. **Une distance : celle du jeu.** L'écran se lit debout, sans se pencher. Chaque emplacement a
   son budget, compté en cellules (§ 3). Lire à deux mètres est un autre besoin, avec son propre
   affichage.
6. **Le résultat, pas le mécanisme.** Les touches et les switchs se lisent dans la barre et dans
   l'aide, sous la forme « touche verbe ». Un message ne cite ni touche, ni geste, ni fichier, ni
   option de commande.
7. **Chaque phrase retirée est une phrase à ne pas traduire.** Ce qui reste devient une entrée
   nommée, complète, avec ses paramètres (§ 9).

## 2. Où va chaque chose

Cinq questions, dans l'ordre. La première qui répond oui décide.

| Question | Alors |
|---|---|
| Le résultat se voit déjà à l'écran, ou rien n'a changé ? | rien, ou l'éclat seul (§ 4) |
| C'est un état qui dure ? | un signal, à sa place (§ 5) |
| C'est quelque chose qui vient d'arriver et ne se voit pas ? | un message, avec son ton (§ 4) |
| Il faut choisir avant de continuer ? | une Question ([`pilotage-au-pied.md`](pilotage-au-pied.md) § 8) |
| Il faut comprendre pourquoi ou comment ? | l'aide ou le guide |

## 3. Les emplacements et leurs budgets

Un écran est fait des mêmes emplacements partout. Chacun a un rôle et une longueur maximale, en
cellules de terminal. Un budget se cale sur la maquette de l'écran : c'est elle qui tranche quand
un texte utile ne tient pas.

| Emplacement | Ce qu'il porte | Forme | Budget |
|---|---|---|---|
| Bandeau de mode | où je suis : l'espace, la scène, l'édition | un mot en aplat de couleur, en capitales | ≤ 12 |
| En-tête | le nom de ce qu'on joue, les états globaux, le tempo | un nom, puis des signaux | signal + 1 mot |
| Titre de panneau | ce que le panneau contient | un nom, des comptes ; ni verbe, ni commentaire | ≤ 32 |
| Corps | les données | pas de consigne, sauf écran vide (§ 6) | — |
| Ligne d'écoute | ce qui sonne, puis le chemin du signal | `♪` nom, puis les blocs séparés par `›` | une ligne |
| Ligne de mesures | les niveaux et les indicateurs (§ 7) | barre, valeur, unité | une ligne |
| Ligne de message | ce qui vient d'arriver | glyphe du ton, puis 2 à 6 mots | ≤ 48 |
| Barre | ce qu'on peut faire maintenant | « touche verbe » ; l'aide et quitter à droite | ≤ 8 entrées de ≤ 14 |
| Question | un choix | titre en question, réponses en verbes, la sûre d'abord | réponse ≤ 36 |
| Aide | tout le reste | phrases complètes, tutoiement | libre |

**La barre retire des entrées plutôt que de les tronquer.** Ce qui n'y tient pas se lit dans
l'aide : les entrées remplissent la première ligne puis la seconde, et quand la place manque ce
sont les dernières qui partent, entières, remplacées par `…`. Les sorties — l'aide, quitter, et
dans `browse` les autres espaces — sont à droite de la première ligne, quelle que soit la largeur.
Au pédalier, la barre prend quatre colonnes, une par switch : la frappe sur la première ligne, le
maintien dessous, précédé de « tenu » ; un switch sans commande montre `—`, et un libellé trop long
pour sa colonne finit par `…`.

**Une Question montre les touches de l'appareil utilisé.** Chaque réponse porte sa touche directe,
au clavier ou au pédalier selon la barre affichée ; se déplacer et valider se lisent dans la barre.

## 4. Les tons, l'éclat et la ligne

Un message a un ton. Le ton décide du glyphe, de la couleur, de la durée, et de l'éclat.

| Ton | Quand | Ce que l'écran fait | Durée de la ligne |
|---|---|---|---|
| Silence | le résultat se voit sans aide, ou l'événement ne concerne pas celui qui joue | rien | — |
| Sans effet | le geste est compris mais ne change rien : bout de liste, rien à faire ici | éclat blanc sur le curseur, ou sur ce qui explique le refus | pas de ligne |
| Info | quelque chose vient de changer | éclat blanc sur ce qui a changé ; une ligne seulement si aucun signal ne montre le changement | 2 s |
| `✓` Fait | un effet durable a réussi : enregistré, chargé, exporté | éclat vert sur ce qui est fait, et la ligne | 2 s |
| `!` Attention | le geste est refusé, ou quelque chose attend | éclat ambre sur la cible, qui garde un `!` tant que la ligne est là, et la ligne | jusqu'au geste suivant |
| `✕` Erreur | quelque chose a échoué | éclat rouge sur la cible, qui garde un `✕`, et la ligne ; sans cible, le tour de l'écran s'allume deux fois | 4 s au moins, puis jusqu'au geste suivant |
| Coupé | la basse est coupée exprès | bandeau violet, écran gris ([`accordeur.md`](accordeur.md) § 7) | tant que ça dure |

**Un message s'annonce en deux temps : l'éclat, puis la ligne.** La ligne du bas porte le détail,
mais on ne la regarde pas toujours. L'éclat s'allume là où l'on regarde : sur la **cible** du
message, dans la couleur de son ton. La ligne arrive elle-même en aplat, puis reste dans sa
couleur.

- **La cible** est l'élément que le message concerne : le curseur, un son, un morceau, le tempo, un
  bandeau. Un message qui n'a rien à désigner à l'écran vise la ligne du bas ; une erreur dans ce
  cas vise le tour de l'écran.
- **L'éclat** est un aplat tenu un tiers de seconde environ, puis retiré net : le terminal ne fond
  pas. Sa durée se juge sur le Pi.
- **Un refus qui tient à un mode** allume le bandeau de ce mode, sans texte : une touche d'édition
  sur scène allume `SCÈNE`, une touche refusée pendant l'accordage allume `BASSE COUPÉE`.
- **Un message ne redit pas un signal.** Changer de son, lancer la battue, taper le tempo : le
  signal bouge, l'éclat le montre, la ligne reste vide.

## 5. Les signaux

Le vocabulaire est fermé : un écran n'emploie aucun autre glyphe pour dire un état. Chaque signal
garde sa couleur de la charte ; la forme suffit quand la couleur manque.

| Signal | Sens, le seul |
|---|---|
| `▶` | ici : le curseur d'une liste, la réponse surlignée, la section où en est le morceau |
| `♪` | ce qui sonne |
| `●` | non enregistré |
| `✓` | enregistré, fait, juste |
| `!` | attention |
| `✕` | échec |
| `◆` `◇` | l'entrée et la sortie d'un parallèle |
| `B` en aplat | la référence d'une comparaison A/B |
| `★` | conseillé |
| barré et gris | coupé |
| un mot en aplat, en capitales | le mode courant (bandeau), ou un état sorti du normal (§ 7) |
| `›` | le chemin du signal, d'un bloc au suivant |
| `→` | ce qui vient ensuite : le son ou le morceau d'après, le son prévu pour une section |
| `·` | le séparateur, le seul |
| `①` `②` `③` `④` | les switchs |
| `⏵` `⏸` | la battue ou le transport, en marche ou à l'arrêt |
| `▲` `▼` | un sens : monter, descendre, la ligne d'avant, la ligne d'après |

- **`▶` suit le curseur.** Sur scène au repos, il est sur le morceau joué ; il le quitte quand on
  en vise un autre. Le morceau joué reste vert, et son son porte `♪`.
- **Aucun emoji.** Leur largeur décale l'écran selon le terminal, et un bandeau en aplat dit la
  même chose. Un glyphe retenu se vérifie sur la police du Pi avant d'entrer dans cette table.
- **Le contenu d'un prompteur n'est pas un signal** : accords, barres de mesure et repères viennent
  du fichier du morceau ([`prompteur.md`](prompteur.md)).

## 6. La voix

| Ce qu'on écrit | Forme | Exemple |
|---|---|---|
| une action (barre, réponse) | un verbe à l'infinitif, un mot si possible | `S enregistrer` · `Rester` |
| un fait | le nom, puis un participe | `✓ Néon retiré du set` |
| un refus | le constat seul ; l'issue est dans la barre | `! Chaîne sans nom` |
| une erreur | ce qui a échoué · ce qui reste vrai, ou ce qu'on peut faire | `✕ SVT clair non chargé · Muff fuzz gardé` |
| un état | un signal, au plus un mot | `● Sans nom` |
| un écran vide | ce qui manque, et l'action qui le remplit, au format de la barre | `Set vide · a ajouter un morceau` |

- **Sans adresse.** Ni « tu », ni « vous », ni « on » dans l'écran de jeu : un participe pour un
  fait, un infinitif pour une action. Le tutoiement reste la voix de l'aide et du guide.
- **La casse dit le rôle.** Capitale initiale pour un message, un titre, une réponse. Minuscules
  dans la barre. Capitales pour un bandeau.
- **Une ponctuation.** Pas de point final, pas de parenthèse qui explique, pas de deux-points suivi
  d'une raison. Un séparateur : « · ».
- **Un mot par chose.** « Enregistrer », et jamais « sauver », « garder » ou « conserver » pour le
  même geste. Le lexique se fixe écran par écran et s'ajoute ici.
- **Les mots du bassiste.** Ni chemin de fichier, ni option de commande, ni erreur brute du
  système : le détail technique va dans le journal. « CC » et « PC » se lisent dans l'écran MIDI,
  dans le détail déplié d'un morceau, et dans un message qui répond à un message MIDI reçu
  (`! PC 7 hors du set`) ; nulle part ailleurs. Une exception : la bibliothèque sans modèle ni IR
  montre le dossier lu et `--library`, parce que rien d'autre ne distingue des sons absents de sons
  rangés ailleurs.
- **Un geste sans effet ne dit rien.** Ni « rien à régler ici », ni « déjà dans la Bibliothèque » :
  l'éclat du ton « sans effet » suffit (§ 4).

**Des nombres d'une seule main.** Virgule décimale, vrai signe moins, unité séparée par une
espace : `−1,5 dB`, `86 %`, `+7 cents`. Un pluriel s'accorde sur le nombre, sans « (s) ».

## 7. Les mesures et les états hors du normal

Une mesure qui compte à l'usage reste affichée avec sa valeur, même quand tout va bien : c'est le
nombre qui permet de régler. Ce qui change, c'est sa forme quand elle sort du normal.

| Mesure ou état | Normal | Hors du normal |
|---|---|---|
| niveaux d'entrée et de sortie | barre verte, valeur en dB | saturation : barre et valeur rouges, sans autre marque |
| carte son | les niveaux | `CARTE DÉBRANCHÉE` en aplat rouge, à la place des niveaux, jusqu'à son retour ; `CARTE BLOQUÉE` de même quand elle est branchée mais ne joue plus rien ; ne cède jamais |
| son trop lourd pour la machine | rien | `SON DE SECOURS` en aplat rouge, devant les niveaux, tant que la basse passe en direct ; ne cède qu'à l'absence de la carte. La ligne du bas dit quoi faire, tant que ça dure aussi ; un message à durée y passe devant |
| limiteur | `limiteur 0 dB`, nom en gris | `LIMITEUR −2,3 dB` en aplat rouge |
| charge | `charge 15 %`, nom en gris | `CHARGE 86 %` en aplat ambre |
| craquements | `craquements 0`, nom en gris | `CRAQUEMENTS 3` en aplat rouge |
| source du tempo | rien après le tempo quand il vient du preset ou du morceau ; `tap` ou `MIDI` sinon | `HORLOGE PERDUE` en aplat ambre ; `TEMPS À CONFIRMER` en aplat ambre, à la place de `MIDI`, quand le temps 1 d'une horloge rejointe en cours n'est pas sûr |
| clic | rien, ou `clic` après le tempo quand il est allumé | `! clic` quand aucune sortie ne le reçoit |
| instrument joué | son nom, en gris | son nom et `NON CALIBRÉE` en aplat ambre |

Les niveaux gardent leurs barres et leurs décibels ; limiteur, charge et craquements se lisent à
droite de la même ligne. Un aplat réservé à ce qui sort du normal reste rare, donc visible : un nom
d'instrument en aplat vert à côté du bandeau de mode dirait deux choses avec la même forme.

**Les seuils.** Le limiteur sort du normal au-delà de 0,05 dB de réduction, la charge à partir de
80 %, les craquements dès le premier. Un niveau sature au-delà de −3 dBFS.

**La charge dit le coût habituel, l'aplat la pointe.** Au repos, `charge` est la médiane des
buffers de la dernière seconde : ce que la chaîne coûte, le nombre qui sert à régler. Un buffer
isolé qui traîne — la fréquence du processeur qui baisse entre deux buffers — ne le fait pas
monter. L'aplat s'allume quand un buffer atteint 80 %, et il écrit alors ce buffer.

**Une crête tient une demi-seconde.** La pointe de charge et la réduction du limiteur restent
affichées à leur valeur la plus haute pendant 500 ms avant de retomber : une pointe se lit, et des
pointes rapprochées donnent un aplat stable, pas un clignotement. Une mesure qui monte encore s'affiche
tout de suite.

**Sur un écran étroit, quelque chose cède, jamais ce qui sort du normal.** Dans l'ordre : ce que
reçoit le modèle, la largeur des barres, puis les indicateurs **au repos** — `craquements 0`,
`limiteur 0 dB`, et la charge en dernier, parce que son nombre sert à régler. Sur 80 colonnes, on
lit ainsi les niveaux, `limiteur 0 dB` et `charge 15 %`. Si les trois indicateurs sortent du normal
à la fois, ce sont les niveaux qui s'effacent : leurs barres, puis la sortie.

## 8. La scène

L'écran de `namfoop run --set`, tel que la maquette le montre.

- **En-tête** : le bandeau `SCÈNE` en aplat vert, le nom du set, la place du morceau joué (`2/5`) ;
  à droite l'instrument et le tempo (§ 7). Le nom du fichier du set n'y figure pas.
- **Set list** : titre `Set`. Une ligne par morceau, avec son tempo. Le morceau joué est vert et
  déplie ses sons ; celui qui sonne porte `♪` en aplat vert. Le signe « a un prompteur » n'y figure
  pas.
- **Cadre du morceau** : en titre le morceau et le son joués, et dans le coin droit ce qui vient
  ensuite (`→ 3 Marée basse · Reggae rond`). Dessous, la bande de battue puis le prompteur. La
  bande ne rappelle pas la touche qui la lance. Un morceau sans prompteur affiche
  `Pas de prompteur`.
- **Morceau visé** : il porte `▶` et passe en ambre dans la set list ; au pédalier ses sons se
  déplient sous `①` `②` `③`, et la barre passe en ambre. Le coin droit du cadre affiche le morceau
  visé. **Le cadre garde la battue et le prompteur du morceau joué** : rien n'y remplace ce qui
  sonne.
- **Détail déplié** : pour chaque son, la valeur du CC 69 et son volume s'il n'est pas nul ; pour
  le morceau, son Program Change.
- **Accordeur** : bandeau `BASSE COUPÉE` en aplat violet, écran gris, cadre titré `ACCORDEUR`. La
  ligne d'écoute garde le son, barré et gris. Les gestes sont à l'infinitif (`▼ descendre`,
  `▲ monter`, `✓ juste`). Le morceau suivant reste sous l'aiguille, avec sa première ligne. Au
  retour du son, le bandeau `SON RENDU` en aplat vert tient deux secondes.
- **Quitter la scène ?** : deux réponses, `Rester` et `Quitter la scène`, sans ligne de contexte.
- **Ligne d'écoute** : `♪`, le morceau et le son, puis le chemin du signal sans les réglages des
  blocs. Le volume du morceau se lit dans le détail.
- **Barre, au clavier** : `PgDn/PgUp son`, `↑↓ morceau`, `Espace battue`, `* tap`, `k clic`,
  `u accordeur`, et à droite `h aide`, `q quitter`. Le reste se lit dans l'aide.

Ce que la scène dit. « — » : aucun texte.

| Ce qui se passe | Ligne de message | Ton | Cible de l'éclat |
|---|---|---|---|
| son suivant ou précédent | — | info | le son qui sonne |
| morceau suivant, précédent, ou joué | — | info | le morceau joué |
| bout du set | — | sans effet | le curseur |
| son dont le preset manque | `! SVT clair introuvable` | attention | le son |
| morceau sans aucun son jouable | `! Néon sans son jouable` | attention | le morceau |
| son qui ne se charge pas | `✕ SVT clair non chargé · Muff fuzz gardé` | erreur | le son |
| son trop lourd : la basse passe en direct | `✕ Trop lourd · basse en direct · changer de son` | erreur, tant que ça dure | la ligne du bas |
| un son installé après le secours | — | silence | — : l'aplat `SON DE SECOURS` s'éteint |
| touche qui n'existe pas sur scène | — | sans effet | le bandeau `SCÈNE` |
| retour au jeu | — | silence | — |
| retour au jeu, rien d'ouvert ni de visé | — | sans effet | le curseur |
| viser un morceau | — | silence | — : le curseur se déplace |
| visée oubliée | — | info | le curseur, revenu sur le morceau joué |
| switch sans son sur le morceau visé | — | sans effet | sa case dans la barre |
| battue lancée | — | info | `⏵` dans la bande |
| battue arrêtée, fin du morceau | — | info | `⏸` dans la bande |
| section suivante ou précédente | — | info | le titre de la section |
| bout des sections, morceau sans prompteur | — | sans effet | le curseur |
| tap tempo | — | info | le tempo, suivi de `tap` |
| clic allumé ou éteint | — | info | `clic` après le tempo |
| clic sans sortie pour le recevoir | `! Aucune sortie pour le clic` | attention | `clic` après le tempo, qui garde `! clic` |
| basse coupée | — | coupé | le bandeau `BASSE COUPÉE` |
| son rendu | — | fait | le bandeau `SON RENDU` |
| touche refusée pendant l'accordage | — | sans effet | le bandeau `BASSE COUPÉE` |
| Program Change au-delà du set | `! PC 7 hors du set` | attention | la ligne du bas |
| changement de son impossible, reçu par le MIDI | `! Le Phare sans son 4` | attention | le morceau joué |
| message MIDI coupé sur ce canal | — | silence | — : l'écran MIDI le montre |
| position reçue de la source | — | silence | — : la bande de battue le montre |
| « Rester », à la question | — | silence | — : la fenêtre se ferme |

## 9. Préparer la traduction

namfoop parle français. Ces règles ne choisissent pas d'outil de traduction : elles rendent le
choix possible le jour où une deuxième langue arrive.

- **Un message est une entrée nommée**, avec ses paramètres, rangée dans le catalogue de son écran.
  Le code ne porte que le nom et les valeurs.
- **Jamais de phrase assemblée.** Une phrase recollée de morceaux n'a pas d'ordre des mots dans une
  autre langue ; un pluriel bricolé non plus.
- **Les nombres et les unités passent par une seule fonction** (§ 6).
- **Les bibliothèques ne parlent pas** : elles rendent des erreurs typées, et le binaire choisit
  les mots.
- **Les touches ne dépendent pas de la langue.** La barre affiche la touche puis un verbe ; seul le
  verbe se traduit.
- **La mise en page se compte en cellules**, pas en caractères ni en octets, et les budgets (§ 3)
  laissent de la marge : une traduction est souvent plus longue que le français.

## 10. Un écran à la fois

Un écran se reprend en trois temps, et le code vient en dernier.

1. **L'inventaire** : tout ce que l'écran affiche et tout ce qu'il peut dire, relevé dans le code
   et dans les oracles (`keyboard.ref.txt`, `commands.ref.txt`). L'écran tel qu'il est se rend en
   texte par `scripts/ecrans.sh`, à la taille de la maquette : la colonne « aujourd'hui » part de
   là.
2. **La maquette** : une illustration actionnable qui montre l'écran tel qu'il est et tel que ces
   règles le font, vue par vue, avec les gestes qui le font parler.
3. **La validation** : celui qui joue la manipule et tranche. C'est là que s'attrape ce qui compte
   à l'usage et qu'une règle générale ne voit pas ; la décision s'écrit ici, comme au § 7 pour les
   décibels des niveaux.

Chaque écran validé ajoute sa section à la fin de ce fichier, avec ses décisions et son tableau.
La story de l'écran reprend le tableau « ce que l'écran dit » de sa maquette, avec le ton et la
cible de chaque message ([`style-issues.md`](../style-issues.md)). Un écran dont la maquette n'est
pas validée ne se code pas.

## 11. Ce qu'on a écarté, et pourquoi

- **N'afficher une mesure que lorsqu'elle sort du normal.** Les décibels des niveaux servent à
  régler, et un limiteur à zéro est une information : la valeur reste, c'est sa forme qui change
  (§ 7).
- **Des emoji pour le mode et la coupure.** Leur largeur varie d'un terminal à l'autre et décale
  l'écran ; un bandeau en aplat dit la même chose.
- **Un écran lisible à deux mètres.** Il demanderait de grossir tout ce qui compte, au détriment du
  reste ; ce besoin aura son propre affichage.
- **La ligne du bas seule pour annoncer un message.** On ne la regarde pas quand le geste ne donne
  pas ce qu'on attend : l'éclat sur la cible amène l'œil au bon endroit (§ 4).
- **Une couleur par famille d'effet.** La couleur dit déjà l'espace et l'état ; une troisième
  lecture la rendrait ambiguë.
- **Citer la touche dans le message** (« S pour enregistrer »). La touche change avec l'appareil,
  clavier ou pédalier, et la barre l'affiche déjà.
- **Remplacer le prompteur par le morceau visé.** Le morceau visé se lit dans la set list, dans la
  barre et dans le coin du cadre ; le morceau joué garde sa battue et son texte.

## 12. Tests attendus

Ce qui a son mécanisme :

- **l'écriture des nombres** (§ 6) : `crates/namfoop/src/num.rs`, la seule fonction, dont les tests
  fixent le zéro, le signe et l'arrondi ;
- **la ligne de mesures** (§ 7) : `crates/namfoop/src/browse/ui/tests/measures.rs` — chaque
  indicateur de part et d'autre de son seuil, la saturation, ce qui cède sur 80 colonnes ;
- **les états de l'en-tête** (§ 7) : `crates/namfoop/src/browse/ui/tests/header.rs` ;
- **la mise en page de la barre** (§ 3) : `crates/namfoop/src/bar.rs` — les sorties à droite, des
  entrées retirées entières, quatre colonnes au pédalier ;
- **ce que l'écran répond** (§ 4, [ADR 0015](../adr/0015-ton-cible-eclat.md)) :
  `crates/namfoop/src/notice/`. Les règles qui suivent valent pour un écran repris — la vue de jeu ; un
  écran qui ne l'est pas dit ses messages sans ton ni cible, comptés par zone dans
  `crates/namfoop/src/notice/legacy.txt`. Chacune est jouée aussi sur un cas fautif écrit à la
  main :
  - **un message sans ton ni cible ne compile pas** : `Notice::say` et `Notice::flash` exigent les
    deux ;
  - **les durées** : les tests de `crates/namfoop/src/notice/mod.rs`, sur l'horloge fournie — une
    information s'efface à 2 s, un refus au geste suivant, une erreur survit à un geste avant 4 s ;
  - **les oracles du clavier et des commandes notent le ton et la cible** de chaque geste
    (`[ton → cible]`). Deux règles en sortent, dans
    `crates/namfoop/src/browse/state/keyboard/signals.rs` : ne rien changer et répondre par l'éclat
    « sans effet » vont ensemble ; un refus ou une erreur a un ton et une cible ;
  - **le catalogue des messages est testé**, à côté de lui
    (`crates/namfoop/src/browse/state/set/says.rs` pour la vue de jeu) : longueur en cellules sous le
    budget de la ligne (§ 3), glyphes du vocabulaire seulement (§ 5), aucun emoji, pas de point
    final, aucune touche citée ;
  - **chaque cible déclarée est allumée par au moins un écran**, comme une touche annoncée doit
    avoir un propriétaire : `crates/namfoop/src/browse/ui/tests/said.rs`, qui vérifie aussi
    l'aplat de chaque réponse de la scène et le signe que sa cible garde.

Le reste se tient à la relecture et sur maquette. Reste à mécaniser :

- **Un nombre dans un message passe par sa fonction** : un contrôle refuse une virgule ou un signe
  posé à la main dans un message.

Restent à la relecture, sans mécanisme : le choix du ton, la justesse d'un mot, et le respect d'une
place fixe d'un écran à l'autre.

## 13. Le Set et son édition

La scène est la vue de jeu du Set, verrouillée (§ 8) : dans l'espace Set, cette vue est la même,
avec l'en-tête à trois espaces et trois touches de plus (`e éditer`, `L sets`, `t prompteur`). Cette
section dit ce qui n'existe que dans l'espace Set, tel que la maquette le montre.

- **En-tête** : pendant l'édition, le bandeau `ÉDITION` en aplat ambre suit l'espace `3 Set`, puis
  le nom du set. Un set modifié porte `●` après son nom, sans rappel de touche ; `●` disparaît à
  l'enregistrement. Un enregistrement qui échoue y pose `✕`.
- **La table d'édition** : pleine largeur, filet ambre, titrée du nom du set et de ses comptes. Une
  ligne par morceau : numéro, titre, Program Change, tempo, `≡` s'il a un prompteur, puis ses sons
  séparés par `·`. `▶` marque la ligne visée, et la case visée (le morceau ou un son) est en aplat
  ambre. `♪` marque le morceau joué et le son qui sonne. Un Program Change manquant s'écrit `! PC`,
  un preset introuvable `! nom`. Un volume propre au son suit son nom (`+1,5 dB`).
- **Un morceau sans tempo à lui** s'écrit `♩ du son`, en gris : il n'impose aucun tempo, chaque son
  garde celui de son preset.
- **La barre de l'édition a deux lignes fixes** : celle des morceaux (`a ajouter`, `r renommer`,
  `T tempo`, `p PC`, `[ ] déplacer`, `X retirer`, et à droite `S enregistrer`, `h aide`,
  `Échap sortir`), celle des sons (`←→ son`, `+ ajouter`, `Entrée remplacer`, `, . volume`,
  `{ } déplacer`, `x retirer`). La ligne du niveau visé est en clair, l'autre en gris. La table ne
  porte aucun rappel de touches.
- **La saisie** : une fenêtre titrée du nom du champ (`Titre`, `Tempo`, `Program Change`,
  `Nom du set`), la valeur et son curseur. Un refus s'écrit sous le champ, en ambre. Valider et
  annuler se lisent dans la barre.
- **La liste des presets** (ajouter ou remplacer un son) : titrée du geste et du morceau
  (`Ajouter un son · 4 Néon`), `▶` et aplat sur le preset essayé, `! modèle introuvable` après un
  preset qui ne peut pas jouer, `… 7 de plus` quand la liste déborde.
- **« Retirer « Néon » du set ? »** : `Garder`, `Retirer « Néon »`, sans ligne de contexte.
- **Le choix d'un set** : fenêtre `Sets`, une ligne par set avec ses comptes, puis `Aucun set` et
  `Nouveau set`.
- **Écrans vides** : `Aucun set · L choisir un set` ; un set sans morceau,
  `Set vide · a ajouter un morceau` ; un morceau sans son, `Aucun son · + ajouter`.

Ce que le Set dit. « — » : aucun texte.

| Ce qui se passe | Ligne de message | Ton | Cible de l'éclat |
|---|---|---|---|
| entrer dans l'édition, en sortir | — | silence | — : le bandeau `ÉDITION` apparaît ou disparaît |
| touche en sommeil pendant l'édition | — | sans effet | le bandeau `ÉDITION` |
| geste qui demande un set, sans set ouvert | — | sans effet | la ligne `Aucun set · L choisir un set` |
| set vide, set ouvert | — | silence | — : l'écran le montre |
| set illisible | `✕ Samedi illisible · détail dans le journal` | erreur | sa ligne dans la liste des sets |
| ajouter, renommer, tempo, Program Change | — | info | la case qui vient de changer |
| déplacer un morceau | — | info | la ligne du morceau |
| bout de la liste (morceaux ou sons) | — | sans effet | le curseur |
| retirer un morceau | `Néon retiré` | info | la ligne du bas |
| renoncer : saisie, ajout, retrait | — | silence | — : la fenêtre se ferme |
| titre vide | `! Titre vide` | attention | le champ de saisie |
| tempo refusé | `! Entre 30 et 300, ou vide` | attention | le champ de saisie |
| Program Change hors bornes | `! Entre 1 et 128` | attention | le champ de saisie |
| Program Change déjà pris | `! PC 2 déjà pris par Le Phare` | attention | le champ de saisie |
| touche de son alors qu'un morceau est visé | — | sans effet | `←→ son` dans la barre |
| ajouter, remplacer, déplacer un son | — | info | le son |
| volume du son | — | info | la valeur, après le son |
| retirer un son | `Disto retiré` | info | la ligne du bas |
| aucun preset à proposer | `! Aucun preset enregistré` | attention | la ligne du bas |
| set enregistré | `✓ Set enregistré` | fait | le nom du set, qui perd `●` |
| enregistrement impossible | `✕ Set non enregistré · détail dans le journal` | erreur | le nom du set, qui garde `●` |
| rien à enregistrer | — | sans effet | le curseur |
| nom de set vide | `! Nom vide` | attention | le champ de saisie |
| set sans nom à l'enregistrement | `! Set sans nom` | attention | le nom du set |
| prompteur relu au retour de l'éditeur | `✓ Prompteur relu · 12 lignes` | fait | le cadre du morceau |
| prompteur illisible | `✕ Prompteur illisible · ligne 4` | erreur | le cadre du morceau |

Un retrait est le seul geste d'édition qui garde un texte : ce qui est retiré ne peut pas s'allumer.
Une touche de son tapée alors qu'un morceau est visé ne s'explique pas par une phrase : la barre
allume l'entrée qui débloque.

## 14. La Chaîne

L'espace où l'on règle le son, tel que la maquette le montre. Les spécifications de l'écran sont
dans [`browse-chaine.md`](browse-chaine.md) ; cette section dit comment il s'exprime.

- **En-tête** : `2 Chaîne` en aplat cyan, sans compte ; puis le nom du preset et sa place dans la
  banque (`Muff fuzz 2/7`), `●` s'il a des réglages non enregistrés, `✕` après un enregistrement
  qui échoue. Une chaîne sans preset s'écrit `Sans nom`. Sans effets, le bandeau `SANS EFFETS` en
  aplat ambre suit les espaces. Pas de ligne de rappel sous l'en-tête.
- **Le synoptique** : titre `Chaîne · 5 blocs · 1 NAM`. Dans le coin droit du cadre, toujours à la
  même place, l'alignement sur le DI et le volume du preset (`DI +5,6 dB · volume +3 dB`) : en bout
  de chaîne, ils sortaient du cadre dès qu'il y a un parallèle. La chaîne finit par `OUT`. Le
  curseur est un aplat cyan ; un bloc coupé, une branche muette et, sans effets, les effets sont
  barrés et gris. L'en-tête d'une branche porte `muet`, `solo` ou `phase` quand ils sont mis. Les
  vumètres des blocs restent des barres sans chiffre.
- **Pas d'alerte de charge dans le titre** : `CHARGE` en aplat (§ 7) mesure la machine qui joue.
  Prévenir au bureau qu'une chaîne pèsera trop sur le Pi demande un chiffre mesuré, pas une
  estimation.
- **Le panneau des réglages** : titré d'un nom et de ses comptes (`chorus`, `parallèle · 2 branches
  sur 4`, `nam · branche > 150 Hz`), sans description ni consigne. La ligne grise qui explique le
  réglage visé reste. Les valeurs s'écrivent à la française (`1,5 s`, `−50 dB`) : la bibliothèque
  des effets fournit la valeur et son unité, l'écran les écrit (§ 9). Un gain que l'alignement sur
  le DI annule porte `! aligné sur le DI` à côté de sa valeur.
- **Pas de ligne de commande à l'écran** : `namfoop run` et ses options s'affichent en quittant,
  quand la chaîne tient en ligne de commande. `t` montre le TOML du preset à la place.
- **La barre a deux lignes fixes** : celle du bloc (`←→↑↓ aller`, `Entrée régler` — `choisir` sur
  un modèle ou une IR —, `a ajouter`, `[ ] déplacer`, `x retirer`, `b couper`, et à droite
  `h aide`, `q quitter`), celle du parallèle puis du preset (`s parallèle`, `+ branche`, `m muet`,
  `, . volume`, `r sans effets`, `PgDn/PgUp preset`, `P banque`, `S enregistrer`). Ce qui ne
  s'applique pas à l'élément visé passe en gris, à sa place. Le reste se lit dans l'aide.
- **Le catalogue** : fenêtre titrée du geste et du lieu (`Ajouter après chorus`), le filtre, une
  ligne par bloc avec sa description.
- **Le sélecteur sur place** : titré `Modèle` ou `IR` et la branche ; `♪` sur ce qu'on entend, `B`
  en aplat sur l'actuel, `BLOC SEUL` dans le titre pendant l'écoute isolée.
- **La banque** : fenêtre `Presets` et leur nombre, `♪` sur le preset qui joue, `✕` sur un preset
  illisible.
- **La saisie du nom** : fenêtre `Nom du preset`, comme les saisies du Set (§ 13).
- **« Remplacer la chaîne sans nom ? »** : `Garder la chaîne`, `Enregistrer d'abord`,
  `Charger « Chill verse »`. **« Revenir à Muff fuzz enregistré ? »** : `Garder les réglages`,
  `Revenir à l'enregistré`. Sans ligne de contexte.
- **Écran vide** : `Chaîne vide · a ajouter un bloc`. Le sélecteur sans rien à proposer :
  `Aucun modèle · q quitter, puis namfoop import <zip>`, ou `Aucune IR · …` ; sans modèle ni IR,
  le dossier lu en plus (§ 6).

Ce que la Chaîne dit. « — » : aucun texte.

| Ce qui se passe | Ligne de message | Ton | Cible de l'éclat |
|---|---|---|---|
| ajouter, déplacer, couper ou remettre un bloc | — | info | le bloc |
| créer un parallèle | — | info | `◆` et ses branches |
| ajouter une branche | — | info | l'en-tête de la branche |
| retirer un bloc, une branche, défaire le parallèle | `Chorus retiré` · `Branche 2 retirée` · `Parallèle défait` | info | la ligne du bas |
| renoncer : catalogue, sélecteur, question | — | silence | — : la fenêtre se ferme |
| filtre sans résultat, puis Entrée | — | sans effet | le filtre |
| geste d'édition sur une chaîne vide, rien à enregistrer, chaîne déjà vierge | — | sans effet | la ligne `Chaîne vide · a ajouter un bloc` |
| couper sur `◆` | — | sans effet | `b couper` dans la barre |
| parallèle dans un parallèle | `! Un seul niveau de parallèle` | attention | le curseur |
| une branche de trop | `! 4 branches au maximum` | attention | `◆` |
| touche de branche hors d'un parallèle | — | sans effet | `+ branche` ou `m muet` dans la barre ; le curseur pour `{ }`, `o`, `p` |
| muet, solo, phase | — | info | l'en-tête de la branche |
| touche d'édition sur `◇` | — | sans effet | `◆` |
| rien à régler, réglages de `◇` | — | sans effet | le curseur |
| réglages demandés sur un modèle ou une IR | — | sans effet | `Entrée choisir` dans la barre |
| changer une valeur | — | info | la valeur |
| touche d'édition dans les réglages | — | sans effet | `Échap chaîne` dans la barre |
| vumètres, sans effets, écoute isolée, comparaison | — | silence | — : le signal apparaît ou disparaît |
| volume du preset | — | info | la valeur, dans le coin du synoptique |
| volume en butée | — | sans effet | la valeur, dans le coin du synoptique |
| comparer avant d'avoir essayé | — | sans effet | `↑↓ essayer` dans la barre |
| garder l'essai | — | info | le bloc |
| calibrer depuis le sélecteur | — | sans effet | l'espace `1 Bibliothèque` |
| autre touche dans le sélecteur | — | sans effet | le titre du sélecteur |
| changer de preset | — | info | le nom du preset |
| un seul preset, rien à défaire | — | sans effet | le nom du preset, ou `Sans nom` |
| banque vide | `! Aucun preset enregistré` | attention | la ligne du bas |
| preset illisible | `✕ Chill verse illisible · détail dans le journal` | erreur | sa ligne dans la banque |
| fichiers illisibles à l'ouverture | `✕ 3 fichiers illisibles · voir le journal`, ou le nom s'il n'y en a qu'un | erreur | le tour de l'écran |
| preset enregistré | `✓ Preset enregistré` | fait | le nom du preset, qui perd `●` |
| enregistrement impossible | `✕ Preset non enregistré · détail dans le journal` | erreur | le nom du preset, qui garde `●` |
| mélange d'IR pas encore enregistré | `! Mélange d'IR non enregistré` | attention | le bloc `ir·mélange` |
| revenir à l'enregistré | — | info | le nom du preset, qui perd `●` |
| nouvelle chaîne vierge | — | silence | — : l'écran vide le dit |
| Échap sans rien à fermer, dans un espace | — | sans effet | `q quitter` dans la barre |
| l'espace où l'on est déjà | — | sans effet | l'espace dans l'en-tête |
| retour au jeu alors qu'on y est | — | sans effet | le curseur |

Les trois dernières lignes valent pour les trois espaces : la Chaîne les reprend pour tous.
