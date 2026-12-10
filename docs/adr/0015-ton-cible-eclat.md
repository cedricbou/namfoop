# ADR 0015 · Ce que l'écran répond : un ton, une cible, un éclat

**Statut : adopté** (décision de l'utilisateur, sur la maquette de la scène, 12/2026 ; issue #528,
épique #505). **Amende** l'[ADR 0009](0009-clavier-de-browse.md) sur un point : une touche possédée
qui ne change rien ne s'explique plus par une phrase, elle répond par un éclat. Le comportement
attendu est dans la spécification [`regles-interface.md`](../design/regles-interface.md) (§ 4 les
tons, l'éclat et la ligne ; § 8 la scène) ; cet ADR en dit la structure et le pourquoi.

## Le problème

Tout ce qu'un écran répondait arrivait sur la ligne du bas, d'une seule couleur, et y restait
jusqu'au message suivant. Trois défauts, tous vus sur scène :

- **on ne regarde pas en bas** quand un geste ne donne pas ce qu'on attend : on regarde là où le
  changement devait se produire — le son, le morceau, le bandeau ;
- **une phrase coûte une lecture** : buter en fin de set disait « fin du set », une touche d'édition
  sur scène affichait plus de cent caractères, un son qui ne chargeait pas affichait l'erreur brute
  du système ;
- **rien ne distinguait** un changement, un refus et une panne, et rien ne s'effaçait : un message
  vieux d'une minute se lisait comme s'il venait d'arriver.

L'ADR 0009 avait posé la règle inverse du silence — « quand une touche n'a rien à faire là, elle
le dit » — pour qu'un appui ne reste jamais sans réponse. La réponse reste due ; c'est sa forme qui
change.

## La décision

### Un message a un ton et une cible, et ne se dit que par là

On ne parle à l'écran que par `crate::notice` (`crates/namfoop/src/notice/`), et ses deux entrées
exigent **un ton et une cible** :

- `say(ton, cible, message, instant)` : l'éclat sur la cible, puis la ligne du bas ;
- `flash(ton, cible, instant)` : l'éclat seul, sans texte.

**Le ton** (`Tone`) décide du glyphe, de la couleur et de la durée : sans effet (`Bump`), info,
fait, attention, erreur. Le silence n'est pas un ton : c'est l'absence d'appel. « Coupé » non plus :
c'est un état de l'écran.

**La cible** (`Target`) est l'élément que le message concerne, là où l'éclat se pose. C'est une
énumération **fermée** : le curseur, la ligne du bas (pour ce qui n'a rien à désigner), le tour de
l'écran (pour une erreur qui n'a rien à désigner), le bandeau de mode, un son, un morceau. Un écran
repris y ajoute les siennes, et un test exige que chacune soit dessinée par au moins un écran : une
cible que rien n'allume serait un message qui ne s'annonce nulle part.

**Le message** est une entrée nommée d'un catalogue, avec ses paramètres — un catalogue par écran
(`regles-interface.md` § 9). `say` reçoit l'entrée, jamais une phrase assemblée au vol : c'est ce
qui permet de vérifier d'un test la longueur, les glyphes et l'absence de touche citée, et ce qui
rendra une traduction possible.

### Une touche possédée qui ne change rien répond par un éclat, sans texte

Ce point **remplace** la phrase de l'ADR 0009 selon laquelle le propriétaire d'une touche sans
effet « explique » (« Pourquoi la pédale n'est pas éclipsable », « La propriété est statique ; les
gardes dynamiques ne font que parler »). Le propriétaire **répond** toujours, mais par l'éclat du
ton « sans effet » :

- au bout d'une liste, **le curseur** s'allume ;
- un refus qui tient à un **mode** allume le bandeau de ce mode : une touche hors de la liste
  blanche de la scène allume `SCÈNE`.

Le reste de l'ADR 0009 ne bouge pas : la propriété reste statique, les écrans qui ne sont pas des
espaces gardent leur liste blanche, et une touche **sans propriétaire** reste retenue dans
`State::unhandled` et tracée, sans rien à l'écran.

Pour les oracles, un éclat seul **est** une réponse : une touche qui ne fait qu'allumer sa cible
n'est pas « inerte ». Ils notent `[ton → cible]` à côté du texte, et trois règles s'y vérifient
(`browse/state/keyboard/signals.rs`, `browse/state/set/says.rs`) : ne rien changer et répondre
« sans effet » vont ensemble ; un refus ou une erreur a un ton et une cible ; aucun message ne cite
une touche.

### Les durées

Des constantes de `notice`, pas des réglages :

| Quoi | Durée |
|---|---|
| l'éclat | 350 ms, puis retiré net ; le tour de l'écran s'allume deux fois pour une erreur |
| la ligne d'une info ou d'un fait | 2 s |
| la ligne d'un refus (attention) | jusqu'au geste suivant |
| la ligne d'une erreur | 4 s au moins, puis jusqu'au geste suivant |

- **L'instant vient de l'horloge fournie à l'état**, jamais de l'horloge système : l'état reste
  pur et les durées se testent. L'expiration se fait dans `State::tick`, que la boucle appelle à
  chaque tour (30 ms) ; le dessin demande si l'éclat est allumé à cet instant-là.
- **Le geste suivant** est l'entrée d'une touche (`on_key`) et d'un geste au pied. Un message MIDI
  reçu d'Ableton n'est pas un geste du bassiste.
- **Une réponse remplace la précédente** : un éclat seul vide la ligne. Une erreur fait
  exception, elle **tient ses 4 s** : ni un geste, ni une information, ni un message sans ton ne
  l'effacent avant ; seul un refus ou une erreur plus récents la remplacent.
- **Le signe gardé** : la cible d'un refus ou d'une erreur garde `!` ou `✕` tant que sa ligne est
  là. Il part avec elle.
- La durée de l'éclat se juge au pédalier, sur la console du Pi : c'est une valeur à ajuster par
  l'essai, pas par le goût.

### Une seule fonction rend l'éclat

`notice/ui.rs` est le seul endroit où un ton devient un style : un écran dit quel élément il
dessine et son style au repos, et reçoit le style à poser. Les teintes viennent de
`crate::theme`, comme toutes les autres. Aucun écran ne recalcule une couleur d'éclat — c'est ce qui
garde le même blanc, le même ambre et le même rouge d'un écran à l'autre.

Le terminal ne fond pas : l'éclat est un **aplat tenu puis retiré**. La maquette le montre par un
fondu ; l'aplat en est la forme fidèle sur une console.

### Un écran à la fois

Les écrans passent à ce mécanisme un par un (`regles-interface.md` § 10), la scène d'abord. D'ici
là, `Notice::legacy` dit les messages sans ton, sans cible ni durée ; ses appels sont comptés par
zone dans `crates/namfoop/src/notice/legacy.txt`, et `scripts/check-arch.sh` refuse qu'un compte
monte. Une fonction partagée entre la scène et un écran non repris choisit entre la réponse des
règles et l'ancienne phrase par des entrées provisoires nommées (`State::answers_by_rules`,
`State::stage_bump`) : leurs appels sont comptés dans le même fichier, le contrôle en refuse un de
plus, et le compte tombe à zéro quand l'écran non repris répond comme la scène.

## Ce qu'on a écarté

- **Garder la ligne du bas seule, avec des couleurs par ton.** On ne la regarde pas quand le geste
  surprend : l'éclat sur la cible amène l'œil au bon endroit.
- **Un fondu simulé** par plusieurs teintes successives : la console du Pi n'a que les couleurs de
  base, et chaque image redessinée coûte sur un écran qui bat déjà la mesure.
- **Une cible libre** (une chaîne, une position à l'écran) : rien ne garantirait qu'un écran la
  dessine. La liste fermée se vérifie.
- **Un ton et une cible facultatifs.** Un message sans eux redevient une phrase de la ligne du
  bas ; l'obligation est dans la signature, donc dans le compilateur.
- **Une durée par message** : cinq tons suffisent, et une durée choisie à la main par message
  redevient une question à chaque phrase.
- **L'horloge système dans `notice`** : l'état ne se testerait plus sans attendre.

## Ce que ça change

- **`crates/namfoop/src/notice/`** porte le ton, la cible, les durées et le dessin de l'éclat.
- **L'oracle du clavier et l'oracle des commandes** notent `[ton → cible]` ; l'oracle des commandes
  gagne ce que l'écran répond à chaque geste au pied, mesuré en le jouant.
- **Une story qui reprend un écran** donne, pour chaque message, son ton et sa cible
  (`docs/style-issues.md`), ajoute ses cibles à `Target`, range ses phrases dans un catalogue et
  baisse le compte de sa zone dans `legacy.txt`.
