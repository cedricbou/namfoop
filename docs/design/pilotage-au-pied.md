# Spécification · piloter namfoop au pied

**Ce que couvre ce fichier** : piloter `namfoop browse` et la scène `namfoop run --set` avec un
pédalier à quatre switchs, le Hotone Ampero Control, aussi bien qu'au clavier — jouer, viser un
morceau, la couche d'outils, l'accordeur et le tap tempo, la seule forme de Question, les brouillons
de preset, les fenêtres restées au clavier, la touche `j`, et ce que `namfoop midi` et la fiche en
montrent. Les trois couches (commandes, gestes, liaisons) et les CC des switchs sont dans
l'[ADR 0014](../adr/0014-commandes-gestes-liaisons.md), les étages du clavier dans l'[ADR 0009](../adr/0009-clavier-de-browse.md), les
conventions MIDI dans l'[ADR 0011](../adr/0011-midi-conventions-fractal.md), les appareils et les
canaux dans l'[ADR 0012](../adr/0012-midi-appareils-et-canaux.md), l'horloge et le tap dans
l'[ADR 0008](../adr/0008-tempo-et-divisions.md). Le set et la vue scène sont dans [`set.md`](set.md),
l'accordeur dans [`accordeur.md`](accordeur.md), les trois espaces dans
[`browse-espaces.md`](browse-espaces.md), l'écran MIDI dans [`midi.md`](midi.md), le changement
d'instrument dans [`instruments.md`](instruments.md) § 8 : ce fichier y renvoie sans les recopier.

**État** : spécification **à livrer**. Rien ici n'est vérifié par un test : c'est la cible que
suivent les stories de l'épique « Piloter namfoop au pied, sans jamais rester coincé ». À mesure
qu'elles sont livrées, le code, l'oracle des commandes et les tests font foi, et ce paragraphe se
retire.

Quatre maquettes, des **illustrations actionnables** validées avec l'utilisateur, à ouvrir dans un
navigateur : les touches 1 à 4 y font l'appui et le relâcher d'un pied. Leurs réglages par défaut
sont les décisions. Le set, les sons et les textes qu'elles montrent sont fictifs, et leur
JavaScript n'est pas à reprendre.

| Maquette | Ce qu'elle montre |
|---|---|
| [`pilotage-au-pied-morceau.html`](pilotage-au-pied-morceau.html) | viser un morceau puis le jouer (§ 5) |
| [`pilotage-au-pied-outils.html`](pilotage-au-pied-outils.html) | la couche d'outils, ses listes, le retour au jeu (§ 6, § 10) |
| [`pilotage-au-pied-question.html`](pilotage-au-pied-question.html) | la Question et les brouillons de preset (§ 8, § 9) |
| [`pilotage-au-pied-listes.html`](pilotage-au-pied-listes.html) | les mêmes gestes dans les trois espaces, ③ ④ (§ 4, § 7) |

La maquette des listes fait foi pour ③ ④ : ④ tape le tempo, 3 tenu ouvre l'accordeur. Les trois
autres montrent l'accordeur sous ④ ; c'est la seule chose à n'en pas reprendre.

**Couleurs** : « vert », « ambre », « violet », « gris » et « blanc » désignent le vert signal, le
jaune ambre, le violet UV, le gris acier et le blanc pur de la [charte](../identite/charte.md). Les
espaces gardent leurs couleurs (Bibliothèque magenta, Chaîne cyan, Set vert). Ce qui joue est vert,
ce qui est visé est ambre et clignote (l'ambre dit « demande attention », comme dans
[`midi.md`](midi.md)), la basse coupée est violette, et la couche d'outils et ses listes sont en **bleu outils**, la teinte
que la charte leur réserve.

## 1. Le besoin et les règles

Sur scène, la basse dans les mains, piloter namfoop avec quatre switchs : changer de son et de
morceau, choisir un set, changer d'instrument, s'accorder, taper le tempo — et ne jamais rester
coincé devant une fenêtre que seul le clavier sait fermer.

1. **Jamais bloqué.** Depuis n'importe quelle surface, un geste ramène au jeu : 4 tenu au pied, `j`
   au clavier. Tout se referme avec sa réponse sûre, le son revient, le clic continue.
2. **Au pied, on joue et on configure ; on ne crée pas.** Choisir un son, un morceau, un set, un
   instrument, s'accorder, taper le tempo, enregistrer un preset. Bâtir une chaîne reste au clavier.
3. **L'écran ne nomme pas le mécanisme.** Ce qui joue reste fixe et vert, à sa place ; ce qui est
   visé clignote. Les messages disent ce qui s'est passé ou ce qu'on peut faire ensuite, jamais
   « appui long » ni « CC 106 ».
4. **Les automatismes passent toujours.** Un Program Change ou un CC venu d'Ableton referme ce qui
   attend (morceau visé, Question, outils) avec sa réponse sûre, puis agit.
