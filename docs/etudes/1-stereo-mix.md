# Étude 1 · Stéréo et mix libre

**La question.** Comment namfoop passe-t-il de « une basse mono, un rôle par sortie » à des sources et
des sorties mono ou stéréo, dosées librement, sans rien compliquer pour qui a une entrée et une sortie ?

## 1. La recommandation

**Donner d'abord à chaque sortie son propre mix, en mono. Ajouter ensuite les paires stéréo, puis des
effets stéréo après la capture.** C'est l'option B du § 5, livrée par étapes utiles seules.

- **Une sortie = une liste de sources**, chacune avec son niveau : ma basse, ma basse directe, chaque
  entrée branchée, le clic. Changer de preset ou de morceau n'y touche pas.
- **Une source ou une sortie est seule ou en paire.** Sur une paire, chaque source a aussi une balance.
- **La chaîne part en mono et devient stéréo au premier effet stéréo.** Personne ne règle « le mode
  stéréo » d'un preset : on choisit un effet stéréo, et l'écran montre le passage.
- **Une sortie seule reçoit les deux côtés mélangés.** Un preset stéréo se joue donc partout.
- **Un plafond par sortie, après le mix.** Il corrige aussi le dépassement connu pendant un changement de son.
- **Qui ne change rien entend exactement la même chose**, et ne voit rien de nouveau à régler.

**Le coût ne décide de rien.** Le mix et la stéréo après la capture ajoutent moins de 1 % du temps
disponible sur le PC de mesure, pour une carte 4 × 4 (§ 4). Seule la stéréo **avant** la capture coûte : elle double tout.

## 2. Ce que je peux faire avec ma carte

| Carte | Ce que je peux faire | Ce que je ne peux pas faire | Ce qu'il faudrait |
|---|---|---|---|
| **1 × 1** | jouer ; doser ma basse, ma basse directe et le clic dans la sortie | rien d'autre à mélanger, pas de stéréo ; le clic part là où part la sortie | une deuxième sortie, pour un retour à soi |
| **2 × 2**, au choix | **stéréo** : une paire, pour la maison ou une façade stéréo<br>**façade et retour** : deux sorties mono, deux mix différents<br>**traité et direct** : deux sorties mono vers la console | deux de ces choix à la fois ; ma basse et un clavier stéréo | 3 sorties pour une façade stéréo et un retour ; 3 entrées pour la basse et un clavier stéréo |
| **2 × 2**, deuxième entrée | un micro, l'AUX de la console, un clavier ou une boîte à rythmes en mono | | |
| **4 × 4** | façade stéréo **et** retour stéréo ; ou façade mono, direct et retour stéréo. En entrée : basse, clavier stéréo et micro | façade stéréo, retour stéréo **et** direct | 5 sorties |
| **Davantage** | un mix par musicien ou par destination | rien que la fonction limite ; la charge se vérifie sur la machine | |

La règle tient en une phrase : **une paire prend deux prises**. namfoop peut donc faire le compte lui-même.

## 3. Ce que font les autres

Statuts : **lu**, **extrait**, **mesuré**, **supposé** ([cadre](README.md)).

### Les pédaliers

