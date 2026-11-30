# Contexte — cadrage du pilotage de `namfoop browse`

Ce fichier résume un pré-cadrage mené avec Cédric les 28 et 29 novembre 2026, sur le dépôt au
commit `8e4a602` (version 0.8.0). Il sert de point de départ à l'agent qui poursuit le cadrage
dans le dépôt.

**Statut de ce qui suit.** L'analyse a été faite par lecture du code, sans toolchain Rust et sans
accès aux issues GitHub. Rien n'a été exécuté. Le comportement du clavier vient de l'oracle
(`keyboard.ref.txt`), donc mesuré par les tests du dépôt. Le comportement du MIDI sous une fenêtre
est lu dans le code. Tout constat est donc une hypothèse à vérifier, pas un fait établi.

Ne pas ranger ce fichier dans `docs/` : il contient des mots-signal temporels et des constats
provisoires que `scripts/check-docs.sh` refuserait.

---

## 1. Le problème posé par Cédric

namfoop est conçu pour le clavier. Il supporte les pédaliers MIDI de façon minimale, et
l'interface n'est pas pensée pour eux : des fenêtres modales apparaissent que le pied ne peut pas
fermer. Il n'existe pas de travail de cohérence sur les commandes, les écrans et les modales qui
permette un pilotage uniforme au clavier, au pédalier, ou par un autre appareil.

Objectif : cartographier tout `browse`, puis proposer un modèle qui se pilote aussi bien au
clavier (avec ses raccourcis) qu'avec un pédalier. Le pédalier de référence est un Hotone Ampero
Control, 4 switchs.

Périmètre : `browse`, et `run --set` qui est le même écran verrouillé. `setup`, `namfoop midi`,
`calibrate` et `run` sans set sont hors périmètre pour l'instant.

## 2. Les principes fixés par Cédric

Ils ne se rediscutent pas ; ils cadrent toute proposition.

1. **Un parcours progressif.** Un ordinateur et un clavier suffisent pour commencer. Un pédalier
   s'y ajoute pour la scène. Une version intégrée, avec HAT et boutons, viendra. Ce parcours « de
   rien vers une solution packagée » est l'essence de namfoop.
2. **Les automatismes ne se perdent jamais.** L'ADR 0009 est juste et une couture est à créer,
   mais les Program Change et les CC venus d'Ableton ou d'ailleurs doivent toujours passer.
3. **L'affichage changera**, vers quelque chose de plus graphique que le terminal. Changer
   d'interface ne doit pas devenir un cauchemar de code dispersé.
4. **Au pied, on utilise et on configure ; on ne crée pas.** Le pédalier simplifie la vie sur
   scène : choisir les sons, piloter la set list, changer d'instrument, recalibrer au besoin. Les
   versions matérielles donneront plus tard des possibilités créatives. Si modifier une chaîne au
   pied émerge du modèle, lent mais fonctionnel, on le garde.
5. **Jamais bloqué.** L'utilisateur ne doit jamais rester coincé dans un menu ou un champ.
6. **`setup`, `midi` et `calibrate` deviendront accessibles depuis `browse`**, en restant
   relativement indépendants. À garder en tête pour urbaniser le code.
7. **Un side-car est une piste**, pas une décision : un processus indépendant qui enrichirait
   n'importe quel contrôleur MIDI vers namfoop. Ce qui freine Cédric : la performance sur un
   Raspberry Pi et la simplicité d'utilisation. À cadrer pour décision.

Précision de Cédric : au clavier, la calibration se fait par `namfoop calibrate`.

## 3. La démarche voulue

1. **Pré-cadrage** : maîtriser l'existant et l'objectif. C'est l'étape en cours.
2. **Maquettes** : un agent avec la toolchain valide les hypothèses et le fonctionnement.
3. **Architecture de la solution.**
4. **Implémentation très itérative**, par des agents indépendants : des chantiers qui ne cassent
   pas namfoop, de taille acceptable pour un agent, chaque story testable par Cédric en jouant.

Cédric n'a pas encore répondu aux questions à trancher (§ 9). Il préfère avancer sur des bases
éprouvées, même si cela prend du temps.

## 4. L'existant, en bref

**28 contextes clavier** (`browse/state/context.rs`), regroupés ici en neuf familles :

| Famille | Contextes |
|---|---|
| Espaces (6) | Bibliothèque · Modèles, IR, Mélange ; Chaîne ; sortie d'un parallèle ; Set |
| Panneaux (2) | réglages d'un effet ; édition du set |
| Fenêtres à liste (6) | banque `P` ; choix du set `L` ; sélecteur sur place ; catalogue ; « mettre dans la chaîne » ; liste des presets de l'édition du set |
| Mode spatial (1) | mode pose |
| Fiche (1) | éditeur d'un modèle `e` |
| Saisies (5) | nom ; filtre de liste ; filtre du sélecteur ; champ de l'éditeur ; champ d'un morceau |
| Murs (5) | Quitter ? ; Quitter ? chaîne vide ; Non enregistré ; Retirer le morceau ? ; Quitter la scène ? |
| Aide (1) | `h` |
| Scène (1) | `run --set` |