5. **Un son, un appui.** Un son change tout de suite, jamais par une attente, jamais par une
   question.
6. **Le parcours est progressif.** Un ordinateur et un clavier suffisent ; un pédalier s'ajoute pour
   la scène ; un matériel intégré, avec un affichage plus graphique, viendra par le même modèle.

## 2. Le vocabulaire

| Mot | Ce qu'il veut dire |
|---|---|
| **Surface** | Ce qui a le clavier et le pédalier à un instant : un espace au jeu, la couche d'outils, une liste des outils, l'accordeur, une Question, une fenêtre restée au clavier. Une seule à la fois ; elle décide de tout. |
| **Commande** | Une chose que le bassiste fait, nommée par un verbe, propre à une surface. Le vocabulaire est fermé : la table du § 13. |
| **Geste** | Ce qu'un appareil produit : une touche ; pour un switch, l'appui, le relâcher, la frappe (appui puis relâcher avant 600 ms) et le maintien (600 ms sans relâcher). |
| **Liaison** | Un geste vers une commande, par surface, pour une famille d'appareil. Le clavier et l'Ampero Control sont les deux premières. |
| **Le jeu** | La surface où l'on joue : l'espace Set (et la scène `run --set`), l'espace Chaîne, l'espace Bibliothèque. |
| **Couche d'outils** | Ce qui n'a pas de switch, derrière 4 tenu : des entrées par pages de trois, dont certaines ouvrent une liste. |
| **Question** | La seule forme de ce que namfoop demande : un titre, deux ou trois réponses en verbes, une réponse sûre. |
| **Retour au jeu** | Tout refermer avec la réponse sûre et rendre le son : 4 tenu de partout, `j` au clavier. |

Dans ce fichier, ① ② ③ ④ désignent la **frappe** d'un switch, « n tenu » son **maintien**.

## 3. Commandes, gestes, liaisons

Trois couches, pour qu'un autre pédalier ou un autre affichage ne touche pas aux deux autres :

1. **Les commandes**, par surface : le contrat. Une refonte de l'affichage le garde.
2. **Les gestes** : namfoop les fabrique à partir des messages reçus. Le détecteur de maintien ne
   connaît aucune commande.
3. **Les liaisons** : le clavier est déclaré dans la table des touches (ADR 0009) ; un pédalier
   l'est dans un gabarit, comme les gabarits MIDI de l'ADR 0011. Jamais « switch 4 » dans la
   logique : toujours une commande.

**Le pédalier.** Les quatre switchs sont en mode Momentary : l'Ampero Control envoie son groupe A à
l'appui et son groupe B au relâcher, avec le CC et la valeur qu'on choisit. namfoop réserve
**quatre CC aux switchs, 105 à 108 par défaut**, 127 à l'appui et 0 au relâcher. Ils appartiennent
au canal (`cc_switch`, redit par canal comme `cc_sound`), dans la famille des CC non définis de la
norme, à côté de 103 et 104. Le pédalier ne porte aucune logique.

**Le maintien dure 600 ms.** Ce que fait une frappe dépend de ce que le switch porte :

| Le switch porte… | La frappe part… | Pourquoi |
|---|---|---|
| aucun maintien | à l'appui | rien à attendre |
| un maintien, et un son | au relâcher | il faut savoir que ce n'est pas un maintien ; un son ne se date pas après coup |
| un maintien, et le tap tempo | datée à l'appui, confirmée au relâcher | le relâcher écarte le maintien, la date de l'appui garde le tempo exact |
| un maintien, et autre chose | au relâcher | même raison que le son |

Les sons des switchs 1 à 3 partent donc au relâcher, prix des maintiens qu'ils portent ; le délai
est le temps que le pied se lève. Il se mesure avec le pédalier réel : s'il gêne, la seule issue
est de retirer les maintiens des switchs 1 à 3, pas d'accélérer le relâcher.

**Un appareil qui ne sait qu'appuyer** (un switch en mode Single, un CC au relâcher, Ableton) ne
passe pas par les gestes : il lie un CC direct à une commande entière — le son (CC 34), le tap
(CC 14), l'accordeur (CC 15), le morceau précédent et suivant (CC 103, 104), l'instrument (CC 102).
Pas de maintien, donc ni visée ni outils, mais rien de bloqué. C'est aussi le chemin d'un pédalier à
nombreux switchs. Il n'y a pas de processus à part (side-car) : le détecteur de gestes et les
gabarits vivent dans namfoop.

**Un autre pédalier** change le nombre d'entrées par page de la couche d'outils, pas la mécanique :
un gabarit de plus. Le gabarit de l'Ampero Control, dont l'[ADR 0014](../adr/0014-commandes-gestes-liaisons.md)
fixe la forme et le pourquoi :

```toml
name = "Hotone Ampero Control"
switches = 4
cc_switch = [105, 106, 107, 108]   # 127 à l'appui, 0 au relâcher
# les liaisons par défaut sont celles du § 13 ; un gabarit peut les redire
```