| Appareil | Ce qu'il fait | Statut |
|---|---|---|
| **Helix Stadium** | **Le modèle le plus proche.** Une table par sortie (jack, XLR, casque) : niveau, balance, muet et solo pour les chemins, les pistes, le clic, l'USB et une entrée AUX. L'AUX est prévue pour le retour de la console ou une boîte à rythmes. Chaque sortie a son EQ ; deux sorties peuvent être liées | [lu](https://manuals.line6.com/en/helix-stadium/v1.5/matrix-mixer) |
| | Un effet passe de mono à stéréo d'un geste, en gardant ses réglages. Les amplis sont mono et additionnent ce qu'ils reçoivent en stéréo | [lu](https://manuals.line6.com/en/helix-stadium/v1.5/building-and-editing-tones) |
| **Quad Cortex** | Niveau, balance, muet et solo sur chaque sortie d'une rangée ; balance par branche au mélangeur. Delays, compresseurs et baffles existent en mono et en stéréo | [lu](https://neuraldsp.com/manual/quad-cortex) |
| **Fractal** | Chaque sortie se règle en stéréo, somme des deux côtés, ou côté gauche copié. Le manuel prévient : en mono, un ping-pong perd un écho sur deux si l'on ne garde qu'un côté ; la somme peut creuser le son | [lu, p. 6](https://www.fractalaudio.com/downloads/manuals/axe-fx-3/Axe-Fx-III-Owners-Manual.pdf) |
| | Le bloc de sortie a un niveau et une balance par rangée | [lu](https://www.fractalaudio.com/downloads/manuals/fas-guides/Fractal-Audio-Blocks-Guide.pdf) |
| **Kemper** | La source se choisit par sortie ; « Master Mono » mélange les deux côtés. L'entrée AUX a un niveau par sortie | mono : [lu, forum](https://forum.kemper-amps.com/forum/thread/49411-mono-stereo-selection-of-aux-for-each-output/) ; AUX : extrait |
| **Boss GT-1000** | Sorties principales et secondaires réglées séparément selon ce qui est branché | [lu](https://www.boss.info/us/products/gt-1000/), page produit seulement |
| **Hotone Ampero II, Darkglass Anagram** | Sorties stéréo ; leur repli en mono n'est pas établi | extrait, manuels non lus |

### Les domaines voisins

- **Consoles numériques.** Sur la X32, deux bus voisins se lient en paire ; un réglage donne alors le
  niveau, l'autre la balance (extrait, [manuel](https://www.adorama.com/col/productManuals/BEX32K.pdf)).
- **Logiciels de carte son.** TotalMix (RME) et Focusrite Control donnent un mix par sortie : on choisit
  la sortie, puis on dose les sources. Une paire se délie en deux sorties mono (extrait,
  [RME](https://forum.rme-audio.de/viewtopic.php?id=38864),
  [Focusrite](https://userguides.focusrite.com/hc/en-gb/articles/18653359204370-Focusrite-Control-s-Output-Routing-page)).
- **Gig Performer.** Des utilisateurs placent le mix **hors** des presets, et l'un conseille de tout mélanger
  en stéréo puis de réduire en mono juste avant la prise
  ([lu, forum](https://community.gigperformer.com/t/quick-mono-output/14979) : usage, pas documentation).
- **MainStage.** Des tranches auxiliaires regroupent plusieurs sons vers une sortie
  ([lu](https://support.apple.com/en-me/guide/mainstage/mstg7ad67acc/mac)). Puissant, mais c'est un studio.

**Ce qu'on en retient** : tout le monde part de **la sortie**, puis dose les sources. Aucun ne montre
d'abord une grande grille à qui veut seulement un retour.

### La technique

- **Balance.** Les consoles baissent souvent le centre de 3 à 6 dB
  ([lu](https://www.soundonsound.com/sound-advice/q-what-pan-law-setting-should-use)). Pour namfoop : **centre
  à 0 dB, et la balance baisse le côté opposé**. Tout autre choix changerait le volume des sons existants.
- **Retour en mono : (gauche + droite) / 2.** Deux côtés identiques redonnent exactement le son d'origine.
- **Élargir par un retard est à proscrire.** Le son se creuse ou disparaît en mono
  ([lu](https://www.soundonsound.com/sound-advice/q-can-haas-delays-be-mono-compatible)). À 12 ms, le
  premier creux tombe à 42 Hz : le mi grave d'une basse (41 Hz) perd 22 dB **[mesuré]**.

## 4. Dans namfoop

### Ce que le code permet et ce qui bloque

| Endroit | Aujourd'hui | Ce qui change |
|---|---|---|
| Routeur (`crates/engine/src/router.rs`) | une source copiée par sortie, puis le clic ajouté | une somme de sources avec niveau ; le changement reste local |
| Réglages (`crates/model/src/routing.rs`, `crates/model/src/card.rs`) | `source` et `click` par sortie, dans le profil de la carte ; une basse et un micro | des entrées nommées, des paires, une liste de sources par sortie |
| Étage (`Stage`, `crates/dsp/src/lib.rs`) | un tampon mono | **les étages mono restent tels quels** ; la fin de chaîne accepte deux côtés |
| Changement de son (`crates/dsp/src/swap.rs`) | fondu sur l'entrée, sortie et queue mono | l'entrée reste mono ; sortie et queue passent à deux tampons |
| Parallèle (`crates/dsp/src/split.rs`) | branches mono, retards alignés | une branche peut finir stéréo ; l'alignement se mesure sur la version mono |
| Niveau « match » | sonie d'un signal mono | la moyenne des deux côtés, pour qu'un son mono garde le même gain |
| Limiteur (`crates/dsp/src/limiter.rs`) | dernier étage de chaque chaîne | il reste, et un plafond s'ajoute par sortie ; commun aux deux côtés d'une paire, sinon l'image bouge |
| Accordeur (`crates/engine/src/cut.rs`) | coupe la basse traitée et directe seulement | **déjà juste** : le reste du mix continue |

- **Les niveaux du mix sont des réglages vivants**, avec la rampe de 20 ms qui existe : ni chaîne rebâtie,
  ni coupure. La table se réserve au démarrage pour toute la carte ; ajouter une source ouvre un niveau.
- **Mélanger n'ajoute aucune latence** : tout se fait dans le même bloc. Mais une entrée qui traverse
  namfoop fait l'aller-retour de la carte. Ce que cela change pour l'oreille relève de l'[étude 2](2-more-me.md).
- **Compresseur, gate et limiteur stéréo doivent agir pareil des deux côtés** : une seule détection.

### Le coût, mesuré

Prototype jetable en Rust sur les étages de `crates/dsp`, compilé en `release`, bloc de 64 à 48 kHz
(1 333 µs disponibles), Xeon à 2,3 GHz, modèle d'exemple léger. **Ces chiffres comparent des solutions ; ils
ne valent ni pour le vieux portable, ni pour le Pi 5.**

| Élément | µs par bloc | Part |
|---|---|---|
| capture et IR, mono | 14,7 | 1,1 % |
| capture et IR **en double** | 29,6 | 2,2 % |
| chorus, delay et réverbe, mono | 2,7 | 0,2 % |
| les mêmes en double (majorant du stéréo) | 5,4 | 0,4 % |
| mix 3 sources × 2 sorties | 0,1 | 0,01 % |
| mix 6 × 4, tous les niveaux en mouvement | 2,2 | 0,2 % |
| mix 16 × 14, tous les niveaux en mouvement | 20,2 | 1,5 % |
| plafond et EQ à 5 filtres sur 4 sorties | 3,8 | 0,3 % |

- **Le doublement avant la capture est confirmé.** Avec le modèle le plus lourd de la bibliothèque, déjà
  mesuré à 104 µs (`crates/dsp/CLAUDE.md`), il coûterait environ 104 µs de plus **[estimé]**.
- Une chaîne stéréo joue deux fois ses effets pendant un changement de son : le surcoût reste celui des
  effets, pas des captures.

### Un preset stéréo sur une sortie mono, mesuré

Basse synthétique, somme (gauche + droite) / 2 comparée au même effet en mono.

| Effet | Ce qui se passe en mono | Verdict |
|---|---|---|
| réverbe à 15 % (défaut) | −0,1 dB au total, −0,5 dB au pire tiers d'octave | s'entend à peine |
| réverbe à 50 % | −0,5 dB au total, −2,6 dB au pire | un peu moins de réverbe |
| chorus, deux voix décalées | −0,3 dB au total, −0,6 dB au pire | sans gêne |
| chorus dont un côté est inversé | **le chorus disparaît**, le son direct reste | à ne pas livrer |
| delay ping-pong | chaque écho perd 6 dB, aucun ne manque **[calculé]** | acceptable, à dire |
| élargissement par 12 ms de retard | −22 dB à 40 Hz | à ne pas livrer |

**Donc** : trois effets stéréo suffisent, réverbe, delay et chorus. Le grave reste au centre, grâce au
`lowcut` que ces effets ont déjà. Un test peut refuser tout effet qui se creuse en mono.

### Les décisions à amender

- **[ADR 0005](../adr/0005-effets-et-chaines.md)** : « tout reste mono » devient « mono jusqu'au premier
  effet stéréo ; une capture reçoit toujours du mono ».
- **[ADR 0006](../adr/0006-chaine-en-blocs-et-parallele.md)** : « pas de routage stéréo » devient « une branche
  peut finir stéréo ». Le reste tient : un seul niveau, quatre branches, pas de graphe.
- **[ADR 0008](../adr/0008-tempo-et-divisions.md)** : le clic devient une source du mix. Sa garantie reste
  entière : **aucune sortie ne le reçoit sans l'avoir demandé**.

Un nouvel ADR « Le mix appartient à la sortie » portera les trois amendements.

## 5. Les trois options

| | A. Le mix en mono | **B. Le mix, puis la stéréo après la capture** | C. Tout en stéréo |
|---|---|---|---|
| Ce que j'y gagne | façade et retour dosés à part, micro, AUX, clic | A, plus clavier stéréo, réverbe large, façade stéréo | B, plus un instrument stéréo avec sa chaîne |
| Ce qui manque | toute stéréo, à la maison aussi | un clavier joué **dans** une chaîne stéréo | rien |
| Travail | routeur et réglages | A, plus la fin de chaîne et trois effets | tous les étages, l'éditeur, les captures en double |
| Risque pour l'existant | faible | moyen, tenu par les rendus de référence | fort |
| Verdict | **la première étape de B**, et la plus petite qui serve | **recommandée** | écartée : le double du coût pour un usage occasionnel |

## 6. Les réponses au brief

1. **Où la chaîne devient-elle stéréo ?** Au premier effet stéréo. Une capture placée après remet en mono ;
   l'écran le montre au lieu de l'interdire.
2. **Un preset stéréo sur une sortie mono ?** Les deux côtés mélangés, sans réglage de plus. Pas de choix
   « côté gauche seul » : il perd des échos.
3. **Une source stéréo comme instrument ?** Pas dans cette étape. Un clavier stéréo est une source du mix.
   Le format des réglages prévoit déjà qu'un instrument soit une paire.
4. **Le modèle du mix ?** Par source : un niveau, un muet, et une balance si la sortie est une paire. EQ,
   polarité et retard appartiennent à l'étude 2.
5. **Où vivent les réglages ?** Dans la **carte**, jamais dans le preset ni l'instrument : la calibration
   met déjà les basses au même niveau. Une autre carte a son propre mix ; namfoop ne devine pas une
   correspondance entre leurs prises. **Une même carte sert à plusieurs endroits** : stéréo à la maison,
   façade et retour sur scène. Elle doit donc pouvoir garder plusieurs **branchements** nommés, chacun avec
   ses paires et ses mix.
6. **Dire « il te faudrait une sortie de plus » ?** Au moment où l'on essaie, avec le compte : « Une façade
   stéréo et un retour demandent 3 sorties. Ta carte en a 2. Tu peux garder la façade en mono. »
7. **L'existant ?** Un profil d'avant se lit comme un mix d'une seule source à 0 dB. Une basse sous le
   plafond traverse le nouveau limiteur sans être touchée (un test du limiteur le vérifie déjà). Une sortie
   directe ou micro seule reste sans plafond, comme aujourd'hui. Seule différence voulue : là où le clic
   s'ajoute à une basse déjà au plafond, la somme est retenue au lieu d'écrêter. Les rendus de référence ne changent pas.

**Une tension à lever.** La story du micro chant demande un gate, une EQ et un compresseur sur le micro. La
décision des ateliers dit : pas de chaîne d'effets sur les autres entrées. Proposition : laisser cette story
en attente, et décider dans l'étude 2 si une source a droit à un petit traitement fixe.

**Une porte laissée ouverte.** « Ma basse sans le baffle », pour un ampli de scène pendant que la façade a
l'IR, serait une source de plus. L'étude 2 dira si elle sert.

## 7. La suite

### Le découpage pressenti

Au plus deux crates par étape ; chacune se joue seule.

| | Ce que le bassiste y gagne | Crates |
|---|---|---|
| 1 | Chaque sortie a son mix : basse, direct, micro, clic, avec leur niveau et un plafond | `engine`, `model` |
| 2 | Je règle ce mix en jouant, et je le retrouve le lendemain | `namfoop`, `engine` |
| 3 | Toutes mes entrées se mélangent, seules ou en paire ; mes sorties aussi | `model`, `engine` |
| 4 | Rien d'audible : la fin de chaîne accepte deux côtés (atelier) | `dsp`, `engine` |
| 5 | Réverbe, delay et chorus stéréo | `dsp` |
| 6 | Je vois où mon son devient stéréo, et je l'écoute en mono pour vérifier | `namfoop`, `dsp` |
| 7 | Mes branchements « Maison » et « Scène », et ce que ma carte permet | `namfoop`, `model` |

**Les étapes 1 à 3 suffisent à lancer « More me ».** L'ordre supposé par le cadre, stéréo puis mix, gagne
donc à être inversé.

### Les essais matériels à demander

1. **iTwo, deux mix** : façade sortie 1, retour sortie 2. Régler l'un ne change pas l'autre.
2. **iTwo, casque** : que joue la prise casque quand les deux sorties diffèrent ? Risque **[supposé]** : la
   façade dans une oreille, le retour dans l'autre.
3. **Écoute directe de la carte** : le bouton Mixer de l'iTwo et le MIX de la UMC404HD ajoutent l'entrée
   brute à la sortie. Vérifier qu'au réglage « lecture seule » rien ne se double.
4. **UMC404HD** : quelles sorties suivent le bouton MIX, et le casque.
5. **Vieux portable et Pi 5** : le coût des étapes 1 et 5, avec une vraie capture.
6. **À l'oreille** : les trois effets stéréo au casque, puis les mêmes sur une sortie mono.

### Ce qu'on ne fera pas

- Une grille sources × sorties comme écran principal, ni un routage libre à la MainStage.
- Un élargisseur stéréo, ni un effet qui disparaît en mono.
- Une chaîne d'effets sur les autres entrées, ni deux instruments à la fois.
- Une réserve de puissance annoncée pour le Pi 5 avant de l'avoir mesurée.

### Les décisions attendues

| Question | Réponse par défaut |
|---|---|
| Le mix se fait-il avant la stéréo ? | oui, il sert dès une carte 2 × 2 |
| Un niveau de mix est-il gardé tout seul, comme sur une console, sans « enregistrer » ? | oui |
| Une carte garde-t-elle plusieurs branchements, « Maison » et « Scène » ? | oui, et le nom n'apparaît qu'à partir du deuxième |

### Ce qui n'a pas pu être lu

Sites bloqués par le réseau : `api.darkglass.com` (manuel de l'Anagram, le plus utile pour la basse),
`support.focusrite.com`, `forum.rme-audio.de`. Le manuel du GT-1000 sur `static.roland.com` refuse l'accès de
lui-même. Aucun ne change la recommandation.
