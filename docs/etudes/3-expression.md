# Étude 3 · Pédale d'expression

**La question.** Comment une pédale fait-elle vivre un son sans clic, sans surprise au changement de son,
et sans configuration pénible ? S'appuie sur les études [1](1-stereo-mix.md) et [2](2-more-me.md).

## 1. La recommandation

**Comme sur le Quad Cortex, avec un volume prêt d'avance.** Sans rien configurer, la pédale est le volume de ma basse. Un
preset peut la prendre pour un ou plusieurs de ses réglages. C'est l'option B du § 5, livrée par étapes utiles seules.
Le Quad Cortex est la référence choisie par l'utilisateur, pour rester facile à utiliser.

- **Je bouge ma pédale, namfoop la reconnaît.** Je choisis ce qu'elle tient ; chaque réglage a sa valeur **talon** et
  sa valeur **pointe**. Rien d'autre à régler.
- **Le son suit toujours le pied.** Au changement de son, la pédale donne la valeur de là où elle est.
- **Pédale muette, valeur enregistrée.** Tant que namfoop n'a rien reçu d'elle, le réglage garde sa valeur. Un son ne
  démarre donc jamais coupé à cause d'une pédale absente.
- **Bouger la pédale ne marque jamais « modifié ».** Changer ce qu'elle tient, son talon ou sa pointe, oui.
- **L'affectation vit avec ce qu'elle vise** : dans le preset pour un réglage du preset, dans le branchement pour un
  niveau du mix.
- **Elle peut régler « plus de moi »**, dans des bornes choisies.
- **128 positions suffisent**, à condition de lisser.

**Le verrou est plus petit que prévu pour le volume.** Il se pose à la sortie de la chaîne et ne reconstruit rien : la
pédale de volume peut arriver **avant** les réglages d'effet vivants. Elle demande seulement que sa position rejoigne le son
sans passer par la boucle d'écran, qui la livre par paquets toutes les 31 ms (§ 4).

## 2. Ce que je peux faire avec ma carte

La pédale arrive en MIDI : elle ne prend aucune prise de la carte.

| Carte | Ce que la pédale peut tenir | Ce qu'elle ne peut pas |
|---|---|---|
| **1 × 1** | le volume de ma basse, un réglage du preset | régler mes oreilles à part de la façade |
| **2 × 2** | les mêmes, plus « plus de moi » ou le blend traité / DI si la sortie 2 va à mes oreilles | un niveau par oreille : le retour est mono |
| **4 × 4** | les mêmes, sur un retour stéréo | rien que la fonction limite |
| **Davantage** | les mêmes, sur le retour de mon choix | rien que la fonction limite |

Il faut une **entrée MIDI** : l'USB d'un pédalier suffit.

## 3. Ce que font les autres

Statuts : **lu**, **extrait**, **mesuré**, **calculé**, **supposé** ([cadre](README.md)).

### Les pédaliers