## 4. Le jeu

Les huit gestes du jeu — quatre frappes, quatre maintiens — sont tous pris. ③ ④ et leurs maintiens
**ne changent jamais d'un espace à l'autre** ; ① ② portent l'élément de l'espace, leurs maintiens le
niveau au-dessus.

| | Set et scène | Chaîne | Bibliothèque |
|---|---|---|---|
| ① ② | sons 1 et 2 du morceau joué | preset précédent / suivant, entendu tout de suite | ligne précédente / suivante, entendue après le délai d'écoute |
| 1 tenu / 2 tenu | viser le morceau précédent / suivant (§ 5) | une page de presets en arrière / en avant | une page de lignes en arrière / en avant |
| ③ | son 3 du morceau joué | libre | libre |
| 3 tenu | l'accordeur | l'accordeur | l'accordeur |
| ④ | le tap tempo | le tap tempo | le tap tempo |
| 4 tenu | la couche d'outils | la couche d'outils | la couche d'outils |

- **La Chaîne est la banque de presets** : ① ② y chargent le preset voisin, préchargé, entendu
  tout de suite. Un preset qui a un brouillon s'entend avec son brouillon (§ 9).
- **La Bibliothèque écoute en passant**, comme ↑↓ au clavier ([`browse-espaces.md`](browse-espaces.md)
  § 3). Ses onglets Modèles, IR, Mélange sont des lignes de « espace ▸ » (§ 6) : pas de geste
  d'onglet. « Mettre dans la chaîne » reste au clavier (Entrée) ; ③ y est libre.
- **Une page**, ce sont dix lignes, comme PgUp PgDn dans la Bibliothèque : la hauteur affichée
  varie avec l'écran, le geste non. Un saut de page ne charge rien en route : on entend
  l'arrivée. Il s'arrête au bout de la liste, et du bout repart à l'autre bout.
- **Toutes les listes bouclent, sauf le Set** : au dernier morceau, 2 tenu dit `fin du set`.
- **On ne tape pas de filtre au pied.** Le filtre tapé au clavier reste actif et s'affiche dans
  l'en-tête ; les gestes parcourent la liste filtrée.
- **Sur scène**, rien ne s'édite ([`set.md`](set.md) § 9) : la couche d'outils n'a pas de
  « preset ▸ » ni d'« espace ▸ ».

**La barre du bas dit ce que font les quatre switchs**, frappe et maintien, sur la surface
courante, dès qu'un switch a été reçu dans la session : le premier CC de switch prouve qu'un
pédalier en Momentary est là, et la barre des switchs remplace celle du clavier jusqu'à la fin de
la session. Rien ne s'enregistre ; le premier appui agit normalement. La barre se calcule depuis la
liaison active : un gabarit à trois switchs y montre trois cases, des gestes redits s'y lisent.
Le nom d'un appareil ne suffit pas à reconnaître un pédalier (derrière une interface DIN, il porte
le nom de l'interface), et les CC de switch ont une valeur par défaut sur tout canal : ni l'un ni
l'autre ne déclenche la barre.

```
 ① son 1 · Fuzz  · tenu : ◀ morceau   ② son 2 · Clair · tenu : morceau ▶   ③ son 3 · Octave · tenu : accordeur   ④ ♩ tap tempo · tenu : outils
```

Dans la Chaîne : `① ◀ preset · tenu : page ◀   ② preset ▶ · tenu : page ▶   ③ — · tenu : accordeur   ④ ♩ tap tempo · tenu : outils`.
Un switch sans commande montre `—`.

## 5. Le morceau visé

Un morceau **se vise, puis se joue**, comme ↑↓ puis Entrée au clavier ([`set.md`](set.md) § 5).

- **1 tenu / 2 tenu** visent le morceau précédent / suivant ; chaque maintien avance d'un pas. Le
  son courant continue : rien ne change à l'oreille.
- **Pendant qu'un morceau est visé, ① ② ③ sont ses sons** : le switch du son le joue, tout de suite
  sur ce son-là. Un switch sans son dit `« Néon » n'a pas de son 2` et ne change rien.
- **④ oublie la visée** ; **6 secondes sans geste** aussi. Dans les deux cas rien n'a changé, et le
  message dit `tu joues toujours 2 Le Phare`.
- **4 tenu** oublie la visée et ramène au jeu.
- Un Program Change ou un CC venu d'Ableton oublie la visée et agit.

À l'écran, ce qui joue reste fixe et vert ; ce qui est visé clignote en ambre :

