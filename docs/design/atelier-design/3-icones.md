# Icônes des réglages · ce qui se comprend, et quoi dessiner

Enquête sur un premier jeu de 38 icônes, remplacé depuis. **Les dessins retenus et ce qui est contredit ici
sont dans [`3-icones-dessin.md`](3-icones-dessin.md).** Le critère : un bassiste reconnaît le
signe. Figurer dans une norme ou un jeu d'icônes ne suffit pas.

**En bref**

1. Sur 38 réglages, **10 peuvent se comprendre seuls, 16 seulement avec leur nom, 12 pas du tout**.
2. **Pour ces 12, pas de dessin : la valeur elle-même** dans la pastille (`-40`, `10`, `800`).
3. **6 icônes à garder, 2 à retoucher, 16 à refaire** ; 2 rejoignent Volume ; les 12 autres ne se dessinent pas.
4. Il reste **24 signes** : 19 dessins, et 5 inscriptions de matériel (`MIX`, `MID`, `OCT`, `L R`, `4:1`).
5. Trois noms trompent : **Tonalité** (celle du morceau), **Retours** (ceux de scène), **Hauteur**.

**[lu]** : dessin ouvert et regardé dans le paquet cité. **[extrait]** : texte d'un résultat de recherche,
page non ouverte. **[rapporté]** : par l'utilisateur. **[supposé]** : jugement de l'atelier, à tester.

## 1. Pourquoi si peu de dessins

- **[rapporté]** Le bassiste a raté presque toutes les icônes, montrées sans leur nom avec quatre réponses
  au choix. Seules celles déjà vues ailleurs ont été reconnues, et le hasard explique d'autres réussites.
- **[extrait]** C'est courant : dans une étude de UserTesting, 60 % de bonnes réponses sans le nom, 88 % avec.
  Le Nielsen Norman Group recommande un nom toujours visible.
- **[extrait]** Les façades de synthés trouvées écrivent surtout des mots. Aucun multi-effet consulté ne
  montre une icône par réglage : **il n'y a pas de langage commun à reprendre**, sauf quelques signes.
- **[lu]** Les logiciels audio dessinent des courbes : enveloppes et filtres dans Fontaudio, Calf et LMMS.
  Elles parlent à qui mixe. Le test montre qu'elles ne suffisent pas ici.

### La valeur à la place d'un dessin

- Pour un seuil ou un temps d'attaque, le chiffre est ce que l'on cherche ; aucune image ne le remplace.
- Trois caractères au plus, l'unité avec le nom dessous : « Attaque · ms ». Au-delà de 999, `1k2`.
- Quand le réglage n'a pas d'unité parlante, une graduation de 0 à 10, comme sur un ampli.
- La couleur de famille reste, l'anneau aussi : il montre la position, le chiffre la valeur exacte.
- **En petit**, dans un anneau de 26 px, la pastille mesure environ 16 px. Trois caractères y sont à la limite :
  à dessiner étroits et gras. S'ils ne se lisent pas, laisser la pastille vide plutôt qu'illisible.

## 2. Les 38 réglages

**Consensus** : fort, partiel ou aucun, **chez les musiciens et le public**. **Seule ?** : l'icône *proposée* se
comprend-elle seule ? Cette colonne est entièrement **[supposée]** ; la section 6 dit comment la vérifier.

### Niveau

| Nom | Consensus | Ce que montrent les sources | Verdict | Seule ? | Le dessin à faire |
|---|---|---|---|---|---|
| Volume | fort | [lu] haut-parleur et ondes : Lucide, Tabler, Phosphor, Carbon, Fluent, Material | garder | **oui** | Haut-parleur de profil, deux ondes courbes à droite |
| Niveau | partiel | [lu] curseur de table (Carbon `audio-console`) ; un seul curseur isolé ne dit rien | regrouper avec Volume | **oui** | Le même haut-parleur : c'est le volume d'un élément, et le nom dit lequel |
| Mélange | partiel | [lu] deux cercles croisés = mélange chez Lucide et Tabler, mais **stéréo** chez Fontaudio. [extrait] `Mix` chez Zoom et Strymon, `BLEND` sur un préampli basse | refaire | **oui** | Les trois lettres `MIX`, sans autre signe |
| Seuil | aucun | [lu] Calf : une onde entre deux pointillés, pour tous ses effets de dynamique. [extrait] `THRSH` chez Zoom, `Thres` chez Boss | sans dessin | non | La valeur, en dB : `-40` |
| Taux | partiel | [lu] flèches qui serrent = « compresser » ou « replier » (Material, MDI, Phosphor), pas un taux. [extrait] les bassistes parlent en 2:1, 4:1 | refaire | avec son nom | L'inscription `4:1` ; elle suit la valeur réglée, `∞:1` pour un limiteur |
| Douceur | aucun | [extrait] `Knee`, « Hard » ou « Soft », chez Zoom ; aucun signe partagé | sans dessin | non | La valeur, en dB : `6` |
| Rattrapage | aucun | [lu] flèche et trait = **envoyer** (Phosphor, Tabler). [extrait] c'est le bouton `Output`, `Gain` ou `Level` des compresseurs | regrouper avec Volume | **oui** | Le même haut-parleur, sous le nom « Volume » |
| Réduction | aucun | [lu] flèche et trait = **télécharger** (Phosphor, Tabler) | sans dessin | non | La valeur, en dB : `-60` |

