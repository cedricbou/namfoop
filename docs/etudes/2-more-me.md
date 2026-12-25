# Étude 2 · More me

**La question.** Comment un musicien s'entend-il bien, longtemps et sans danger, en recevant le mix de la
console et en y ajoutant lui-même sa basse ? S'appuie sur l'[étude 1](1-stereo-mix.md).

## 1. La recommandation

**Demander à la console un retour sans ma basse, et ajouter la mienne dans namfoop.** C'est la solution que
les musiciens recommandent, et la seule qui sonne juste sans réglage délicat. namfoop y apporte quatre choses :

- **Mon son pour mes oreilles** : le même preset que la façade, avec une EQ pour mes ears et un
  **blend** entre le son traité (*wet*) et le DI. La façade n'en sait rien.
- **Une tranche de console sur chaque entrée et chaque sortie** : de quoi sculpter le son, sans chaîne d'effets.
  Un coupe-bas et une EQ sur le retour reçu font déjà de la place à ma basse.
- **Une garde sur le retour** : si la console l'envoie soudain beaucoup plus fort, namfoop baisse aussitôt son
  volume, pas celui de ma basse, et l'affiche.
- **Un démarrage doux et un plafond** sur la sortie des oreilles.

**Une carte 2 × 2 suffit au cas A** : basse et AUX en entrée, console et ears en sortie. En mono.

**Si ma basse reste dans le retour (cas C)**, namfoop peut limiter les dégâts, pas les effacer. Le remède est
de la faire baisser d'au moins 10 dB à la console.

**namfoop ne peut pas promettre un niveau sans danger** : il ignore ce que l'ampli casque et les écouteurs en
font. Il peut promettre de ne pas dépasser le plafond choisi, et de ne pas surprendre.

## 2. Ce que je peux faire avec ma carte

| Carte | Ce que je peux faire | Ce que je ne peux pas faire | Ce qu'il faudrait |
|---|---|---|---|
| **1 × 1** | envoyer ma basse vers un petit mélangeur qui reçoit aussi l'AUX | mélanger l'AUX dans namfoop ; avoir un son à part pour mes oreilles si la sortie va aussi à la console | une entrée et une sortie de plus |
| **2 × 2** | **le cas A en entier**, en mono ; ou ma basse, un micro chant et pas d'AUX | l'AUX **et** un micro ; des ears en stéréo avec la console branchée | 3 entrées pour un micro, 3 sorties pour la stéréo |
| **4 × 4** | **le cas B** : basse, AUX et deux micros ; ears en stéréo, plus la console | un AUX stéréo avec deux micros | 5 entrées |
| **Davantage** | un retour par musicien, avec les mêmes outils | rien que la fonction limite | |

**Le cas B sur une carte 2 × 2** : brancher le micro d'ambiance à la console s'il y reste une entrée, et le
recevoir dans l'AUX.

## 3. Ce que font les autres

Statuts : **lu**, **extrait**, **mesuré**, **calculé**, **supposé** ([cadre](README.md)).

### Le même besoin, partout

