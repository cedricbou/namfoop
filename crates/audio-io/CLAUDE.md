# audio-io — accès à la carte son

**Responsabilité.** Ouvrir une carte (ALSA direct ou carte simulée), régler buffer et
périodes, passer le thread audio en temps réel, et appeler un `Processor` à chaque cycle avec un
`Io` (canaux désentrelacés, nombre de canaux = celui de la carte). Rien d'autre.

**Interdit** (vérifié par `scripts/check-arch.sh`) : `clap`, la config utilisateur (`toml` et
`serde` : rien ici ne se sérialise), `dsp`, `nam-sys`, `ratatui`, `namfoop`. Les options CLI et la lecture de la config vivent dans le
binaire (`crates/namfoop/src/cli_audio.rs`), qui produit un `Settings`. Erreurs : `thiserror`
(`error.rs`) ; les messages sont ceux que voit l'utilisateur, ne pas les changer au passage.

**Fichiers.** `lib.rs` (traits `Io`, `Processor`, `Stream`, `VecIo`, `Stats`, `Settings`, `start`,
`start_with`), `session.rs` (**la boucle audio, commune aux deux backends** : trait `Card`, xrun,
carte débranchée, carte bloquée ; `session/tests.rs` la met devant une carte qui flanche), `alsa.rs` (capture puis playback, **non liés** — voir les faits mesurés —, `alsa/backlog.rs` : la file
de sortie ramenée au buffer après chaque démarrage,
`--capture-device` séparé, `alsa/mixer.rs` : contrôles `Settings.mixer` réglés à l'ouverture,
avertissement si absents, sonde `cards` / `probe_channels` / `proc_usb_channels`, profil
PipeWire mis à « off » puis restauré, y compris sur panic ; **aucun device par défaut** — pas
de carte configurée, ou carte absente (`ENODEV` / `ENOENT`), rend `no_card_message` : les cartes vues et la marche à suivre, et jamais une carte choisie à la place de
l'utilisateur), `sim.rs` (basse synthétique sur l'entrée 1, bruit sur la 2 ; `4x6,arrache=BLOCS:ESSAIS` arrache
son câble, `4x6,bloque=BLOCS:ESSAIS` la fige sans la débrancher), `rt.rs` (SCHED_FIFO 80, RLIMIT_RTTIME, dénormaux, `setup_audio_thread` : cœur `Settings.cpu`
et pile préchargée, appelé au démarrage des threads ALSA et sim). Le flush-to-zero a un bloc
**d'assembleur aarch64** qu'aucune compilation x86 ne regarde : `scripts/check-aarch64.sh` le
compile (en `cargo build`, un `cargo check` ne validant pas le contenu d'un `asm!`).

**Règles temps réel** : celles de [`crates/dsp/CLAUDE.md`](../dsp/CLAUDE.md) s'appliquent aux
callbacks (aucune allocation, lock, I/O, log ni panic ; buffers de n'importe quelle longueur).

**Tester sans matériel** : `cargo test -p audio-io`, puis le test de fumée
`namfoop --no-config --backend sim --device 4x6 run -q --seconds 2 --master-db -120`. Sur le
matériel (utilisateur seulement, câble sortie 1 -> entrée 2 sur l'iTwo, qui est son défaut) :
`scripts/test-backends.sh` — une autre carte, ses canaux et son routage se donnent en variables
(`ALSA_DEV`, `OUT_CH`, `IN_CH`, `BASS_IN`, `ROUTES` ; l'en-tête du script en donne un exemple).

## Carte débranchée en jouant

`ENODEV` (`session::is_gone`), rendu par une lecture, une écriture ou le redémarrage qui suit un
xrun apparent, veut dire que le descripteur est mort pour de bon. Ce qu'il faut tenir :

- **rouvrir hors du fil audio** : le fil `namfoop-carte`, de priorité ordinaire, ferme la carte morte
  puis essaie de l'ouvrir par son nom toutes les `REOPEN_EVERY`. Il libère de nouveau la carte si
  PipeWire l'a reprise, repose les contrôles du mixer, et refuse une carte dont la fréquence, la
  période, le buffer ou les canaux ont changé : le routage a été vérifié pour ceux du démarrage ;
- **le `Processor` continue de tourner sur du silence**, au rythme de la période : changer de chaîne
  passe par lui, et rien ne doit se bloquer faute de carte. `Stats::card_gone` le dit à l'écran, et
  `Stats::card_loss` dit pourquoi ;
- **le fil audio dort à chaque tour**, même si le traitement dépasse la période : aucune carte ne le
  cadence, et en `SCHED_FIFO` il confisquerait son cœur ou se ferait tuer par `RLIMIT_RTTIME` ;
- **l'arrêt n'attend pas la carte** : il interrompt l'attente entre deux essais. Un essai en cours,
  lui, va à son terme, et ne dure que parce que chaque appel à `pactl` est borné (`command.rs`,
  `PACTL_LIMIT`) : ne jamais lancer une commande du système sans ce délai sur ce chemin ;
- **une mesure ne conclut rien si `Stats::was_lost`** : la première perte reste connue après le retour de
  la carte, car la prise est trouée de silence. `calibrate`, `latency` et le test des buffers de
  `setup` le lisent.

La carte simulée et `session/tests.rs` couvrent la boucle ; ce que le noyau rend à l'arrachement
d'une vraie carte n'est vérifié par aucun test.

## Carte bloquée, encore branchée

Toute autre erreur que `ENODEV` redémarre les flux de la même carte. Si `BLOCKED_AFTER` passe depuis la
première sans qu'une période soit jouée, la carte part au fil `namfoop-carte`, comme une carte
débranchée. Ce qu'il faut tenir :

- **une machine trop lente ne fait jamais rouvrir la carte** : une période lue dont l'écriture rend
  `EPIPE` prouve que la carte vit, et remet le délai à zéro. Toute autre erreur d'écriture compte. Une
  sortie seule en `EPIPE` sans fin, entrée vivante, passe donc pour un traitement lent ;
- **une période jouée ne coûte rien de plus** : l'horloge n'est lue que sur une erreur ;
- **avant le verdict, la séquence d'appels est celle d'un xrun** : rien ne la change au démarrage ni
  après un craquement isolé, et le `Processor` ne tourne pas, pour qu'une mesure ne se remplisse pas
  de silence avant d'apprendre la perte ;
- **une carte rouverte est à l'essai jusqu'à sa première période** : `card_gone` reste vrai, le
  `Processor` tourne entre deux redémarrages, aucun craquement ne se compte, et le même délai la
  renvoie à la réouverture ;
- **un appel bloqué dans le noyau ne s'interrompt pas de l'extérieur** : lecture, écriture ou
  fermeture, le verdict et l'arrêt attendent qu'il revienne. Le délai est celui du pilote et du noyau.

Ce que rend une vraie carte figée n'est vérifié par aucun test.

## Faits mesurés

- Priorité du thread audio (iTwo, ALSA 48×3, b7k 8 canaux + IR, 3 × 60 s) : rtkit (FIFO 20) ->
  p99 20–31 %, p99,9 32–64 %, jusqu'à 9 buffers > 100 % par minute (max 237 %) ; groupe
  `realtime` (FIFO 80) -> p99 10–11 %, p99,9 13–16 %, aucun buffer > 50 % (max 19–49 %), 0 xrun.
  C'est le seul réglage qui compte sur ce PC : gouverneur `performance`, `mlockall`, cœur dédié
  (`--cpu`) et `cpu_dma_latency` = 0 ne changent rien de mesurable. Médiane 8 %
  dans tous les cas (34 µs au bench, ~80 µs en jeu : non expliqué, sans conséquence).
- Buffer de l'iTwo : **48 frames tient**, 32 et 16 donnent des xruns massifs. Plancher matériel de
  l'aller-retour ~1–2 ms (USB + convertisseurs).
- **Latence sous charge** (`latency --chains --count 10`, Soundcraft Signature 12 MTK, ALSA
  buffer 64 / 3 périodes, boucle sortie 3 (AUX) -> entrée 2, retour à -15 dBFS sur un bruit de fond à
  -103 dBFS, modèle d'exemple WaveNet 3 canaux) : aller-retour **250 frames = 5,21 ms**,
  **dispersion 0** sur les dix mesures comptées, **0 xrun**. **La boucle suit la taille du
  buffer** : la même, à **48**, donne **203 frames = 4,23 ms**, soit **47 frames pour 16 frames de
  buffer**. Deux points ne font pas une loi — ne pas extrapoler à 32, à 128 ni à une autre carte —,
  mais ils suffisent à ne pas prendre un changement de buffer pour une régression.
  **La charge ne décale pas la latence** : les cinq lignes « à côté » donnent 250 frames, à la frame
  près, jusqu'à quatre `nam › ir` en parallèle. L'écart de la ligne « dans le trajet » — 16 frames
  pour un modèle seul, 18 (0,4 ms) pour tout le reste du catalogue — est le temps que l'**attaque**
  du son met à monter, et non un retard que la chaîne ajouterait : il ne dépend ni du nombre de
  modèles ni des effets.
  Charge par bloc, passe « à côté » en régime établi : `nam` 2 / 3 %, `nam › ir` 2 / 4 %, avec
  effets 2 / 4 %, deux `nam › ir` 3 / 6 %, quatre 6 / 10 % (médiane / p99,9) — **aucun bloc au-delà
  de 80 %** du budget.
  Deux conditions à cette stabilité, toutes deux nécessaires : **attendre que le flux soit établi**
  (3 s, plus deux fenêtres d'échauffement non comptées ; sans elles la référence dispersait de
  42 frames) et chercher le **début** du retour et non sa crête (l'instant du maximum sautait d'un
  lobe à l'autre, 42 frames d'écart, alors que chaque passe était stable).
- ALSA : format négocié dans `alsa/format.rs` (S32_LE > S24_3LE > S24_LE > S16_LE, chaque sens
  séparément ; iTwo = S32_LE, conversion S32 vérifiée par un test) ; côté
  capture, au moins 4 périodes (n'ajoute pas de latence, absorbe les à-coups).
- **Reprise après un xrun : les flux ne sont pas liés.** Sur l'iTwo (snd-usb-audio, noyau 7.0),
  un groupe `snd_pcm_link` démarre bien la première fois mais ne repart **jamais** après un xrun :
  `READI` bloque le temps du buffer entier puis rend `EPIPE`, à chaque reprise, des centaines de
  fois par seconde, sans rien dans `dmesg`. Mesuré en C avec alsa-lib (mêmes réglages, un xrun à
  3 s, 13 s de mesure) : groupe lié 23 % des périodes jouées, avec ou sans attente de 20 à 100 ms,
  prepare explicite de la capture ou démarrage par la capture ; **non lié, capture d'abord et
  playback à la première période lue : 100 %** à 48, 64 et 128. Démarrer les deux flux non liés
  l'un après l'autre aussitôt échoue comme le groupe : c'est d'attendre la première période de la
  capture qui compte. Amorcer `periods` périodes au lieu de `periods − 1` ajouterait une période de
  latence. Au-delà de `STUCK_AFTER` reprises sans période **lue**, la boucle
  le logue et espace les essais ; un calcul trop lent ne les espace jamais, sinon le son trop lourd
  qu'on quitte n'en finit plus. `scripts/test-backends.sh` provoque un xrun (gel de 50 ms) et exige
  que le flux reparte.
- **Le retard des flux non liés, et son retrait** (`alsa/backlog.rs`). Partis l'un après l'autre, les
  flux laissent dans la file de sortie plus que le buffer : `delay` lu après une écriture le dépasse.
  L'excédent dépend de la machine et de la période — iTwo, Ryzen 7 5700G, noyau 7.3.9 : 96 frames
  à 48 × 3, 80 à 64 × 3, 96 à 96 × 3, 112 à 128 × 3 ; 14 à 64 × 3 sur un Core i3 (noyau 7.0) —,
  d'où un retrait mesuré et jamais une constante. Il est fait après chaque démarrage, en quelques
  dixièmes de seconde, par morceaux de 16 frames fondus dans la période ; sous une demi-milliseconde
  il reste en place, c'est la marge d'une machine lente. **Les seuils ne sont calés que sur l'iTwo**
  et vérifiés sur la MTK (excédent de 96 à 134 frames, retiré ; la latence y varie de 6 frames d'un
  lancement à l'autre, flux liés compris). Le retard lu n'est qu'une estimation du pilote : le retrait total est plafonné à deux périodes et
  128 frames, ce qui laisse au moins une période en file dès 3 périodes. Aller-retour obtenu, celui de deux flux
  liés : **195 frames = 4,06 ms à 48 × 3, 243 = 5,06 ms à 64 × 3**, 339 à 96 × 3, 435 à 128 × 3, le
  même à chaque lancement et 3 frames de plus après un xrun. PipeWire aligne de la même façon une
  sortie qu'il n'a pas pu lier ; JACK et Ardour lient les flux et les relancent liés.
- **La file raccourcie est une marge en moins.** Sur dix gels du processus à 64 × 3 : aucun xrun à
  2 ms, et à 3 ou 4 ms la série s'arrête à 3, parce que `Backlog::restart` laisse alors la file
  longue jusqu'à la réouverture de la carte. Avec la file longue, 3 ms passent sans xrun. Ce repli ne
  protège que les machines qui ont un excédent : là où il n'y en a pas, la marge est celle de
  `--buffer` et `--periods`.
- `start_with` attend 500 ms puis remet les xruns à zéro : les premiers callbacks sont à froid, et
  les xruns comptés ensuite sont ceux du régime établi.

## Les backends

Deux, et le DSP leur est commun (trait `audio_io::Io`, nombre de canaux de la carte) : seuls l'accès
à la carte et le threading diffèrent. Tout changement qui touche l'audio doit marcher sur **ALSA**
(testé sur le matériel) et sur **sim** (sans matériel, donc vérifiable par un agent). Décision :
[ADR 0010](../../docs/adr/0010-retrait-de-jack.md).
- ALSA : `namfoop --backend alsa --device hw:iTwo --buffer 48 --periods 3 ...` ; si PipeWire tient la
  carte, son profil passe à « off » pendant la session puis est restauré (y compris en cas de panic).
  Un SIGKILL laisse le profil à « off » : `pactl set-card-profile <carte> pro-audio` pour réparer.
- sim : `namfoop --no-config --backend sim --device 4x6 run -q --seconds 2 -m b7k` exerce toute la
  chaîne temps réel sans carte ; `--backend sim setup` ouvre l'assistant.
- Les tests matériels (`scripts/test-backends.sh`) demandent un câble de la sortie qui émet vers
  l'entrée qui écoute — sortie 1 -> entrée 2 sur l'iTwo, et le bouton Mixer côté Playback.
  Le script affiche en tête la carte et le câblage qu'il vient d'employer : un « OK » sans eux ne se
  compare à rien. **Un agent ne peut pas brancher de câble : demander à
  l'utilisateur**, et prévenir avant de lancer des tests qui émettent des clics ou prennent la carte.
- Ne pas lancer `run` avec un gain audible sans l'accord de l'utilisateur (utiliser
  `--master-db -120` pour les tests de fumée).

La place de cette crate dans le graphe des dépendances : la carte du `CLAUDE.md` racine et
[`docs/architecture.md`](../../docs/architecture.md).