```
 namfoop browse  1 Bibliothèque  2 Chaîne  [3 Set]   → 3 Néon               ♩ 124 4/4   preset Fuzz
┌ ♪ Groupe 1 · Live Mairie · 2/6 ─────────┐┌ → 3 Néon   ① Octave · ② — · ③ —   ④ annuler ─────────────┐
│   1 Ouverture        ♩96                ││ 3 Néon   ♩100 4/4                                          │
│ ▶ 2 Le Phare         ♩124               ││                                                            │
│      ● Fuzz                             ││    ① Octave                                                │
│      ○ Clair                            ││                                                            │
│      ○ Octave                           ││ tu joues : Le Phare · Fuzz                                 │
│ → 3 Néon             ♩100               ││                                                            │
│      ① Octave                           ││                                                            │
│   4 Marée basse      ♩82 6/8            ││                                                            │
└─────────────────────────────────────────┘└────────────────────────────────────────────────────────────┘
 ① → Néon · Octave   ② —   ③ —   ④ ✕ annuler · tenu : retour au jeu
```

- **En-tête** : `→ 3 Néon`, en aplat ambre, clignote après le nom de l'espace.
- **Set list** : la flèche `→` et les sons numérotés ① ② ③ du morceau visé clignotent ; le morceau
  joué garde son `▶` vert et son son `●`.
- **Colonne du prompteur** : le morceau visé en titre, le son que chaque switch jouerait, et ce qui
  joue.
- **Barre du bas** : `① → Néon · Octave`, le switch et ce qu'il jouerait.

Au clavier, → ← jouent le morceau voisin sans viser ([`set.md`](set.md) § 5) ; au pied on vise
toujours. Les deux commandes existent.

## 6. La couche d'outils

**4 tenu depuis le jeu** ouvre la couche d'outils : ce qui n'a pas de switch. Elle **remplace les
étiquettes des switchs**, dans la barre du bas et dans la colonne de droite ; elle ne coupe jamais
le son et n'expire jamais. Une entrée s'exécute et **la couche reste** ; on en sort par ④.

| Page | `browse` | Scène (`run --set`) |
|---|---|---|
| 1 | ① espace ▸ · ② tempo · clic ▸ · ③ preset ▸ | ① tempo · clic ▸ · ② instrument ▸ · ③ set ▸ |
| 2 | ① instrument ▸ · ② set ▸ | — |

- **Trois entrées par page**, le quatrième switch sort. **Deux pages au plus** : au-delà, c'est le
  signe qu'on en fait trop.
- **4 tenu** fait le tour des pages, en boucle ; sur une couche d'une seule page, il ramène au jeu.
  **1 tenu / 2 tenu** vont à la page d'avant ou d'après. La sortie reste ④.
- L'en-tête porte `OUTILS 1/2` ; la colonne de droite liste les entrées sous leur switch.

```
┌ OUTILS · page 1/2 · ① espace ▸ · ② tempo · clic ▸ · ③ preset ▸ · ④ sortir ┐
│   ① espace ▸ (Modèles, IR, Mélange, Chaîne, Set)                          │
│   ② tempo · clic ▸ (taper le tempo, clic allumé / éteint)                 │
│   ③ preset ▸ (enregistrer, revenir à l'enregistré)                        │
│   ④ ✕ sortir   · tenu : page suivante, en boucle                          │
│                                                                           │
│ le son ne change pas                                                      │
└───────────────────────────────────────────────────────────────────────────┘
```

**Les listes des outils** — espace, instrument, set — se parcourent comme les morceaux : ① ② visent
la ligne (rien ne change), ③ choisit, ④ revient aux outils, 4 tenu ramène au jeu.

- **espace ▸** s'ouvre sur l'espace courant ; ses lignes sont `1 Bibliothèque › Modèles`,
  `1 Bibliothèque › IR`, `1 Bibliothèque › Mélange`, `2 Chaîne`, `3 Set`. La Bibliothèque s'ouvre
  sur la ligne que la chaîne utilise.
- **instrument ▸** liste les instruments, celui qui joue marqué `(joué)`. Changer demande ③ une
  seconde fois dans les 5 secondes (`Passer à 2 Fretless ? ③ encore (5 s) · ④ non`), comme le geste
  refait du CC 102 ([`instruments.md`](instruments.md) § 8) : même set, même morceau, même son, un
  silence le temps de charger. L'instrument qui joue, choisi deux fois, se recalibre.
- **set ▸** liste les sets ; ③ ouvre le set choisi sur son premier morceau.

**preset ▸** : ① enregistrer, ② revenir à l'enregistré (une Question, § 8), ③ libre, ④ sortir. La
banque n'en fait pas partie : c'est l'espace Chaîne.

**tempo · clic ▸** : ① ② tapent, ③ allume ou éteint le clic, ④ ramène au jeu. Les frappes
s'oublient en entrant et en sortant.

## 7. L'accordeur et le tap tempo

**④ tape le tempo, 3 tenu ouvre l'accordeur**, sur le même côté du pédalier, dans tous les espaces.

- **Une frappe de ④** affiche le tempo deux secondes dans la colonne de droite (`♩ 124 du morceau ·
  une frappe n'a rien changé`) et ne change rien ; **deux frappes dans les deux secondes** fixent le
  tempo, affiché `♩ 118 (tap)` dans l'en-tête. Le tempo tapé suit l'[ADR 0008](../adr/0008-tempo-et-divisions.md).
  La frappe est datée à l'appui (§ 3).
