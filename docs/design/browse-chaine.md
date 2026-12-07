# Spécification · l'espace **Chaîne** de `browse` : l'éditeur de chaîne

**Ce que couvre ce fichier** : la chaîne en blocs telle qu'on l'édite à l'écran — synoptique,
vumètres, navigation, édition, réglages, enregistrement d'un preset. Décisions :
[ADR 0006](../adr/0006-chaine-en-blocs-et-parallele.md). La navigation entre espaces, le banc d'essai
et le **sélecteur sur place** d'un bloc `nam` / `ir` sont dans
[`browse-espaces.md`](browse-espaces.md) ; l'espace Set dans [`set.md`](set.md).

Ce qui **fait foi** pour le comportement : le code et l'oracle du clavier
(`crates/namfoop/src/browse/state/keyboard.ref.txt`), qui sont vérifiés à chaque commit. La maquette
[`browse-chaine.html`](browse-chaine.html) est une **illustration** validée avec l'utilisateur
(clavier, exemples, vumètres sur un signal simulé) : à ouvrir dans un navigateur, sans en reprendre le
JavaScript. Les noms de modèles et d'IR qu'elle montre (`b7k`, `svt`, `fuzz`, `sm57`, `8x10`…) sont
fictifs.

**Couleurs** : « magenta », « cyan », « vert », « jaune », « rouge » et « gris » désignent ici le
magenta électrique, le cyan néon, le vert signal, le jaune ambre, le rouge clip et le gris acier de la
[charte](../identite/charte.md), qui dit aussi quand le terminal les remplace par ses couleurs de base.

## 1. Ce qu'on édite

- Une **chaîne** = une suite de **blocs** entre `IN` et `OUT` : effets du catalogue, `nam` (modèle),
  `ir`, et **parallèles**.
- Un **parallèle** (`◆`) : 2 à **4 branches**, chacune une suite de blocs (vide = son direct), avec
  gain, polarité, muet, et un nom en mode copie. Modes : **copie** ou **bandes** (2 à 4 bandes, N-1
  coupures). Pas de parallèle dans une branche. Plusieurs parallèles peuvent se suivre.
- Le niveau, le master et le limiteur sont **hors** de l'éditeur : ils sont le cadre, en fin de chaîne.

## 2. Synoptique

Une ligne de blocs par branche, une ligne de vumètres au-dessus de chaque ligne de blocs (§ 3).

```
IN ─ gate -60 ─ ◆─┬─ < 150 Hz ─ son direct ──────── -2 dB ─┬─ peak ─ reverb ─ OUT
                  └─ > 150 Hz ─ nam·b7k ─ ir·sm57 ─  0 dB ─┘

IN ─ hpf 30 ─ comp 4:1 ─ ◆─┬─ propre ─ lpf 250 ─ comp 8:1 ─────────────   0 dB ─┬─ gate -50 ─ OUT
                           ├─ fuzz   ─ nam·fuzz ─ ir·4x10 ─ hpf 150 ─ -3 dB S ─┤
                           └─ ampli  ─ nam·svt ─ ir·8x10 ─ peak ─────    -4 dB ─┘
```

- Séries : blocs séparés par ` ─ `. Entrée d'un parallèle : `◆─` puis `┬─` (branche 1), `├─`
  (branches du milieu), `└─` (dernière). Sortie : ` ─┬` (branche 1, la ligne continue à droite),
  ` ─┤`, ` ─┘`. Sur les lignes de vumètres, sous un `├`/`└`/`┤`/`┘`, un `│` relie les branches.
- **Toutes les lignes d'un parallèle ont la même largeur** : étiquettes complétées à droite, blocs
  suivis de `─` jusqu'à la colonne des gains, gains alignés à droite. Les traits verticaux sont dans
  la même colonne sur toutes les lignes.
- Étiquette de branche : en copie, son nom (défaut `B1`…`B4`) ; en bandes, `< 150 Hz`,
  `150–600 Hz`, `> 600 Hz`.
