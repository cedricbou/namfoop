# Neural DSP Quad Cortex, Quad Cortex mini et Nano Cortex : piloter l'appareil au pied, et depuis un pédalier MIDI tiers

État au 30 novembre 2026. Firmware courant : CorOS 4.1.1 (manuel « Quad Cortex User Manual 4.1.1 ») ; CorOS 4.1.0 publié le 26 août 2026, CorOS 4.0.0 (qui introduit le Quad Cortex mini à 4 footswitches) le 21 janvier 2026. Nano Cortex : NanOS 2.1.0 (24 juillet 2025).

Repères matériels utiles pour la suite : le Quad Cortex a 11 footswitches (A–H sur deux rangées de 4, plus BANK UP, BANK DOWN, TEMPO) dont les capuchons sont des encodeurs rotatifs ; le Quad Cortex mini en a 4 (A, B, C, D, deux rangées de 2) avec un écran tactile 7 pouces ; le Nano Cortex en a 2 (I et II), eux aussi rotatifs, sans écran. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini) ; [Manuel Nano Cortex](https://neuraldsp.com/manual/nano-cortex) ; [Premier Guitar](https://www.premierguitar.com/gear/reviews/neural-dsp-quad-cortex)

## Question 1 — Quels gestes existent sur les footswitches (appui, maintien, double appui, rotation, deux à la fois) et que fait chacun ?

### Takeaway
Sur le Quad Cortex, les gestes « riches » (maintien, double appui, deux switches ensemble) sont réservés aux trois switches de service (BANK UP, BANK DOWN, TEMPO) ; les switches A–H ne font qu'un appui simple (plus, depuis CorOS 3.1.0, un comportement momentané optionnel en mode Stomp). C'est le Quad Cortex mini (4 switches, CorOS 4.0.0) qui montre le modèle complet « peu de switches » : chaque switch a une fonction d'appui, une fonction de maintien, et les paires A+C / B+D servent d'accord ; la durée de maintien est réglable de 500 à 1000 ms.

### Cited Findings

**Quad Cortex (11 switches)**
- Fonction des switches A–H selon le mode : en PRESET ils chargent un preset, en SCENE une scène, en STOMP ils basculent le bypass d'un bloc, en HYBRID chaque rangée (A–D, E–H) a son propre mode. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- Changer de mode au pied : appuyer BANK DOWN + TEMPO ensemble (dans The Grid ou Gig View). Les versions antérieures du manuel disaient « les deux switches les plus à droite ». — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [Sweetwater, doc QC 2021](https://www.sweetwater.com/sweetcare/media/2021/04/Quad-Cortex-Product-Documentation.pdf)
- Maintenir TEMPO ouvre l'accordeur ; BANK UP en sort vers The Grid. Appuyer TEMPO deux fois ouvre le menu Tempo & Metronome ; BANK UP en sort. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- Réglage « SWAP TEMPO AND TUNER » (ajouté en CorOS 2.3.0, 2 janvier 2024) : inverse les deux gestes — double appui sur TEMPO = accordeur, maintien = tempo. Un bug corrigé en CorOS 3.1.0 faisait s'ouvrir l'accordeur sur un simple appui quand ce réglage était actif. — [CorOS 2.3.0](https://neuraldsp.com/quad-cortex-updates/cortex-control-public-release-and-coros-2-3-0-are-now-available) ; [CorOS 3.1.0](https://neuraldsp.com/news/coros-3-1-0-and-cortex-control-1-2-0-are-now-available)
- Maintenir BANK DOWN + TEMPO bascule Gig View, si « GIG VIEW ACCESS » est activé dans Device Settings (ajouté en CorOS 4.0.0) ; dans ce cas le cycle des modes se déclenche au relâchement des switches, pas à l'appui. — [CorOS 4.0.0](https://neuraldsp.com/us/quad-cortex-updates/coros-4-0-0-and-cortex-control-4-0-0-are-now-available) ; [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- Réglage « HOLD TIMING » (CorOS 4.0.0) : durée de maintien avant déclenchement de l'action HOLD, plage réglable de 500 ms à 1000 ms. — [CorOS 4.0.0](https://neuraldsp.com/us/quad-cortex-updates/coros-4-0-0-and-cortex-control-4-0-0-are-now-available)
- Avant ce réglage, les utilisateurs mesuraient à l'oreille « environ deux secondes » de maintien pour l'accordeur. — [Forum Neural, « Soft switch for tuner/tap tempo », p. 2](https://unity.neuraldsp.com/t/soft-switch-for-tuner-tap-tempo-selection-instant-tuner-option/6924?page=2)
- Rotation : les capuchons de A–H, BANK DOWN et TEMPO sont des encodeurs qui règlent le paramètre assigné quand un éditeur de paramètre est ouvert ; BANK UP tourné fait défiler les appareils d'une même catégorie, ou les presets en audition. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [Premier Guitar](https://www.premierguitar.com/gear/reviews/neural-dsp-quad-cortex)
- Maintien sur A–H : non documenté hors Looper X. En mode Stomp (et Hybrid Stomp), depuis CorOS 3.1.0 (28 novembre 2024), un bloc peut être « momentané » : actif seulement tant que le switch est tenu ; se règle via « Assign Footswitch » ou en renommant le stomp dans Gig View. Looper X ne peut pas être momentané ; pour Freeze, le momentané déclenche l'effet plutôt que le bypass ; **les assignations MIDI ne supportent pas le momentané**. — [CorOS 3.1.0](https://neuraldsp.com/news/coros-3-1-0-and-cortex-control-1-2-0-are-now-available)
- Looper X : les actions (RECORD, OVERDUB, PLAY/STOP, PUNCH IN, DUPLICATE, RE-LOOP, ONE SHOT, HALF SPEED, REVERSE, UNDO, REDO) sont pré-assignées à A–H et réassignables (CorOS 3.2.0) ; RECORD, OVERDUB et PUNCH peuvent être Toggle ou Momentary. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [CorOS 3.2.0](https://neuraldsp.com/quad-cortex-updates/coros-3-2-0-and-cortex-control-1-3-0-are-now-available)
- CorOS 4.1.0 (26 août 2026) : « Dual Footswitch Assignments » — la fonction secondaire d'un appareil (ex. Freeze du Vintage Digital) peut être posée sur un autre switch que son bypass. Limité à trois appareils (Vintage Digital, Aeons Reverb, Laser). — [CorOS 4.1.0](https://neuraldsp.com/news/coros-and-cortex-control-4-1-0-are-now-available)
- Bug corrigé en CorOS 3.2.0 : « une banque supplémentaire se chargeait après relâchement du switch UP ou DOWN suivant un appui long » — signe que BANK UP/DOWN distinguent appui long (défilement) et appui court. — [CorOS 3.2.0](https://neuraldsp.com/quad-cortex-updates/coros-3-2-0-and-cortex-control-1-3-0-are-now-available)

**Quad Cortex mini (4 switches A/B/C/D, CorOS 4.0.0+)** — tous les points suivants : [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini)
- Appui simple : preset (mode PRESET), scène (SCENE) ou bypass d'un bloc (STOMP) ; en SCENE et STOMP, l'assignation dépend de la **page active** (Page I / Page II), ce qui double les 4 switches.
- Maintien B : bascule Page I / II. Maintien D : menu Tempo & Metronome. Maintien A : bascule Gig View (si activé). Maintien B + D : Bank Up (PRESET) ou preset suivant (SCENE/STOMP). Maintien A + C : Bank Down ou preset précédent.
- Appui B + D ensemble : cycle des modes. Appui A + C ensemble : accordeur ; appui B pour sortir vers The Grid.
- « SWAP TEMPO AND TUNER » sur le mini : A + C ouvre le Tempo, maintien D ouvre l'accordeur.
- Rotation : C déplace le focus entre paramètres, D change la valeur du paramètre sélectionné, B fait défiler les appareils d'une catégorie ou les auditions de presets.
- HOLD TIMING : 500 ms à 1000 ms (pas non documenté).
- Un utilisateur du mini s'est plaint : « j'ai essayé d'appuyer sur les deux boutons et ça ne marchait pas ! » jusqu'à découvrir qu'il fallait activer le geste dans les réglages (Gig View Access). — [Forum Neural, « Quad Cortex Mini / CorOS 4.0.0 », p. 2](https://unity.neuraldsp.com/t/quad-cortex-mini-coros-4-0-0/20882?page=2)

**Nano Cortex (2 switches I/II, rotatifs, sans écran)** — [Manuel Nano Cortex](https://neuraldsp.com/manual/nano-cortex) ; [NanOS 2.1.0](https://neuraldsp.com/us/nano-cortex-updates/nanos-2-1-0-is-now-available)
- Switch I : appui = alterne presets IA / IB (le preset se charge **au relâchement**, pas à l'appui) ; rotation = navigation entre slots de capture (dépasser le dernier slot bypasse la capture) ; maintien (durée non documentée) = mode Tap Tempo (ajouté en NanOS 2.1.0), on tape I pour le tempo, II pour sortir.
- Switch II : appui = alterne presets IIA / IIB ; rotation = slots d'IR (dernière position = bypass de l'IR) ; maintien 2 s = accordeur, appui pour sortir ; dans l'accordeur, maintien 1 s = mute/unmute de l'entrée.
- Capture : maintien 3 s sur le bouton CAPTURE dédié (pas un footswitch).
- LED du switch I : clignote au tempo, bleue sur horloge MIDI reçue, rouge quand le preset courant n'est assigné à aucun switch.

### Inferences
- Neural a choisi de garder A–H « purs » (une action, zéro latence de décision) et de concentrer les gestes composés sur des switches dédiés ; le compromis inverse (gestes sur tous les switches) n'est arrivé qu'avec le mini, par nécessité.
- Le réglage HOLD TIMING à 500–1000 ms arrive après des années de plaintes sur un maintien jugé long (~2 s) : une durée courte et réglable semble être la leçon.
- Le « momentané impossible via MIDI » implique que l'appareil reçoit les CC comme des événements d'appui, pas comme des états appuyé/relâché.

### Gaps
- Aucune durée en ms pour le double appui TEMPO ni pour le « long press » de BANK UP/DOWN n'est publiée.
- Le manuel ne documente pas de double appui sur A–H.

## Question 2 — Comment joue-t-on une set list au pied (preset up/down, scènes A–H) ? Qu'est-ce que le mode Hybrid ?

### Takeaway
Une set list (jusqu'à 12 utilisateur, 256 presets chacune) se **choisit à l'écran** (Directory) ou par MIDI (CC#32) ; au pied on ne navigue que dans la set list active, par banques de 8 (mode Preset) ou preset par preset (modes Scene/Stomp), avec un « mode clignotant » qui exige un appui de confirmation sur A–H. Hybrid, depuis CorOS 2.0.0, affecte un mode différent à chaque rangée de switches ; combiné à Preset, il divise les banques par deux.

### Cited Findings
- En mode PRESET, BANK UP/DOWN changent de banque de 8 presets ; en SCENE ou STOMP, BANK UP/DOWN passent au preset suivant / précédent. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- « Blinking Mode » : après BANK UP/DOWN, les switches clignotent ; on continue d'appuyer UP/DOWN pour parcourir les banques, on appuie A–H pour rappeler un preset, et TEMPO annule et revient au preset chargé. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- Sur le mini, le même « Blinking Mode » : A + C ou B + D pour changer de banque, A/B/C/D pour rappeler, maintien A + C ou B + D pour annuler. — [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini)
- Set lists : gérées dans le Directory à l'écran ; jusqu'à 256 presets par set list et 10 set lists utilisateur selon le manuel du mini (le support parle de 12 set lists personnalisées : CC#32 = 2–12). Le manuel ne décrit aucune navigation de set list au pied. — [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini) ; [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- Scènes : 8 par preset (A–H), rappelées par les switches A–H en mode SCENE ou par CC#43 (0–7) ; depuis CorOS 4.0.0 un menu déroulant des scènes apparaît en touchant l'indicateur de scène. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [CorOS 4.0.0](https://neuraldsp.com/us/quad-cortex-updates/coros-4-0-0-and-cortex-control-4-0-0-are-now-available)
- Hybrid Mode : introduit en CorOS 2.0.0 (23 janvier 2023) via « Modes configuration » dans le menu principal ; on y réordonne les modes, on en supprime (1, 2 ou 3 modes dans le cycle) et on crée un Hybrid en assignant un mode distinct à chaque rangée de switches. — [CorOS 2.0.0](https://neuraldsp.com/news/coros-2-0-0-is-now-available) ; [Premier Guitar, CorOS 2.0.0](https://www.premierguitar.com/news/neural-dsp-coros-2-0-0)
- Quand Hybrid inclut PRESET, les banques sont « effectivement coupées en deux » : une seule rangée (A–D ou E–H) sélectionne les presets ; sur le mini, deux presets par banque au lieu de quatre. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini)
- CorOS 2.0.0 a aussi ajouté le contrôle de « si l'état de bypass des blocs dans une scène est sauvegardé » quand on le change en Stomp, Hybrid Stomp, MIDI ou tactile (réglage SCENE BYPASS BEHAVIOR : « Footswitch Presses are not saved »). — [Premier Guitar, CorOS 2.0.0](https://www.premierguitar.com/news/neural-dsp-coros-2-0-0) ; [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini)
- Gig View (plein écran des fonctions des switches) : balayer vers le haut depuis The Grid ou maintenir BANK DOWN + TEMPO. En PRESET : nom du preset par switch ; en SCENE : nom de scène + EDIT/SWAP/COPY SCENE ; en STOMP : assignation + EDIT STOMP (un tap sur l'icône ouvre l'éditeur du bloc depuis CorOS 3.2.0) ; en HYBRID : disposition adaptée. Sur le mini, Gig View montre aussi en aperçu le contenu de l'autre page (CorOS 4.0.0). — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [CorOS 3.2.0](https://neuraldsp.com/quad-cortex-updates/coros-3-2-0-and-cortex-control-1-3-0-are-now-available) ; [CorOS 4.0.0](https://neuraldsp.com/us/quad-cortex-updates/coros-4-0-0-and-cortex-control-4-0-0-are-now-available)
- Live Tuner (CorOS 3.2.0) : un accordeur permanent s'affiche en haut de Gig View sans quitter la vue. — [CorOS 3.2.0](https://neuraldsp.com/quad-cortex-updates/coros-3-2-0-and-cortex-control-1-3-0-are-now-available)
- LED « dimmed » : réglage de luminosité atténuée des LED, pour tous les modes (CorOS 3.2.0). — [CorOS 3.2.0](https://neuraldsp.com/quad-cortex-updates/coros-3-2-0-and-cortex-control-1-3-0-are-now-available)

### Inferences
- Le « Blinking Mode » est la seule « confirmation » au pied du Quad Cortex : on ne charge pas une banque, on la prévisualise (clignotement) puis on confirme en choisissant un preset ; l'annulation est sur le switch de service (TEMPO).
- La set list est une décision d'avant-concert, pas de scène : tout le modèle suppose qu'on prépare la liste à l'écran puis qu'on n'avance plus que linéairement ou par banque.

### Gaps
- Je n'ai pas trouvé de description officielle des couleurs de LED par mode (preset / scène / stomp actif ou non).
- Divergence non résolue : 10 set lists utilisateur (manuel mini) contre 12 (CC#32 = 2–12 et page support).

## Question 3 — Ce qui est impossible sans toucher l'écran ; pop-ups et confirmations ; plaintes des utilisateurs

### Takeaway
Au pied, on ne peut ni changer de set list, ni sauvegarder, ni éditer un bloc, ni configurer les modes ; tout cela passe par l'écran tactile ou Cortex Control. Les plaintes récurrentes sont : le maintien trop long pour l'accordeur et son déclenchement accidentel du tempo, l'absence de fonctions secondaires (hold) sur A–H, l'absence de CC « preset suivant/précédent » (toujours vraie en 2026) et l'absence totale de retour MIDI vers un pédalier tiers.

### Cited Findings
- Le manuel 4.1.1 ne décrit aucune boîte de confirmation déclenchée par footswitch ; l'overlay Power/Lock s'ouvre par le bouton POWER. La configuration des modes se fait par appui long tactile sur l'indicateur de mode. — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- L'écran de tap tempo « prend tout l'écran et reste », gênant avant un solo ou un décompte ; plusieurs demandent une petite fenêtre plutôt qu'un plein écran. — [Forum Neural, « Soft switch for tuner/tap tempo », p. 2](https://unity.neuraldsp.com/t/soft-switch-for-tuner-tap-tempo-selection-instant-tuner-option/6924?page=2)
- Plaintes sur l'accordeur : le maintien d'environ deux secondes est trop lent pour réaccorder entre deux morceaux ; en maintenant, on tape parfois le tempo par erreur ; un utilisateur a dû désactiver le tempo à la main en plein concert avant de pouvoir accorder. Suggestions : appui simple = accordeur et long = tempo, accordeur sur BANK UP, désactiver le tap tempo, bloc « accordeur » assignable à n'importe quel switch, accordeur quand la pédale d'expression est au talon, indicateur d'accord permanent. — [Forum Neural, « Soft switch for tuner/tap tempo », p. 2](https://unity.neuraldsp.com/t/soft-switch-for-tuner-tap-tempo-selection-instant-tuner-option/6924?page=2)
- Switch TEMPO/accordeur qui cesse de répondre après ~2 h de concert ; le redémarrage prend « un peu moins de 2 minutes », impraticable sur scène (CorOS 1.4.0, septembre 2022). Sujets similaires en 2023, 2024, février 2025 et janvier 2026. — [Forum Neural, « Tuner/tap tempo switch unresponsive »](https://unity.neuraldsp.com/t/tuner-tap-tempo-switch-unresponsive-during-live-performance/8095)
- « Hold & Secondary Functions for foot switches » : demande ouverte depuis août 2024 (45+ réponses), sans réponse officielle dans la partie lue ; le forum est « saturé de demandes de fonctions assignables / secondaires / momentanées ». — [Forum Neural, « Hold & Secondary Functions »](https://unity.neuraldsp.com/t/hold-secondary-functions-for-foot-switches/3878/45) ; [Forum Neural, « Assignable footswitches »](https://unity.neuraldsp.com/t/assignable-footswitches/8577/5)
- Demandes « Hybrid mode with press & hold » : maintenir un switch pour faire monter un paramètre ou un boost appelable depuis n'importe quelle scène, plutôt que d'y consacrer une scène entière. — [Forum Neural, « Hybrid mode with press & hold »](https://unity.neuraldsp.com/t/hybrid-mode-with-press-hold/11487/2)
- Pas de CC « preset suivant » : constaté en octobre 2024 (« Apparently there is no CC for "next preset" »), redemandé en 2025 (« Add a midi command to go up and down in presets », avec au moins deux autres demandes identiques) et en mars 2026 pour le mini. Contournement : le pédalier calcule lui-même des PC incrémentés. — [Forum Neural, « Midi CC# for Next and Previous Bank »](https://unity.neuraldsp.com/t/midi-cc-for-next-and-previous-bank/15679) ; [Forum Neural, « Add a midi command to go up and down »](https://unity.neuraldsp.com/t/add-a-midi-command-to-go-up-and-down-in-presets/21391) ; [Forum Neural, « Bank Up/Down via MIDI on QC Mini »](https://unity.neuraldsp.com/t/bank-up-down-via-midi-on-qc-mini/21571)
- HOLD TIMING jugé « très bonne fonction » mais un utilisateur le voudrait par scène plutôt que global. — [Forum Neural, « Quad Cortex Mini / CorOS 4.0.0 », p. 2](https://unity.neuraldsp.com/t/quad-cortex-mini-coros-4-0-0/20882?page=2)
- Cortex Control (éditeur de bureau, sortie publique avec CorOS 2.3.0, janvier 2024) : édition, gestion des set lists, import de presets de plugins, réglages Hold Timing / Gig View Access (4.0.0), gestion de plusieurs appareils et presets de I/O (4.1.0). Ce n'est pas un contrôleur de scène. — [CorOS 2.3.0](https://neuraldsp.com/quad-cortex-updates/cortex-control-public-release-and-coros-2-3-0-are-now-available) ; [CorOS 4.0.0](https://neuraldsp.com/us/quad-cortex-updates/coros-4-0-0-and-cortex-control-4-0-0-are-now-available) ; [CorOS 4.1.0](https://neuraldsp.com/news/coros-and-cortex-control-4-1-0-are-now-available)

### Inferences
- Le Quad Cortex évite les confirmations modales au pied : l'écran de tempo et l'accordeur sont des « vues » dont on sort par un switch de service, pas des dialogues oui/non.
- Les plaintes convergent vers deux principes : l'action la plus urgente en concert (accorder, couper) doit être au geste le plus court, et le geste composé ne doit pas déclencher au passage l'action du geste simple (tap tempo pendant le maintien).

### Gaps
- Je n'ai pas lu les pages 1–3 du fil « Hold & Secondary Functions » ni Reddit directement (recherche limitée à l'index) ; aucune réponse officielle de Neural sur ce point n'a été trouvée.

## Question 4 — Intégration d'un pédalier MIDI tiers : CC exacts, ce qui ne se pilote pas, retour d'état, gabarits Morningstar/Hotone, mappage d'un 4 switches

### Takeaway
Le Quad Cortex expose une table de CC fixe (pas de MIDI learn pour ses fonctions globales) : émulation des switches A–H (CC#35–42), scènes (CC#43, 0–7), tap (CC#44), accordeur (CC#45), Gig View (CC#46), mode (CC#47), Looper X (CC#48–61), plus PC avec bank select (CC#0 = moitié 0–127/128–256, CC#32 = set list). Il n'existe **aucun CC preset/banque suivant/précédent**, aucun retour d'état vers le pédalier (RJM confirme), et les CC ne portent pas le momentané ; les pédaliers tiers compensent avec des compteurs de PC et un suivi d'état local.

### Cited Findings

**Transport et réglages** — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- MIDI sur USB-B et DIN 5 broches (In, Out/Thru) ; réglages MIDI CHANNEL (ou OMNI), MIDI OVER USB, MIDI THRU (activé, il désactive les messages Preset MIDI Out), IGNORE DUPLICATE PC (ON : un PC identique répété ne recharge pas le preset ; OFF : recharge à chaque PC ; aussi pilotable par CC#62), MIDI CLOCK IN/OUT (LED Tempo rouge en émission, bleue en réception).

**Table des CC entrants (CorOS 4.1.1, Quad Cortex)** — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex)
- CC#0 (0–1) : Bank MSB, 0 = presets 0–127, 1 = presets 128–256.
- CC#32 (0–12) : Bank LSB = set list, 0 = Factory Presets, 1 = My Presets, 2–12 = dossiers utilisateur. Puis PC (0–127) = preset dans le groupe choisi. Exemple du manuel repris par un utilisateur : preset 129 (17A) de la set list 5 = CC#0 val 1, CC#32 val 5, Program 1 ; la valeur de CC#0 reste en vigueur jusqu'à changement. Neural fournit un « MIDI PC Calculator ». — [Forum Neural, « Morningstar Preset Change in Setlist »](https://unity.neuraldsp.com/t/morningstar-preset-change-in-setlist/9003) ; [Support Neural, PC calculator](https://support.neuraldsp.com/help/quad-cortex-midi-pc-calculator)
- CC#1 / CC#2 : pédale d'expression 1 / 2 (0 = talon, 127 = pointe) ; EXP 2 est « MIDI Exclusive » sur le mini.
- CC#35–42 : appui des switches A–H (valeur 0–127). Sur le mini : CC#35–38 = A–D page I, CC#39–42 = A–D page II.
- CC#43 : scène, 0–7 = A–H (sur le mini : 0–3 = A–D page I, 4–7 = A–D page II).
- CC#44 (0–127) : émulation d'un appui Tap Tempo.
- CC#45 : accordeur, 0–63 ferme, 64–127 ouvre.
- CC#46 : Gig View, 0–63 ferme, 64–127 ouvre.
- CC#47 : mode, 0 = slot 1 (Preset par défaut), 1 = slot 2 (Scene), 2 = slot 3 (Stomp). Si on réordonne les modes, les valeurs ne suivent pas ; un slot vide ne rappelle rien.
- CC#48 : éditeur Looper X (0–63 ouvre en Perform, 64–127 ferme — un bug inverse corrigé en CorOS 3.1.0) ; CC#49–51 Duplicate / One Shot / Half Speed (64–127 bascule) ; CC#52 Punch In/Out (0–63 punch out, 64–127 bascule) ; CC#53 Record/Overdub (0–63 arrête l'enregistrement, 64–127 bascule) ; CC#54–56 Play/Stop, Reverse, Undo/Redo ; CC#57 Duplicate Mode (0 Free, 1 Sync) ; CC#58 Quantize (0 off, 1–8 temps, 9 = 16 temps) ; CC#59 MIDI Clock Start ; CC#60 Perform/Parameters ; CC#61 routage du looper (0–13).
- Note du manuel : le comportement « 0–63 » des CC looper ne marche que si le paramètre est momentané et que la valeur est envoyée au relâchement du switch.
- CC#62 : Ignore Duplicate PC (0–63 off, 64–127 on).
- CC#64 (mini uniquement) : bascule de page, 0–63 = page I, 64–127 = page II. — [Manuel QC mini 4.1.1](https://neuraldsp.com/manual/quad-cortex-mini)
- Le manuel qualifie ces CC de « réservés au contrôle direct des paramètres du Quad Cortex » ; aucun CC de volume master, bypass par bloc, ni preset/banque up/down n'y figure.

**Ce qui n'existe pas**
- Pas de CC « preset suivant/précédent » ni « banque suivante/précédente », sur Quad Cortex comme sur mini (demandes 2024, 2025, 2026). — [Forum Neural 15679](https://unity.neuraldsp.com/t/midi-cc-for-next-and-previous-bank/15679) ; [Forum Neural 21391](https://unity.neuraldsp.com/t/add-a-midi-command-to-go-up-and-down-in-presets/21391) ; [Forum Neural 21571](https://unity.neuraldsp.com/t/bank-up-down-via-midi-on-qc-mini/21571)
- Pas de momentané via MIDI (CorOS 3.1.0). — [CorOS 3.1.0](https://neuraldsp.com/news/coros-3-1-0-and-cortex-control-1-2-0-are-now-available)
- Pas de retour d'état : RJM Music (Mastermind) écrit qu'« aucune donnée ne revient du Quad Cortex », donc pas d'affichage d'accordeur ni d'état des effets sur le pédalier ; Neural a demandé une interface avancée à RJM, proposition envoyée, « travail en cours » sans date. — [RJM Music, support](https://rjmmusic.freshdesk.com/support/solutions/articles/262986-neural-dsp-quad-cortex-advanced-midi-integration-support)
- Le QC envoie du MIDI quand une scène change depuis ses propres switches, mais **pas** quand la scène change par un CC entrant ; le message sortant est lié au switch, pas à la scène (il part aussi en mode Stomp). — [Forum Neural, « MIDI msg sent with scene change »](https://unity.neuraldsp.com/t/midi-msg-sent-with-scene-change/5382)
- La page support « incoming-midi » citée partout renvoie aujourd'hui une 404. — [Support Neural, incoming MIDI](https://support.neuraldsp.com/help/incoming-midi)

**MIDI sortant (Preset MIDI Out)** — [Manuel QC 4.1.1](https://neuraldsp.com/manual/quad-cortex) ; [CorOS 3.0.0](https://neuraldsp.com/quad-cortex-updates/coros-3-0-0-and-cortex-control-1-1-0-are-now-available)
- Depuis CorOS 3.0.0 (juillet 2024) : jusqu'à 12 messages par switch A–H (CC, CC Toggle avec min/max, ou PC avec bank CC#0/CC#32), envoyés sur USB et/ou DIN ; jusqu'à 4 CC par pédale d'expression ; jusqu'à 12 messages (CC ou PC, pas Toggle) au chargement d'un preset. Les messages de switch ne partent qu'en modes SCENE, STOMP ou HYBRID (pas en PRESET) ; sur le mini, pages I et II ont des messages distincts.

**Gabarits et pratiques des pédaliers tiers**
- Morningstar MC4 PRO + QC mini (billet Morningstar, 2026) : un appui long « ouvre automatiquement des banques Scène dédiées » (accès aux 8 scènes), un switch banque haut, un banque bas, banque « Favoris » par PC, sauts directs entre modes Preset/Scene/Stomp, switches jouant le rôle de « page 2 » du mini ; l'écran du MC4 PRO affiche le mode actif et une couleur par preset favori — état suivi localement, puisque rien ne revient du QC. Les valeurs exactes ne sont que dans la description d'une vidéo. — [Morningstar, MC4 PRO + Quad Cortex mini](https://www.morningstar.io/post/midi-control-quad-cortex-mini-with-mc4-pro)
- Contournement « preset suivant » sur Morningstar : compteurs qui incrémentent/décrémentent le numéro de PC (décembre 2022), jugé « peu intuitif » et susceptible de se désynchroniser après une erreur ; en 2026, « PC Number Scroll » ×4 pour sauter d'une banque entière sur le mini. — [Forum Neural 9003](https://unity.neuraldsp.com/t/morningstar-preset-change-in-setlist/9003) ; [Forum Neural 21571](https://unity.neuraldsp.com/t/bank-up-down-via-midi-on-qc-mini/21571)
- MC6 PRO + QC (janvier 2025) : usages cités = rappeler Gig View, la vue looper, basculer Scene/Stomp, rappeler l'accordeur ; types d'action disponibles côté Morningstar : press, release, long press, hold, double tap ; piège : un toggle doit changer d'état de position (1 → 2) sinon le même message part à l'appui et au relâchement ; « le QC a encore des limitations MIDI ». — [Forum Neural, « QC with Morningstar MC6Pro »](https://unity.neuraldsp.com/t/qc-with-morningstar-mc6pro/17012)
- La page d'aide Morningstar « Neural DSP » ne traite que des plugins (CC Toggle à 127, Note On sous Ableton), pas du Quad Cortex. — [Morningstar help, Neural DSP](https://help.morningstar.io/en/article/neural-dsp-j5vw9y)
- Hotone Ampero Control (4 switches, press/hold, 16 messages par switch, 100 banques, USB-B, Bluetooth en sortie seulement) : un propriétaire de QC rapporte une configuration « scènes, presets et stomps » en 5–10 minutes ; mais il « ne peut pas envoyer PC +1/−1 » pour parcourir les banques, contrairement au MC4 PRO. Hotone ne publie pas de gabarit QC trouvé. — [Sweetwater, Ampero Control](https://www.sweetwater.com/store/detail/AmperoCont) ; [Forum Neural 21571](https://unity.neuraldsp.com/t/bank-up-down-via-midi-on-qc-mini/21571)

**Nano Cortex (2 switches) côté MIDI** — [Manuel Nano Cortex](https://neuraldsp.com/manual/nano-cortex) ; [Neural, « Using MIDI on Nano Cortex »](https://neuraldsp.com/getting-started/using-midi-on-nano-cortex) ; [NanOS 2.1.0](https://neuraldsp.com/us/nano-cortex-updates/nanos-2-1-0-is-now-available)
- Entrée : USB-C et TRS MIDI type A (le port EXP/MIDI est soit MIDI soit expression, pas les deux). PC 0–63 = slots de preset 0–63 (bouton PC/CC dans la liste des presets pour voir la correspondance).
- CC entrants (NanOS 2.1.0, juillet 2025) : CC#1 expression (0 talon, 127 pointe) ; CC#34 bypass Input Gate ; CC#35 bypass capture ; CC#36 bypass Cab/IR ; CC#37–41 bypass FX 1–5 (0–63 off, 64–127 on) ; CC#42 tap tempo (0–127) ; CC#43 accordeur (0–63 off, 64–127 on). Pas de CC preset up/down.
- Sortie USB : 12 messages par switch (à l'appui), 12 par preset (au chargement), CC ou PC avec bank CC#0/CC#32, canal 1–16. MIDI Thru TRS → USB depuis 2.1.0.

### Inferences
- Pour un pédalier à 4 switches face au QC, le mappage dominant est : 4 switches = scènes (CC#43 0–3) ou switches A–D (CC#35–38), avec hold/long press côté pédalier pour accordeur (CC#45 = 127) et mode (CC#47) ; la navigation de presets passe par des PC calculés, jamais par un « suivant ».
- L'absence de retour d'état oblige chaque pédalier à maintenir sa propre copie de l'état (toggle position, preset courant) : c'est la faiblesse la plus citée et la raison d'être des « interfaces avancées » Fractal/Kemper que RJM attend de Neural.
- Un appareil qui veut être piloté par un petit pédalier doit donc offrir au minimum : scène directe, preset direct **et** preset relatif, accordeur en on/off, et idéalement un retour (nom et état) vers le pédalier — exactement les manques du QC.

### Gaps
- Table de CC sortants « Preset MIDI Out » non détaillée (structure seulement).
- Aucune affirmation officielle sur le « MIDI learn » pour les paramètres de bloc : le manuel lu ne montre que des CC fixes ; l'existence d'un « Assign MIDI » sur un paramètre de bloc n'est ni confirmée ni infirmée par les extraits lus.
- Mappage exact (CC/valeurs par switch et geste) des gabarits Morningstar pour QC : uniquement en vidéo, non lu.
- Reddit non consulté directement (résultats de recherche renvoyant au forum Neural).

## Chronologie CorOS utile (synthèse)

- CorOS 1.x (2021–2022) : trois modes Stomp/Scene/Preset, changement de mode par les deux switches de droite, hold TEMPO = accordeur. — [Sweetwater, doc QC 2021](https://www.sweetwater.com/sweetcare/media/2021/04/Quad-Cortex-Product-Documentation.pdf)
- CorOS 2.0.0 (23 janv. 2023) : Hybrid Mode, « Modes configuration » (réordonner/supprimer des modes), sauvegarde ou non des bypass changés en Stomp. — [CorOS 2.0.0](https://neuraldsp.com/news/coros-2-0-0-is-now-available)
- CorOS 2.3.0 (2 janv. 2024) : Cortex Control public ; « Swap Tempo and Tuner ». — [CorOS 2.3.0](https://neuraldsp.com/quad-cortex-updates/cortex-control-public-release-and-coros-2-3-0-are-now-available)
- CorOS 3.0.0 (juil. 2024) : 12 messages MIDI par switch, 4 par expression. — [CorOS 3.0.0](https://neuraldsp.com/quad-cortex-updates/coros-3-0-0-and-cortex-control-1-1-0-are-now-available)
- CorOS 3.1.0 (28 nov. 2024) : switches momentanés en Stomp ; renommage des stomps dans Gig View. — [CorOS 3.1.0](https://neuraldsp.com/news/coros-3-1-0-and-cortex-control-1-2-0-are-now-available)
- CorOS 3.2.0 (7 août 2025) : Live Tuner dans Gig View, métronome, LED atténuées, Looper X réassignable. — [CorOS 3.2.0](https://neuraldsp.com/quad-cortex-updates/coros-3-2-0-and-cortex-control-1-3-0-are-now-available)
- CorOS 4.0.0 (21 janv. 2026) : Quad Cortex mini (4 switches, pages I/II, CC#64), Hold Timing 500–1000 ms, Gig View au pied, menu déroulant des scènes. — [CorOS 4.0.0](https://neuraldsp.com/us/quad-cortex-updates/coros-4-0-0-and-cortex-control-4-0-0-are-now-available)
- CorOS 4.1.0 (26 août 2026) : Dual Footswitch Assignments, presets d'appareils, gestion multi-appareils. — [CorOS 4.1.0](https://neuraldsp.com/news/coros-and-cortex-control-4-1-0-are-now-available)
- NanOS 2.1.0 (24 juil. 2025) : CC entrants (bypass, expression, tap, accordeur), tap tempo au pied, MIDI Thru. — [NanOS 2.1.0](https://neuraldsp.com/us/nano-cortex-updates/nanos-2-1-0-is-now-available)