- **3 tenu** coupe la basse et affiche l'accordeur, tel que le décrit [`accordeur.md`](accordeur.md)
  (§ 2 à § 9). ④ ou 3 tenu rendent le son ; tout geste de jeu — un son, un preset, une ligne — rend
  le son et agit ; viser un morceau ne le rend pas ; 4 tenu ramène au jeu. Le clic continue.
- **L'accordeur est une surface** : il ne s'ouvre qu'au-dessus du jeu (ce qui était ouvert se
  referme d'abord), et rien ne s'ouvre sous lui — ni la couche d'outils, ni une fenêtre. Seules la
  question « Quitter ? » et l'aide s'ouvrent par-dessus. Son clavier est dans
  [`accordeur.md`](accordeur.md) § 9.
- **Le clic** vit dans les outils, `tempo · clic ▸`.
- Au clavier, `*`, `u`, `k` gardent leurs touches, et `*` tape dans tous les espaces.

## 8. La Question

Tout ce que namfoop demande encore prend **une seule forme** :

```
┌ Quitter ? ─────────────────────────────────────────────────┐
│ Ceci n'est pas enregistré :                                │
│   ● Fuzz (drive 6,5)                                       │
│   ● le set « Groupe 1 · Live Mairie »                      │
│                                                            │
│ ▶ Rester                          Échap · Entrée   ③ · ④   │
│   Enregistrer tout (2) puis quitter            S           │
│   Quitter sans enregistrer                     Q           │
└────────────────────────────────────────────────────────────┘
```

- **Un titre qui pose la question**, une ou deux lignes de contexte, **deux ou trois réponses en
  verbes**. La réponse proposée est surlignée ; **la réponse sûre est toujours sous Échap et ④**.
- Au clavier : ↑ ↓ choisissent, Entrée valide la réponse surlignée, Échap répond la sûre, la lettre
  d'une réponse la donne directement. Au pied : ① ② choisissent, ③ valide, ④ répond la sûre, 4 tenu
  répond la sûre puis ramène au jeu.
- **Pendant une Question, les switchs répondent** : ils ne jouent pas de son.
- **Aucune Question n'expire.** Un Program Change d'Ableton la referme avec la réponse sûre et agit.
- **Au pied, une réponse n'écrit jamais rien de durable.**

| Question | Réponses (la sûre en premier) | Lettres |
|---|---|---|
| `Quitter ?`, avec la liste de ce qui n'est pas enregistré | Rester · Enregistrer tout (n) puis quitter · Quitter sans enregistrer | — · `S` · `Q` |
| `Quitter la scène ?` | Rester · Quitter la scène | — · `Q` |
| `Retirer « Néon » du set ?` | Garder · Retirer « Néon » | — · `X` |
| `Revenir à « Fuzz » tel qu'enregistré ?` | Garder mes réglages · Revenir à la version enregistrée | — · `R` |
| `Fretless n'est pas calibrée sur iTwo.` | Jouer sans calibrer, cette fois · Calibrer maintenant (proposée) · Ne plus demander pour Fretless sur iTwo · Ne pas jouer | — · — · `N` · `q` |

- « Quitter la scène ? » reste : rien ne s'y enregistre, mais couper le son d'un concert sur une
  touche serait pire.
- « Retirer du set ? » reste une confirmation : sans annulation, c'est elle qui protège.
- **La calibration** ([`instruments.md`](instruments.md) § 5) : « Jouer sans calibrer » vaut pour
  cette fois, la question revient à la prochaine session. « Ne plus demander » et « Ne pas jouer »
  sont au clavier seul ; « Ne plus demander » écrit dans le fichier de l'instrument. Au pied, le
  geste de l'instrument calibre et un bouton de son joue sans.

## 9. Les brouillons de preset

**Changer de son ne pose aucune question.** Les réglages non enregistrés d'un preset sont
**conservés jusqu'à l'extinction** : le preset garde son brouillon, on le retrouve en y revenant.

- Le brouillon est une **comparaison d'états**, pas un drapeau : ramener un réglage à sa valeur
  enregistrée efface le brouillon.
- Un **●** marque le preset dans la banque (la liste `P` et l'espace Chaîne) et dans l'en-tête ;
  un son du set qui l'appelle dit `2 Le Phare · Fuzz ● (tes réglages)`.
- **Enregistrer** (`S`, outils › preset › enregistrer) écrit le preset courant et éteint son ●.
- **Revenir au preset enregistré** est une Question (§ 8), au clavier et au pied.
- **« Quitter ? »** liste tous les brouillons et le set non enregistré, et propose de tout
  enregistrer d'un coup.
- Un Program Change, un CC 103 ou 104, un son du set, PgUp PgDn dans la Chaîne : tous changent de
  son sans rien demander, et le brouillon reste où il est.
- **Sur scène**, rien ne s'édite : jamais de brouillon.

## 10. Les fenêtres restées au clavier

L'édition du set, les saisies (nom, filtre, champ d'une fiche), le sélecteur sur place, le
catalogue, l'éditeur de modèle, l'aide, le choix du set `L` restent des fenêtres du clavier.

