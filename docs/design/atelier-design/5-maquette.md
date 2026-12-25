# La chaîne : la corde, la tranche, la carte et le contrôle

Maquette à manipuler : [`5-horizon.html`](5-horizon.html) ; l'adresse suivie de `#controle` ou `#long` ouvre un état. Les raisons sont
dans l'[étude](5-paralleles.md), les pièces dans le [socle](socle.md). La basse et les niveaux y sont simulés.

## 1. Ce qui est validé par l'utilisateur

- **La corde** va de gauche à droite, sans jamais revenir au début. Une branche sans effet est une corde nue, sans texte.
- **La tranche** : au repos, l'horizon est une bande fine, comme la tranche du boîtier de CD. Deux à quatre couches, l'aigu en haut, le
  grave en bas, la fréquence écrite à chaque coupure. On la touche pour ouvrir le paysage et tirer les lignes.
- **Ajouter une bande** la crée vide ; seule une bande vide se retire, pour ne jamais perdre un effet.
- **Le nom de la bande** reste au bord gauche quand la chaîne défile.
- **La carte** : la même chaîne en petit, seulement si elle dépasse l'écran. Toucher saute à l'effet, glisser fait défiler. Elle sert
  à se repérer ; elle n'a pas à se lire à deux mètres.
- **Glisser la chaîne ne déplace jamais un effet.** Sur l'Anagram, un essai raconte des déplacements involontaires en faisant
  défiler ([Guitar World](https://www.guitarworld.com/gear/multi-effect-pedals/darkglass-anagram-review), lu, un auteur).

## 2. Le contrôle des niveaux (validé)

**Le besoin** [rapporté] : des vumètres de niveau et de compression pour régler un seuil, un gain, une saturation ; rien
de cela en jeu, sauf un contrôle rapide en cas de doute.

**Ailleurs** : le Fractal FM3 a une vue des niveaux de chaque bloc, à part (lu, manuel). Chez Neural DSP, une demande décrit la même
chose : niveaux verticaux entre les blocs, affichés à la demande, alerte de saturation toujours là
([fil](https://unity.neuraldsp.com/t/mode-for-monitoring-input-and-output-levels-for-each-block/3817), lu). Deux réponses y tempèrent : dans la
chaîne, rien ne sature vraiment ; ce qui compte est l'entrée, la sortie et ce que retiennent compresseur et gate.

| Règle | Pourquoi |
|---|---|
| **Un seul bouton, Contrôle** (touche V), ajoute les mesures ; rien ne bouge de place dans la chaîne | on garde ses repères ; en jeu, l'écran reste calme |
| **La bordure du bloc s'allume** : sur le bord droit, le niveau qui sort de l'effet monte, en doré ; le bloc garde son plastique et ses planètes | une lumière dans tout le bloc a été essayée : trop vive. Sur le bord, c'est « beaucoup plus élégant » |
| **Sur le bord gauche** du gate, du comp et du limiteur, ce qu'ils retiennent descend du haut, en bleu comme le repère du seuil | monter ou descendre, droite ou gauche : la couleur n'est pas seule à le dire. Pas de chiffre sur le bloc : la barre suffit, le panneau donne la valeur |
| **La lune** : un point doré tourne sur l'anneau du seuil avec ta basse. Quand elle dépasse la valeur, l'effet agit | le seuil se règle en jouant, sans changer l'anneau, qui porte toujours la valeur |
| **Le seuil se tire aussi sur le vumètre d'entrée**, dans le panneau de l'effet | la bordure donne l'allure, le panneau donne la précision |
| **Le maximum reste marqué** jusqu'à « À zéro » | les deux mains sont sur la basse : on joue, puis on regarde |
| **« ✕ Entrée saturée » s'affiche même sans contrôle** | c'est la seule saturation que rien ne rattrape ensuite |
| **Les mesures ne s'animent que pendant le contrôle** | aucune animation permanente. Mesuré dans un navigateur de bureau : 0,3 % du temps au repos, 10 % en contrôle ; à mesurer sur Raspberry Pi |

**Les blocs sont debout**, planètes empilées, comme dans [`3-chaine.html`](3-chaine.html). Debout, un bloc est déjà un vumètre, et treize effets tiennent
sur 1024 points de large. Le prix est la hauteur : une branche vide prend moins de place, et les planètes se rangent en triangle
quand quatre rangs doivent tenir sur un écran bas.

**Acquis dans namfoop** (lu dans `crates/dsp/src/meter.rs` et `crates/engine/src/meters.rs`) : le niveau après chaque bloc et chaque branche, ce que
retiennent le compresseur, le gate et le limiteur, l'entrée, la sortie et le compte des saturations.

**À étudier** : le niveau à l'entrée d'une bande, juste après la coupure ; la lune compare une crête au seuil, alors que le
compresseur suit sa propre mesure du niveau ; entendre le seuil **pendant** qu'on le tire, car la chaîne se reconstruit à chaque changement.

## 3. Les six gestes de répétition (principe validé)

L'utilisateur retient surtout le « + » qui apparaît quand on touche une branche : on voit où l'on ajoute, et c'est facile.

Compté sur la maquette, au doigt comme à la souris, quand l'effet est visible. La référence est dans l'[étude](5-paralleles.md), § 4.

| Geste | Actions | Comment |
|---|---|---|
| Ajouter un effet **en parallèle** | 3 | l'effet, « + En parallèle », le nouvel effet |
| Changer un effet | 2, ou 3 hors de sa famille | l'effet, ▶ ; ou « Remplacer » et la réserve, qui reste ouverte pour en essayer plusieurs |
| Changer un réglage | 2 | l'effet, tourner la planète |
| Modifier l'EQ | 2 | l'EQ, tourner la planète |
| Ajouter un EQ | 2 ou 3 | toucher la corde nue, l'EQ ; ou l'effet, « + Après », l'EQ |
| Ajouter un compresseur | 2 ou 3 | de même |

- **La réserve** montre tous les effets d'un coup, en quatre familles : dynamique, grain, timbre, espace. Un « + » sur la corde dit où l'effet ira.
- **Annuler** défait chaque geste, en une action, sans question avant. C'est ce qui permet d'oser en répétition.
- **« Corde nue »** ajoute une voie sans effet, pour mélanger le son direct.
- **Retirer le dernier effet d'une voie retire la voie** ; une bande, elle, reste. Au plus quatre voies et deux étages.
- **Déplacer** (proposé) : au doigt, maintenir le bloc un instant puis le glisser ; à la souris, le glisser tout de suite. Les places
  possibles s'allument, rondes sur la corde, carrées sous un effet pour jouer en parallèle ; la plus proche grossit et se nomme (« Après EQ »).
  Rien ne change avant de lâcher ; lâcher sur sa place d'origine, ou Échap, renonce. Défiler ne déplace jamais rien : c'est le reproche fait à l'Anagram.
  Sans glisser : « Déplacer », puis toucher un point.
- **Au clavier** : A après, P en parallèle, D déplacer, R remplacer, B couper, Suppr retirer, Ctrl+Z annuler.
- **Demande un changement de namfoop** : un parallèle dans une branche. Le reste existe déjà dans l'éditeur du terminal, sauf Annuler, que le guide ne mentionne pas.

## 4. Laissé à la version finale

L'utilisateur juge que les clés du design et de l'univers sont là. Ces points se règlent avec l'écran réel, et avec l'atelier UX :

- **Choisir dans la bibliothèque** : la réserve montre douze effets d'un coup ; une vraie bibliothèque de captures en compte bien plus.
- **Le détail d'un effet** : où il s'affiche, et combien de réglages au-delà des trois planètes. Sur 1024 × 600, une chaîne à quatre rangs pousse
  le panneau en partie sous le bord.
- **Doser les voies entre elles** : pas dessiné.
- **À éprouver** sur un vrai écran tactile, à côté d'un Quad Cortex ; et l'animation du contrôle sur un Raspberry Pi.
- **L'intégration dans la démo** [`4-demo.html`](4-demo.html) : pas faite.