Hors contexte : l'accordeur (non bloquant), la question d'instrument dans la ligne de message
(5 s), la fenêtre PC + CC (15 ms), les bandeaux, les panneaux d'affichage (TOML, Bandes,
vumètres), la question « pas calibrée » avant l'écran (`prepare.rs`), `$EDITOR` sur le prompteur.

**Environ 75 commandes clavier**, déclarées dans `browse/state/bindings/` (environ 160 lignes de
table), en quatre étages (ADR 0009) : modes, pédale (`1 2 3 q h * k u`), espace, communes.

**Le pied aujourd'hui**, deux voies sans navigation :

- six touches réglables pour un footswitch qui tape des touches (morceau suivant et précédent,
  section du prompteur, battue, accordeur), plus `PgDn` `PgUp` ;
- six gestes MIDI (ADR 0011, 0012) : Program Change, CC 34 (son), CC 14 (tap), CC 15
  (accordeur), CC 103 et 104 (morceau, ou preset dans l'espace Chaîne), CC 102 (instrument, par un
  geste refait dans les 5 s), plus l'horloge, Start, Stop, Continue et SPP.

## 5. Les constats à vérifier

| N° | Constat | Source | Statut |
|---|---|---|---|
| 1 | Chaîne modifiée, puis un PC, un CC 103 ou 104, ou un son du set : le mur « Non enregistré » s'ouvre, aucun message MIDI n'y répond, un second PC laisse la fenêtre ouverte | `state/midi/mod.rs`, `state/preset/mod.rs` | lu, non exécuté |
| 2 | Un message agit derrière les fenêtres : charger un preset ne referme que le sélecteur et la banque ; aide, « Quitter ? », éditeur, « mettre dans la chaîne », pose, choix du set restent ouverts | `state/preset/mod.rs` | lu, non exécuté |
| 3 | La garde de saisie ne couvre que le PC et le CC 102 ; un CC 34, 103 ou 104 agit pendant qu'on tape un nom | `state/midi/` | lu, non exécuté |
| 4 | Aucun geste de navigation : rien ne change d'espace, n'ouvre, ne valide ni n'annule au pied | `state/midi/mod.rs` | lu |
| 5 | L'écran ne dit jamais ce que fait le pédalier | `ui/footer.rs` | lu |
| 6 | Un son du set qui ouvre « Non enregistré » déplace quand même la position du set et repose la référence du « non enregistré » avant la réponse | `state/set/mod.rs` | lu, non exécuté, à traiter comme un bug possible |
| 7 | Cinq murs, cinq implémentations, cinq façons de dire oui (`Q`, `X`, `S`, `Entrée`, geste refait) ; `Entrée` fait rester dans « Quitter ? » et perd la chaîne dans « Non enregistré » | oracle | mesuré par l'oracle |
| 8 | L'étage pédale ne répond « pareil partout » que dans 5 fenêtres ; dans l'éditeur d'un modèle et la liste des presets, `u`, `*`, `k` sont inertes | `state/keys/mod.rs` | lu |
| 9 | Dans une session `browse` ouverte, seul le CC 102 change d'instrument ou recalibre ; au clavier cela passe par `namfoop calibrate`, hors de la session | `state/midi/instrument.rs` | lu |

Piège rencontré : dans l'oracle, une touche peut figurer parmi les « inertes » parce que la
fixture ne lui laisse rien à déplacer, et non parce que le code l'ignore. Vérifier dans le code
avant de conclure qu'une touche ne fait rien.

Un précédent va dans le bon sens : le changement d'instrument passe par un geste refait dans les
5 secondes, « plutôt que d'ouvrir une fenêtre qu'il faudrait fermer au clavier »
(`docs/design/instruments.md`, § 8).

## 6. Le modèle proposé

**Trois couches**, pour survivre à un changement d'appareil ou d'affichage :

| Couche | Rôle |
|---|---|
| Appareils | transformer un signal en geste, en intention ou en commande ; une table par appareil |
| Modèle d'interaction | les surfaces, leur type, leurs commandes, ce qui est ouvert ; commun à tous les écrans |
| Affichage | dessiner un type de surface ; le terminal en est un rendu parmi d'autres |

**Six types de surface**, à la place de 28 cas particuliers :