| Appareil | Ce qu'il fait | Statut |
|---|---|---|
| **Quad Cortex** | Presque tout réglage, avec un minimum et un maximum ; on les croise pour inverser. **Au chargement d'un preset, la position actuelle de la pédale est gardée**, elle ne s'enregistre pas. Un réglage tenu par la pédale sort des scènes. Calibration commune à tous les presets | [lu](https://neuraldsp.com/manual/quad-cortex) |
| | Une pédale déplace plusieurs réglages à la fois | extrait ([notice 3.1](https://downloads.neuraldsp.com/file/quad-cortex/Quad%20Cortex%20User%20Manual%20v3.1.0.pdf)) |
| | Pas de volume commun à tous les presets en 2023 : un utilisateur le demande, on lui répond de poser un bloc volume dans chaque preset. La notice lue n'en décrit pas | [lu, forum](https://unity.neuraldsp.com/t/volume-pedal-for-all-presets/12410) |
| **Helix Stadium** | Valeurs talon et pointe, apprentissage en bougeant la pédale, ou un CC. Ajouter un bloc wah ou volume l'affecte tout seul | [lu](https://manuals.line6.com/en/helix-stadium/v1.5/bypass-and-controller-assign) |
| | Position **par preset** (défaut) ou **globale**, conseillée pour un volume ou un wah | [lu](https://manuals.line6.com/en/helix-stadium/v1.5/global-settings) |
| **Fractal** | Le plus complet : minimum, maximum, courbe, lissage (environ 5 ms conseillés pour une pédale), effet qui s'allume quand la pédale bouge | [lu, p. 58 à 60](https://www.fractalaudio.com/downloads/manuals/axe-fx-3/Axe-Fx-III-Owners-Manual.pdf) |
| | Un volume global se règle **hors des presets**, à l'entrée (la saturation change) ou à la sortie (les queues suivent) | lu, même manuel, p. 13 |
| | **Une pédale MIDI vaut 0 tant qu'elle n'a rien envoyé** ; une valeur de départ évite un preset « bloqué » en silence | lu, même manuel, p. 63 et 79 |
| **Kemper** | Une pédale de *morphing* déplace plusieurs réglages à la fois ; elle ne peut pas être aussi la pédale de volume | [lu, forum](https://forum.kemper-amps.com/forum/thread/51930-control-the-volume-pedal-with-morph/) |
| **Darkglass Anagram** | Début et fin par affectation ; la pédale a son CC, le 89, modifiable | [lu](https://api.darkglass.com/static/Anagram-Manual.pdf) |
| **Boss EV-1-WL** | Pédale qui envoie elle-même du MIDI : un CC de 0 à 127, quatre courbes | [lu](https://www.boss.info/us/products/ev-1-wl/) |
| **Hotone Ampero Control** | Quatre CC au plus par pédale, minimum et maximum, sept courbes. Calibration : switch 4 tenu à l'allumage | extrait ([notice](https://www.manualslib.com/manual/2464062/Hotone-Ampero-Control.html?page=7), [guide](https://manualmachine.com/hotone/amperocontrol/27303218-user-guide)) |

**La panne que tout le monde connaît : le silence après un changement de son.** Des utilisateurs du
[Quad Cortex](https://unity.neuraldsp.com/t/volume-mutes-after-changing-preset/12135) et du
[Helix Stadium](https://line6.com/support/topic/71029-snapshots-don%E2%80%99t-honor-volume-pedal-position%E2%80%A6) la
décrivent dans les mêmes termes : plus de son, jusqu'à ce qu'on bouge la pédale (lu, forums). C'est elle que namfoop doit
rendre impossible.

**Ce qu'on reprend du Quad Cortex** : talon et pointe par réglage, plusieurs réglages d'un geste, position gardée au
changement de son, calibration faite une fois. **Ce qu'on fait autrement** : un volume sans bloc à poser, comme Fractal, et
la valeur enregistrée tant que la pédale n'a rien envoyé.

### Les domaines voisins

- **Trois façons de reprendre une valeur** sur une surface de contrôle : sauter, attendre le croisement, ou bouger
  d'autant. MainStage les propose toutes ([lu](https://support.apple.com/en-me/guide/mainstage/mstg539c021a/mac)) ;
  Ableton aussi le croisement et une mise à l'échelle ([extrait](https://www.ableton.com/live-manual/12/midi-and-key-remote-control/)).
- **Attendre le croisement convient à la main, pas au pied.** Le musicien ne voit pas où est la valeur : une pédale qui
  « ne répond pas » passe pour une panne **[supposé]**.
- **Le bruit de crans.** Des utilisateurs de synthétiseurs l'entendent sur un filtre résonant, même en 14 bits
  ([extrait](https://forum.moogmusic.com/t/14-bit-zipper-just-as-bad-as-7-bit-filter-sweep/9804)). Le remède est le
  lissage à l'arrivée, plus que la résolution.

### Le câblage

- **Aucun standard.** Le curseur est le plus souvent sur la pointe du jack, l'inverse existe
  ([extrait](https://missionengineering.com/understanding-expression-pedals/)). Le Helix a un réglage de
  polarité ; la [Boss EV-30](https://www.boss.info/us/products/ev-30/) a un interrupteur (lu).
- **Une Boss FV-500 demande une vérification.** Sa notice la destine à la prise EV-5 de Roland et Boss, et prévient que la
  brancher **ailleurs peut abîmer l'appareil** ([lu](https://static.roland.com/assets/media/pdf/FV-500L_eng06_W.pdf)). Des
  utilisateurs s'en servent avec d'autres marques, parfois en croisant deux fils du câble
  ([extrait](https://forum.fractalaudio.com/threads/ax-fx-iii-fc-12-boss-fv-500l-expression-pedal.151376/)).
- **Sur cette pédale, la molette MINIMUM VOLUME se met à zéro** avant de calibrer (lu, même notice).
- **La calibration se fait dans le pédalier** quand il sait la faire. namfoop rattrape le reste.

## 4. Dans namfoop

### Ce que le code fait d'un geste continu

| Endroit | Aujourd'hui | Conséquence |
|---|---|---|
| Lecture MIDI (`crates/midi-io/src/seq.rs`) | un fil à part, réveillé à chaque message | rapide ; rien à changer |
| Boucle d'écran (`crates/namfoop/src/browse/mod.rs`) | vide la file, puis attend une touche 30 ms, puis dessine | **c'est elle qui hache le geste** |
| `run` (`crates/namfoop/src/live.rs`) | même principe, attente de 20 ms | idem |
| Volume du preset (`crates/dsp/src/gain.rs`) | vivant, rampe de 20 ms | le modèle à suivre |
| Réglage d'effet | reconstruit la chaîne | impossible à tenir au pied |
| « Modifié » (`crates/namfoop/src/browse/state/quit.rs`) | compare la chaîne jouée à celle enregistrée | la valeur de la pédale ne doit pas entrer dans la chaîne |

### Le retard, mesuré

Vrai `namfoop browse`, carte et port MIDI simulés, un CC toutes les 10 ms pendant 20 s, sur un Xeon à 2,3 GHz.
**Ni le vieux portable ni le Pi 5 ne sont mesurés** ; un dessin plus lent allongerait ces chiffres.

| | Retard médian | 95 % sous | Pire | Écart entre deux livraisons |
|---|---|---|---|---|
| écran 111 × 30 | 16 ms | 30 ms | 32 ms | 30 ms |
| écran 200 × 50, touches pressées ou non | 16 ms | 30 ms | 32 ms | **31 ms** |

Trois valeurs arrivent donc d'un coup, une trentaine de fois par seconde.

### Ce que cela donne à l'oreille, calculé

Prototype jetable : une note tenue, un geste du talon à la pointe en 0,2 s, comparé au même geste parfait. **Plus l'écart
est bas, plus c'est lisse.** Le volume va de −40 à 0 dB, le filtre de 300 à 3 000 Hz, avec résonance.

| Chemin | Volume : écart | Filtre : écart | Bruit aigu ajouté au volume | Retard total |
|---|---|---|---|---|
| boucle d'écran, sans lissage | −23 dB | −15 dB | **−52 dB** | 19 ms |
| boucle d'écran, rampe de 20 ms | −28 dB | −20 dB | −103 dB | 30 ms |
| boucle d'écran, rampe de 40 ms | −30 dB | −27 dB | −113 dB | 41 à 47 ms |
| direct, sans lissage | −34 dB | −26 dB | **−55 dB** | 5 ms |
| **direct, rampe de 20 ms** | **−37 dB** | **−32 dB** | −120 dB | **19 à 23 ms** |
| direct, rampe de 20 ms, 14 bits | −37 dB | −32 dB | −120 dB | 19 à 22 ms |

- **Le lissage supprime les crans** ; le chemin direct rend le geste fidèle. Il faut les deux.
- **Le 14 bits n'apporte rien à un geste rapide.** Sur un geste lent (1 s), il gagne 11 dB sur le volume et 15 sur le
  filtre, là où l'écart est déjà de −47 et −39 dB. Un pas de CC vaut 0,3 dB, ou 1,8 % de la fréquence. À rouvrir
  seulement si l'oreille entend des crans.
- **Un filtre vivant ne coûte presque rien** : 214 ns par bloc de 64 au lieu de 189, coefficients refaits tous les
  16 échantillons **[mesuré, même machine]**.
- Hypothèses : un CC toutes les 10 ms, une boucle à 33 ms, et ni le câble ni la carte son dans le retard total.
- Ces écarts comparent des solutions. Ils ne disent pas ce qu'un bassiste entend en jouant.

### Le chemin direct, sans casser la règle

L'[ADR 0007](../adr/0007-parametres-vivants.md) veut **un seul écrivain par case**, et c'est l'écran. On garde la règle avec
**deux cases** :

1. **la position** de la pédale, écrite par le fil MIDI seul ;
2. **le réglage** (valeur enregistrée, talon, pointe), écrit par l'écran seul.

Le son lit les deux une fois par bloc et fait la conversion. C'est déjà ainsi que l'horloge MIDI rejoint le clic. Un écran
occupé à charger ou à dessiner ne fige donc pas la pédale. Le fil MIDI doit seulement savoir quel appareil, quel canal et quel
CC est « la pédale » ; il ne sait pas ce qu'elle règle.

**Un futur HAT n'aura qu'à écrire la même position.** Rien de plus n'est à prévoir.

### Ce que les réglages vivants doivent apporter au minimum

La story « Entendre un réglage au moment où on le tourne » n'a pas besoin d'être finie pour la pédale :

| Réglages | Pour la pédale | Remarque |
|---|---|---|
| volume de ma basse, niveaux du mix | **ne dépendent pas d'elle** | hors de la chaîne |
| dose d'un effet, gain, niveau d'une branche, réinjection | **le premier lot** | la rampe existante suffit |
| fréquence, gain et largeur d'un filtre | **le deuxième lot** | recalcul tous les 16 échantillons |
| temps d'un delay | **à exclure** | chaque changement achève d'un coup le fondu en cours : un geste continu ferait des clics |
| allumer, éteindre un bloc ; durée d'une réverbe | plus tard | rien ne l'exige |

Quatre pièges relevés dans le code :

- **Une case par chaîne, pas une case pour toutes.** L'ADR 0007 partage la case du volume entre toutes les chaînes. La « dose
  du delay » n'existe pas dans tous les presets : la case doit naître avec la chaîne. **Amendement à proposer.**
- **Le niveau « match » se mesure à la construction.** Il doit se faire avec la valeur **enregistrée**. Sinon, une chaîne
  rebâtie pédale au talon remonterait le volume que le pied vient de baisser.
- **Une queue garde sa valeur.** Quand je change de son, la réverbe quittée ne doit pas suivre le pied, occupé à autre
  chose. Le gel qui existe pour le tempo sert aussi à cela.
- **La durée annoncée d'une queue dépend de la dose.** Elle doit suivre la valeur jouée, sinon la queue se coupe trop tôt.

## 5. Les trois options

| | A. Une pédale de volume | **B. Des réglages au choix, comme le Quad Cortex** | C. Des modulations complètes |
|---|---|---|---|
| Ce que j'y gagne | le volume de ma basse, partout, sans rien régler | A, plus un ou plusieurs réglages du preset, ou un niveau du mix, talon et pointe | B, plus des courbes, un effet qui s'allume seul, d'autres sources qu'une pédale |
| Ce qui manque | filtre, dose d'effet, « plus de moi » | dessiner sa réponse | rien |
| Dépend de | rien | réglages vivants ; mix de l'étude 1 | B |
| À apprendre | rien | choisir une ligne, deux valeurs | un écran de plus par réglage |
| Verdict | **première étape** | **recommandée** | si l'usage le réclame |

Le fichier du preset écrit les affectations comme une **liste**, un réglage par ligne.

## 6. Les réponses au brief

1. **Que pilote-t-elle d'abord ?** Le volume de **ma basse** : talon, silence ; pointe, volume normal. Il agit après la chaîne
   et ses queues, et **sur le son traité comme sur le direct**, sinon le DI continuerait d'arriver à la console pédale au
   talon. Il ne monte jamais au-dessus du volume réglé, et ne touche ni l'AUX ni le clic.
2. **Où vit l'affectation ?** Avec ce qu'elle vise. **Un seul propriétaire à la fois** : le preset s'il s'en sert, sinon le
   branchement, sinon le volume. En attendant les branchements, le choix commun vit dans les réglages. Dans un preset, elle
   peut tenir plusieurs réglages.

   | La pédale tient… | Enregistré avec | Changer talon ou pointe marque |
   |---|---|---|
   | un réglage d'effet, le niveau d'une branche | le preset | le preset |
   | « plus de moi », le blend traité / DI, l'intensité de « Moi devant » | le branchement | le mix |
   | le volume de ma basse | rien à enregistrer | rien |

   **Enregistrer un preset n'enregistre pas la position du pied.** La valeur enregistrée reste celle qu'on a réglée sans pédale.
3. **Au changement de son ?** On suit la pédale, et le fondu entre les deux sons cache l'écart. **Ce que la pédale lâche
   revient à sa valeur enregistrée**, en glissant sur environ 200 ms **[supposé, à régler à l'oreille]** ; ce qu'elle prend la
   rejoint de même. À savoir : pédale de volume au talon, passer à un preset où elle tient un filtre **fait revenir le son**.
   Pour se couper sûrement, l'accordeur reste le bon geste.
4. **Courbe, zone morte, calibration ?** Pas de courbe à choisir : chaque réglage suit son unité (décibels, octaves, pour
   cent), et le volume s'éteint tout en bas. Les deux positions extrêmes de chaque côté comptent comme le bout
   **[supposé]**. À la déclaration, on balance la pédale du talon à la pointe : namfoop retient l'appareil, le CC, les
   bouts et le sens. **CC 11 par défaut**, le numéro d'expression, celui de la première pédale du pédalier MFC-101 de
   Fractal (lu, p. 13).
5. **Un wah, une bascule en bout de course ?** Le filtre d'abord : une cloche ou un passe-bas résonant tenu au pied s'en
   approche. Un vrai wah, qui s'efface au talon, vient en dernier. L'interrupteur sous la pointe est un switch comme un autre.
6. **128 pas suffisent-ils ?** Oui, avec la rampe de 20 ms.
7. **« Plus de moi » ?** Oui. **Talon : le niveau de mon mix ; pointe : 6 dB de plus**, par défaut, sous le plafond de mes
   oreilles. Le talon ne coupe pas : on ne se perd pas dans ses oreilles par un geste du pied.

**L'intensité de « Moi devant »** est possible par le même chemin, mais c'est un réglage de début de set : aucune raison d'y
mettre le pied en premier.

**Mono et stéréo.** L'affectation nomme l'effet et le réglage, jamais une version. Passer un effet de mono à stéréo la garde ;
les deux côtés lisent la même position et la même rampe, donc l'image ne bouge pas.

**Pédale débranchée.** namfoop voit partir un appareil USB : le réglage revient en glissant à sa valeur enregistrée. Il ne
voit pas une pédale retirée **du pédalier**, qui peut même envoyer n'importe quoi. D'où une ligne du menu, **« Ignorer la
pédale »**, qui rend toutes les valeurs enregistrées.

**Régler à la main ce que la pédale tient.** La ligne propose talon et pointe au lieu de − +, et l'on entend la valeur que l'on règle.

## 7. La suite

### Le découpage pressenti

| | Ce que le bassiste y gagne | Crates |
|---|---|---|
| 1 | Rien d'audible : la position d'une pédale rejoint le son sans attendre l'écran (atelier) | `midi-io`, `engine` |
| 2 | Je bouge ma pédale, elle devient mon volume | `namfoop`, `model` |
| 3 | J'entends la dose, le gain et le filtre pendant que je les tourne | `dsp`, `namfoop` |
| 4 | Un preset donne ma pédale à un ou plusieurs de ses réglages, avec talon et pointe | `dsp`, `namfoop` |
| 5 | « Plus de moi » et le blend traité / DI au pied | `engine`, `model` |
| 6 | Un wah qui s'efface au talon | `dsp` |

**Les étapes 1 et 2 ne dépendent de rien** et passent avant le mix. L'étape 5 attend le mix de l'étude 1 et l'AUX de l'étude 2.

**Les ADR.** Le 0007 reçoit deux compléments : la position d'une pédale a sa case, écrite par le fil MIDI, et un réglage
d'effet a une case par chaîne. Le [0014](../adr/0014-commandes-gestes-liaisons.md) gagne une phrase : une pédale est **tenue
par une place**, elle ne déclenche pas une commande. Le [0011](../adr/0011-midi-conventions-fractal.md) reçoit le CC 11.

### Les essais matériels à demander

Au développement, avec des versions de test, chez soi :

1. **La Boss FV-500L de l'utilisateur** (modèle à confirmer sous la pédale) : demander à Hotone si la prise EXP de l'Ampero
   Control l'accepte, avant de brancher.
2. **La même sur l'Ampero Control**, câble TRS, MINIMUM VOLUME à zéro, calibrée, puis `namfoop midi` : va-t-elle de 0 à 127, dans le bon sens, sans
   trembler pied posé ? À quel rythme envoie-t-elle ?
3. **La même en USB, puis en DIN** par l'iTwo, avec l'horloge d'Ableton : le tempo reste-t-il stable ?
4. **Débrancher la pédale du pédalier** : que reçoit namfoop ?
5. **Au casque, une note tenue** : volume lent, volume rapide, puis filtre résonant. Entend-on des crans, ou un retard ?
6. **Le retard sur le vieux portable et le Pi 5**, écran chargé.
7. **En jouant** : changer de son pédale à mi-course.

### Ce qu'on ne fera pas

- Attendre le croisement, ni enregistrer la position du pied dans un preset.
- Tenir le temps d'un delay au pied.
- Une courbe à dessiner, ni un second étage de calibration quand le pédalier en a un.
- Concevoir la prise du HAT.

### Les décisions

| Sujet | Décision |
|---|---|
| La pédale arrive en MIDI ; chacun a son matériel ; un HAT reste possible | **prise** |
| Une pédale reste attachée à une place, menu ouvert ou fermé | **prise**, ateliers UX |
| Sans réglage, la pédale est le volume de ma basse, silence au talon, traité et direct ensemble | **prise** |
| Au changement de son, on suit le pied | **prise** |
| Le Quad Cortex sert de référence, pour rester facile à utiliser | **prise** |
| « Plus de moi » : du niveau de mon mix à 6 dB de plus, jamais coupé | ouverte ; par défaut oui |
| Plusieurs réglages à la fois dans un preset | **prise**, par la référence au Quad Cortex |

### Ce qui n'a pas pu être lu

Le site de Hotone (`www.hotone.com`) répond, mais sa page de téléchargement n'affiche aucune notice : ce qui concerne
l'Ampero Control vient d'extraits de copies, sur `www.manualslib.com` et `manualmachine.com`. Les sites d'Ableton, de Moog et
de Mission Engineering sont bloqués par le réseau. **Rien n'établit que la pédale Boss de l'utilisateur marche sur l'Ampero
Control** : c'est l'essai 1. Le comportement des appareils Boss et Hotone au changement de preset n'a pas été trouvé.
