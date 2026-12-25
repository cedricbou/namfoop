# Étude 5 · Les effets en parallèle

Comment montrer et construire un son qui passe par plusieurs chemins à la fois ? Lecture du 25 décembre
2026. Elle prolonge [`1-instruments.md`](1-instruments.md) et part du [socle](socle.md).

**En cinq lignes**

1. **Le fil rouge est une vraie chaîne** (§ 1), et **six gestes de répétition** à réussir aussi vite que sur un Quad Cortex (§ 4).
2. **Une chaîne se comprend d'un coup d'œil** si elle va toujours de gauche à droite, sans jamais revenir au début.
3. **À la basse, un besoin domine** : garder le grave intact pendant qu'on traite l'aigu. C'est le cas réel.
4. **On se perd surtout après avoir construit** : le volume saute, un effet coupé laisse passer le son direct.
5. **Retenu** : la corde, avec l'horizon réduit à une fine tranche, et une carte de toute la chaîne (§ 7). Le duo est écarté.

**Poids des preuves.** **[lu]** : page ouverte. **[extrait]** : résumé de moteur de recherche, page non
ouverte. **[rapporté]** : dit par l'utilisateur. **[supposé]** : notre lecture. Les nombres comptent des
personnes distinctes dans les fils lus : ce sont des planchers, pas des proportions.

## 1. Le cas réel, et ce que namfoop sait faire

**[rapporté]** Schéma confirmé par l'utilisateur :

```
basse ─ crossover ─┬─ aigu ──┬─ effet 1 ─┬─ EQ ─┬─ comp ─ NAM ─ sortie
                   │         └─ effet 2 ─┘      │
                   └─ grave ── son direct ──────┘
```

C'est un parallèle **dans une branche** : l'[ADR 0006](../../adr/0006-chaine-en-blocs-et-parallele.md) le refuse, il faudrait changer le moteur. **L'équivalent
à un seul niveau** : trois branches en copie, `lpf` 24 dB sur la première, `hpf` 24 dB en tête des deux autres, l'EQ
répétée dans chacune. Le son est le même par calcul [supposé, à écouter]. On y perd : une coupure à changer à
trois endroits, deux EQ à tenir égales, et **aucun compresseur commun aux aigus**, car il ne se répète pas sans changer le son.

| Acquis (lu dans le code et le guide) | Pas encore |
|---|---|
| 2 à 4 branches, en **copie** ou en **bandes** ; plusieurs parallèles à la suite | un parallèle dans une branche |
| gain, polarité, muet et solo par branche ; une branche vide est le son direct | un niveau à la sortie ; couper une branche au pied |
| retards entre branches compensés tout seuls | entendre un réglage **pendant** qu'on le tourne : la chaîne se reconstruit, sauf volume et tempo |
| un `mix` sur le compresseur, le chorus, le delay et la reverb | un `mix` sur une capture : il faut une branche |