- Branche vide : `son direct` (en gris italique).
- Sortie du parallèle : `◇` juste après la colonne des gains, sur la ligne de la branche 1.
- Gain : `-3 dB`, `+2 dB`, suivi de ` ø` si la polarité est inversée et de ` S` si solo ; `muet` à la
  place si muette.
- Étiquettes de blocs : `nam·<modèle>`, `ir·<ir>`, `lpf <freq>`, `hpf <freq>`, `comp <ratio>:1`,
  `gate <seuil>`, sinon le nom de l'effet.
- Couleurs : effets en clair, `nam` / `ir` en blanc gras, `◆` en jaune gras, en-têtes de branche en
  blanc gras, traits en gris. Bloc coupé : gris barré. Branche muette, ou hors solo quand une
  branche est en solo : toute la ligne assombrie. Curseur : fond cyan.
- Chaîne vide : `IN ─ (chaîne vide : a pour ajouter) ─ OUT`.
- **Volume du preset** (`,` / `.`), en gris, **après** l'étage d'alignement et juste avant
  `OUT` : `─ volume +3 dB ─ OUT`. C'est l'ordre du signal. Comme l'alignement, ce n'est pas un bloc
  (pas de curseur, pas de vumètre) ; il disparaît au neutre, et se lit aussi dans l'en-tête.
- **Alignement de niveau sur le DI** (`level = "match"`), en bout de chaîne juste avant `OUT`, en
  gris : `─ niveau DI -11.1 dB ─ OUT`. Ce n'est **pas un bloc** : pas de curseur dessus, pas
  de réglage, pas de déplacement, pas de vumètre. Sa valeur est celle de la chaîne **installée**
  (elle arrive avec sa table de vumètres, comme les barres) et change à chaque reconstruction. Il
  est caché quand la chaîne est vide ou quand le volume n'est pas aligné sur le DI. Il est là parce
  qu'il **annule tout bloc `gain`** de la chaîne : sans lui à l'écran, un `gain` sans effet sur
  `OUT` est incompréhensible. Un `gain` sous le curseur ajoute en plus un avertissement sous ses
  réglages (§ 6), et l'ajout d'un `gain` le dit dans le message.
- Titre du cadre : `chaîne — NAM actifs : N · parallèles : P`, plus ` ⚠ CPU ≈ ×N (à mesurer sur Pi 5)`
  en jaune **dès 2 NAM actifs** (le coût est linéaire et deux modèles restent confortables sur x86 :
  on alerte, on ne refuse pas). NAM actifs = blocs `nam` non coupés, dans une branche audible.
- Terminal trop étroit : défilement horizontal qui garde le curseur visible.

## 3. Vumètres

