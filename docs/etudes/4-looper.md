# Étude 4 · Looper

**La question.** Quel looper servirait un musicien sur scène et à la maison sans faire de namfoop un studio
d'enregistrement ? S'appuie sur les études [1](1-stereo-mix.md), [2](2-more-me.md) et [3](3-expression.md).

**Étude validée** : pas de looper dans namfoop pour l'instant.

## 1. La recommandation

**Ne pas le développer pour l'instant : une petite pédale de boucle, branchée après la carte son, rend déjà cet usage.** C'est l'option A du
§ 5.

**L'usage réel, raconté par l'utilisateur** : à la maison, une petite pédale Boss. Il lance sa boîte à rythmes, empile des
couches, et **change son son entre chaque couche**. Il va rarement plus loin.

- **La même pédale se branche derrière namfoop** : sortie de la carte, pédale, ampli ou casque. Chaque couche garde le son avec lequel elle est
  jouée, puisque la boucle est après. Le rythme et la boucle viennent du même appareil : rien ne glisse.
- **Un looper sans couches ferait moins bien qu'elle.** La plus petite version qui serve dans namfoop est donc déjà une vraie fonction :
  boucler, superposer, annuler la dernière couche, sur un rythme (option B).
- **Ce que namfoop y ajouterait** : un appareil de moins, le son suivant au pied sans quitter la boucle, un niveau à part dans mes oreilles.
  C'est du confort, à rouvrir après le mix si l'envie est là.

**Ce que la refonte doit quand même permettre**, car le rattraper coûterait cher : **une page dont les switchs partent à l'appui, sans aucun maintien.**
Partir au lever du pied ferait perdre environ 180 ms à chaque reprise (§ 4). Sur le Quad Cortex Mini, un utilisateur juge le
looper « inutilisable » pour cette seule raison.

**S'il se fait un jour**, la boucle est au-dessus des sons, comme sur le Darkglass Anagram et le Kemper : elle survit au changement de son, et c'est une
source du mix. Rien ne se garde.

## 2. Ce que je peux faire avec ma carte

Avec une pédale de boucle derrière une sortie, toutes les cartes suffisent. Avec un looper **dans** namfoop :

| Carte | Ce que je peux faire | Ce que je ne peux pas faire |
|---|---|---|
| **1 × 1** | boucler ma basse et jouer par-dessus ; doser la boucle face à moi | entendre la boucle seul, ou faire entrer le son d'une boîte à rythmes |
| **2 × 2** | la même chose, plus **une boîte à rythmes en mono** sur l'entrée 2 ; ou la boucle à un niveau pour la façade et à un autre pour mes oreilles | une boîte à rythmes stéréo |
| **4 × 4** | boîte à rythmes stéréo, façade et oreilles à part ; boucle stéréo si ma chaîne l'est | rien que la fonction limite |
| **Davantage** | la boucle sur sa propre sortie, pour que le sondier la dose | rien que la fonction limite |

- **La boîte à rythmes donne le temps par MIDI**, pas par une prise audio. Son USB ou une entrée MIDI suffit.
- **La boucle est faite du son traité.** Une console qui ne reçoit que le DI ne l'entend pas : l'écran doit le dire.
- **Durée : deux minutes en mono, une en stéréo**, comme le Helix Stadium. La mémoire est de 44 Mio dans les deux cas
  **[calculé]**, peu de chose même sur une vieille machine.

## 3. Ce que font les autres

Statuts : **lu**, **extrait**, **mesuré**, **calculé**, **supposé** ([cadre](README.md)).

### Dans un son, ou au-dessus ?