**Le niveau de sortie servirait ici** : placé avant le comp et le NAM, il change combien on les pousse. En bout de chaîne, au
contraire, l'alignement sur la basse en direct devrait l'annuler [supposé, d'après `crates/dsp/CLAUDE.md`]. À mesurer.

## 2. Le marché

| Appareil | Créer une branche | Régler le mélange | Voir d'un coup d'œil | Au pied, petit écran | Le cas réel |
|---|---|---|---|---|---|
| **Quad Cortex** [lu, [manuel](https://neuraldsp.com/manual/quad-cortex)] | glisser un bloc vers la rangée du dessous, ou appui long sur une case vide | deux jetons, S et M : balance, A/B ou crossover ; niveau de chaque chemin, phase, niveau de sortie | grille de 4 rangées ; un seul parallèle par paire de rangées | réglages sur la moitié basse de l'écran | pas tel quel : une séparation par paire de rangées |
| **Helix Stadium** [lu, [manuel](https://manuals.line6.com/en/helix-stadium/v1.5/signal-path-routing)] | glisser un bloc vers le bas ; vider la branche la fait disparaître | un rond à la séparation, un rond à la jonction, qu'on touche ou qu'on déplace | ligne qui descend et remonte ; plusieurs parallèles à la suite | sur un Helix, on confie à un switch le niveau de la branche [lu, [forum](https://line6.com/support/topic/61924-hx-stomp-xl-issue-with-parallel-mode)] | parallèles à la suite, oui ; l'un dans l'autre, non trouvé |
| **Darkglass Anagram** (basse) [lu, [manuel](https://api.darkglass.com/static/Anagram-Manual.pdf)] | poser un bloc *Split*, puis un bloc *Merge* | *1 Lo / 2 Hi* et une fréquence ; *Blend* et niveau de sortie | deux rangées de 12 blocs, de gauche à droite, sans retour ; on fait défiler au doigt | écran en bandeau : on ne voit pas toute la chaîne [extrait, TalkBass] ; aucune vue d'ensemble trouvée dans le manuel | non : une seule séparation [extrait] |
| **Fractal FM3** [lu, [manuel](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)] | tirer des câbles virtuels de case en case, remplir les vides | un niveau par entrée d'un bloc *Mixer* [extrait] | grille libre ; une vue *Zoom* pour la voir en entier | se règle aux boutons, case par case | oui, la grille est libre |
| **Boss GX-100** [lu, [guide](https://static.roland.com/manuals/gx-100_parameter_v200/en-US/9138023596031115.html)] | glisser une icône : séparation et jonction arrivent ensemble | balance A/B ; filtre ou **force du jeu** par chemin | deux chemins, A et B | un switch peut choisir A ou B [supposé] | non ; oui sur le GT-1000, une séparation dans une autre [lu, [essai](https://www.guitarworld.com/gear/review-boss-gt-1000-guitar-effects-processor)] |
| **Kemper** [lu, [article](https://www.kemper-amps.com/news/18/KEMPER_PROFILER_is_hitting_rock_bottom_for_that_perfect_bass_Rig)] | allumer *Parallel Path*, fait pour la basse | un seul réglage de mélange | rien à dessiner : la place est fixe | aucun chemin à lire | non |
| **MainStage** [lu, [guide](https://support.apple.com/en-asia/guide/mainstage/lgcef14a2004/3.5/mac)] | cliquer un point sur un câble gris | une pédale *Mixer* dans la rangée | pédales en bas, câbles à part | ordinateur | non trouvé |
| **Bias FX 2** [lu, [essai](https://www.soundonsound.com/reviews/positive-grid-bias-fx-2-elite)] | passer en double chemin d'un bouton | séparation et mélange fixes, autour de l'ampli | deux lignes | ordinateur | non |
| **Parallax X** (basse) [lu, [essai](https://www.soundonsound.com/reviews/neural-dsp-parallax-x)] | rien à créer : trois bandes, toujours là | tirer les points d'une **courbe** : fréquence et niveau | la courbe au centre, une section par bande | ordinateur | non : effets fixes |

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
- **Modifier sur l'appareil, vite** : un utilisateur dit bâtir un son en cinq minutes sur Helix, et juge les changements
  à la volée impossibles sur un Axe-Fx ([fil](https://unity.neuraldsp.com/t/quad-cortex-v-fm3/4120), lu, 1 personne).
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

### Ce qu'ils changent en répétition

**[rapporté]** L'utilisateur : ajouter un effet en parallèle, en changer un, bouger un réglage, modifier l'EQ, ajouter un EQ ou un
compresseur. Son guitariste le fait « en deux deux » sur son Quad Cortex, au doigt et aux boutons rotatifs. **On
bâtit donc aussi en répétition**, on ne fait pas que doser. Sur le forum Fractal, on y corrige surtout l'aigu, le grave et les niveaux [extrait].

## 4. Le banc d'essai : un coup d'œil et six gestes

**Pourquoi la grille du Quad Cortex se comprend** [supposé, d'après le manuel] : un seul sens de lecture, des cases de même
taille, l'entrée et la sortie toujours au même endroit, ce qui est en parallèle l'un sous l'autre.

**D'où vient la gêne** : une rangée a huit cases. Une chaîne plus longue sort à droite et reprend **à gauche, deux
rangées plus bas**. L'utilisateur doit alors « réfléchir un peu » [rapporté] ; 3 personnes disent ce saut bizarre ou
peu intuitif ([fil](https://unity.neuraldsp.com/t/why-cant-i-go-from-row-1-to-row-2/14997), lu). La cause est le partage des processeurs, pas la musique.

**Notre règle** : la chaîne ne revient jamais au début. Les capsules rétrécissent, puis l'écran défile.

| Geste, en nombre d'actions | Quad Cortex | Anagram | Démo actuelle | Visé, au doigt comme à la souris |
|---|---|---|---|---|
| Ajouter un effet **en parallèle** | 4 : case, famille, effet, glisser | 6 ou plus : *Split*, *Merge*, puis l'effet | impossible | **3** : l'effet voisin, *En parallèle*, le nouvel effet |
| Remplacer un effet | 2 : bloc, bouton rotatif | 3 | ranger, ajouter, puis déplacer | **2** : l'effet, le suivant de sa famille |
| Changer un réglage, modifier l'EQ | 2 : bloc, bouton rotatif | 1 si l'effet est à l'écran | 3 avec OK | **2** : l'effet, tourner |
| Ajouter un EQ, un compresseur | 3 : case, famille, effet | 2 ou 3 | 2, puis déplacer : l'effet arrive en fin de chaîne | **2 ou 3** : la corde à l'endroit voulu, l'effet |

Compté sur les manuels [lu], sans défilement ni chronomètre : un ordre de grandeur. Le nôtre est un but, pas un acquis.

**Au clavier**, les mêmes gestes : flèches, puis une touche. **Au pied sans écran tactile**, le raisonnable est de couper, doser et
remplacer ; ajouter reste possible par le menu, plus lent.

## 5. Ce qui nous nourrit, ce qu'on refuse

| On prend | On refuse |
|---|---|
| Toucher la corde **là où l'on veut ajouter** | Ajouter en bout de chaîne, puis déplacer |
| Un seul sens de lecture | Une chaîne qui repart du début |
| Descendre un effet pour créer la branche ; la vider pour la défaire | La grille vide à remplir et les câbles à tirer |
| Séparation et jonction posées **d'un seul geste**, jamais l'une sans l'autre | Deux blocs techniques, *Split* et *Merge*, à comprendre avant d'entendre quelque chose |
| Le grave et l'aigu réglés **sur une image**, comme la courbe de Parallax | Une page de réglages chiffrés pour une seule fréquence |
| Les niveaux des branches côte à côte | Des niveaux cachés dans chaque bloc |
| Le retard compensé tout seul, et **dit** : « aligné » | Demander au musicien de corriger la phase |
| Un `Mix` dans la capsule quand il suffit | Ouvrir une branche pour ce qu'un bouton fait déjà |

**Une place libre**, dans ce qu'on a lu : aucun appareil ne dit clairement « ton son direct passe encore ici ».

## 6. Trois idées dans notre univers

Les trois croquis dessinent le cas réel : [`5-croquis.html`](5-croquis.html). **Commun aux trois** : sans parallèle, la chaîne reste celle de la
démo. Un seul bouton, **Mettre en parallèle** (*Parallel*), propose d'abord des sons tout prêts : « grave clair, aigu saturé », « garder mon
son direct », « deux amplis ». Le détail vient après.

### A · La corde se dédouble

- **L'émotion** : *je peux tout essayer, mon son est encore là.* La sécurité, puis l'audace.
- **L'image** : la corde se sépare en brins, puis se renoue ; un brin peut se dédoubler à son tour, une fois. Son
  **épaisseur** dit son niveau, avec le nombre écrit. Un brin sans effet porte « son direct » ; un brin coupé est rompu.
- **Les six gestes** : toucher la corde ajoute à cet endroit ; glisser un effet dessous crée le brin ; le vider le défait.
- **Sur le cas réel** : tout y est, dans l'ordre, sans retour en arrière.

### B · L'horizon

- **L'émotion** : *le sol tient, le ciel se déchaîne.* La puissance sans perdre pied.
- **L'image** : le ciel du morceau, coupé par son horizon. Dessous, la terre : le grave. Dessus, le ciel : l'aigu. On **monte ou descend
  l'horizon** pour choisir où couper. Trois ou quatre bandes font des couches : terre, mer, nuages, ciel.
- **Sur le cas réel** : le grave et l'aigu se voient avant de lire, mais il faut la corde de A dans le ciel pour les deux effets.

### C · Le duo

- **L'émotion** : *je suis seul, et nous sonnons à deux.*
- Un panneau par chemin. **Écarté** : l'EQ commune aux deux effets n'y a pas de place, et l'ordre se perd.

## 7. La corde, la tranche et la carte

Maquette à manipuler : [`5-horizon.html`](5-horizon.html). L'utilisateur trouve A et B plus faciles à comprendre ; il découpe souvent en
trois, et trouve le bloc du paysage trop gros sur une longue chaîne.

- **La tranche** : au repos, l'horizon est une bande fine, comme la tranche du boîtier de CD. Deux à quatre couches, l'aigu
  en haut, le grave en bas, la fréquence écrite à chaque coupure. La corde sort de chaque couche.
- **Le paysage ne s'ouvre que pour régler** : toucher la tranche, tirer une ligne ou presser − et +. Ajouter une bande la crée vide
  (« son direct ») ; seule une bande vide se retire, pour ne jamais perdre un effet.
- **Le nom de la bande reste au bord gauche** quand la chaîne défile : on sait toujours si l'on est dans le grave ou l'aigu.
- **La carte** : la même chaîne en petit, au-dessus, avec un cadre sur la partie visible. Toucher saute à l'effet ; glisser
  fait défiler. Elle n'apparaît que si la chaîne dépasse l'écran : le cas réel tient en entier, même sur téléphone.
- **Glisser la chaîne ne déplace jamais un effet**. Sur l'Anagram, un essai raconte des déplacements involontaires en faisant défiler
  ([Guitar World](https://www.guitarworld.com/gear/multi-effect-pedals/darkglass-anagram-review), lu, un auteur).

**Reste à dessiner** : les six gestes. **À éprouver** : la carte à deux mètres, où elle montre la forme et pas les noms.

**Ce qui demanderait un changement de namfoop** : un parallèle dans une branche, deux niveaux au plus ; entendre un réglage pendant
qu'on le tourne ; couper ou doser une branche au pied ; un niveau de sortie, après la mesure du § 1.

## 8. Ce qu'on n'a pas pu lire

- **Refus de la lecture automatique** : TalkBass et le forum Fractal ; Reddit est fermé à la recherche. BassChat, OnlyBass, Sweetwater et
  le manuel de Guitar Rig sont hors du réseau autorisé ici. Leurs avis sont des extraits.
- **Pas trouvé** : un débutant que le parallèle a fait fuir (ceux qui renoncent n'écrivent pas) ; comment HeadRush et Zoom montrent un parallèle ; le Tone Master Pro en permet, sans détail lu.
- **Aucun appareil essayé** : on juge des manuels et des captures. La lecture au pied et à deux mètres reste inconnue.

## 9. Décisions

- **Cas réel et six gestes** : donnés par l'utilisateur ; ils servent de banc d'essai.
- **Tactile, souris et clavier** à égalité de simplicité ; le pied sans écran tactile passe après. Demande de l'utilisateur.
- **A et B** retenues, trois bandes au moins, pas de gros bloc : demande de l'utilisateur. **La tranche et la carte** : proposées, à valider.