- Au pied, **un seul geste : 4 tenu referme avec la réponse sûre** (« rester ») et ramène au jeu.
- Les autres switchs ne font rien, et la ligne de message le dit :
  `cette fenêtre se ferme au clavier, ou 4 tenu`.
- Un Program Change d'Ableton referme la fenêtre avec sa réponse sûre et agit (§ 1, règle 4).

## 11. Le clavier

Clavier et pédalier envoient **les mêmes intentions** à chaque type de surface : précédent / suivant
(↑↓, ① ②), valider (Entrée, ③), retour (Échap, ④), retour au jeu (`j`, 4 tenu). Une seule
déclaration par surface, que le clavier, le pédalier, la barre du bas et l'aide lisent.

Ce que cette spécification demande au clavier :

- **`j` ramène au jeu de partout**, à l'étage pédale de l'ADR 0009 avec `q` et `*`.
- **« Revenir au preset enregistré »** reçoit une touche, prise parmi les lettres libres de l'étage
  pédale et des espaces (`d f g l w y`).
- **`*` tape le tempo dans tous les espaces**, Bibliothèque comprise.
- **PgUp PgDn dans la Chaîne** changent de preset sans rien demander (§ 9).
- Pas de touche « outils » : chaque entrée de la couche a déjà la sienne (`S`, `k`, `*`, `L`,
  `1` `2` `3`). Changer d'instrument n'a pas de touche dans `browse` : l'entrée des outils est son
  premier chemin.

## 12. `namfoop midi` et la fiche

- **Une ligne de geste « Pédalier · switchs 1 à 4 »** par canal, dans l'onglet Appareils et canaux
  ([`midi.md`](midi.md) § 4), qui s'allume au switch reçu et se règle dans la fenêtre « Régler »
  comme les autres numéros. Un appui qui n'est suivi d'aucun relâcher fait dire à la ligne
  `appui sans relâcher : mets le switch en Momentary`.
- **Un gabarit livré « Ampero Control »** à côté des gabarits Fractal, Helix et Quad Cortex : les CC
  105 à 108 sur le canal, et ce que chaque switch fait.
- **Un bloc dans la fiche** ([`midi.md`](midi.md) § 7) : les quatre switchs, leurs CC, Momentary,
  127 à l'appui et 0 au relâcher.
- La zone « reçu » traduit un switch en geste puis en commande : `CC 108 = 127 · switch 4 tenu →
  outils`.
- Les CC directs (son, tap, accordeur, morceau, instrument) ne changent pas.

## 13. Les commandes

Un **oracle des commandes engendré depuis le code**, à côté de l'oracle du clavier
(`keyboard.ref.txt`), remplacera cette table : il listera chaque commande de chaque surface avec sa touche, son geste au pied et son
chemin par les outils. Jusque-là, la table fait foi.

Colonnes : la **commande** · au **clavier** (« + » : à ajouter) · au **pied** sur l'Ampero ·
par les **outils** · **ce que l'écran dit** · **quand ça part** (appui, relâcher, daté à l'appui,
au maintien ; § 3). « — » au pied : clavier seul.

### Partout au jeu

| Commande | Clavier | Pied | Outils | L'écran dit | Part |
|---|---|---|---|---|---|
| Taper le tempo | `*` | ④ | tempo · clic › taper | `♩ 118`, le tempo au deuxième tap | daté à l'appui |
| Ouvrir l'accordeur | `u` | 3 tenu | | `accordeur · basse coupée` | au maintien |
| Rendre le son | `u`, Échap | ④, ou tout geste de jeu | | `son rendu` | appui |
| Ouvrir les outils | la touche de l'entrée | 4 tenu | | la page 1 sous les switchs | au maintien |
| Retour au jeu | `j` + | 4 tenu | | `tu joues …` | au maintien |
| Allumer / éteindre le clic | `k` | | tempo · clic › clic | `clic` dans l'en-tête | appui |
| Changer d'espace | `1` `2` `3` | | espace › choisir | l'onglet qui s'allume | appui |
| Enregistrer le preset | `S` | | preset › enregistrer | `enregistré`, le ● s'éteint | appui |
| Revenir au preset enregistré | `d` | | preset › revenir | Question | appui |
| Changer d'instrument | | | instrument › choisir, deux fois | Question de calibration ou `instrument : …` | appui |
| Choisir le set | `L` | | set › choisir | `set : …`, premier morceau | appui |
| Quitter | `q` | — | | Question `Quitter ?` | appui |
| Aide | `h` `?` | — | | les touches de la surface | appui |