| Appareil | Où vit la boucle | Au changement de son | Statut |
|---|---|---|---|
| **Darkglass Anagram** | **à part des presets** ; avant ou après la chaîne, au choix | **continue** ; perdue à l'extinction | [lu](https://api.darkglass.com/static/Anagram-Manual.pdf) |
| **Helix Stadium** | un bloc du preset, un seul par preset | **s'arrête**, sauf si le preset suivant a le même bloc au même endroit | [lu](https://manuals.line6.com/en/helix-stadium/v1.5/looper-block) |
| **Kemper** | à part des sons ; avant ou après, au choix | **continue** | [lu, forum](https://forum.kemper-amps.com/forum/thread/48673-looper-can-we-change-profiles-for-different-passes) |
| **Quad Cortex** | un bloc du preset, dont l'entrée et la sortie se choisissent ([lu](https://neuraldsp.com/manual/quad-cortex)) | continue si le preset suivant a aussi un looper, **avec un petit trou** pour les uns, sans pour d'autres | [lu, forum](https://unity.neuraldsp.com/t/loop-persistence-when-switching-presets-on-neural-qc-possible-workarounds/15959), [lu, forum](https://unity.neuraldsp.com/t/reduce-latency-from-preset-to-preset-when-using-the-looper/8225) |
| **Hotone Ampero II** | avant ou après la chaîne | continue, placée après | [extrait](https://audiotechnology.com/?p=64401) |
| **Fractal** | un bloc du preset ; 229 s sur l'Axe-Fx III, 120 s sur les FM9 et FM3 | non dit par la notice | [lu, p. 55](https://www.fractalaudio.com/downloads/manuals/fas-guides/Fractal-Audio-Blocks-Guide.pdf) |

Ranger la boucle dans le preset crée la contrainte du Stadium et du Quad Cortex. **Au-dessus est plus simple à expliquer, et à
coder.**

### Le geste

| Appareil | Les commandes | Statut |
|---|---|---|
| **Quad Cortex** | une page à lui, qui prend les switchs : enregistrer et superposer sur l'un, jouer et arrêter sur un autre, annuler sur un troisième | lu, même notice |
| **Anagram** | une page à lui : A joue et arrête, B enregistre et superpose. A tenu efface, B tenu sort | lu, même notice |
| **Boss RC-5** | un seul switch : un appui enregistre, joue, superpose ; deux appuis en moins d'une seconde arrêtent ; tenir 2 s annule | [lu, p. 4 et 5](https://static.roland.com/assets/media/pdf/RC-5_reference_eng02_W.pdf) |
| **TC Ditto** | un seul switch, même principe : deux appuis arrêtent, tenir 1,5 s annule | [extrait](https://vjmedia.wpi.edu/images/3/3a/Ditto_Looper.pdf) |

**Un seul switch suffit, mais s'arrêter y est un exercice.** La notice du Boss explique comment frapper le quatrième temps, puis
le premier, pour finir juste. Deux switchs l'évitent.

**Une page à part a un défaut connu.** Sur Kemper, les switchs du looper sont ceux des sons : il faut sortir pour changer de son, puis
revenir pour arrêter. Un utilisateur le décrit comme pénible sur scène, avec « beaucoup de place pour l'erreur » ; un autre conseille un
double switch séparé (lu, même forum). D'où les deux parades du § 6 : le son suivant **sur** la page, et des messages directs.

**Appui ou lever : la référence de l'utilisateur a buté dessus.**

- Sur le grand Quad Cortex, la boucle part à l'appui ([lu, forum](https://unity.neuraldsp.com/t/looper-x-start-recording-on-release/21664)).
- Sur le **Quad Cortex Mini**, elle part au lever. « Inutilisable » : on doit anticiper la fin, mais pas trop, sinon le
  maintien s'ouvre ([lu, forum](https://unity.neuraldsp.com/t/qc-mini-looperx-is-unusable-detects-only-on-footswitch-release/21986)).
- Même plainte sur le Nano Cortex, dont les switchs attendent le lever pour laisser l'accordeur sous le maintien
  ([lu, forum](https://unity.neuraldsp.com/t/how-do-you-deal-with-the-delayed-foot-switch-pedal/17790)). **C'est la situation de
  namfoop dans Jouer.**
- Un utilisateur du Fractal FM3 a retrouvé des boucles justes en retirant le maintien de son switch
  ([extrait](https://forum.fractalaudio.com/threads/looper-setup-fm3.162506/post-1947209)).
- Une voix contraire : quelqu'un qui joue du violon préfère le lever, pour des nappes ([lu, forum](https://unity.neuraldsp.com/t/looper-x-record-on-release-of-footswitch-or-press/21669)).

### Avec une boîte à rythmes

**C'est le point où le Quad Cortex n'est pas un modèle.** Plusieurs utilisateurs voient leur boucle glisser peu à peu devant la boîte
à rythmes ([lu](https://unity.neuraldsp.com/t/looper-wont-stay-in-time-with-external-clock/8231),
[lu](https://unity.neuraldsp.com/t/looper-x-drifting-with-respect-to-a-4-bar-midi-drum-loop-from-reaper/7693)). L'un d'eux trouve que
cela dépend du tempo, et soupçonne une longueur arrondie ; d'autres n'ont aucun souci. Le § 4 montre comment namfoop tomberait dans le même piège,
et comment l'éviter.

Le Boss RC-5 propose de fixer d'avance le nombre de mesures : la boucle se ferme seule, sans second appui (lu, même notice). Le Quad
Cortex aussi, de 1 à 32 mesures.

### Les domaines voisins

- **Le Looper d'Ableton Live** cale les appuis sur la mesure quand le morceau tourne : « pas besoin d'une précision mortelle du pied ».
  Sans morceau, c'est la boucle qui fixe le tempo. Le même article prévient que chaque couche ajoute du niveau **et du bruit**
  ([lu](https://www.soundonsound.com/techniques/live-looping)).
- **Régler un son les mains libres.** Fractal conseille de placer le looper **avant** la chaîne : il joue pendant qu'on tourne les
  boutons ([lu, p. 52](https://www.fractalaudio.com/downloads/manuals/axe-fx-3/Axe-Fx-III-Owners-Manual.pdf)). Un utilisateur du Quad Cortex
  dit ne s'en servir que pour essayer des presets (lu, même forum). C'est peut-être l'usage le plus
  utile à namfoop, à la maison.
- **El Ten Eleven, le rêve.** Deux Boomerang III, avec une pédale de hauteur **entre les deux** pour transposer une boucle entière ; le batteur
  y boucle aussi ses rythmes ([extrait](https://www.premierguitar.com/videos/rig-rundown/el-ten-eleven)). Le MIDI ne sert que sur cinq ou
  six morceaux ; le reste se joue sans clic ([extrait](https://moderndrummer.com/?p=62068)). Donc **deux boucles indépendantes, et un batteur qui
  suit** : un autre instrument, à part entière.
- **Logiciels libres** : SooperLooper existe sous Linux ; sa documentation n'a pas pu être lue.

## 4. Dans namfoop

### Ce que le code permet et ce qui bloque

| Endroit | Aujourd'hui | Pour la boucle |
|---|---|---|
| Changement de son (`crates/dsp/src/swap.rs`) | l'ancienne chaîne sort, avec sa queue | la boucle vit **après** : elle n'en sait rien. **Rien ne bloque** |
| Sorties (`crates/engine/src/router.rs`) | une source copiée par sortie, puis le clic ajouté | une source du mix ; attend l'étape 1 de l'étude 1 |
| Plafond (`crates/dsp/src/limiter.rs`) | dans chaque chaîne, avant l'ajout de la boucle | le plafond **par sortie** de l'étude 1 est nécessaire : deux couches montent déjà la crête de 6 dB |
| Gestes (`crates/namfoop/src/browse/state/pedal.rs`) | un switch sans maintien part à l'appui | **déjà ce qu'il faut** : une page dont les switchs n'ont pas de maintien |
| Date du geste (`crates/midi-io/src/lib.rs`) | chaque message porte son instant d'arrivée | **déjà là** ; il manque sa traduction en position dans le son |
| Boucle d'écran (`crates/namfoop/src/browse/mod.rs`) | agit jusqu'à 32 ms après le geste ([étude 3](3-expression.md)) | supportable si le geste est daté |
| Mesure (`crates/engine/src/metronome.rs`) | le son connaît le temps ; le nombre de temps est commun à tout, et la mesure du morceau (6/8, 3/4) n'est connue que de l'écran | à lui transmettre avant de caler sur la mesure |
| Accordeur (`crates/engine/src/cut.rs`) | coupe ma basse, pas le reste du mix | la boucle continue : on peut s'accorder pendant qu'elle tourne |

### Le geste, chiffré

Deux défauts à ne pas confondre : la **longueur fausse**, qui s'entend à chaque tour, et la **reprise en retard**, qui
s'entend une fois, quand la boucle se met à jouer. Tirage au hasard de 200 000 gestes **[calculé]**.

| Le geste part… | Longueur fausse, médiane / 95 % | Reprise en retard, médiane / 95 % |
|---|---|---|
| au lever, traité par l'écran | 50 / 134 ms | 181 / 258 ms |
| au lever, **daté de l'appui** | 0,4 / 1 ms | 180 / 258 ms |
| à l'appui, traité par l'écran | 9 / 24 ms | 15 / 29 ms |
| **à l'appui, daté** | **0,4 / 1 ms** | **15 / 29 ms** |
| à l'appui, daté, par le chemin direct de l'étude 3 | 0,4 / 1 ms | 1 / 3 ms |

Hypothèses : un pied qui se lève en 80 à 250 ms **[supposé]**, un écran qui répond en 0 à 31 ms (étude 3), un son par blocs de 64 à 48 kHz.
Le pied lui-même n'est pas compté.

- **Dater corrige la longueur, pas la reprise.** namfoop garde en permanence les deux dernières secondes : il peut donc commencer
  une boucle dans le passé. Il ne peut pas faire entendre dans le passé.
- **C'est pourquoi le maintien est à bannir** là où l'appui s'entend aussitôt : fermer la boucle, la relancer, l'arrêter. Changer
  de son ou annuler une couche peut attendre le lever.
- **Le chemin direct est un confort, pas un préalable.** Sans lui, il manque 15 ms à la première note, une seule fois.

### Rester avec une horloge, mesuré

Le vrai arbitre de tempo de namfoop, nourri d'une horloge qui tremble de 1,5 ms (la gigue mesurée dans
`crates/midi-io/CLAUDE.md`). 300 tirages à 92, 120 et 142 BPM, 8 pour la dernière ligne ; ce résultat ne dépend pas de la machine
**[mesuré, prototype]**.

| La longueur de la boucle vient… | Glissement par minute, boucle de 4 mesures : médiane / 95 % |
|---|---|
| du tempo affiché | 42 à 65 ms / **65 à 169 ms** |
| du comptage des tops, puis la boucle tourne seule | 2 à 4 ms / 7 à 11 ms |
| du comptage, **et chaque tour repart du bon top** | ne s'accumule pas ; 2 ms au pire à chaque tour |

- **Ne jamais calculer une boucle depuis le tempo affiché.** Il est arrondi exprès, pour que le delay ne vibre pas ; après deux minutes,
  l'écart s'entend.
- **Repartir du bon top à chaque tour**, comme le clic le fait déjà ([ADR 0008](../adr/0008-tempo-et-divisions.md)).
- **Si le tempo change franchement**, la boucle garde sa longueur et l'écran dit qu'elle n'est plus calée. L'étirer
  est un autre métier.
- **Sans MIDI, une boucle fermée au pied glisse toujours** face à une boîte à rythmes : 20 ms d'erreur du pied font 100 ms après cinq tours
  **[calculé]**. Avec une boîte à rythmes, l'horloge est donc nécessaire.

### Le raccord, le niveau, le coût

| Point | Résultat | Statut |
|---|---|---|
| Raccord sans fondu, note tenue | un clic aussi fort que la note | mesuré |
| Raccord en fondu de 10 ms | bruit aigu à −51 dB, creux de 1,2 dB au pire | mesuré |
| Couches ajoutées | 2 couches : crête +6 dB, niveau moyen +3 dB ; 4 couches : +12 et +6 | mesuré, basse synthétique |
| Superposer sans compensation | la couche arrive 6,35 ms en retard, l'aller-retour mesuré sur la MTK à 64 | calculé |
| Coût, une boucle mono | 0,2 µs par bloc de 1 333 µs, soit 0,02 % | mesuré |
| Coût, trois couches lues et une écrite, stéréo | 0,8 µs, soit 0,06 % | mesuré |
| Réserver 88 Mio d'avance | 14 ms, une fois, au démarrage | mesuré |

- Coût, raccord et couches : prototype jetable en Rust, `release`, Xeon virtuel. **Ni le vieux portable ni le Pi 5 ne sont mesurés**, mais la marge
  est immense : ce n'est pas la puissance qui limite un looper.
- **La mémoire se réserve à l'ouverture**, pages touchées, jamais pendant le jeu. Le prototype n'a pas vu d'à-coup sans cette précaution ; la règle
  du fil audio l'impose quand même.
- **Pas de perte de qualité à la superposition** : les couches s'additionnent en nombres à virgule. Le bruit de fond, lui, s'ajoute.

## 5. Les trois options

| | **A. Ma pédale, derrière namfoop** | B. Des couches dans namfoop | C. Plusieurs boucles |
|---|---|---|---|
| Ce que j'y gagne | rythmes, couches, un son différent par couche, dès aujourd'hui | un appareil de moins, le son suivant au pied, un niveau par sortie | un couplet et un refrain, le rêve à la El Ten Eleven |
| Ce qui manque | un niveau de boucle à part dans mes oreilles | une boîte à rythmes : namfoop n'a que son clic, ou une horloge MIDI externe | rien |
| Dépend de | rien | mix par sortie, latence de la carte | B, et plus de switchs |
| À apprendre | un branchement | trois switchs et un maintien | un appareil dans l'appareil |
| Verdict | **recommandée** | **après le mix, si l'envie est là** | un autre produit |

**Une boucle sans couches est écartée** : elle ne sert ni l'usage raconté, ni mieux que la pédale.

**Sur le clic de namfoop, une boucle ne glisse pas** : les deux comptent les mêmes échantillons. C'est le premier calage à faire ; l'horloge d'une
boîte à rythmes externe vient ensuite. Le clic remplace mal un vrai rythme, et c'est la meilleure raison de garder la Boss.

**Brancher la Boss** : l'entrée d'une RC-5 est prévue pour un niveau d'instrument (−20 dBu, [lu](https://www.boss.info/us/products/rc-5/)), une sortie
de carte est plus forte. Baisser la sortie jusqu'à ce que la pédale ne sature pas ; modèle de l'utilisateur à confirmer.

**Ce que B doit laisser possible** : une boucle est **une source parmi d'autres**, donc une liste et non une case unique ; une commande dit
**quelle** boucle elle vise ; la page du looper n'est pas écrite pour un nombre fixe de switchs.

## 6. Les réponses au brief

1. **La plus petite version utile ?** Enregistrer, superposer, annuler la dernière couche, jouer, arrêter. Sans les couches, elle ne sert pas.
2. **Où prend-elle le son ?** Après la chaîne et après le volume de ma pédale d'expression : la boucle garde ce que j'ai joué, et la pédale
   n'agit plus sur elle. Elle rejoint les sorties par le mix. « Moi devant » ne la baisse pas : son niveau est celui que j'ai choisi.
   Avant la chaîne, c'est l'autre usage, **« rejouer ma phrase »** pour régler un son les mains libres : une étape à part.
3. **Libre ou calée ?** **Calée dès qu'une horloge bat ou que le clic est allumé**, libre sinon, et
   l'écran le dit. La boucle ne donne jamais le tempo : c'est la boîte à rythmes qui mène. L'appui se rattache à la mesure la plus proche, même
   s'il arrive un peu après.
   namfoop ne sait où est le premier temps que si la boîte envoie **Start** ; sinon, taper le tempo une fois sur le 1 suffit.
4. **Plusieurs boucles ?** Non. À partir de deux, il faut les nommer, les choisir au pied et les doser : c'est un autre produit.
5. **Que garde-t-on ?** Rien. Pas de fichier, pas de boucle dans un morceau.
6. **Mono ou stéréo, combien de temps ?** Comme la chaîne ; deux minutes en mono, une en stéréo. Au bout, la boucle se
   ferme et joue, comme sur le Boss.

**Où passe la limite avec un studio ?** La boucle est **jouée ici, maintenant, par moi**. Dès qu'il faut un fichier, une piste ou un montage, c'est non.
« Jouer par-dessus une piste » reste donc écarté : la piste est préparée ailleurs.

**Que devient-elle au morceau suivant ?** Elle s'éteint en fondu, que le changement vienne du pied ou du séquenceur. Une boucle qui déborde sur le
morceau d'après est la panne à craindre sur scène. Un changement de **son** ne la touche pas.

### Où ranger ses gestes

**Une page « Looper », ouverte par une ligne du menu.** Elle remplace les étiquettes des switchs, comme les outils d'aujourd'hui, et ne se ferme pas
seule.

| | 4 switchs | 3 switchs combinables | Clavier | Part… |
|---|---|---|---|---|
| **Enregistrer**, puis fermer la boucle, qui joue | ① | ① | une touche | **à l'appui** |
| **Jouer / Arrêter** | ② | ② | une touche | **à l'appui** ; à trois switchs, 50 ms après **[supposé]** |
| **Son suivant** du morceau | ③ | ③ | la touche habituelle | au lever, sans gêne |
| **Retour** à Jouer, la boucle continue | ④ | ② et ③ ensemble | Échap | au lever |
| Menu | 4 tenu | par Retour | une touche | maintien |
| **Superposer** | ① pendant qu'elle joue | ① | la même | **à l'appui** |
| **Annuler la couche** | 3 tenu | 3 tenu | une touche | maintien, sans urgence |

- **① ne détruit rien.** Pendant que la boucle joue, il superpose. À l'arrêt, il commence une nouvelle prise ; l'ancienne reste
  jusqu'à ce que la nouvelle soit fermée.
- **« Son suivant » est là pour ne pas sortir** : boucler, changer de son, ajouter une couche, c'est ① ① ③ ①. C'est l'usage raconté.
- **Pas de double appui**, ni de maintien sur ① et ②.
- **À trois switchs**, ② attend un instant pour savoir si ③ vient avec lui. C'est le coût connu des combinaisons
  ([ADR 0014](../adr/0014-commandes-gestes-liaisons.md)) ; ① n'en fait pas partie, et c'est lui qui compte.
- **Un pédalier à six switchs** envoie deux messages directs, « enregistrer » et « jouer / arrêter », de partout, sans ouvrir la page.
- **Au clavier**, une touche gardée enfoncée se répète : la répétition doit être ignorée.
- **Loin de la page**, arrêter la boucle demande trois gestes : 4 tenu, la ligne Looper, ②. C'est le défaut de cette solution. Les parades : le
  morceau suivant l'arrête, et le message direct le fait en un geste.

**Écarté : la boucle rangée sous ③ comme un son**, l'idée des ateliers. ③ tenu est l'accordeur : le switch partirait au lever, soit 180 ms de trou, et
le morceau y perdrait un son. **Écarté aussi : un geste de plus dans Jouer** ; les huit sont pris, et ils servent plus souvent.

**Le mot** : « Looper » pour la fonction, en français comme en anglais, « boucle » pour ce qu'on a enregistré. « Boucleur » est rare chez les musiciens
**[supposé]**.

## 7. La suite

### Le découpage pressenti

Seulement si l'option B est retenue un jour, après l'étape 1 de l'étude 1. Rien n'attend le looper.

| | Ce que le bassiste y gagne | Crates |
|---|---|---|
| 1 | Rien d'audible : une boucle sait tourner sans clic, et un geste daté retrouve sa place dans le son (atelier) | `dsp`, `engine` |
| 2 | J'empile des couches, j'annule la dernière, je change de son entre deux, calé sur le clic si je l'allume | `namfoop`, `engine` |
| 3 | Ma boucle reste avec une boîte à rythmes en MIDI | `engine`, `namfoop` |
| 4 | *À part* : je rejoue ma phrase dans la chaîne pour régler un son les mains libres | `engine`, `namfoop` |

**Les ADR.** Le [0014](../adr/0014-commandes-gestes-liaisons.md) gagne une règle : une commande qui se joue en rythme et s'entend tout de suite ne partage
pas son switch avec un maintien. Le [0011](../adr/0011-midi-conventions-fractal.md) reçoit deux messages directs. Le
[0008](../adr/0008-tempo-et-divisions.md) dira, pour l'étape 3, que le fil audio connaît aussi la mesure du morceau. La source « boucle »
entre dans l'ADR du mix annoncé par l'étude 1.

### Les essais matériels à demander

**Sans attendre** : la Boss derrière la carte son, trois couches avec trois sons. Le niveau convient-il ? Que manque-t-il ?

Au développement, avec des versions de test :

1. **Au pied, sur l'Ampero Control** : une boucle de quatre mesures, dix fois. Tourne-t-elle juste ? La première note manque-t-elle ?
2. **Une note tenue sur le raccord**, au casque : entend-on la couture ?
3. **La page Looper en jouant** : boucler, changer de son, revenir, arrêter, sans regarder ses pieds.
4. **Une boîte à rythmes en MIDI**, dix minutes : la boucle reste-t-elle avec elle ? Envoie-t-elle Start ?
5. **Le vieux portable et le Pi 5** : la mémoire réservée au démarrage, et la charge.
6. **La latence de chaque carte**, avant de superposer.

### Ce qu'on ne fera pas

- Plusieurs boucles, des pistes, un mixeur de couches, une boucle à l'envers ou à demi-vitesse.
- Enregistrer, importer ou ranger une boucle dans un morceau.
- Étirer une boucle pour suivre un tempo.
- Une boîte à rythmes dans namfoop.

### Les décisions

| Sujet | Décision |
|---|---|
| C'est un nice to have ; le rêve ne dimensionne pas la première version | **prise** |
| L'usage à servir : des couches sur un rythme, un son différent par couche, à la maison | **posé** par l'utilisateur |
| Garder la pédale derrière namfoop, et ne rien développer pour l'instant | **prise** |
| Au morceau suivant, la boucle s'éteint ; au changement de son, elle continue | ouverte ; par défaut oui |
| « Rejouer ma phrase » pour régler un son les mains libres | ouverte ; par défaut une étape à part |

### Ce qui n'a pas pu être lu

- **sheeranloopers.com** s'ouvre, mais ses notices sont sur `cdn.inmusicbrands.com`, bloqué. D'après des
  [revendeurs](https://www.sweetwater.com/sweetcare/articles/sheeran-looper-quickstart-guide/) (extrait), le Looper + a
  deux pistes, jouables ensemble ou l'une après l'autre comme un couplet et un refrain.
- **Bloqués par le réseau** : `www.premierguitar.com`, `moderndrummer.com`, `www.ableton.com`, `www.tcelectronic.com`, `www.ehx.com`,
  `vjmedia.wpi.edu`, `sonosaurus.com`. Aucun ne changerait la recommandation.
- **Ce que devient une boucle au changement de preset** n'est pas dit par les notices de Fractal et du Quad Cortex ; pour ce dernier, les forums
  répondent. Kemper n'est connu ici que par son forum, Hotone et Electro-Harmonix par des extraits : le
  [1440](https://www.ehx.com/wp-content/uploads/2020/10/1440_manual_web_v3.pdf) arrondit la boucle à la mesure quand une horloge arrive.