### Grain

| Nom | Consensus | Ce que montrent les sources | Verdict | Seule ? | Le dessin à faire |
|---|---|---|---|---|---|
| Gain | partiel | [lu] flamme = chaleur (Material `mode-heat`). [extrait] Marshall : le niveau de distorsion ou de « grain ». Le mot « chauffer » colle à la flamme [supposé] | retoucher | avec son nom | Une flamme pleine et large, une seule pointe, un creux clair au centre ; pas de seconde langue |
| Fuzz | aucun | [lu] zigzag = **pouls** chez Fluent, distorsion chez Calf. [extrait] on parle de velcro, de scie, de haut-parleur déchiré ; une pédale s'appelle Ripped Speaker | refaire | avec son nom | Un haut-parleur **vu de face**, deux cercles, fendu du bord au centre par une déchirure en éclair |
| Bias | aucun | [extrait] image très partagée : la **pile qui meurt**. Une pédale s'appelle Dying Batt, une autre a un `Sag` qui imite une pile faible | refaire | avec son nom | Une **pile 9 V** debout, rectangle et deux plots ronds inégaux au-dessus, remplie d'un cinquième seulement |
| Octave | partiel | [extrait] `OCT 1` et `OCT 2`, puis `-1 OCT` et `+1 OCT`, sur les octaveurs Boss | refaire | **oui** | Les trois lettres `OCT` ; le sens est dans le nom : « Octave −1 » |

### Timbre

| Nom | Consensus | Ce que montrent les sources | Verdict | Seule ? | Le dessin à faire |
|---|---|---|---|---|---|
| Graves | partiel | [lu] barres = égaliseur en général (Material, MDI), jamais « graves ». [extrait] la norme IEC a un symbole pour les graves (5038) ; son dessin n'a pas été vu. La clé de fa est celle du bassiste [supposé] | refaire | avec son nom | La **clé de fa** : une virgule pleine et ses deux points, sans portée |
| Médiums | partiel | [lu] `L`, `M`, `H` sur l'égaliseur de Mixxx. [extrait] `Mid` sur des pédales et des amplis | refaire | **oui** | Les trois lettres `MID`, justes pour « mids » comme pour « médiums » |
| Aigus | partiel | [extrait] symbole IEC pour les aigus (5037), dessin non vu. La clé de sol appelle la musique aiguë, ou la musique tout court [supposé] | refaire | avec son nom | La **clé de sol**, simplifiée à une boucle et une hampe épaisses |
| Tonalité | aucun | [lu] cercle à moitié plein = **contraste de l'écran** (Lucide, Carbon, Tabler). [extrait] on parle de son sombre ou brillant | refaire | avec son nom | Une forme coupée en deux : croissant de lune plein à gauche, demi-soleil à trois rayons à droite |
| Présence | aucun | [lu] étoile à quatre branches = **intelligence artificielle ou nouveauté** (Fluent, Lucide). [extrait] un aigu plus rauque, plus agressif | sans dessin | non | La valeur, de `0` à `10`, comme sur l'ampli |
| Coupe-grave | partiel | [lu] pente montante : Fontaudio, LMMS, Calf. [extrait] même pente, ou un trait et « 80 », sur les tables. Connu des sonorisateurs, pas du testeur | refaire | avec son nom | La clé de fa des Graves, plus petite, **barrée** d'un trait oblique épais |
| Coupe-aigu | partiel | [lu] pente descendante, mêmes paquets | refaire | avec son nom | La clé de sol des Aigus, plus petite, **barrée** du même trait |
| Fréquence | aucun | [lu] bosse = filtre passe-bande (Fontaudio, LMMS) | sans dessin | non | La valeur, en Hz : `800`, `1k2` |
| Largeur | aucun | [lu] double flèche = déplacer ou élargir (Lucide) | sans dessin | non | La valeur : `0.7` |
| Hauteur | partiel | [lu] note de musique pour « pitch » chez Calf ; le diapason n'est dans aucun paquet lu, et notre Y ressemble à un lance-pierre | refaire | avec son nom | Un **bémol et un dièse** côte à côte, `♭♯` : plus bas, plus haut |

