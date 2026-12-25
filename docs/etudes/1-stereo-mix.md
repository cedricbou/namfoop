# Étude 1 · Stéréo et mix libre

**La question.** Comment namfoop passe-t-il de « une basse mono, un rôle par sortie » à des sources et
des sorties mono ou stéréo, dosées librement, sans rien compliquer pour qui a une entrée et une sortie ?

## 1. La recommandation

**La stéréo est possible d'un bout à l'autre, et elle ne coûte que là où elle sert. Chaque sortie a son
propre mix.** C'est l'option C du § 5, livrée par étapes utiles seules : le mix, les paires, puis la chaîne.

- **Une sortie = une liste de sources**, chacune avec son niveau : mon instrument, son signal direct, chaque
  entrée branchée, le clic. Changer de preset ou de morceau n'y touche pas.
- **Mono ou stéréo se dit une fois, là où l'on branche** : une prise, ou une paire. Tout ce qui suit s'adapte
  seul, comme sur la Behringer WING.
- **L'instrument aussi peut être une paire.** Un clavier entre en stéréo, traverse sa chaîne et sort en stéréo.
- **Une basse reste mono jusqu'au premier effet stéréo.** Rien n'est calculé en double avant.
- **namfoop prévient, il n'interdit pas.** Une capture jouée des deux côtés compte double : l'écran le dit,
  montre où passe la charge et propose de quoi l'alléger.
- **Le mix s'enregistre comme un preset** : modifié, enregistré, ou rendu à ce qu'il était.
- **Une sortie seule reçoit les deux côtés mélangés.** Un preset stéréo se joue donc partout.
- **Un plafond par sortie, après le mix.** Il corrige aussi le dépassement connu pendant un changement de son.
- **Qui ne change rien entend exactement la même chose**, et ne voit rien de nouveau à régler.

**Le coût ne ferme aucune porte.** Le mix et les effets stéréo ajoutent moins de 1 % du temps disponible sur
le PC de mesure, pour une carte 4 × 4 (§ 4). Seule la capture en double pèse, et un ordinateur puissant l'absorbe.

## 2. Ce que je peux faire avec ma carte

| Carte | Ce que je peux faire | Ce que je ne peux pas faire | Ce qu'il faudrait |
|---|---|---|---|
| **1 × 1** | jouer ; doser ma basse, ma basse directe et le clic dans la sortie | rien d'autre à mélanger, pas de stéréo ; le clic part là où part la sortie | une deuxième sortie, pour un retour à soi |
| **2 × 2**, au choix | **stéréo** : une paire, pour la maison ou une façade stéréo<br>**façade et retour** : deux sorties mono, deux mix différents<br>**traité et direct** : deux sorties mono vers la console | deux de ces choix à la fois ; ma basse **et** un clavier stéréo | 3 sorties pour une façade stéréo et un retour ; 3 entrées pour la basse et un clavier stéréo |
| **2 × 2**, les entrées | un instrument mono, plus un micro, l'AUX de la console ou une boîte à rythmes en mono ; **ou un clavier stéréo comme instrument, avec sa chaîne** | un clavier stéréo et un micro | une troisième entrée |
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
| **Darkglass Anagram** | Un niveau par sortie (XLR, jack, casque), avec un lien stéréo par paire ; ces niveaux **restent en place quand on change de preset**. Séparations et jonctions s'adaptent seules au mono ou au stéréo | [lu](https://api.darkglass.com/static/Anagram-Manual.pdf) |
| **Hotone Ampero II** | Sorties stéréo ; le repli en mono n'est pas établi | extrait, manuel non lu |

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