- Un bassiste sur Kemper reçoit un retour « sans aucune basse » et règle ce retour contre sa basse, trois fois
  par semaine. Il lui manque **une EQ pour le casque seul**
  ([lu, forum](https://forum.kemper-amps.com/forum/thread/58295-in-ear-monitors)).
- Chez Line 6, la réponse à un guitariste dont le sondier change le son : un petit mélangeur, et demander au
  sondier de retirer sa guitare du retour. Un autre confirme : « ça marche à merveille »
  ([lu, forum](https://line6.com/support/topic/67544-in-ear-monitor-directly-from-hx-stomp-xl-not-via-front-of-house)).
- Sur Quad Cortex, un utilisateur sacrifie une rangée de chaque preset pour l'AUX, et demande de le régler
  depuis le casque ([lu, forum](https://unity.neuraldsp.com/t/monitoring-system-managed-directly-by-quad-cortex/10188)).

Trois témoignages ne font pas une statistique, mais ils décrivent la situation A mot pour mot.

### Les appareils

| Appareil | Ce qu'il fait | Statut |
|---|---|---|
| **Helix Stadium** | Le plus proche : une entrée AUX prévue pour le retour de la console, un mix **et une EQ par sortie**, dont une pour le casque | lu : [mix](https://manuals.line6.com/en/helix-stadium/v1.5/matrix-mixer), [EQ](https://manuals.line6.com/en/helix-stadium/v1.5/global-eq) |
| **Rolls PM351** | Un boîtier : retour, micro et instrument, un bouton chacun, vers le casque | [lu](https://rolls.com/product/PM351) |
| **Behringer P16-M** | 16 voies ; EQ à 3 bandes par voie, coupure d'urgence, limiteur « pour protéger les oreilles » | [lu](https://www.behringer.com/en/products/0609-AAB) |
| **Behringer P2**, **RockBoard HA 1** | Amplis de ceinture à une seule prise, mono ou stéréo : ils ne mélangent pas deux retours | P2 : [lu](https://www.behringer.com/en/products/0609-AAJ) ; HA 1 : extrait |
| **ASI 3DME** | Micros dans les écouteurs, et un limiteur gradué en **vrais décibels** : possible parce que l'appareil connaît ses écouteurs | [lu](https://www.soundonsound.com/reviews/asi-audio-3dme) |

### Bien s'entendre

- **Moins il y a de choses, moins on monte.** Un ingénieur retour et un audiologiste conseillent un mix
  réduit : soi au centre, puis ce qui donne la justesse et le temps
  ([lu](https://www.prosoundweb.com/iem-fundamentals-hearing-conservation/3/)).
- **Le grave peut manquer sans que la note disparaisse.** L'oreille reconstruit la fondamentale à partir des
  harmoniques ([lu](https://www.prosoundweb.com/keeping-it-real-psychoacoustics-in-iem-mixing/)). Une basse
  perdue se retrouve donc souvent en montant son médium. Avant l'EQ, vérifier que l'embout ferme bien :
  sinon, le grave part en premier (extrait).
- **Un seul écouteur est dangereux** : il faut jusqu'à 10 dB de plus dans l'autre (lu, même article). Se sentir
  coupé du groupe se soigne avec un micro d'ambiance, pas en retirant un écouteur.
- **Un micro d'ambiance arrive en retard, et c'est normal** : 5 m font 15 ms **[calculé]**. Ne pas chercher à
  l'aligner.
- **Le retard de namfoop est à la limite usuelle.** Shure donne 5 ms ou moins pour des in-ears (extrait) ; une
  étude trouve de 1,4 à 42 ms selon l'instrument et l'écoute
  ([extrait](https://aes2.org/publications/elibrary-page/?id=14256)). Aller-retour mesuré sur la MTK : 5,1 ms.

### La santé

| Niveau | Durée par semaine avant 100 % de la dose |
|---|---|
| 80 dB(A) | 40 h |
| 86 dB(A) | 10 h |
| 92 dB(A) | 2 h 30 |
| 98 dB(A) | 37 min |

Source : norme OMS et UIT pour l'écoute de loisir
([lu, tableau 1](https://www.itu.int/rec/T-REC-H.870-202203-I)). **3 dB de plus divisent la durée par deux.** Pour
le travail, l'institut américain NIOSH retient 85 dB(A) pendant 8 h par jour (extrait).

**Des in-ears ne protègent pas tout seuls.** Dans une étude, des musiciens passés des retours au sol aux ears
gardaient presque le même niveau, 0,6 dB de moins. Mais ils pouvaient descendre d'environ 6 dB avant d'être
gênés ([extrait](https://pubs.asha.org/doi/10.1044/1092-4388(2008/011)), repris par l'article lu ci-dessus).
Mieux s'entendre sert donc à **baisser**.

## 4. Ce que j'ai mesuré

Prototype jetable en Rust sur les filtres, le compresseur et le limiteur de `crates/dsp`, à 48 kHz. Basse et
groupe **synthétiques** : cela compare des solutions, cela ne remplace pas l'oreille.

### Ma basse en double (cas C)

La copie de la console est compressée, gonflée dans le grave, et arrive 6,6 ms après la mienne : un
aller-retour dans namfoop, plus la console (1,5 ms, supposé).

| Ce que j'essaie | Pire creux dans ma basse | Pire bosse |
|---|---|---|
| rien, copie aussi forte que la mienne | **−8,4 dB à 80 Hz** | +5,7 dB à 40 Hz |
| inverser la polarité | −4,2 dB à 160 Hz | +6,3 dB à 80 Hz |
| couper le retour sous 150 Hz | −1,7 dB à 160 Hz | +3,6 dB à 200 Hz |
| baisser la copie de 6 dB | −5,8 dB | +3,1 dB |
| **baisser la copie de 10 dB** | −3,3 dB | +2,0 dB |
| baisser la copie de 15 dB | −1,7 dB | +1,2 dB |
| retarder la mienne d'autant | aucun creux | +6,4 dB, mais 6,6 ms de retard en plus dans les doigts |

- **La polarité déplace le trou, elle ne le bouche pas.**
- **Le coupe-bas marche bien, mais il emporte la grosse caisse** : −22 dB sous 120 Hz.
- **Le niveau est le vrai remède** : chaque décibel compte, et il se demande au sondier.

Prendre la basse de la console avant namfoop, par un boîtier de direct, réduit l'écart à environ 1 ms. Le grave se
renforce alors au lieu de se creuser, et le trou passe vers 500 Hz (−6,4 dB). Mais la façade perd le son de namfoop.

### Retirer ma basse du retour

namfoop sait exactement ce qu'il envoie à la console. Il peut donc apprendre à le reconnaître et à le
soustraire, comme un téléphone retire l'écho.

| Situation | Ce qui reste de ma basse |
|---|---|
| console sans compression, moi seul | −34 dB |
| console qui compresse, moi seul | −28 dB |
| **le groupe joue avec moi** | **−10 dB** environ |

Le groupe trouble l'apprentissage, surtout la grosse caisse qui tombe avec la basse. Dix décibels sont utiles,
pour 14 µs par bloc de 64, soit 1 %. Mais c'est autant qu'un sondier obtient d'un geste, avec un risque de
dérive en plein concert. **À garder pour plus tard.** L'hypothèse du brief est donc confirmée pour un retrait
*propre*, et nuancée pour une atténuation.

### La console monte d'un coup

Retour en hausse de 12 dB pendant que je joue, plafond à −1 dBFS, garde réglée à 3 dB au-dessus du niveau habituel.

| | Plafond seul | Avec une garde sur le retour |
|---|---|---|
| ce que j'entends au total | **+6,4 dB** | +0,2 dB |
| ma basse | retenue jusqu'à 3,7 dB par le plafond | inchangée en moyenne, 2,8 dB au pire |
| délai | immédiat | l'essentiel est retenu en 19 ms |

**Un plafond seul ne protège pas d'une hausse** : il coupe les crêtes et laisse monter tout le reste. La garde
compare le retour à son niveau habituel, tolère un écart, puis retient. À +20 dB, l'entrée de la carte sature :
le niveau est tenu, le son reste sale, et namfoop doit le dire.

Sa limite : ici le groupe joue à niveau constant. Un vrai refrain monte aussi, et une marge trop courte
l'écraserait. **La marge se règle à l'oreille** ; je propose de partir de 6 dB.

## 5. Dans namfoop

### Ce que le code permet

| Besoin | Aujourd'hui | Ce qui change |
|---|---|---|
| L'AUX avec ma basse | une source par sortie (`crates/engine/src/router.rs`) | le mix de l'étude 1 |
| EQ des ears, EQ du retour, garde | filtres, gate, compresseur et limiteur existent (`crates/dsp`) | les poser sur une source ou une sortie, pas seulement dans la chaîne |
| Blend wet / DI par sortie | une sortie reçoit l'un **ou** l'autre | un dosage entre les deux, que le mix de l'étude 1 sait déjà faire |
| Démarrage doux | le son part à plein niveau à l'ouverture (`crates/engine/src/lib.rs`) | une montée, comme la rampe de l'accordeur |
| Arrêt | le flux s'arrête net (`crates/audio-io/src/alsa.rs`) | une descente avant de rendre la carte |

**Le blend ne coûte presque rien** : les deux sons existent déjà. À 100 %, j'entends le son de la façade ; à 0 %,
ma basse directe. Il a deux effets à connaître :

- **Le DI enlève aussi l'ampli et le baffle**, pas seulement la réverbe. Pour garder son ampli avec moins de
  réverbe, il faudrait doser contre le son pris juste avant chorus, delay et réverbe. C'est possible au même
  prix : une deuxième prise dans la chaîne.
- **Mélanger le DI à un son passé par un baffle peut le colorer.** À écouter avant de choisir un réglage de départ.

**Le coût** reste sous 1 % du temps disponible sur le PC de mesure, d'après les mesures de l'étude 1 et en
comptant la garde **[estimé]**. Le vieux portable et le Pi 5 restent à mesurer.

**Aucun ADR de plus.** Celui que propose l'étude 1, « Le mix appartient à la sortie », dira aussi que
chaque source et chaque sortie a sa tranche.

### La tranche, le package de base

Décision de l'utilisateur : pouvoir sculpter le son des entrées et des sorties comme sur une console.

| | Coupe-bas | Gate | EQ | Compresseur | Protection |
|---|---|---|---|---|---|
| Une entrée (AUX, micro, ambiance, clavier) | oui | oui | oui | oui | la garde |
| Une sortie (console, ears) | oui | non | oui | oui | le plafond |

- **Les mêmes réglages partout, dans un ordre fixe**, tous éteints au départ : aucun bloc à ajouter ni à déplacer.
- **Elle s'enregistre avec le branchement** ; un changement de preset n'y touche pas.
- **Ma basse garde sa chaîne.** Sa tranche est celle des sorties où elle va.
- **Des points de départ livrés** : « micro chant », « retour sans ma basse », « ears », « ambiance ».
- Gate, EQ et compresseur existent déjà pour la chaîne : rien à inventer côté son.

### Ce que namfoop peut promettre

| Il promet | Il ne promet pas |
|---|---|
| ne jamais dépasser le plafond choisi pour mes oreilles | que ce plafond soit sans danger |
| monter doucement au démarrage, au changement de branchement, au retour de la carte | éviter le claquement d'un câble ou d'un ampli allumé trop tôt |
| baisser un retour qui arrive soudain beaucoup plus fort, et le dire | protéger d'un volume trop fort toute la soirée |
| dire de combien c'est plus fort qu'au début | donner un niveau en décibels dans l'oreille |

La dernière ligne est utile et honnête : « **3 dB de plus qu'au début : la durée sans risque est divisée par deux** ».

**Jamais de remontée automatique.** Si le retour disparaît, namfoop le signale. Le monter pour compenser
préparerait une surprise au retour du son.

### Si namfoop s'arrête

Le retour passe par lui : tout se tait. Trois parades, de la plus sûre à la plus simple :

1. **Un petit mélangeur** entre namfoop et l'ampli de ceinture : AUX sur une voie, ears de namfoop sur l'autre.
   Le groupe reste audible, et l'AUX ne prend plus d'entrée de la carte. On y perd la garde, le plafond commun
   et l'EQ du retour.
2. **L'écoute directe de la carte** : le bouton Mixer de l'iTwo fait passer l'entrée sans l'ordinateur. À
   garder côté ordinateur en jeu, et à tourner en secours **[supposé, à essayer]**.
3. **Débrancher l'AUX de la carte** et le brancher sur l'ampli de ceinture. Baisser le volume avant.

## 6. Les trois options

| | A. Un mix, rien de plus | **B. Un retour soigné** | C. Une chaîne pour mes oreilles |
|---|---|---|---|
| Ce que j'y gagne | l'AUX et ma basse, dosés dans mes ears | A, plus la tranche de chaque entrée et sortie, le blend wet / DI et la garde | un preset à part pour les oreilles |
| Ce qui manque | une hausse de la console passe ; ma basse reste celle de la façade | un ampli ou une capture différents | rien |
| Coût | presque nul | moins de 1 % | la chaîne en double, à chaque changement de son aussi |
| Entretien | aucun | réglé une fois par branchement | **deux sons à tenir pour chaque morceau** |
| Verdict | **première étape** | **recommandée** | écartée tant que B n'a pas montré sa limite |

## 7. Les réponses au brief

1. **La version la plus simple, en 2 × 2 ?** Oui, elle suffit au cas A, en mono, avec un démarrage doux et un plafond.
2. **Deux sons de ma basse ?** Un seul preset, une EQ par sortie, et un blend entre le son traité et le DI.
3. **Quels traitements pour faire de la place ?** Un coupe-bas et une EQ fixes sur le retour. Un effacement quand
   je joue fait bouger le groupe à chaque note, donc risque de fatiguer **[supposé]** : pas par défaut, à essayer après.
4. **Un gain changé à la console ?** namfoop baisse un retour devenu trop fort. S'il devient trop faible, il le signale sans compenser.
5. **La sécurité des oreilles ?** Le tableau des promesses, au § 5.
6. **Si namfoop s'arrête ?** Trois parades, au § 5 ; le petit mélangeur est la seule qui agisse sans un geste.
7. **Un guide de branchement ?** Oui, attaché aux modèles de l'étude 1 : « Ears, retour sans ma basse », « Ears et
   ambiance », « Ears, retour avec ma basse », « Ears par un petit mélangeur ». Chacun montre les câbles, la
   phrase à dire au sondier et la parade.

**La phrase à dire au sondier** : « Peux-tu m'envoyer un AUX avec tout le groupe **sauf ma basse**, pris avant les
volumes de la façade ? »

**Des bains de pied au lieu des ears** : le mix, l'EQ, la garde et le plafond servent autant. Le coupe-bas du retour
aussi, mais un micro d'ambiance envoyé dans un bain de pied peut partir en larsen : à déconseiller.

**Le micro chant.** Il se règle avec la tranche de son entrée. La décision des ateliers tient : les autres entrées
n'ont pas de chaîne d'effets.

## 8. La suite

### Le découpage pressenti

| | Ce que le bassiste y gagne | Crates |
|---|---|---|
| 1 | Mes oreilles sont ménagées : montée douce, plafond par sortie, descente à l'arrêt | `engine`, `audio-io` |
| 2 | L'AUX et ma basse, dosés dans mes ears (étapes 1 et 2 de l'étude 1) | `engine`, `model` |
| 3 | La tranche des sorties : une EQ pour mes ears, que la façade n'entend pas | `engine`, `model` |
| 4 | La tranche des entrées : un retour qui laisse la place à ma basse, un micro chant propre | `engine`, `model` |
| 5 | Un retour soudain trop fort est baissé aussitôt, et je le vois | `dsp`, `engine` |
| 6 | Le blend entre mon son traité et le DI, dans mes oreilles seulement | `engine`, `namfoop` |
| 7 | Un guide par situation : câbles, phrase au sondier, parade | `namfoop`, `model` |

### Les essais matériels à demander

1. **iTwo, cas A** : AUX en entrée 2, ears en sortie 2. Vérifier d'abord le 48 V : coupé si l'AUX arrive en XLR.
2. **iTwo, bouton Mixer** : fait-il passer l'AUX quand namfoop est arrêté, et dans quelle sortie ?
3. **Arrêter namfoop, puis débrancher la carte**, ears posés sur la table : silence, claquement ou bruit ?
4. **Le vrai retard de la copie**, avec la console du groupe.
5. **La garde** sur un enregistrement du groupe, couplets et refrains : quelle marge ne s'entend pas ?
6. **À l'oreille, à bas volume** : EQ des ears et blend wet / DI, sur une répétition entière.

### Ce qu'on ne fera pas

- Annoncer un niveau « sans danger », ou des décibels dans l'oreille.
- Remonter seul un retour trop faible.
- Retirer automatiquement ma basse du retour, tant que le groupe la ramène à 10 dB.
- Un second preset à tenir pour les oreilles.

### Les décisions

| Sujet | Décision |
|---|---|
| Une tranche de base sur les entrées et les sorties, plus simple qu'une chaîne d'effets | **prise** : nécessaire |
| Un blend entre le son traité et le DI, plutôt qu'un réglage « en retrait » | **prise** pour le principe |
| L'autre côté du blend : le DI brut, ou mon son sans réverbe, delay ni chorus | ouverte ; par défaut le DI brut |
| Le retour arrive soudain beaucoup plus fort : namfoop baisse-t-il son volume tout seul ? | ouverte ; par défaut oui, avec un réglage pour l'éteindre |

### Ce qui n'a pas pu être lu

L'étude sur les niveaux d'écoute et celle sur le retard n'ont été vues que par leurs résumés, dans des résultats
de recherche. TalkBass
refuse les lecteurs automatiques. La fiche du HA 1 n'est vue que chez des revendeurs. La page du NIOSH refuse
l'accès ; la norme OMS et UIT, lue, donne la même règle des 3 dB.