### Temps

| Nom | Consensus | Ce que montrent les sources | Verdict | Seule ? | Le dessin à faire |
|---|---|---|---|---|---|
| Temps | fort | [lu] horloge ou chronomètre partout ; Carbon `delay` est une horloge à moitié pointillée | garder | **oui** | Une horloge ronde, deux aiguilles |
| Division | fort | [extrait] figures de notes sur les delays Roland et Eventide : noire, croche pointée, triolet | retoucher | avec son nom | **La figure réglée** : noire, croche, croche pointée avec un gros point, ou croche et « 3 ». Jamais deux croches liées, signe de « musique » |
| Retours | partiel | [lu] barres décroissantes = icône du delay chez Calf ; boucle = répéter un titre. [extrait] `REPEATS` chez Strymon, `INTENSITY` chez Roland, « feedback » pour Boss | refaire | avec son nom | La même noire **trois fois**, de gauche à droite, de plus en plus petite et pâle |
| Vitesse | fort | [lu] compteur (Material, Lucide, Fluent, MDI) ; lièvre et tortue chez MDI, moins sobres | garder | **oui** | Un compteur en demi-cercle ouvert en bas, aiguille vers la droite, trois graduations |
| Profondeur | aucun | [lu] double flèche = déplacer ou faire défiler ; Calf montre des ondes superposées. [extrait] `Depth`, l'intensité du mouvement | refaire | avec son nom | Une **vague de mer** à la crête enroulée, sur une ligne d'eau plate : le son qui tangue |
| Attaque | aucun | [lu] première pente d'une enveloppe (Fontaudio). Un médiator ferait croire au jeu [supposé] | sans dessin | non | La valeur, en ms : `10` |
| Maintien | aucun | [lu] plateau d'une enveloppe (Fontaudio `ahdsr`) | sans dessin | non | La valeur, en ms : `50` |
| Relâche | aucun | [lu] dernière pente d'une enveloppe (Fontaudio) | sans dessin | non | La valeur, en ms : `200` |
| Durée | partiel | [lu] sablier partout, pour attendre ou pour une durée. [extrait] `Decay` = longueur de la réverbération | garder | avec son nom | Un sablier, sable en haut et en bas ; il ne tourne pas, pour ne pas dire « chargement » |
| Pré-délai | aucun | [extrait] `PreD` chez Zoom, expliqué par une phrase, jamais par un signe | sans dessin | non | La valeur, en ms : `20` |
| Amorti | aucun | [lu] lune = nuit. [extrait] on l'explique par une pièce à moquette ou à **rideaux épais** | refaire | avec son nom | Deux pans de **rideau** épais, plissés, pendus à une tringle et presque fermés |
| Stéréo | partiel | [lu] deux cercles croisés chez Fontaudio ; arcs autour d'un point = son diffusé, ou téléphone qui vibre | refaire | **oui** | Les lettres `L R`, très écartées ; elles se lisent aussi en France sur le matériel [supposé] |

### Génériques

| Nom | Consensus | Ce que montrent les sources | Verdict | Seule ? | Le dessin à faire |
|---|---|---|---|---|---|
| Bouton | aucun | [lu] cercle et trait = potentiomètre (MDI `knob`), mais l'anneau en est déjà un | sans dessin | non | La valeur : c'est la règle pour tout réglage sans signe |
| Nombre | aucun | [lu] `#` = numéro ou mot-clé ; un musicien peut y lire un dièse | sans dessin | non | La valeur, un nombre entier |
| Choix | partiel | [lu] trois lignes à points = liste (Lucide, Tabler, Phosphor) | garder | avec son nom | Trois lignes à points, le premier point plus gros |
| Marche | fort | [lu] cercle ouvert et trait vertical (Lucide `power`, Fontaudio `powerswitch`) | garder | **oui** | Le symbole marche/arrêt, inchangé |

