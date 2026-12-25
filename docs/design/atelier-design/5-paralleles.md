# Étude 5 · Les effets en parallèle

Comment montrer et construire un son qui passe par plusieurs chemins à la fois ? Lecture du 25 décembre
2026. Elle prolonge [`1-instruments.md`](1-instruments.md) et part du [socle](socle.md).

**En cinq lignes**

1. **Tous les appareils dessinent la même chose** : une ligne qui descend, puis remonte. Personne n'en a fait une image à soi.
2. **Le bassiste a un besoin qui domine tous les autres** : garder son grave clair pendant que l'aigu sature.
3. **On se perd après la construction, pas pendant** : le volume saute, un effet coupé laisse passer le son direct.
4. **Trois portes** : un réglage *Mix* pour le débutant, un son tout prêt pour la plupart, tout le détail pour l'expert.
5. **Recommandation** : la corde qui se dédouble, et l'horizon quand on sépare le grave de l'aigu.

**Poids des preuves.** **[lu]** : page ouverte. **[extrait]** : résumé de moteur de recherche, page non
ouverte. **[rapporté]** : dit par l'utilisateur. **[supposé]** : notre lecture. Les nombres comptent des
personnes distinctes dans les fils lus : ce sont des planchers, pas des proportions.

## 1. Ce que namfoop sait faire

Vérifié dans le code et le guide, sans essai à l'oreille.

| Acquis | Pas encore |
|---|---|
| 2 à 4 branches, en **copie** (tout le signal) ou en **bandes** (grave, aigu…) | un parallèle à l'intérieur d'une branche |
| plusieurs parallèles à la suite : **le manque le plus réclamé au Quad Cortex** (§ 3) | un niveau à la sortie du parallèle |
| gain, polarité et muet par branche ; solo pour écouter ; une branche vide est le son direct | couper ou doser une branche **au pied** ; la pédale d'expression |
| retards entre branches mesurés et compensés tout seuls | entendre un gain de branche **pendant** qu'on le tourne : la chaîne se reconstruit à chaque changement |
| un `mix` sur le compresseur, le chorus, le delay et la reverb | un `mix` sur un ampli ou une saturation capturés : il faut une branche |

**À savoir pour le niveau de sortie.** Quand le volume est aligné sur la basse en direct, namfoop mesure la
chaîne entière et compense : ajouter une branche ne devrait donc pas faire monter le son, et un niveau de sortie
serait annulé de la même façon, sauf s'il pousse un ampli placé après [supposé, d'après `crates/dsp/CLAUDE.md`]. À mesurer
avant de dessiner ce réglage.

## 2. Le marché