### Set, et la scène

| Commande | Clavier | Pied | L'écran dit | Part |
|---|---|---|---|---|
| Jouer le son 1, 2, 3 du morceau joué | PgUp PgDn (voisin) | ① ② ③ | `2 Le Phare · Fuzz` | relâcher |
| Viser le morceau précédent / suivant | ↑ ↓ | 1 tenu / 2 tenu | `→ 3 Néon` qui clignote | au maintien |
| Jouer le morceau visé | Entrée (son 1) | ① ② ③ (ce son-là) | `3 Néon · Clair` | relâcher |
| Oublier le morceau visé | Échap | ④ ; 6 s sans geste | `tu joues toujours 2 Le Phare` | appui |
| Jouer le morceau suivant / précédent | → ← | — | `3 Néon · Clair` | appui |
| Voir le détail du morceau | `i` | — | la fiche du morceau | appui |
| Donner le 1 de la mesure | Espace | — | `mesure 1` | appui |
| Section suivante / précédente du prompteur | Fin Début | — | la section | appui |
| Écrire le prompteur | `t` | — | l'éditeur | hors scène |
| Éditer le set | `e` | — | la barre d'édition | hors scène |

Sur scène, les touches d'édition disent `rien ne s'édite ici`.

### Chaîne

| Commande | Clavier | Pied | L'écran dit | Part |
|---|---|---|---|---|
| Preset précédent / suivant, entendu | PgUp PgDn | ① ② | `7/12 Grind`, et le ● s'il a un brouillon | relâcher |
| Une page de presets en arrière / en avant | Début Fin | 1 tenu / 2 tenu | `11/12 …` | au maintien |
| Ouvrir la banque en liste | `P` | — | la liste des presets | appui |
| Bloc précédent / suivant | ← → | — | le bloc souligné | appui |
| Choisir le modèle d'un bloc sur place | Entrée | — | le sélecteur | appui |
| Ajouter un bloc, un parallèle | `a` `i`, `s` | — | le catalogue | appui |
| Couper / remettre un bloc | `b` | — | `nam · 800D coupé` | appui |
| Retirer un bloc | `x`, Retour | — | `nam · 800D retiré` | appui |
| Nouvelle chaîne vierge | `n` | — | `chaîne vierge : a ajoute un bloc` | appui |
| Volume du preset ± 1 dB | `,` `.` | — | `volume −1 dB` | appui |
| A/B sans effets | `r` | — | `sans effets (r pour les remettre)` | appui |
| Réglages d'un effet | `e` | — | le panneau | appui |

### Bibliothèque (Modèles, IR, Mélange)

| Commande | Clavier | Pied | L'écran dit | Part |
|---|---|---|---|---|
| Ligne précédente / suivante, entendue après le délai | ↑ ↓ | ① ② | `57/120 Mesa 400+ · écoute dans 400 ms` | relâcher |
| Une page en arrière / en avant | PgUp PgDn | 1 tenu / 2 tenu | `67/120 …` | au maintien |
| Changer d'onglet | Tab, Maj+Tab, ← → | outils › espace | l'onglet | appui |
| Mettre dans la chaîne | Entrée | — (③ libre) | `dans la chaîne : Mesa 400+` | appui |
| Filtrer | `/` puis le texte | — | `filtre « svt » · 10 lignes` | appui |
| Épingler une référence A/B, comparer | `c`, `r` | — | `référence : …` | appui |
| Couper / remettre l'IR | `b` | — | `IR coupée` | appui |
| Éditer la fiche du modèle | `e` | — | l'éditeur | appui |
| Afficher les bandes | `z` | — | le panneau | appui |

### La couche d'outils, ses listes et ses entrées

| Surface | Commande | Clavier | Pied | L'écran dit | Part |
|---|---|---|---|---|---|
| outils | Entrée 1, 2, 3 de la page | la touche de l'entrée | ① ② ③ | la liste ou l'action | appui |
| outils | Sortir | Échap | ④ | `tu joues …` | appui |
| outils | Page suivante, en boucle | | 4 tenu | `outils 2/2` | au maintien |
| outils | Page précédente / suivante | | 1 tenu / 2 tenu | `outils 1/2` | au maintien |
| liste | Ligne précédente / suivante | ↑ ↓ | ① ② | la ligne surlignée | appui |
| liste | Choisir | Entrée | ③ (instrument : deux fois dans les 5 s) | `espace : Chaîne`, `set : …`, `instrument : …` | appui |
| liste | Sortir | Échap | ④ | retour aux outils | appui |
| preset | Enregistrer | `S` | ① | `enregistré` | appui |
| preset | Revenir à l'enregistré | `d` | ② | Question | appui |
| preset | Sortir | Échap | ④ | retour aux outils | appui |
| tempo · clic | Taper | `*` | ① ② | `♩ 118` | daté à l'appui |
| tempo · clic | Clic allumé / éteint | `k` | ③ | `clic` dans l'en-tête | appui |
| tempo · clic | Sortir | Échap | ④ | retour au jeu | appui |

Dans toutes ces surfaces, `j` et 4 tenu ramènent au jeu — sauf dans la couche d'outils de plus
d'une page, où 4 tenu change de page.

### L'accordeur, la Question, les fenêtres du clavier

| Surface | Commande | Clavier | Pied | L'écran dit | Part |
|---|---|---|---|---|---|
| accordeur | Rendre le son | `u`, Échap | ④ ; un son, une ligne, un preset, qui agit aussi | `son rendu` | appui |
| Question | Réponse précédente / suivante | ↑ ↓ | ① ② | la réponse surlignée | appui |
| Question | Valider la réponse surlignée | Entrée, ou sa lettre | ③ | ce que la réponse a fait | appui |
| Question | La réponse sûre | Échap | ④ | `on reste …` | appui |
| fenêtre du clavier | La refermer avec « rester » | Échap | 4 tenu | `tu joues …` | au maintien |
| toutes | Retour au jeu | `j` | 4 tenu | `tu joues …` | au maintien |

## 14. Ce qu'on a écarté, et pourquoi

- **L'accordeur sous ④.** Une frappe par erreur — une grosse chaussure, l'hiver — couperait la
  basse. Le marché met le tap sur la frappe et l'accordeur sur le maintien du même switch (Kemper,
  Line 6, Fractal) ; une frappe de ④ par erreur affiche le tempo et ne change rien.
- **Un processus à part (side-car)** qui enrichirait n'importe quel contrôleur : une charge de plus
  sur le Raspberry Pi et une installation de plus, pour ce que le détecteur de gestes et les
  gabarits font dans namfoop.
- **Un filtre tapé au pied** : on réduit la liste au clavier, et le filtre reste.
- **Annuler un réglage, un retrait du set** : un historique par preset est un chantier à cadrer pour
  lui-même ; d'ici là, « Retirer du set ? » reste une Question.
- **« Mettre dans la chaîne » au pied** : il viendrait avec l'édition de la chaîne au pédalier, que
  la règle 2 laisse au clavier. ③ reste libre dans la Bibliothèque pour lui.
- **Des rôles par prise** (« le pédalier », « Ableton ») : namfoop raisonne en appareils et en
  canaux ([`midi.md`](midi.md) § 2).
- **Jeter ou demander les réglages non enregistrés** : le marché les jette sans demander (Kemper,
  Line 6, Boss, Neural DSP) ; demander bloquait le pied et Ableton. Les conserver jusqu'à
  l'extinction ne perd rien et ne demande rien.
- **Une couche d'outils qui se referme après chaque action** : allumer le clic puis changer de set
  coûterait deux ouvertures. La couche reste, ④ sort.

**Hors de cette spécification** : toutes les commandes du clavier au pied par une entrée
« commandes » des outils ; des filtres par marque ou par tag dans une liste au pied ; revenir au
morceau d'avant en un geste ; une page de trois morceaux sous les switchs pour les sets longs ;
l'écran de scène lisible de loin ; plus de deux instruments au pied ; la pédale d'expression ; la
voix de namfoop (une règle pour ce que l'écran dit). Chacun est consigné dans l'épique.

## 15. Tests attendus

L'**oracle des commandes**, engendré depuis la déclaration des surfaces comme l'oracle du clavier,
vérifie :

1. Toute commande d'une surface a une touche, ou est marquée « au pied seul » avec sa raison.
2. Toute commande du jeu a un geste au pied, direct ou par les outils, ou est marquée « clavier
   seul » : la liste des « — » du § 13 raccourcit, elle ne s'allonge pas.
3. ③ ④ et leurs maintiens font la même chose dans tous les espaces au jeu ; dans toute liste des
   outils, ③ choisit et ④ sort ; dans toute Question, ④ est la réponse sûre.
4. 4 tenu n'est lié qu'à « outils » depuis le jeu, à « page suivante » dans une couche de plusieurs
   pages, et à « retour au jeu » partout ailleurs.
5. Une touche ou un geste hors table n'existe pas : le test échoue, comme pour le clavier.
6. Une story qui ajoute une commande dit, dans son cadrage technique, sa touche, son geste ou son
   entrée des outils, et ce que l'écran dit.

Logique pure, horloge fournie : le détecteur de gestes (frappe à 599 ms, maintien à 600 ms, la date
de l'appui gardée pour le tap) ; la visée oubliée à 6 s ; un Program Change qui referme une
Question, une liste, une fenêtre du clavier, puis agit ; la barre des switchs qui remplace celle
du clavier au premier CC de switch reçu, et pas avant. De bout en bout : pseudo-terminal,
`--no-config`, un pédalier simulé (`--midi-in sim:<chemin>`) qui envoie 127 puis 0 sur les CC 105
à 108 et joue les parcours des maquettes.
