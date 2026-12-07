# ADR 0014 · Commandes, gestes, liaisons : piloter au pied sans parler de switchs

**Statut : adopté** (décision de l'utilisateur, 06/12/2026). **Amende** l'[ADR 0009](0009-clavier-de-browse.md)
(la table des touches porte le geste au pied) et l'[ADR 0011](0011-midi-conventions-fractal.md)
(quatre CC réservés aux switchs). Le comportement est dans la spécification
[`pilotage-au-pied.md`](../design/pilotage-au-pied.md) ; cet ADR en dit la structure et le pourquoi.

## Le problème

Un pédalier à quatre switchs doit suffire à jouer un concert : changer de son, viser un morceau,
taper le tempo, ouvrir l'accordeur, répondre à une question, choisir un set. Quatre switchs pour
une trentaine de choses à faire, c'est forcément des gestes en plus de l'appui : la frappe, le
maintien, une couche d'outils derrière un maintien.

Trois façons de l'écrire mènent à des bugs que l'[ADR 0009](0009-clavier-de-browse.md) a déjà
connus au clavier :

- **coder « switch 4 »** dans la logique d'un écran : chaque écran décide pour lui-même, et le
  pédalier suivant, à trois switchs ou à six, réécrit tout ;
- **mêler le geste et l'action** : le code qui chronomètre le maintien sait qu'il ouvre les outils,
  et un deuxième maintien se code à côté du premier ;
- **mêler la logique et le dessin** : la couche d'outils ou la Question dessinées par le terminal
  ne pourraient pas être rendues autrement (un écran de scène, un affichage lisible de loin) sans
  tout reprendre.

## La décision

### Trois couches

1. **Les commandes.** Un vocabulaire **fermé**, par surface (un espace au jeu, la couche d'outils,
   une liste des outils, l'accordeur, une Question, une fenêtre restée au clavier). Chaque commande
   a un verbe et un libellé, et elle est **déclarée dans le code**, à côté de la table des touches
   de l'ADR 0009, qui en est la première forme. C'est le contrat : une refonte de l'affichage le
   garde.
2. **Les gestes.** Ce qu'un appareil produit : une touche ; pour un switch, l'**appui**, le
   **relâcher**, la **frappe** (appui puis relâcher avant 600 ms) et le **maintien** (600 ms sans
   relâcher) ; plus tard, si un appareil le demande, un combo ou la rotation d'un encodeur. Le
   **détecteur de gestes ne connaît aucune commande** : il reçoit des CC horodatés, il rend des
   gestes horodatés. Il vit dans le binaire, à côté de la table des touches, et non dans `midi-io`,
   qui livre des messages et rien d'autre.
3. **Les liaisons.** Geste vers commande, par surface, pour une famille d'appareil. Le clavier est
   lié dans la table des touches ; un pédalier l'est dans un **gabarit TOML**, un par appareil,
   comme les gabarits MIDI (`model::midi_template`, `profiles/midi/`). Le gabarit dit ce que
   l'appareil a (`switches`) et ce qu'il envoie (`cc_switch`) ; les liaisons par défaut sont celles
   de la déclaration, et un gabarit peut les redire.

La logique ne dit jamais « switch 4 » : elle dit « outils », « retour au jeu », « tap tempo ». Un
autre pédalier est un gabarit de plus, qui change le nombre d'entrées par page des outils et rien
de la mécanique.

### La frappe et le maintien

Le maintien dure **600 ms**. Un switch qui porte un maintien ne sait qu'au relâcher qu'il a été
frappé : sa frappe part donc **au relâcher**, sauf le **tap tempo**, **daté à l'appui** et confirmé
au relâcher — le relâcher écarte le maintien, la date de l'appui garde le tempo exact. Un switch
sans maintien frappe à l'appui. La durée de 600 ms et le coût du relâcher sur les sons se mesurent
sur le pédalier réel ; s'il gêne, on retire des maintiens, on n'accélère pas le relâcher. La durée
n'est pas dans le gabarit : namfoop la tient, la même pour tout pédalier.

### La logique des surfaces ne connaît aucun rendu

La machine à états des surfaces — qui a le clavier et le pédalier, ce que fait une commande, ce
qu'elle répond — ne dépend d'aucune bibliothèque de dessin ni de terminal. C'est la coupure qui
existe entre `browse/state/` (l'état, les touches, les commandes) et `browse/ui/` (le dessin), ici
nommée et **vérifiée** : `scripts/check-arch.sh` refuse `ratatui` et `crossterm` dans le
code de `crates/namfoop/src/browse/state/`. Un second rendu ne touche que la couche des
gestes et le dessin.

### Une pile de surfaces, dessinée dans son ordre

**Complément** (décision de l'utilisateur, à l'essai de l'accordeur au pied). Une surface est ce que
`State::context()` nomme, et rien d'autre : un état dessiné en surimpression sans être un contexte
— l'accordeur l'était — reçoit les gestes de la surface du dessous et cache ce qui s'ouvre sous
lui. Les surfaces forment une **pile** :

| De bas en haut | Ce qui s'y trouve |
|---|---|
| le jeu | les trois espaces, la scène |
| l'accordeur | la basse coupée ; l'écran du jeu passe en gris dessous |
| les fenêtres et les questions | la couche d'outils, la banque, « Quitter ? »… |
| l'aide | `h` |

- **Le dessin suit la pile** : chaque surface se dessine après celles qu'elle recouvre ; le gris de
  l'accordeur ne touche que le jeu.
- **Une surface qui doit rester visible ne s'ouvre qu'au-dessus du jeu** : ouvrir l'accordeur
  referme d'abord ce qui est ouvert, avec sa réponse sûre (`State::close_surfaces`, le même chemin
  que le retour au jeu). Depuis l'accordeur, seules la question « Quitter ? » et l'aide s'ouvrent.
- **Une surface qui en recouvre une autre peut en reprendre des gestes**, en le déclarant : à
  l'accordeur, la liaison au pied reprend du jeu dessous les seules commandes qui jouent
  (`bindings::foot::command_in`), comme l'aide explique le contexte du dessous.

### Quatre CC pour les switchs

namfoop réserve **`cc_switch = [105, 106, 107, 108]`** aux quatre switchs : **127 à l'appui, 0 au
relâcher**, une valeur de 64 ou plus compte comme un appui. Les numéros **appartiennent au canal**
([ADR 0012](0012-midi-appareils-et-canaux.md)) : `cc_switch` se règle dans `[midi]` et se redit
dans `[[midi.channels]]`, comme `cc_sound`.

- **Pourquoi 105 à 108** : la plage 102-119 n'a pas d'affectation dans la norme MIDI ; 102 à 104
  sont déjà pris par l'instrument et les morceaux voisins (amendement de l'ADR 0011), 105 à 108
  suivent ; aucun des gabarits livrés ne les emploie.
- **Pourquoi 127 puis 0** : c'est ce qu'envoie un switch en mode Momentary (l'Ampero Control, le
  pédalier de référence, envoie un message à l'appui et un au relâcher), et c'est la convention
  des switchs d'effet chez Kemper (non nul à l'appui, zéro au relâcher). Strymon fait l'inverse
  (0 à l'appui) : un pédalier qui l'imite se règle, il ne se devine pas.

```toml
name = "Hotone Ampero Control"
switches = 4
cc_switch = [105, 106, 107, 108]   # 127 à l'appui, 0 au relâcher
```

### Les CC directs restent

Le son (CC 34), le tap (CC 14), l'accordeur (CC 15), l'instrument (CC 102), le morceau précédent
et suivant (CC 103, 104) gardent leur sens : chacun lie un message à une **commande entière**, sans
passer par les gestes. C'est la voie d'Ableton, d'un switch en mode Single (un message au
relâcher) et d'un pédalier à nombreux switchs. Pas de maintien, donc ni visée ni outils, mais rien
de bloqué.

## Ce qu'on a écarté

- **Un processus à part (side-car)** qui traduirait n'importe quel contrôleur en messages simples
  pour namfoop : une charge de plus sur le Raspberry Pi, une installation de plus, un second
  endroit où chercher un geste perdu, pour ce que le détecteur de gestes et les gabarits font dans
  le binaire.
- **L'accordeur sous la frappe du switch 4.** Une frappe par erreur couperait la basse. Le marché
  met le tap sur les frappes et l'accordeur sur le **maintien** d'un switch (Kemper, Line 6,
  Fractal) ; namfoop met le tap sur la frappe de ④ et l'accordeur sur le maintien de ③. Une frappe
  de ④ par erreur affiche le tempo et ne change rien.
- **Le combo de deux switchs.** Kemper en documente le coût : un switch qui participe à un combo
  n'agit qu'après un délai, et le tap tempo y est refusé ; c'est pourquoi Kemper n'en assigne aucun
  par défaut. Le geste reste possible plus tard, dans la couche des gestes, pour un appareil qui le
  demande.
- **Des numéros par appareil**, **des rôles par prise** : écartés par l'ADR 0012, pour les mêmes
  raisons ; `cc_switch` appartient au canal.
- **Un gabarit qui porte la logique** (« switch 4 tenu ouvre les outils » écrit dans le gabarit
  seul) : la commande « outils » existerait sans touche ni test. Le gabarit redit des liaisons, la
  déclaration les définit.

## Ce que ça change

- **La table des touches** (ADR 0009, `state/bindings/`) devient la déclaration des commandes :
  chaque entrée porte aussi son **geste au pied** et, s'il y a lieu, son **chemin par les outils**.
- **L'oracle** : `keyboard.ref.txt` est rejoint par un oracle des commandes, engendré depuis la
  déclaration, relu dans le diff et refusé au commit s'il ment. Ses règles sont dans la
  spécification (§ 15). Livré dans l'autre sens que ci-dessus : c'est la liaison au pied qui
  porte sa touche (ou « au pied seul »), et chaque entrée des outils ses touches ; l'oracle en tire
  le reste (`crates/namfoop/src/browse/state/commands.ref.txt`).
- **Une story qui ajoute une commande** dit sa touche, son geste au pied, son entrée des outils et
  ce que l'écran dit ; la création d'une issue le contrôle (`docs/style-issues.md`).
- **La config** gagne `cc_switch` dans `[midi]` et `[[midi.channels]]` ; **le gabarit MIDI** gagne
  les champs facultatifs `switches` et `cc_switch`, et namfoop livre le gabarit « Ampero Control ».
- **`scripts/check-arch.sh`** vérifie que `browse/state/` ne dépend d'aucun rendu.