| Appareil | Créer une branche | Régler le mélange | Voir d'un coup d'œil | Au pied, petit écran |
|---|---|---|---|---|
| **Quad Cortex** [lu, [manuel](https://neuraldsp.com/manual/quad-cortex)] | glisser un bloc vers la rangée du dessous, ou appui long sur une case vide | deux jetons, S et M : balance, A/B ou crossover ; niveau de chaque chemin, phase, niveau de sortie | grille de 4 rangées ; un seul parallèle par paire de rangées | réglages sur la moitié basse de l'écran |
| **Helix Stadium** [lu, [manuel](https://manuals.line6.com/en/helix-stadium/v1.5/signal-path-routing)] | glisser un bloc vers le bas ; vider la branche la fait disparaître | un rond à la séparation, un rond à la jonction, qu'on touche ou qu'on déplace | ligne qui descend et remonte ; plusieurs parallèles à la suite | sur un Helix, on confie à un switch le niveau de la branche [lu, [forum](https://line6.com/support/topic/61924-hx-stomp-xl-issue-with-parallel-mode)] |
| **Darkglass Anagram** (basse) [lu, [manuel](https://api.darkglass.com/static/Anagram-Manual.pdf)] | poser un bloc *Split*, puis un bloc *Merge* | *1 Lo / 2 Hi* et une fréquence ; *Blend* et niveau de sortie | deux rangées de 12 blocs | écran en bandeau : on ne voit pas toute la chaîne [extrait, TalkBass] |
| **Fractal FM3** [lu, [manuel](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)] | tirer des câbles virtuels de case en case, remplir les vides | un niveau par entrée d'un bloc *Mixer* [extrait] | grille libre ; une vue *Zoom* pour la voir en entier | se règle aux boutons, case par case |
| **Boss GX-100** [lu, [guide](https://static.roland.com/manuals/gx-100_parameter_v200/en-US/9138023596031115.html)] | glisser une icône : séparation et jonction arrivent ensemble | balance A/B ; filtre ou **force du jeu** par chemin | deux chemins, A et B | un switch peut choisir A ou B [supposé] |
| **Kemper** [lu, [article](https://www.kemper-amps.com/news/18/KEMPER_PROFILER_is_hitting_rock_bottom_for_that_perfect_bass_Rig)] | allumer *Parallel Path*, fait pour la basse | un seul réglage de mélange | rien à dessiner : la place est fixe | aucun chemin à lire |
| **MainStage** [lu, [guide](https://support.apple.com/en-asia/guide/mainstage/lgcef14a2004/3.5/mac)] | cliquer un point sur un câble gris | une pédale *Mixer* dans la rangée | pédales en bas, câbles à part | ordinateur |
| **Bias FX 2** [lu, [essai](https://www.soundonsound.com/reviews/positive-grid-bias-fx-2-elite)] | passer en double chemin d'un bouton | séparation et mélange fixes, autour de l'ampli | deux lignes | ordinateur |
| **Parallax X** (basse) [lu, [essai](https://www.soundonsound.com/reviews/neural-dsp-parallax-x)] | rien à créer : trois bandes, toujours là | tirer les points d'une **courbe** : fréquence et niveau | la courbe au centre, une section par bande | ordinateur |

**Trois familles.** Ceux qui font *câbler* (Fractal, MainStage) : libres, mais on fait de la plomberie. Ceux
qui font *descendre un bloc* (Quad Cortex, Stadium) : le geste le plus direct. Ceux qui ont *déjà décidé* (Kemper,
Parallax, Bias FX) : aucun chemin à construire, on ne règle que le résultat.

**La norme** : gauche à droite, branches empilées, séparation et jonction qu'on touche. Au moins quatre
appareils séparent par fréquence dans le bloc même (Quad Cortex, Helix, Anagram, Boss).

## 3. Les utilisateurs

### Ce qu'ils font en parallèle, à la basse

| Usage | Preuves | Ce qui le contredit |
|---|---|---|
| **Grave clair, aigu saturé** | 2 bassistes sur les fils Neural DSP ([fil 1](https://unity.neuraldsp.com/t/allowing-for-multiple-split-and-merges-on-one-set-of-lines/9734), [fil 2](https://unity.neuraldsp.com/t/multiple-signal-splits-and-parallel-routing-options-fractal-style/22846)) ; [Parallax](https://neuraldsp.com/plugins/parallax) en fait tout son produit [lu, vendeur] ; même conseil sur TalkBass, BassChat et OnlyBass [extrait] | **aucun accord sur la fréquence** : 140 à 180, 200, 250 ou 500 Hz, et de 70 Hz à 1,5 kHz selon le jeu [extrait] |
| **Son direct entier sous un son saturé** | Kemper en fait une fonction pour bassistes [lu, vendeur] ; 1 bassiste l'emploie sur toutes ses saturations ([fil](https://www.kemper-amps.com/forum/thread/36171-about-the-parallel-path/), lu) | même fil : 2 personnes disent que cela dépend du son, 1 perd du grave ; ailleurs, « deux sons distincts » qui ne se fondent pas [extrait, OnlyBass et TalkBass] |
| **Chorus, delay, reverb sur l'aigu seul** | TalkBass et forum Line 6 [extrait] ; Kemper met un réglage *X-Over* dans ses chorus [lu] | un filtre dans l'effet suffit souvent [extrait] |
| **Compression parallèle** | TalkBass et BassChat [extrait] | presque toujours par le bouton *Blend* de la pédale, sans branche |
| **Deux amplis, ou deux sorties** (scène sans baffle, façade avec) | au moins 3 personnes, fils Neural DSP [lu] | les deux sorties dépassent le parallèle de namfoop |

**Le consensus** : pour la saturation à la basse, séparer par fréquence l'emporte sur mélanger deux sons
entiers. Il tient sur trois communautés de bassistes, mais surtout **par extraits** ; deux des sources ouvertes
vendent la solution. Chez les guitaristes, le parallèle reste rare, hors le bouton de mélange des pédales ([Sound on Sound](https://www.soundonsound.com/techniques/using-guitar-pedals-parallel), lu, un auteur).

### Ce qu'ils aiment

- **Descendre un bloc et voir la branche naître** : *Sound on Sound* trouve le Stadium très facile sur ce point ([essai](https://www.soundonsound.com/reviews/line-6-helix-stadium-xl), lu, un auteur).
- **Pouvoir séparer plusieurs fois** : 13 personnes le demandent dans cinq fils Neural DSP, de 2023 à
  2026 [lu]. Une seule s'y oppose, par crainte du retard ajouté.

### Ce qui les perd

| Ce qui arrive | Preuve |
|---|---|
| **Couper l'effet ne coupe pas la branche** : le son direct passe toujours, et l'on croit que l'égaliseur touche tout | [HX Stomp XL](https://line6.com/support/topic/61924-hx-stomp-xl-issue-with-parallel-mode), lu, 1 personne ; TalkBass [extrait]. L'aidant écrit : « parallel paths wreak havoc on the mind » |
| **Le volume saute** quand on ajoute ou allume une branche | [HX Stomp](https://line6.com/support/topic/67301-hx-stomp-series-parallel-violume-drop), 5 à 6 dB, lu, 1 personne ; forum Fractal, 6 dB, et TalkBass, 12 dB [extrait] |
| **Le grave s'amincit** : les deux chemins se contrarient | demande d'alignement chez Neural DSP, lu, 1 personne ; TalkBass, BassChat, Fractal [extrait] |
| **On ne sait pas défaire** une branche | [Helix](https://line6.com/support/topic/21789-splits-and-merges), lu, 1 personne |
| **Les niveaux sont dispersés** dans plusieurs blocs | [demande d'une vue de mixage](https://unity.neuraldsp.com/t/preset-mixer-view-for-mixing-multiple-signal-chains/22704), lu, 3 personnes |

**Ce qu'on ne peut pas affirmer** : que le parallèle fait fuir les débutants. Nous l'avons cherché sans
trouver de témoignage direct ; ceux qui renoncent n'écrivent pas. Sur BassChat, on se dit content d'une chaîne
simple, et l'on garde le parallèle pour les cas exigeants [extrait].

## 4. Ce qui nous nourrit, ce qu'on refuse

| On prend | On refuse |
|---|---|
| Descendre un effet pour créer la branche ; la vider pour la défaire | La grille vide à remplir et les câbles à tirer |
| Séparation et jonction posées **d'un seul geste**, jamais l'une sans l'autre | Deux blocs techniques, *Split* et *Merge*, à comprendre avant d'entendre quelque chose |
| Le grave et l'aigu réglés **sur une image**, comme la courbe de Parallax | Une page de réglages chiffrés pour une seule fréquence |
| Les niveaux des branches côte à côte | Des niveaux cachés dans chaque bloc |
| Le retard compensé tout seul, et **dit** : « aligné » | Demander au musicien de corriger la phase |
| Un `Mix` dans la capsule quand il suffit | Ouvrir une branche pour ce qu'un bouton fait déjà |

**Une place libre**, dans ce qu'on a lu : aucun appareil ne dit clairement « ton son direct passe encore ici ».

## 5. Trois idées dans notre univers

**Commun aux trois.** Sans parallèle, la chaîne reste celle de la démo : rien ne signale une complexité. Un seul
bouton, **Mettre en parallèle** (*Parallel*), propose d'abord des sons tout prêts : « grave clair, aigu saturé », « garder
mon son direct », « deux amplis ». Le détail vient après, pour qui le veut.
Croquis : [`5-croquis.html`](5-croquis.html).

### A · La corde se dédouble

- **L'usage** : garder son son direct sous une saturation.
- **L'émotion** : *je peux tout essayer, mon son est encore là.* La sécurité, puis l'audace.
- **L'image** : la corde qui relie les capsules se sépare en deux brins, puis se renoue. Chaque brin porte ses
  effets. Son **épaisseur** dit son niveau, avec le nombre écrit. Un brin sans effet porte les mots « son direct ». Un brin coupé
  est rompu, pas seulement pâli.
- **Le geste** : glisser une capsule sous la corde, ou *Mettre en parallèle* au clavier et au pied. Vider le brin le défait.
- **Pour** : une seule image pour 1 à 4 branches ; elle prolonge la démo sans pièce nouvelle.
- **Contre** : c'est la plus proche du marché ; quatre brins sur un téléphone seront serrés ; elle ne dit pas ce
  qui est grave ou aigu.

### B · L'horizon

- **L'usage** : grave clair, aigu saturé.
- **L'émotion** : *le sol tient, le ciel se déchaîne.* La puissance sans perdre pied.
- **L'image** : le ciel du morceau, coupé par son horizon. Sous la ligne, la terre : le grave. Au-dessus, le ciel :
  l'aigu. La hauteur est la fréquence. On **monte ou descend l'horizon** pour choisir où couper. Trois ou quatre bandes
  font des couches : terre, mer, nuages, ciel.
- **Pour** : l'image agit, elle n'est pas un décor ; grave en bas et aigu en haut se comprennent sans
  leçon [supposé] ; aucun appareil étudié n'a cette image.
- **Contre** : ne vaut que pour les bandes ; deux amplis en copie n'ont ni haut ni bas. Le mot et la fréquence
  doivent rester écrits, car le ciel change avec le morceau.
- **Pourquoi pas la lumière du disque** : le disque irisé marque ce qui joue, et rien d'autre ; et des couleurs par
  bande se confondraient avec les familles de réglages.

### C · Le duo

- **L'usage** : deux amplis, ou une basse qui remplit la place d'une guitare.
- **L'émotion** : *je suis seul, et nous sonnons à deux.*
- **L'image** : deux boîtiers côte à côte, un nom chacun, « Propre » et « Sale », avec ses effets, son niveau et
  un bouton Couper. On dose l'un contre l'autre.
- **Pour** : la plus lisible à deux mètres ; les niveaux sont enfin ensemble ; c'est la plus prête pour le pied.
- **Contre** : on perd l'ordre de la chaîne, avant et après ; le boîtier désigne déjà un morceau, il faudrait une
  autre forme ; son intérêt au pied dépend de fonctions qui n'existent pas.

**Écarté : les matérias reliées.** Dans la démo, un emplacement relié veut dire « confié au tempo ou à la pédale ».
Le même signe pour « en parallèle » aurait deux sens.

## 6. Recommandation

**A pour toute la chaîne, B dès que l'on sépare le grave de l'aigu.** La corde donne la règle générale ; l'horizon
s'ouvre quand on touche la séparation, et rend évident l'usage le plus demandé à la basse. De C, garder les
niveaux côte à côte à l'endroit où les brins se renouent.

**À éprouver en premier** : la corde à trois et quatre brins sur téléphone et en 1024 × 600, et l'horizon devant un
musicien à qui l'on n'explique rien.

## 7. Demandes à étudier, non acquises

1. Entendre le niveau d'une branche et la coupure **pendant** qu'on les tourne.
2. Couper ou ramener une branche au pied, dans le même son.
3. Doser deux branches à la pédale d'expression.
4. Un niveau de sortie, après la mesure du § 1.
5. Un crossover **autour** d'une chaîne qui a déjà des parallèles : un parallèle dans une branche, que l'[ADR 0006](../../adr/0006-chaine-en-blocs-et-parallele.md) refuse.

## 8. Ce qu'on n'a pas pu lire

- **Refus de la lecture automatique** : TalkBass et le forum Fractal ; Reddit est fermé à la recherche. BassChat, OnlyBass, Sweetwater et
  le manuel de Guitar Rig sont hors du réseau autorisé ici. Leurs avis sont des extraits.
- **Pas trouvé** : comment HeadRush et Zoom montrent un parallèle ; le Tone Master Pro en permet, sans détail lu.
- **Aucun appareil essayé** : on juge des manuels et des captures. La lecture au pied et à deux mètres reste inconnue.

## 9. Décisions

En attente du choix de l'utilisateur entre les trois idées.