| Type | Exemples | ◀ ▶ | OK | Retour |
|---|---|---|---|---|
| Espace | Bibliothèque, Chaîne, Set, scène | l'objet principal | l'action principale | rien à remonter : le dit |
| Liste | banque, choix du set, sélecteur, catalogue, menu | la ligne | choisit | annule, rend l'état d'avant |
| Fiche | réglages, éditeur, Mélange, édition du set | le champ ; en ajustement, la valeur | ajuste | sort |
| Question | les 5 murs, instrument, calibration | la réponse | la réponse surlignée | la réponse sûre |
| Saisie | noms, filtres, champs | sans objet | valide la valeur proposée | annule |
| Info | aide, accordeur, bandeaux | passent dessous | ferme | ferme |

Trois attributs : bloquante ou non ; essai (aucun, différé, immédiat) ; réponse sûre.

**Quatre intentions que toute surface comprend** : Précédent, Suivant, OK, Retour. Deux gestes
longs : Menu (la liste des commandes de la surface) et Maison (tout refermer avec la réponse sûre,
revenir au jeu).

**Un menu d'actions** tiré de la déclaration des commandes : ce que l'aide `h` affiche devient
exécutable. Deux variantes : le menu dépose la touche déclarée dans le dispatch existant
(économique, compatible avec l'ADR 0009), ou chaque surface déclare des commandes nommées que le
clavier, le pied, le menu et l'aide lisent (préférée depuis les principes 1 et 3, plus coûteuse).

**Neuf règles**, à vérifier par un oracle des intentions sur le modèle de l'oracle du clavier :

1. Toute surface répond aux quatre intentions ; une intention sans objet le dit.
2. Retour ne détruit rien et ne quitte jamais.
3. Maison ramène à un espace en un geste, depuis n'importe où, murs compris.
4. Un geste de scène n'ouvre jamais une surface bloquante. Deux variantes : « refais le geste
   (5 s) », ou le geste agit toujours et la chaîne non enregistrée est mise de côté, reprenable.
   Seule la seconde convient à un séquenceur, qui n'envoie son message qu'une fois.
5. Un geste de scène referme d'abord les surfaces annulables qu'il recouvre, puis agit.
6. Pendant une saisie, tous les gestes de scène sont ignorés et le disent ; Retour annule.
7. Aucune surface n'exige du texte : OK valide la valeur proposée.
8. L'écran montre en permanence ce que font les quatre switchs.
9. Une commande destructive lancée depuis le menu passe par une Question.

**Trois propositions pour quatre switchs**, emboîtées :

- **A, le menu de scène.** Le pied joue, répond aux questions, ouvre un menu court (aller à un
  morceau, choisir le set, choisir un preset, changer d'instrument, recalibrer, accordeur, clic).
  C'est la cible conçue, élargie à la configuration de scène (principe 4).
- **B, la banque de pilotage.** Pilotage complet par une seconde banque du pédalier, qui envoie
  quatre CC nouveaux (proposés : 105 à 108). Devient ce qui émerge si le modèle est uniforme.
- **C, deux couches dans namfoop.** Une seule banque ; namfoop tient une couche Jeu et une couche
  Pilotage, détecte l'appui court, tenu et répété, et affiche une barre exacte. Suspendue à la
  question du side-car.

## 7. Les hypothèses à valider par maquette

| N° | Hypothèse | Maquette | Validée si |
|---|---|---|---|
| H1 | Les constats 1, 2, 3 et 6 existent | code : un test de caractérisation par constat | chaque test reproduit le constat, ou l'infirme |
| H2 | Six types décrivent les 28 contextes, et aussi `setup`, `namfoop midi`, la question de calibration | code : la déclaration du type par contexte, sans changer un comportement | aucun contexte ne réclame un septième type ni un quatrième attribut |
| H3 | Quatre intentions et un menu suffisent à la scène et à la configuration | écran : l'écran, le pédalier dessous, les parcours en frise | Cédric fait chaque parcours sans clavier, sans rester bloqué |
| H4 | Une seule Question remplace les cinq murs sans surprendre au clavier | écran, puis code | l'oracle du clavier ne change que sur `Entrée` |
| H5 | La mise de côté vaut mieux que « refais le geste » | écran : les deux variantes, avec un PC d'Ableton et un PC du pied | le son change toujours quand Ableton le demande, aucune chaîne perdue |
| H6 | Des commandes nommées coûtent un prix acceptable | code : un prototype sur un seul espace, le Set | table des touches, aide et menu lisent la même déclaration ; taille du changement connue |
| H7 | L'affichage se remplace sans toucher au modèle | code : un second rendu, en texte brut, des six types | ce rendu n'a besoin d'aucune connaissance propre à un écran |
| H8 | Les gestes court et tenu sont fiables, sans latence gênante | matériel : l'Ampero en Momentary ; le port simulé pour le reste | durée du geste tenu confirmée ou corrigée (proposée : 0,6 s) |
| H9 | La table de l'appareil tient en bibliothèque, et pourrait sortir en side-car | code : la frontière ; matériel : mesure sur un Raspberry Pi | même comportement des deux côtés ; coût d'installation et latence chiffrés |

## 8. Les parcours de scène à maquetter

- choisir un son, puis un autre morceau, puis un morceau éloigné dans la set list ;
- changer de set entre deux parties du concert ;
- changer d'instrument, puis recalibrer l'instrument joué ;
- s'accorder, taper le tempo ;
- trois incidents : une question ouverte au clavier puis laissée là ; une chaîne non enregistrée
  au moment d'un changement de son ; un PC d'Ableton qui arrive pendant qu'un menu est ouvert.

## 9. Les questions à trancher, non répondues

| Question | Proposition du pré-cadrage |
|---|---|
| Quel niveau viser ? | A élargie à la configuration ; B si elle émerge ; C selon le side-car |
| Bâtir une chaîne au pied ? | répondu par le principe 4 |
| Couche de jeu : sons 1, 2, 3 en direct, ou précédent / suivant ? | précédent / suivant par défaut, réglable |
| `Entrée` dans « Non enregistré » charge-t-il encore ? | non : `Entrée` devient la réponse surlignée, « rester » par défaut |
| Le catalogue : frappe directe, ou filtre par `/` ? | `/`, comme les autres listes |
| Les CC 105 à 108 ? | oui, réglables par canal |
| Sur scène, le Pilotage est-il permis ? | oui pour viser et jouer ; « quitter la scène » reste au clavier |
| Durées : geste tenu, répétition, fenêtre de 5 s | à mesurer sur l'Ampero |
| Commandes nommées, ou touches déposées ? | commandes nommées, si le coût est acceptable (H6, H7) |
| Mise de côté, ou « refais le geste » ? | mise de côté (H5) |
| Table de l'appareil : dans namfoop, ou side-car ? | une bibliothèque d'abord, sortie possible plus tard (H8, H9) |

## 10. Les décisions écrites que ce chantier touche

| Décision | Où | Ce qui la met en question |
|---|---|---|
| « Un message n'est pas une touche » | `state/midi/mod.rs`, `browse/CLAUDE.md`, au nom de l'ADR 0009 | un geste de navigation doit passer par le contexte |
| Pas d'identifiant d'action dans le dispatch | ADR 0009, « ce qu'on a écarté » | un affichage et des appareils qui changeront |
| Pas de modes, « un geste = une touche » | ADR 0009 | quatre switchs pour 75 commandes imposent deux couches |
| Un geste MIDI = un numéro | ADR 0011 | aucun numéro pour « valider » ou « retour » |
| Pas de priorité entre appareils | ADR 0012 | à respecter : c'est ce qui rend la mise de côté préférable à une règle « Ableton d'abord » |
| La question pour les modales, laissée ouverte | ADR 0009, renvoi à l'issue 253 | à lire |

Le fait nouveau qui autorise à rouvrir : un second appareil de pilotage à quatre entrées, puis un
matériel intégré et un autre affichage.

## 11. Où regarder dans le dépôt

| Besoin | Où |
|---|---|
| Qui a le clavier, la table des touches, le dispatch | `browse/state/context.rs`, `browse/state/bindings/`, `browse/state/keys/` |
| L'oracle du clavier | `browse/state/keyboard.rs`, `keyboard.ref.txt` ; `NAMFOOP_UPDATE_KEYBOARD=1 cargo test -p namfoop --bin namfoop keyboard` |
| Les gestes MIDI | `browse/state/midi/mod.rs`, `browse/state/midi/instrument.rs` |
| La question d'avant session | `prepare.rs` |
| Un pédalier sans pédalier | `mkfifo /tmp/m && namfoop --midi-in sim:/tmp/m browse`, puis `echo 'cc 104 127' > /tmp/m` |
| La forme d'une maquette d'écran | `docs/design/instruments.md` et `instruments.html` |
| Les règles du clavier et de `browse` | `crates/namfoop/src/browse/CLAUDE.md`, ADR 0009 |

## 12. Le pédalier de référence

Hotone Ampero Control : 4 footswitchs, 4 modes par switch (Single, Toggle, Momentary, Hold),
jusqu'à 16 messages par switch, 100 banques, 2 prises EXP/CTRL, messages PC, CC et Note.

- En Single et Toggle, le message part au relâcher ; Momentary envoie à l'appui puis au relâcher.
- Non vérifié sur le matériel : que Momentary envoie bien 127 puis 0 sur un CC ; la façon de
  changer de banque au pied ; le nombre et les modes des switchs externes.
- Sources : [manuel](https://manualmachine.com/hotone/amperocontrol/27303218-user-guide),
  [MIDI Association](https://midi.org/?p=988),
  [avis Thomann](https://www.thomann.de/be/hotone_ampero_control_reviews.htm).