## 3. Les confusions, et ce qui les lève

| Confusion | Levée par |
|---|---|
| Graves, Médiums, Aigus, Seuil et Retours : cinq dessins en barres | clé de fa, `MID`, clé de sol, valeur, trois noires ; aucune barre |
| Attaque, Maintien et Relâche : trois morceaux du même trapèze | leurs valeurs et leurs noms |
| Rattrapage et Réduction = envoyer et télécharger | aucune flèche ; l'un devient Volume, l'autre une valeur |
| Coupe-grave, Coupe-aigu, Douceur et Fréquence : quatre courbes | clés barrées, et valeurs |
| Graves et Coupe-grave partagent la clé de fa | clé plus petite et trait large ; à vérifier à 26 px, surtout pour la clé de sol |
| Largeur, Stéréo et Profondeur : trois idées d'écart | valeur, `L R`, vague |
| Mélange et Stéréo : le même signe à deux cercles selon la source | aucun des deux ne l'emploie |
| Tonalité = contraste ou mode nuit, alors que namfoop a une lumière de scène | lune **et** soleil dans la même forme ; ne jamais employer cette paire pour la lumière de scène |
| Amorti = mode nuit | rideau |
| Présence = intelligence artificielle | pas d'étoile |
| Bias = batterie de l'appareil faible, ce qui inquiéterait sur scène | plots d'une pile 9 V, jamais le contour d'une batterie de téléphone ; ni rouge ni clignotement |
| Volume et Fuzz : deux haut-parleurs | de profil avec ondes, ou de face et déchiré |
| Temps et Vitesse : deux cadrans | cercle fermé à deux aiguilles, ou demi-cercle ouvert à une aiguille |
| Division et Retours : deux dessins de notes | une seule grande figure, ou trois petites qui s'éteignent |
| Bouton et Vitesse : cercle et aiguille | Bouton n'a pas de dessin |

## 4. Les noms à changer