- Au-dessus de chaque bloc (largeur = celle de l'étiquette, 3 au moins), de chaque gain de branche
  (niveau de la branche avant la somme), de `IN` et de `OUT`.
- Crête de sortie, -60 à 0 dBFS sur la largeur, en huitièmes de caractère (`▏▎▍▌▋▊▉█`), barre
  fine (en terminal : choisir le rendu le plus discret lisible). Cyan, la couleur de l'espace ;
  jaune au-dessus de -9 dB ; rouge au-dessus de -1 dB (les gradations de la
  [charte](../identite/charte.md#les-gradations)).
- Balistique : montée immédiate, descente 28 dB/s ; rafraîchissement ~25 images/s.
- `comp` : la réduction de gain remplit la barre **en blanc depuis la droite** (20 dB =
  toute la barre, au moins une case dès 0,3 dB) ; montée immédiate, retour selon le `release` de l'effet.
- `gate` fermé : barre pleine **grise** ; se ferme en douceur (selon `release`), se rouvre
  tout de suite.
- Bloc coupé, branche muette ou hors solo : barre sombre.
- `v` masque / affiche toutes les lignes de vumètres.

## 4. Curseur et navigation (focus « chaîne »)

Positions possibles : un bloc hors parallèle ; le `◆` d'un parallèle ; l'**en-tête** d'une branche
(étiquette et gain, sélectionnés ensemble) ; un bloc dans une branche ; la **sortie** d'un parallèle
(le `◇` de son bord droit). Un clic (souris) sur un élément le sélectionne si le terminal le permet.

| Touche | Effet |
|---|---|
| → | bloc suivant ; depuis `◆` : en-tête de la branche 1 ; depuis un en-tête : premier bloc de la branche ; depuis le dernier bloc d'une branche (ou un en-tête de branche vide) : la **sortie** `◇` ; depuis la sortie : le bloc qui suit le parallèle |
| ← | inverse ; depuis un bloc qui suit un parallèle : sa **sortie** `◇` ; depuis la sortie : dernier bloc de la branche 1 (ou son en-tête si vide) ; depuis le premier bloc d'une branche : son en-tête ; depuis un en-tête : `◆` |
| ↓ / ↑ | dans un parallèle : branche suivante / précédente en gardant la position (bornée à la longueur de la branche, en-tête si vide) ; ↓ sur `◆` : en-tête de la branche 1 ; ↑ sur la branche 1 : `◆` ; ↑ sur la **sortie** : `◆` ; hors parallèle : rien |

### La sortie d'un parallèle (`◇`)

Le bord droit d'un parallèle est **une case qu'on vise**, et non un simple trait : sans elle, ajouter
un bloc après le parallèle demanderait de le poser dans une branche puis de l'en sortir avec `]`. Les
modeleurs du marché font de même du point de fusion un objet sélectionnable (bloc **Merge** chez
Line 6 Helix, **Mixer** chez Quad Cortex et Fractal), déplaçable sur le chemin principal. namfoop
garde son modèle — **le parallèle est un bloc** (ADR 0006) : `x` sur le `◆` le défait, `[ ]` le
déplace en entier :

```
IN ─ ◆─┬─ < 150 Hz ─ son direct ──── 0 dB ─┬─ ◇ ─ reverb ─ OUT
       └─ > 150 Hz ─ nam·… ─ ir·… ── 0 dB ─┘
```

- `a` sur la sortie ajoute **après le parallèle**, `i` **à la fin de la première branche** (le rang
  où la sortie se trouve, comme l'insertion avant un Merge chez Helix). Les messages disent où le
  bloc est allé.
- **Tout le reste du parallèle se règle depuis le `◆`** (`↑`) : mode et coupures, `+`, `x`, `[ ]`.
  Les autres touches sur la sortie le rappellent, sans rien faire.
- Le panneau du bas montre ce qu'elle somme (nombre de branches, mode, gains). La sortie n'a pas de
  réglage propre : le niveau de sortie et le mix du parallèle se règlent branche par branche.

## 5. Édition (focus « chaîne »)

| Touche | Effet | Message (barre du bas) |
|---|---|---|
| `a` / `i` | ouvre le catalogue ; ajoute le bloc choisi **après** / **avant** le curseur, dans sa branche. Sur `◆` : après / avant tout le parallèle. Sur un en-tête : en tête de la branche. Le curseur va sur le bloc ajouté. | `chorus ajouté` |
| `s` | sur un bloc hors parallèle : **le met en parallèle**. Si c'est un `nam` suivi d'un `ir`, les deux partent ensemble et le parallèle est en **bandes à 150 Hz** (grave : son direct ; aigu : `nam › ir`). Sinon : **copie**, B1 = son direct, B2 = le bloc. Curseur sur le bloc déplacé. Dans un parallèle : refusé. | `parallèle créé : crossover 150 Hz, grave = son direct, aigu = nam·b7k › ir·sm57` / `parallèle créé (copie) : B1 = son direct, B2 = chorus` / `un seul niveau de parallèle : sors le bloc avec [ ou ], ou ajoute une branche avec +` |
| `+` | dans un parallèle : ajoute une branche vide à la fin, curseur sur son en-tête. Bandes : ajoute une coupure = dernière × 4 (≤ 12 kHz). Au-delà de 4 : refusé. Hors parallèle : refusé. | `branche 3 ajoutée (son direct) : a pour y mettre un bloc` / `4 branches au maximum` / `+ s'utilise dans un parallèle (s pour en créer un)` |
| `x` / Suppr | bloc : le retire. En-tête : retire la branche (bandes : retire la coupure voisine) ; s'il ne reste qu'une branche, le parallèle est défait et ses blocs remis en série. `◆` : défait le parallèle en gardant la branche qui contient un `nam`, sinon la plus remplie. | `nam·b7k retiré` / `branche retirée : plus de parallèle, nam·b7k › ir·sm57 remis en série` / `parallèle défait : branche 2 gardée (nam·b7k › ir·sm57)` |
| `[` / `]` | déplace le bloc d'un cran dans la série. Un bloc hors parallèle voisin d'un parallèle y **entre** (branche 1 : au début avec `]`, à la fin avec `[`). Un bloc au bout d'une branche en **sort** (avant le parallèle avec `[`, après avec `]`). Sur `◆` : déplace tout le parallèle (sans entrer dans un autre). | `lpf 250 entre dans la branche 1 ({ } pour changer de branche)` / `lpf 250 sort du parallèle` |
| `{` / `}` | bloc dans une branche : le passe dans la branche du dessus / dessous, à la même position (bornée). | |
| `b` | bloc : coupé / actif. En-tête : muet. | `lpf 250 coupé` |
| `m` / `o` / `p` | branche (en-tête ou bloc de la branche) : muet / solo / polarité inversée. | `solo : oui` |
| Entrée, Tab | focus « réglages » (§ 6) si l'élément en a. Sur un bloc `nam` / `ir`, Entrée ouvre le **sélecteur sur place** (§ 5 de [`browse-espaces.md`](browse-espaces.md)) | |
| Échap | ne quitte **jamais**. | `Échap revient en arrière mais ne quitte jamais : q pour quitter` |
| `v` | vumètres affichés / masqués. | `vumètres masqués` |
| `,` / `.` | **volume du preset** : -1 dB / +1 dB, borné à [-24, +12]. Appliqué **après** l'alignement de niveau sur le DI, donc le seul gain du preset que cet alignement n'annule pas. Enregistré dans le `.preset.toml`, compte comme une modification. **Vivant** : s'entend au bloc suivant, sans reconstruction. | `volume du preset +3 dB — après l'alignement sur le DI, S pour l'enregistrer` / `volume du preset : -24 dB, c'est la borne` |
| `t` | déplie / replie le TOML du preset (replié par défaut, une ligne `▸ preset TOML (t)`). | |
| `S` | enregistrer le preset (§ 8). | |
| `n` | **nouvelle chaîne vierge** (§ 8). | `nouvelle chaîne vierge : a ajoute un bloc (son direct en attendant)` / `la chaîne est déjà vierge : a ajoute un bloc` |
| `q` | quitter (§ 8). | |

**Catalogue** (fenêtre au-dessus du synoptique) : titre `ajouter après le curseur` (ou `avant`),
filtre tapé au clavier (les noms qui **commencent** par le filtre d'abord, puis ceux qui le
contiennent dans le nom ou l'aide), ↑↓, Entrée ajoute, Échap annule, Retour arrière efface. Le
catalogue contient les effets, `nam` et `ir` ; pas de parallèle (on le crée avec `s`).

Chaque changement s'écoute après le délai d'écoute (reconstruction de la chaîne + fondu) — **sauf le
volume du preset** (`,` / `.`) et le **tempo**, qui sont des **paramètres vivants**
([ADR 0007](../adr/0007-parametres-vivants.md)) : la chaîne qui joue lit leur valeur une fois par
bloc, donc le réglage s'entend au bloc suivant, lissé sur 20 ms, sans rien rebâtir.

## 6. Réglages (focus « réglages »)

↑↓ choisit le réglage, ←→ change la valeur (Maj : pas fin = pas / 10), Échap / Entrée / Tab
reviennent à la chaîne. Une barre (20 cases) montre la position dans la plage, en cyan sous le
curseur et en gris au repos ; l'aide du réglage s'affiche dessous.

- **Bloc** : ses paramètres (`dsp::fx::ParamInfo`). `nam` : modèle (et niveau) ; `ir` : IR
  (et mix). Titre : `comp : compresseur · branche 2 (> 150 Hz)` pour un bloc dans une branche.
- **`◆`** : titre `parallèle : 3 / 4 branches, retards alignés automatiquement`.
  - `mode` : copie / bandes (←→). Passer en bandes fixe les coupures à 150 / 600 / 2400 Hz
    (selon le nombre de branches) ; passer en copie nomme les branches sans nom `B1`…
  - en bandes, `coupure 1`… : pas multiplicatif ×1,06 (Maj : ×1,01), arrondi à 10 Hz au-dessus de
    200 Hz, borné à 20 Hz–12 kHz et à ×1,25 des coupures voisines ; barre en échelle log.
  - dessous : `Entrée pour régler · + ajoute une branche · x défait le parallèle (garde la branche de l'ampli)`.
- **En-tête de branche** : `gain` (-60 à +12 dB, pas 0,5), `phase` (0° / 180°), `mute`, `solo`.

## 7. En-tête et barre d'aide

- En haut à droite : `preset : <nom> ✓`, ou `preset : <nom> ● non enregistré (S)` dès que la chaîne
  diffère du preset enregistré (comparaison d'états).
- Barre d'aide selon l'élément sous le curseur :
  - bloc : `←→ série  a/i ajouter  s mettre en parallèle  [ ] déplacer (entre dans un parallèle)  x retirer  b couper  Entrée régler`
  - `◆` : `↓ branches  + branche  Entrée mode et coupures  [ ] déplacer le parallèle  x défaire  a/i ajouter après / avant`
  - en-tête : `↑↓ branche  Entrée gain, phase  m muet  o solo  p phase  + branche  x retirer la branche  a ajouter au début`
  - bloc de branche : `←→ série  ↑↓ branche  { } changer de branche  [ ] déplacer (sort aux extrémités)  a/i ajouter  x retirer  Entrée régler`
  - réglages : `↑↓ réglage  ←→ valeur  Maj+←→ pas fin  Échap retour à la chaîne`
- Ligne de commande équivalente : affichée si la chaîne s'exprime en options (`-m`, `-i`, `--pre`,
  `--post`, `--crossover`), sinon `chaîne à enregistrer en preset (S)`.

## 8. Enregistrer et quitter

- `S` : fenêtre `Enregistrer le preset`, `nom : <nom actuel>` modifiable ; Entrée enregistre
  (`preset « <nom> » enregistré dans la bibliothèque`), Échap annule (`enregistrement annulé`).
- `q` sans modification : quitte. Avec modification : la question `Quitter ?`
  ([`pilotage-au-pied.md`](pilotage-au-pied.md) § 8), qui liste les presets qui ont des réglages
  non enregistrés (§ 9 du pilotage au pied : ils les gardent jusqu'à l'extinction) et le set, avec
  `S` enregistrer tout puis quitter, `Q` quitter sans enregistrer, `Échap` rester (défaut).
  **Toute autre touche reste** ; Maj, Ctrl, Alt seuls n'ont aucun effet.
- **Changer de preset ne demande rien** : le preset quitté garde ses réglages (un brouillon, en
  mémoire), marqué `●` dans la banque. `d` propose d'y renoncer (`Revenir à « <nom> » tel
  qu'enregistré ?`).
- `n` (**chaîne vierge**) : la chaîne devient vide, le curseur `Empty`, et le preset courant
  est **détaché** (`preset = None`) — l'en-tête n'annonce plus de preset et `S` proposera donc un
  nom neuf au lieu de réenregistrer par-dessus l'ancien. La chaîne vide devient la référence du
  « non enregistré » (`mark_start`), et on arrive dans l'espace Chaîne (c'est là qu'on bâtit).
  Le preset quitté garde ses réglages ; seule une **chaîne sans nom** modifiée fait demander
  d'abord (`La chaîne sans nom n'est pas enregistrée`), comme pour la bascule de preset : `S`
  l'enregistrer d'abord, `Entrée` repartir quand même, `Échap` rester (défaut). `n` marche depuis les deux
  espaces et depuis la fenêtre de la banque (qu'il referme) ; sur une chaîne déjà vide et sans
  preset, il ne fait rien et le dit.

## 9. Exemples, et le format enregistré

Crossover DI, le cas courant : `gate › ◆ bandes 150 [-2 dB : son direct | nam b7k › ir sm57] › peak
+2 › reverb mix 15`.

Trois branches, inspiré du son de Hysteria (approximation avec le catalogue actuel : la fuzz est une
capture NAM) : `hpf 30 › comp 4:1 › ◆ copie [propre : lpf 250 › comp 8:1 | fuzz -3 dB : nam fuzz › ir
4x10 › hpf 150 | ampli -4 dB : nam svt › ir 8x10 › peak 1200 +3] › gate -50`.

Quatre bandes : `comp › ◆ bandes 100 / 400 / 1600 [direct | nam svt › ir 8x10 | -3 dB : nam fuzz › ir
4x10 | -6 dB : chorus] › delay`.

**Le format enregistré est structuré**, écrit par `serde` (`dsp::preset`), et non compact. La raison
est précise : une syntaxe compacte n'écrirait que ce qui diffère du défaut, donc changer un jour la
valeur par défaut d'un paramètre changerait **en silence** le son des presets déjà enregistrés. La
forme retenue écrit **tous** les paramètres, est uniforme à l'intérieur d'une branche, et ne demande
aucun analyseur maison. L'écran la replie de toute façon (`t`).

```toml
name = "Chill verse"

[[block]]
kind = "nam"
file = "nam/MESA _ BOOGIE BASS 800D/MESA BASS 800D - SEND - FAT CLASSIC ROCK.nam"
id = "m2z7"                 # filet : si le fichier a bougé, l'identifiant retrouve le son

[[block]]
kind = "fx"
on = false                  # bloc coupé (`b`) : gardé tel quel
[block.fx]
type = "gate"
threshold = -60.0
hysteresis = 6.0
# … tous les paramètres de l'effet

[[block]]
kind = "split"
mode = "bands"              # ou "copy"
freqs = [150.0]
  [[block.branch]]
  gain_db = -2.0            # branche vide = son direct
  [[block.branch]]
  gain_db = 0.0
    [[block.branch.block]]
    kind = "ir"
    file = "ir/Mesa Powerhouse 410 & 410+215/Mesa Powerhouse 410 (SM57 + MD421).wav"
    id = "iq60"
```

Les fichiers vivent dans `library/presets/<nom>.preset.toml` et sont **indexés comme les mélanges
d'IR** : identifiant court `p…`, recherche par mots-clés. Le solo n'est jamais enregistré ;
le muet et la polarité d'une branche, si. Le gain d'entrée propre à un modèle reste dans
`library/overrides.toml`, le trim et le niveau dans la config.

## 10. La frontière avec la Bibliothèque

**Aucun onglet de la Bibliothèque n'écrit dans la chaîne**, et aucune touche de la Chaîne ne
sélectionne dans la bibliothèque : le modèle et l'IR d'un bloc se choisissent **sur place**, par
Entrée sur le bloc (§ 5 de [`browse-espaces.md`](browse-espaces.md)). C'est ce qui permet de
travailler un son au banc d'essai sans toucher à la chaîne qu'on a composée.

## 11. Tests attendus

Logique dans `browse::state` (pure, horloge fournie) : chaque règle des § 4 à 8, et l'oracle du
clavier mesure chaque touche dans chaque contexte. Rendu avec `TestBackend` / `screen_text` : les
exemples du § 9, alignement des colonnes, assombrissements.
De bout en bout : pseudo-terminal, `--no-config --backend sim`, bibliothèque jetable,
`NAMFOOP_BROWSE_TRACE` pour vérifier la chaîne réellement installée.