- **Behringer WING.** Le mode mono ou stéréo appartient à **la source** ; la tranche qui la reçoit l'adopte
  seule. Toutes les tranches, leurs traitements et leurs départs acceptent le stéréo sans rien lier. Une paire
  peut réunir deux prises éloignées, avec un gain par côté. Pour un retour, le départ se prend avant le
  volume de la façade ([lu](https://docs.behringer.com/mixers/2.-sources-channels-buses-and-outputs)). « Un
  clavier stéréo ne prend qu'une tranche » ([lu](https://www.behringer.com/en/products/0603-AEV)).

**La WING tranche entre deux écoles.** Sur la X32 on lie deux tranches après coup ; sur la WING on déclare la
source une fois. namfoop suit la WING, y compris pour réunir deux prises qui ne se suivent pas, avec un
petit rattrapage de niveau entre les deux côtés.

### Garder et rappeler toute une installation

Le concept est courant ; son nom varie :

| Où | Le mot | Statut |
|---|---|---|
| Consoles | *scene* ou *snapshot*, employés l'un pour l'autre ; un filtre dit ce qui est rappelé ou protégé | extrait ([WING](https://drewbrashler.com/?p=43975), [Yamaha](https://manual.yamaha.com/pa/mixers/dm3/rm/en-US/6296221195.html)) |
| **Quad Cortex** | **les réglages d'entrées et de sorties s'enregistrent comme des presets**, avec le même geste que ceux d'un effet | [lu](https://neuraldsp.com/manual/quad-cortex) |
| Helix Stadium | *template* : un modèle de routage livré, d'où part un nouveau preset | [lu](https://manuals.line6.com/en/helix-stadium/v1.5/presets) |

**Le nom, choisi par l'utilisateur : « branchement » en français, *live setup* en anglais.** *Setup* seul est
trop général. « Scène » est à éviter : en français c'est aussi le lieu, et chez Neural DSP c'est une variante
**dans** un preset. Des **modèles** (*templates*) livrés donnent un point de départ.

### Prévenir quand la machine fatigue

- **Fractal** affiche la charge du preset, bloque l'ajout d'un bloc vers 80 % et donne la liste des réglages
  gourmands ([lu, p. 42](https://www.fractalaudio.com/downloads/manuals/axe-fx-3/Axe-Fx-III-Owners-Manual.pdf)).
- **Quad Cortex** affiche la charge, puis coupe lui-même son EQ globale et son gate d'entrée quand elle
  déborde ([lu](https://neuraldsp.com/manual/quad-cortex)).
- **Pour namfoop** : montrer et expliquer comme Fractal, mais ne rien bloquer ni couper en silence.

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
| Étage (`Stage`, `crates/dsp/src/lib.rs`) | un tampon mono | **les étages mono restent tels quels** ; un bloc traite un ou deux côtés selon ce qui lui arrive |
| Capture et IR (`crates/dsp/src/nam.rs`, `crates/dsp/src/ir.rs`) | une instance | deux instances si les deux côtés diffèrent, ou une seule sur les deux côtés mélangés, au choix |
| Changement de son (`crates/dsp/src/swap.rs`) | fondu sur l'entrée, sortie et queue mono | entrée, sortie et queue acceptent deux côtés |
| Parallèle (`crates/dsp/src/split.rs`) | branches mono, retards alignés | une branche peut être stéréo ; l'alignement se mesure sur la version mono |
| Niveau « match » | sonie d'un signal mono | la moyenne des deux côtés, pour qu'un son mono garde le même gain |
| Limiteur (`crates/dsp/src/limiter.rs`) | dernier étage de chaque chaîne | il reste, et un plafond s'ajoute par sortie ; commun aux deux côtés d'une paire, sinon l'image bouge |
| Calibration | un signal mono | sur une paire, le même gain des deux côtés, sinon l'image penche |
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

- **Une chaîne entièrement en double coûte le double, pas plus** : capture, IR et effets passent de 17,0 à
  34,1 µs (1,3 à 2,6 %).
- **Avec la capture la plus lourde de la bibliothèque**, deux instances coûtent déjà 209 µs en moyenne et 360 au
  pire sur le PC de référence, soit 16 et 27 % (`crates/dsp/CLAUDE.md`). C'est jouable là ; le vieux portable
  et le Pi 5 restent à mesurer.
- **Le moment critique est le changement de son** : deux chaînes tournent ensemble. Une chaîne à 45 % passe
  vers 90 %. L'avertissement doit donc compter ce moment, pas seulement la charge en jeu.
- **Un clavier sans capture ne pèse presque rien** en stéréo : trois effets, 0,4 %.

### Prévenir et aider à alléger

namfoop affiche déjà la charge, la signale à partir de 80 %, et alerte dès deux captures actives. Il faut y
ajouter le **pourquoi** et le **quoi faire** :

1. **Avant** : un bloc qui se dédouble porte « × 2 », avec sa part de charge.
2. **Quand ça chauffe** : « 62 % en jeu, 100 % ou plus au changement de son. La capture en stéréo en prend la moitié. »
3. **Les remèdes, du plus efficace au plus discret** : une seule capture pour les deux côtés, un modèle plus
   léger, une queue de preset plus courte, un buffer plus grand. Chacun dit ce qu'il fait perdre.

Rien ne se coupe tout seul, et rien n'est refusé.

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
  effet stéréo, ou dès l'entrée si l'instrument est une paire ».
- **[ADR 0006](../adr/0006-chaine-en-blocs-et-parallele.md)** : « pas de routage stéréo » devient « une branche
  peut être stéréo ». Le reste tient : un seul niveau, quatre branches, pas de graphe.
- **[ADR 0008](../adr/0008-tempo-et-divisions.md)** : le clic devient une source du mix. Sa garantie reste
  entière : **aucune sortie ne le reçoit sans l'avoir demandé**.

Un nouvel ADR « Le mix appartient à la sortie » portera les trois amendements.

## 5. Les trois options

| | A. Le mix en mono | B. La stéréo après la capture seulement | **C. La stéréo de bout en bout, à la demande** |
|---|---|---|---|
| Ce que j'y gagne | façade et retour dosés à part, micro, AUX, clic | A, plus réverbe large et façade stéréo | B, plus un clavier stéréo avec sa chaîne, et une capture par côté |
| Ce qui manque | toute stéréo | un instrument stéréo, même sur un ordinateur puissant | rien |
| Travail | routeur et réglages | A, plus la fin de chaîne et trois effets | B, plus l'entrée en paire, la capture en double et l'aide à alléger |
| Risque pour l'existant | faible | moyen, tenu par les rendus de référence | moyen, même filet ; une basse mono suit le chemin d'aujourd'hui |
| Verdict | **première étape**, la plus petite qui serve | deuxième étape | **recommandée** |

## 6. Les réponses au brief

1. **Où la chaîne devient-elle stéréo ?** Dès l'entrée si l'instrument est une paire, sinon au premier effet
   stéréo. Elle le reste ensuite. Une capture placée là se dédouble, et l'on peut choisir une seule capture
   pour les deux côtés : le son repasse alors en mono, et l'écran le montre.
2. **Un preset stéréo sur une sortie mono ?** Les deux côtés mélangés, sans réglage de plus. Pas de choix
   « côté gauche seul » : il perd des échos.
3. **Une source stéréo comme instrument ?** **Oui.** Un clavier stéréo peut être l'instrument, avec sa chaîne
   et ses presets, ou une simple source du mix pendant qu'on joue de la basse. Toujours un instrument à la fois.
   Un preset mono joué par un clavier traite les deux côtés pareil ; un preset fait au clavier reste jouable
   à la basse.
4. **Le modèle du mix ?** Par source : un niveau, un muet, et une balance si la sortie est une paire. EQ,
   polarité et retard appartiennent à l'étude 2.
5. **Où vivent les réglages ?** Dans un **branchement**, rangé avec la carte ; jamais dans le preset ni
   l'instrument, car la calibration met déjà les basses au même niveau. Un branchement dit quelles prises
   servent, seules ou en paire, et porte le mix de chaque sortie.
   - Une carte peut en avoir plusieurs, comme « Maison » et « Concert ». Des **modèles** donnent le départ :
     façade et in-ears, stéréo, traité et direct. namfoop ne propose que ceux que la carte permet.
   - **Il s'enregistre comme un preset**, avec les mêmes mécanismes : « modifié », enregistrer, revenir à
     l'enregistré, et le rappel en quittant. Changer de preset ou de morceau ne perd pas un mix modifié.
   - Une autre carte a ses propres branchements ; namfoop ne devine pas une correspondance entre les prises.
   - En changer peut envoyer un son ailleurs : cela se fait hors du jeu, avec un fondu.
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
| 2 | Je règle ce mix en jouant, et je l'enregistre comme un preset | `namfoop`, `engine` |
| 3 | Toutes mes entrées se mélangent, seules ou en paire ; mes sorties aussi | `model`, `engine` |
| 4 | Rien d'audible : la chaîne accepte un ou deux côtés (atelier) | `dsp`, `engine` |
| 5 | Réverbe, delay et chorus stéréo | `dsp` |
| 6 | Je joue mon clavier stéréo dans sa chaîne, captures comprises | `dsp`, `engine` |
| 7 | Je vois où mon son est stéréo, ce que chaque bloc coûte, et comment alléger | `namfoop`, `dsp` |
| 8 | Mes branchements « Maison » et « Concert », leurs modèles, et ce que ma carte permet | `namfoop`, `model` |

**Les étapes 1 à 3 suffisent à lancer « More me ».** L'ordre supposé par le cadre, stéréo puis mix, gagne
donc à être inversé.

### Les essais matériels à demander

1. **iTwo, deux mix** : façade sortie 1, retour sortie 2. Régler l'un ne change pas l'autre.
2. **iTwo, casque** : que joue la prise casque quand les deux sorties diffèrent ? Risque **[supposé]** : la
   façade dans une oreille, le retour dans l'autre.
3. **Écoute directe de la carte** : le bouton Mixer de l'iTwo et le MIX de la UMC404HD ajoutent l'entrée
   brute à la sortie. Vérifier qu'au réglage « lecture seule » rien ne se double.
4. **UMC404HD** : quelles sorties suivent le bouton MIX, et le casque.
5. **Vieux portable et Pi 5** : une vraie capture en simple puis en double, et la charge pendant un
   changement de son.
6. **À l'oreille** : les trois effets stéréo au casque, puis les mêmes sur une sortie mono.
7. **Un clavier stéréo** dans les deux entrées de l'iTwo : gauche et droite au bon endroit, même niveau.

### Ce qu'on ne fera pas

- Une grille sources × sorties comme écran principal, ni un routage libre à la MainStage.
- Un élargisseur stéréo, ni un effet qui disparaît en mono.
- Une chaîne d'effets sur les autres entrées, ni deux instruments à la fois.
- Une réserve de puissance annoncée pour le Pi 5 avant de l'avoir mesurée.

### Les décisions prises

| Décision de l'utilisateur | Conséquence |
|---|---|
| La stéréo doit être possible de bout en bout, clavier compris ; namfoop prévient et aide à optimiser | option C |
| « Façade et in-ears » est le scénario de départ ; le routage et le mix sont le vrai travail, et se règlent dans namfoop, sans assistant à part | étapes 1 et 2 d'abord, sur une carte 2 × 2 |
| Le mix s'enregistre comme les presets, pour rester cohérent et réutiliser les mêmes mécanismes | pas d'enregistrement automatique |
| Des modèles de branchement sont intéressants | étape 8 ; « branchement », *live setup* en anglais |

### Ce qui n'a pas pu être lu

`userguides.focusrite.com` demande un navigateur, `www.rme-audio.de` renvoie vers un hôte bloqué, et le manuel
du GT-1000 sur `static.roland.com` refuse l'accès : ces points restent en « extrait ». Aucun ne change la recommandation.