| Nom | Proposition | Raison |
|---|---|---|
| **Tonalité** | **Tone** | dans namfoop, la tonalité est celle du morceau (guide, repère `{key}` du prompteur) ; `TONE` est le mot de la pédale [supposé pour l'usage oral] |
| **Retours** | **Répétitions** | « retours » désigne déjà les retours de scène et in-ear ; c'est aussi le mot du guide, et celui de `REPEATS` |
| **Hauteur** | **Note**, ou **Accordage** selon l'effet | « hauteur » peut se lire comme une dimension ou un niveau |
| **Rattrapage** | **Volume** | c'est ce que fait le bouton sur un compresseur en pédale |
| Relâche | Relâchement | l'aide française d'Apple dit « relâchement » [extrait] ; « relâche » évoque un théâtre fermé |
| Taux | Ratio | le même mot en français et en anglais, écrit sur les pédales [extrait] |
| Largeur | Largeur (Q) | évite de la prendre pour la largeur stéréo |
| Réduction | Coupure pour le gate | « le gate coupe les notes » ; pour le ducking, garder Réduction |

## 5. Pour le dessin

- Priorité aux **19 dessins** : haut-parleur, flamme, haut-parleur déchiré, pile 9 V, clé de fa, clé de sol, les
  deux clés barrées, lune-soleil, bémol-dièse, horloge, figure de note, trois noires, compteur, vague, sablier,
  rideau, liste, marche.
- Les inscriptions et les valeurs partagent **une seule** écriture, grasse et étroite : elles forment une famille.
- Dessiner d'abord à 16 px, taille réelle de la pastille dans la chaîne. Ce qui ne s'y lit pas se simplifie.
- Les dessins les plus risqués, **[supposé]** : lune-soleil, vague, rideau et clé de sol barrée. Si l'un échoue au
  test, il prend sa valeur, sans chercher une autre image.

## 6. Le test à refaire

Montrer chaque signe à 26 px, d'abord **seul et sans choix de réponses** (« à quoi sert ce réglage ? »), puis avec son
nom (« qu'est-ce que ça change au son ? »). Un guitariste et une personne qui n'a pas vu la première version valent
mieux que le même testeur. Un « oui » du tableau raté devient « avec son nom » ; un « avec son nom » raté prend sa valeur.

## 7. Sources

**Paquets ouverts et regardés [lu].** On relève des conventions ; aucun tracé n'est repris.

| Paquet | Licence |
|---|---|
| npm `@iconify-json/fad` 1.2.1 (Fontaudio) | CC BY 4.0 pour les icônes |
| npm `@iconify-json/material-symbols` 1.2.103, `@mdi/svg` 7.4.47, `@carbon/icons` 11.94.0 | Apache 2.0 |
| npm `lucide-static` 1.96.0 | ISC |
| npm `@tabler/icons` 3.62.0, `@phosphor-icons/core` 2.1.1, `@fluentui/svg-icons` 1.1.348 | MIT |
| Ubuntu `calf-plugins` 0.90.3, `lmms-common` 1.2.2, `mixxx-data` 2.4.0 | logiciels libres ; licence de chaque image non vérifiée, donc ne rien en reprendre |

**Extraits de recherche [extrait]**, pages non ouvertes :

- Pédales et multi-effets : [Zoom MS-60B, français](https://zoomcorp.com/media/documents/F_MS-60B_FX-list.pdf) et
  [anglais](https://zoomcorp.com/media/documents/E_MS-60B_FX-list_v2.pdf),
  [Boss GT-10B](https://www.manualslib.com/manual/438147/Boss-Gt-10b.html),
  [Boss OC-5](https://www.boss.info/US/products/oc-5) et [ses aînées](https://mixdownmag.com.au/features/gear-icons-boss-octave-pedals/),
  [préampli GR Dual Pre](https://www.bassgeardirect.com.au/wp-content/uploads/manuale_DUAL-pre.pdf).
- Delay : [Roland DM-101](https://static.roland.com/manuals/dm-101_reference/eng/77300812.html),
  [glossaire Boss](https://articles.boss.info/?p=39575),
  [Strymon TimeLine](https://www.scribd.com/doc/183075247/TimeLine-UserManual),
  [Eventide](https://www.eventideaudio.com/?p=123625).
- Compresseur et gate : [Yamaha, la compression du bassiste](https://hub.yamaha.com/guitars/bass/a-bassists-guide-to-compression),
  [MXR M87](https://www.premierguitar.com/articles/MXR_M87_Bass_Compressor_Pedal_Review),
  [Apple, gate en français](https://support.apple.com/fr-afri/guide/final-cut-pro-logic-effects/lgex931a1816/mac).
- Fuzz et bias : [Dying Batt](https://www.premierguitar.com/tsvg-introduces-dying-batt-fuzz),
  [SolidGoldFX Fuzzbox](https://www.effectsdatabase.com/model/solidgold/fuzbox),
  [Ripped Speaker](https://www.zzounds.com/item--EHXRIPPED?siid=294023),
  [Dirt Transmitter](https://www.zzounds.com/item--ERQDIRT).
- Timbre : [Marshall, l'égalisation](https://www.marshall.com/fr/fr/backstage/beginners/understanding-basic-eq-how-to-shape-your-guitar-tone),
  [Fender, la présence](https://www.fender.com/articles/parts-and-accessories/be-in-the-moment-the-presence-control-explained),
  [coupe-bas des tables](https://www.prosoundweb.com/?p=42648).
- Réverbération : [Reverb.com](https://reverb.com/news/what-does-a-reverb-effect-do-the-basics) et
  [MusicRadar](https://www.musicradar.com/how-to/explainers-reverb-parameters-and-how-they-work) ; le moteur de recherche
  résume plusieurs pages ensemble, sans dire laquelle parle des rideaux.
- Compréhension des icônes : [Nielsen Norman Group](https://www.nngroup.com/articles/icon-usability/),
  [UserTesting](https://www.usertesting.com/blog/user-friendly-ui-icons/).
- Numéros IEC 5037 et 5038 : [table d'un contributeur de Wikipédia](https://de.wikipedia.org/wiki/Benutzer:Maxi123ID/IEC_60417_table),
  pas la norme elle-même.

**Ce qui n'a pas pu être lu**

- Les dessins de la norme IEC 60417 (accès payant ou bloqué) et ceux de SF Symbols : aucun argument n'en dépend.
- Les pages web et manuels eux-mêmes : le réseau de la session les bloque. Les façades de pédales n'ont donc pas
  été **vues**, seulement décrites.
- Les forums de bassistes. Aucune source ne définit « ça bave », « ça crache » ou « claquant », et peu de
  sources françaises parlent des réglages : le vocabulaire oral reste à demander à des musiciens.
