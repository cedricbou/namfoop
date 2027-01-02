# browse — les écrans

**Responsabilité.** L'écran plein écran `browse` : trois espaces (Bibliothèque, Chaîne, Set), la
chaîne éditée en blocs, les presets, le set de concert et le prompteur. `state/` est de la logique
**pure** (horloge fournie, testée sans terminal ni carte, sans `ratatui` ni `crossterm` :
`check-arch.sh` le vérifie, ADR 0014), `ui/` ne fait que dessiner (ratatui,
`TestBackend`), `actions/` **exécute** ce que l'état demande — c'est là que sont les effets de bord,
et nulle part ailleurs —, et `mod.rs` tient la boucle : les touches, l'horloge, les vumètres, le
dessin.

Spécifications : [`browse-espaces.md`](../../../../docs/design/browse-espaces.md),
[`browse-chaine.md`](../../../../docs/design/browse-chaine.md),
[`set.md`](../../../../docs/design/set.md),
[`prompteur.md`](../../../../docs/design/prompteur.md) (le prompteur en grille ; le son par section
et l'ajout depuis un prompteur y restent à construire),
[`accordeur.md`](../../../../docs/design/accordeur.md) (l'accordeur et la basse coupée),
[`instruments.md`](../../../../docs/design/instruments.md) (instruments, cartes et gestes au pied,
cible à construire), [`pilotage-au-pied.md`](../../../../docs/design/pilotage-au-pied.md)
(commandes, gestes et liaisons ; le pédalier à quatre switchs ; la Question ; cible à construire),
[`regles-interface.md`](../../../../docs/design/regles-interface.md) (ce qu'un écran montre, dit et
laisse à l'aide : emplacements, tons, signaux, formes de phrase ; cible à construire, un écran à la
fois).
**Une action nouvelle est une commande déclarée** dans la table (`state/bindings/`), avec sa
touche, son geste au pied et son chemin par les outils (ADR 0014) : jamais une touche ou un geste
traités à côté de la table, jamais « switch 4 » dans la logique.

Le reste
du binaire (CLI, commandes, `setup`) : [`crates/namfoop/CLAUDE.md`](../../CLAUDE.md).

## Les trois espaces — `state/space/`

`Space::Library` (onglets Modèles / IR / Mélange : on entend le banc d'essai basse › modèle › IR
**sans aucun effet**), `Space::Chain` (on entend la chaîne) et `Space::Set` (la vue scène).
`1` / `2` / `3` changent d'espace et l'écoute suit ; `Tab` et `→` `←` restent dans la Bibliothèque
(`switch_tab`, testée dans les deux sens : `Tab` / `Maj+Tab` bouclent sur les trois onglets, `→` /
`←` vont de proche en proche).

**Les espaces sont indépendants.** `step_preset` (la banque, en boucle) est à la **Chaîne** ;
`step_set` (la liste à plat du set) est à l'**espace Set** et à la scène. Ne jamais détourner l'un
vers l'autre : à la maille preset, on travaille dans la Chaîne. Même règle en sens inverse —
l'espace Set **éclipse** `n`, pour qu'une touche d'un espace n'agisse pas sur l'objet d'un autre.

## Le clavier

### La table — `state/bindings/`

**Ce que chaque contexte possède est déclaré une fois**, ici : `label` et `what` (l'aide), `bar`
(la barre du bas), `keys` (la jointure). `ui/footer.rs` et `ui/windows.rs::help_lines` en
**dérivent** leur texte : ajouter une touche, c'est ajouter une ligne ici.

La barre se déclare là aussi. `row` **fixe** un segment sur la première ou la seconde ligne : une
table qui en fixe un garde sa forme quand le curseur bouge (`crate::bar::keys`), sinon ses entrées
coulent d'une ligne à l'autre. `off` dit **ce qui ne vaut pas ici** : le segment passe en gris
(`theme::bar_off`) au lieu de disparaître. Une entrée de la barre est la cible d'un message par sa
touche (`Target::Key`) : `ui/footer.rs::keys` calcule son style par `notice::ui::style`, comme
toute cible. La Chaîne s'en sert (`bindings/chain.rs`) : deux lignes fixes, le gris de chaque entrée
selon ce que vise le curseur, et une seule entrée dynamique, le verbe d'`Entrée` (`ui/fx.rs::chain_head`).
La sortie `◇` (`Context::ChainMerge`) garde la même table.

Un fichier par famille d'écrans, et `mod.rs` porte **les étages** : les communes (`S P n`), la
pédale (`* k`) et les sorties (`h`, l'autre espace, `q`) sont déclarées **une fois** et ajoutées à
la table de chaque espace dans cet ordre. Un écran **surcharge** une touche d'étage par une entrée
de sa liste `OVERRIDES` — d'autres mots, ou `bar: ""` pour la laisser à l'aide `h` — mais il ne la
**replace** pas : c'est ce qui fait qu'on la retrouve au même endroit d'un écran à l'autre. Les
écrans qui ne sont pas des espaces (les fenêtres, les réglages, l'édition d'un set, la scène)
gardent leur table à la main : ce qu'ils laissent passer est une **liste blanche**.

### Qui a le clavier — `state/context.rs`

`State::context()` nomme le contexte actif. `context_under_help()` existe parce que `h` explique le
contexte **du dessous**.

### L'ordre des couches — `state/keys/mod.rs` (ADR 0009)

`on_key` est un `match` sur `State::context()` : **une ligne par contexte**, qui dit qui le traite.
Le `match` est **exhaustif**, donc un `Context` nouveau sans preneur ne compile pas. Un **mode**
(scène verrouillée, confirmations, aide, éditeur, saisies, fenêtres modales) a sa fonction, qui ne
retombe jamais ; un contexte d'**espace** descend les quatre étages de `tiers` : **la pédale**
(`1 2 3 q h * k j`, qu'un espace ne peut **pas** éclipser : un risque live, pas une esthétique) >
**l'espace** (`set_key` / `fx_key` / `library_key`) > **les communes** (`S P n`, éclipsables par un
espace **qui le déclare**) > **le dernier recours** (`Échap`, et la touche sans propriétaire posée
dans `State::unhandled`, que la boucle trace). L'espace passe avant les communes : seule issue
tenable quand la plupart des lettres sont déjà prises. Deux règles seulement précèdent le contexte : un mur ne
se traverse pas, et `h` ouvre l'aide hors saisie.

Quatre règles à ne pas casser :

- **une modale ne retombe jamais** — sauf devant la **pédale**, qui la **referme** d'abord (comme
  `Échap`, avec l'annulation que la fenêtre connaît) puis agit : `1 2 3 q * k j` répondent pareil
  partout, et rester coincé dans une fenêtre est un risque en concert. Une touche qui *traverse* une
  modale, elle, agirait derrière elle ;
- **un panneau non plus.** Les réglages d'un effet (`FxFocus::Params`) gardent une liste
  **blanche** — une liste de refus échoue **ouverte**. Passent ce qui écoute ou montre (`,` `.` `r`
  `v` `S` `P`) et `PgDn` / `PgUp`, le geste du pédalier, qui ne se bloque jamais ;
- **`library_key` rend `None` sur une touche inconnue**, sinon les étages du dessous meurent dans la
  Bibliothèque. Sa couche est la dernière et porte sa **garde d'espace** : sans elle, une touche
  qu'un espace ne consomme pas agit sur un écran qu'on ne regarde pas (depuis la vue scène, `b`
  couperait l'IR du son joué, `e` ouvrirait l'éditeur de modèle). `Échap` et `q` valent partout ;
- **toute saisie de texte** (nom, filtre des listes, filtre du catalogue) passe **avant** les
  touches communes, sinon une lettre commune est volée au filtre et agit deux fois.

### L'oracle — `state/keyboard/` (la mesure ; `contexts.rs` : les contextes mesurés)

Un test qui mesure, pour **chaque** contexte et **chaque** touche (`all_keys()`), ce qui se passe
vraiment — couche qui consomme, action, ce que l'écran répond, champs d'état changés — et le fige
dans `keyboard.ref.txt`. **C'est lui qu'on lit pour savoir ce que fait une touche** : `on_key` est
une cascade de fonctions réparties sur plusieurs fichiers, la lire ne suffit pas.

**Ce que l'écran répond** s'y écrit `« le texte de la ligne »`, puis `[ton → cible]` quand la
réponse en porte (ADR 0015) ; `[ton → cible]` seul est un éclat sans texte, et c'est une réponse :
la touche n'est pas « inerte ». `keyboard/signals.rs` en tire deux règles, mesurées sur la scène et
vérifiées chacune sur un cas fautif : ne rien changer et répondre « sans effet » vont ensemble (un
refus, et la frappe de tap que l'arbitre retient sans que l'oracle la mesure, en sont exceptés) ;
un refus ou une erreur a un ton et une cible. L'empreinte de l'état compte les outils et
l'accordeur ouverts : sans eux, le retour au jeu, qui se tait, paraîtrait inerte.

Régénérer **après avoir voulu le diff** :
`NAMFOOP_UPDATE_KEYBOARD=1 cargo test -p namfoop --bin namfoop keyboard`.

Deux pièges d'écriture : chaque touche part d'un état **neuf** (sinon on mesure une séquence), et
on ne regarde **jamais** l'écran (ratatui n'écrit que les cellules modifiées).

### L'oracle des commandes — `state/commands.rs`, `commands.ref.txt`

La même idée pour le pied (ADR 0014, `pilotage-au-pied.md` § 15) : chaque surface, chaque geste,
sa commande, quand elle part, sa touche (`bindings::foot::Kbd` : les touches, ou « au pied seul »
et pourquoi), ce que l'écran **répond** au geste (mesuré en le jouant sur le dernier contexte de
l'oracle du clavier qui porte la surface, dans la notation de cet oracle), et sur les surfaces du
jeu les touches sans geste, avec leur chemin par les outils (`tools::Entry::keys`) ou « clavier
seul ». Les règles du § 15 sont des tests, chacun vérifié aussi
sur une déclaration fautive ; la **jointure** (règle 5) joue chaque geste non déclaré sur chaque
contexte de l'oracle du clavier et exige qu'il ne change rien. Régénérer après avoir voulu le
diff : `NAMFOOP_UPDATE_COMMANDS=1 cargo test -p namfoop --bin namfoop commands`.

### Sans aucun son — `state/keyboard/no_sound.rs`

`browse` s'ouvre et joue sans modèle ni IR : **ne jamais supposer une liste non vide**. Le test joue
chaque paire de touches sur une bibliothèque vide depuis chaque espace et chaque sélecteur, et
dessine l'écran après chaque touche : un index ou une division qui suppose un son y panique. Ce qui
manque se dit par `ui/rows.rs::no_sound`, le même dans les listes et le sélecteur ; sans modèle ni
IR, il montre aussi le dossier lu (`State::library`, posé par `run`, `None` dans les oracles).

## La chaîne éditée — `state/chain/`, `state/edit/`, `state/label.rs`

`chain/` porte la chaîne en blocs (`Leaf` / `Split` / `Branch`) et le curseur 2D (`Cursor` /
`Spot`), dont `Cursor::Merge` : la **sortie** d'un parallèle, le ◇ de son bord droit, d'où `a`
ajoute après lui (le bloc Merge / Mixer du marché ; tout le reste du parallèle se règle depuis
le ◆). `edit/` tient la navigation 2D et les règles d'édition (`s`, `+`, `x`, `[ ]`, `{ }`, `b`,
`m` / `o` / `p`) ; `label.rs` les étiquettes du synoptique. Chaque geste d'édition **rend** sa
réponse (`chain::says::Reply` : rien, un éclat, ou un éclat et une ligne) au lieu de l'écrire : celui
qui l'appelle la dit (`State::reply`), ou la tait — le sélecteur qui renonce à un bloc tout juste
posé le retire sans rien dire. Un éclat vise ce qui a changé (`Cursor::target` : le bloc, l'en-tête
de la branche, le `◆`).

Le **volume** (`,` / `.`, `adjust_volume`) et le **tempo** du preset vivent dans `chain::Chain`,
**avec** les blocs, pour qu'`unsaved()` les voie sans code en plus.

L'affichage d'une valeur de réglage passe par `crate::num::param` : à la française (`1,5 s`,
`−50 dB`, `4:1`), et une division par son nom de note (`1/8.`). Les étiquettes du synoptique
(`label::num`) écrivent leurs nombres de la même façon (`gate −50`). Un paramètre remplacé par une
division se montre **entre parenthèses** avec la durée que le tempo lui impose (`(375 ms)`,
`(2000 ms, plafond)`), et le régler est refusé **avec la marche à suivre** : ne jamais afficher un
nombre qui n'agit pas.

## Ce qu'on entend — `state/target.rs`, `plan.rs`, `build.rs`, `actions/sound.rs`

`target.rs` dit la chaîne telle qu'on l'écoute **selon l'espace** : banc à nu, ou blocs édités avec
l'essai du sélecteur et l'écoute isolée. `plan.rs` en fait la demande au thread de construction
(chemins résolus, blocs coupés retirés, solo en muets).

`build.rs` est **le thread de construction** : il possède la `engine::bank::Bank` — donc l'envoi de
chaînes —, bâtit la chaîne demandée hors temps réel avec sa table de vumètres
(`dsp::meter::ChainMeters`) et **précharge** les chaînes des presets entre deux demandes, si bien
qu'une bascule n'installe qu'une chaîne déjà prête. Une demande porte la place de banque dont elle
est exactement la chaîne (`Request::preset`, égalité des blocs résolus) ; dès qu'on édite, isole ou
essaie un son, elle vaut `None` et la chaîne est rebâtie, et `Job::Bank(reqs)` rejoue le
préchargement après chaque enregistrement de preset. `drain()` vide la file sans bloquer, **la
dernière chaîne demandée gagne**, et elle est rappelée **juste avant** d'installer : une chaîne
bâtie pendant que l'utilisateur a déjà rappuyé est **jetée** plutôt qu'installée, sinon on entend le
preset d'il y a un ou deux appuis. Le préchauffage (`bank.prewarm`, 26 à 54 ms) précède donc cette
vérification, et l'installation passe par `bank.install_warm`. Le thread démarre par
`engine::rt::background_thread` (priorité basse, loin du cœur audio et de son jumeau quand `--cpu`
est donné, `Frame::audio_cpu`), comme `namfoop-grain` : sur une machine lente, un préchargement
occupe un cœur entier pendant une minute.

**L'entrée MIDI** arrive par `Start::midi` : un `cli_midi::MidiIn` déjà ouvert par le binaire, qui
ne rend que les messages des canaux écoutés, dont la boucle vide la file **à chaque tour**, hors du
fil audio, et dont chaque message passe par `State::on_midi_from` (`state/midi/mod.rs`, pure —
ADR 0011) avec son canal : ses numéros sont ceux du canal (`State::midi_channels`, ADR 0012),
sinon ceux de `[midi]` (`State::midi`). Trois choses à ne pas casser :

1. la file se vide **même quand l'action du tour est déjà prise** (sinon un top d'horloge
   attendrait) ; l'action qu'un message demande patiente dans `midi_pending` jusqu'à un tour libre,
   et **la dernière demande gagne**, comme pour les chaînes du thread de construction ;
2. un message **n'est pas une touche** : il n'a ni contexte ni propriétaire (ADR 0009) et aucune
   fenêtre ne le retient. La seule exception est `typing()` — on est alors au clavier, pas au pied ;
3. un `PC` emprunte `switch_to`, **le chemin du pied sur `PgDn`** : même banque préchargée, même
   fondu, même question quand la chaîne n'est pas enregistrée. Ne pas le court-circuiter.

**Avec un set**, les mêmes messages parlent du set (§ 12 de `set.md`) : `PC` = le morceau dont le
`pc` vaut n, `CC cc_sound` = le son k+1 du morceau joué, `CC cc_next_song` / `cc_prev_song` (≥ 64)
= `→` / `←` (`step_set_song`, le même chemin ; un PC en attente est oublié), `Start` / `Stop` / `Continue` / `SPP` =
la battue (`set/beat.rs` : `beat_from_start`, `beat_stop`, `beat_continue`, `beat_seek_sixteenths`
— `Continue` recale les deux repères, l'arbitre réancrant l'horloge —, qui passent par
`library::bars::BarMap` — elle seule sait qu'une section change de mesure). Deux pièges :

- **la fenêtre PC + CC** : un `PC` ne joue pas tout de suite, il se pose dans `State::midi_pc` et
  c'est `tick` qui le libère (`flush_midi_pc`) une fois la fenêtre passée. Un `CC` arrivé entre
  temps le consomme, si bien qu'Ableton — qui envoie les deux en tête de clip — ne provoque **qu'un**
  changement de son. Ne pas jouer le morceau depuis `midi_song` : ce serait deux installations ;
- un son hors du morceau, un `pc` qu'aucun morceau ne porte, une position au-delà du morceau :
  **ignorés avec un message**. Fractal écrête, namfoop le dit (ADR 0011).

**Dans l'espace Chaîne**, `cc_next_song` / `cc_prev_song` prennent le chemin de `PgDn` / `PgUp`
(`step_preset`), set ou non.

**Le pédalier à quatre switchs** (ADR 0014, `docs/design/pilotage-au-pied.md`) : les CC
`cc_switch` passent **avant** les autres numéros dans `midi_control`, vers `state/midi/foot.rs`. Trois
couches, à ne pas mêler : `state/pedal.rs` (le détecteur, pur : appui / relâcher datés → appui bref
daté de l'appui ou maintien à 600 ms, **sans aucune commande**), `state/bindings/foot.rs` (la liaison :
geste → `FootCommand` par contexte, et `holds`, la seule chose que le détecteur en apprend), et
`state/midi/foot.rs` (ce que fait la commande ; la logique ne lit jamais un numéro de switch). Le
maintien part du **tic** de la boucle (`foot_tick` dans `tick`), sans attendre le relâcher. **La
visée** (`State::aim`) déplace `ActiveSet::cursor` et s'oublie sur ④, après 6 s, et dès que le son
joué change par un autre chemin (PC, CC, clavier) — `tick` compare `set.at` au son du moment où
l'on a visé. `Pedal::seen` fait passer la barre du bas aux switchs (`ui/footer.rs::switches`).

**Les questions** (`state/question.rs`, forme dans `crate::question`) : « Quitter ? », sa variante
chaîne vide, « Quitter la scène ? », « Retirer du set ? ». Leur **sujet** reste l'état qui les ouvre
(`confirm_quit`, `Edit::confirm_remove`) ; `State::asked` en tire la `Question`, et une réponse est
rejouée comme la touche que la fenêtre traitait (`confirm_quit_key`, `locked_key`,
`set_remove_key`) : ce que fait une réponse n'a pas changé d'endroit. Au clavier, toute touche
hors ↑ ↓, `Entrée` et les lettres donne la réponse sûre, comme ces fenêtres l'ont toujours fait.
**Quels contextes sont des questions** : `Context::QUESTIONS`, la seule liste, lue par le clavier
(`question_key`), la barre, la table du pied et l'oracle du clavier ; le test
`a_question_is_exactly_what_asks` la confronte à `State::asked` sur chaque cas de l'oracle.

**La couche d'outils et le retour au jeu** (`state/tools.rs`) : deux contextes modaux, `Tools` et
`ToolsList`, dans `browse` comme sur scène (où ils passent avant `Stage`) ; leurs pages sont
`State::tool_pages` (une seule sur scène). Une touche de la pédale les referme puis agit — sur
scène, par `locked_key`, sinon `1` changerait d'espace. **`return_to_game`** est le seul retour au
jeu (4 tenu, `j`, la dernière page d'une couche d'une page) : il rejoue `Échap` jusqu'à un contexte
du jeu (`tools::is_game`), parce qu'`Échap` est la réponse sûre de chaque fenêtre ; ne pas
recopier ce que chaque fenêtre ferme. Toute surface a une liaison au pied, au moins 4 tenu
(`bindings/foot.rs` ; règles vérifiées par `state/commands.rs`). Dans une fenêtre, la barre
reste celle du clavier, plus `4 tenu : retour au jeu` (`footer::window_suffix`). « tempo · clic »
est un troisième contexte de la couche (`ToolsTempo`), où `*` et `k` agissent **sans** la refermer.
**Les listes des outils** (`tools::ToolList`) : `ListKind` dit ce qu'elles parcourent (espace,
instrument, set) et `State::tool_list_rows` leurs lignes. « set ▸ » demande la liste à la boucle
(`Action::ListSets`, que `adopt_sets` range aussi dans la liste ouverte) ; « instrument ▸ » passe
par `propose_instrument` (`midi/instrument.rs`), le chemin du CC de l'instrument. **① ② dans la
Chaîne et la Bibliothèque** : `step_preset` / `page_preset` et `foot_line` (`lists.rs`, en
boucle), une page valant `lists::PAGE` lignes ; au clavier, les deux écrans les donnent aux mêmes
touches (PgUp PgDn un cran, Début / Fin une page).
**④ au jeu** (`FootCommand::TapTempo`, `midi/foot.rs::foot_tap`) fait trois choses selon l'état,
dans cet ordre : rendre le son à l'accordeur, oublier une visée, taper — daté de l'**appui**
(`Gesture::Tap::at_us`), jamais du relâcher.

**L'instrument** (`state/midi/instrument.rs`, `CC cc_instrument`) : un geste pose
`State::instrument` en attente (5 s, libérée par `tick`), le même confirme et rend
`Action::Relaunch`. `run` quitte alors la boucle et rend `Outcome::relaunch` avec la `Resume`
(espace, set, son) et le **port MIDI**, que `stage.rs` repasse à la session suivante. L'écran ne
change jamais d'instrument lui-même : ni la banque ni `build.rs` ne le connaissent. La trace
écrit une ligne `session instrument=… reprise=…` par session, que lit `scenario_instrument_au_pied`.
**Carte absente, pas de relance** : la boucle dit à l'état si la carte joue (`set_card_gone`, d'après
`Engine::card_gone`) avant de lire les gestes, et `propose_instrument` refuse (`midi/says.rs`). Elle
relit la carte à la confirmation. Si la carte part après, `reopen.rs` réessaie de l'ouvrir derrière
un écran d'attente, en jetant les gestes MIDI reçus entre-temps ; seule une session **relancée** y
passe (`Start::resume`) : au premier lancement, une carte absente reste une erreur.

**Le son de secours** (`state/rescue.rs`) : la boucle dit à l'état si le moteur a passé la basse en
direct (`set_rescued`, d'après `Engine::rescued`). Un son **choisi** pendant ce temps (`apply_pending`, le
curseur de la Bibliothèque) se rejoue même s'il est identique au dernier (`take_again`, lu par
`actions/sound.rs`) ; aucune autre demande ne le retente. Sa ligne de message n'est pas un `say` : elle
dure autant que l'état (`notice::ui::lasting`) et ne cède qu'à un message à durée, jamais à un
`legacy`.

Le **tempo** vient de là aussi (ADR 0008) : les tops d'horloge, `Start` / `Continue` / `Stop` vont à
l'arbitre, et le CC de tap appelle `tap_tempo_at` — **la touche `*`, au message près**. Chaque
message porte **son** instant (`on_midi(event, at_us)`), et c'est vital : la boucle ne repasse que
toutes les 30 ms, alors qu'un top vaut 20,8 ms à 120 BPM et qu'un tap horodaté au tour de boucle se
tromperait de 7 BPM. `[midi] clock = false` coupe l'horloge **sans** couper le tap.

La boucle **trace** chaque message (`midi PC 4`) et le port écouté est nommé dans la ligne d'état :
c'est ce qui rend « mon pédalier parle-t-il ? » vérifiable de bout en bout par
`scripts/check-e2e.py`, qui lui écrit dans un tube.

**Les paramètres vivants** (ADR 0007, ADR 0008) ne passent pas par là : la boucle tient les cases
`dsp::param::Control` du volume, du tempo et du clic, et les écrit d'après `st.plan()` **juste
après** le `match action` — pour qu'une chaîne installée par ce tour-ci les lise dès son premier
bloc — et les trace quand elles changent (`volume=±x.x`, `tempo=xxx.x`). Le thread de construction
les pose en `Volume::Live` / `Tempo::Live` dans **toutes** les chaînes, banque comprise.

**Le clic du métronome** suit le même chemin (`gain`, à zéro quand c'est éteint, et `downbeat` =
`Arbiter::beat_epoch`), plus **deux cases de phase** qui ne passent pas par le tempo : `clock_ticks`,
le compteur de tops que tient le fil de lecture MIDI (`midi_io::Input::clock_ticks`), et
`clock_phase`, écrite à chaque tour par `Arbiter::clock_phase`. Dès qu'une horloge est verrouillée,
le clic **compte les tops** au lieu de compter des échantillons : sa position devient absolue, donc
insensible à la dérive et aux changements de tempo. La phase est le **numéro du top d'ancrage**, que
le message a apporté (`midi_io::Message::clock_seq`) : une constante entre deux ancrages, donc
l'endroit du tour où la boucle l'écrit n'a aucune importance. `State::clock_phase_confirmed` dit
si l'ancre a été observée ou devinée, et l'en-tête l'annonce : `TEMPS À CONFIRMER` en aplat ambre,
à la place de `MIDI` (`regles-interface.md` § 7).
`State::transport` dit ce que la source a **annoncé** (`Start` / `Stop`) : l'en-tête le montre par
`⏵` / `⏸`, les signes de la bande de battue (`docs/design/set.md` § 11), juste après le tempo et
**avant** la source. Sans set à
l'écran, c'est la seule chose qui distingue « je reçois le transport » de « je ne reçois que des
tops », et c'est elle qui dit si le temps 1 est tenu ou s'il reste à taper. Un Song Position
Pointer, lui, est un **événement** : il va dans la ligne de message, et seulement sans morceau joué
— avec un set, la bande de battue montre déjà le saut. `k` le bascule (`State::metronome`, éteint au démarrage, jamais dans un
preset : `unsaved()` ne le voit pas) et il ne va que dans les sorties déclarées **in-ear** par
`setup` (`OutputRoute::click`, posé par `setup/state.rs` d'après `OutRole::InEar`) : c'est ce qui
garantit qu'il n'atteint jamais le sondier. `State::metronome_routed` dit si une sortie le reçoit ;
sinon `k` renvoie à `setup` au lieu d'allumer un clic inaudible.

**L'accordeur** (`state/tuner.rs`, `ui/tuner.rs`, `docs/design/accordeur.md`) : `State::tuner`
**est** la basse coupée — un seul état, pas de muet sans accordeur. **C'est une surface** (`Context::Tuner`,
ADR 0014 « une pile de surfaces ») : il ne s'ouvre que par `open_tuner`, qui referme d'abord tout
ce qui est ouvert (`close_surfaces`) ; son clavier est la liste blanche `tuner_key`
(`state/keys/mod.rs`) ; sa liaison au pied reprend du jeu dessous les seules commandes qui jouent
(`bindings::foot::command_in`, `State::game_context`). `ui/mod.rs` dessine la pile dans son
ordre : le jeu, le gris et l'accordeur, puis les fenêtres (« Quitter ? »), puis l'aide. La boucle en tire la case
`engine::cut::BassCut`, au même endroit que le volume, et ne lit le tap d'entrée (vidé à chaque tour)
**que** pendant l'accordage : `dsp::pitch` toutes les 50 ms, lissé par `Smoother`, tracé
(`basse=coupée`, `accordeur A1 +0 cents`) pour `scripts/check-e2e.py`. Trois choses à ne pas
casser :

1. **le retour automatique vit dans `apply_pending`**, seul passage de tout chargement de son
   (clavier, banque, set, MIDI) : ne pas le recopier ailleurs. Le MIDI n'y ajoute que `Start`
   (en tête de `on_midi`, même horloge coupée) et le CC de l'accordeur (`midi_tuner`), qui n'est
   **pas** une bascule. `play_set_sound` réécrit le message
   après coup, d'où son propre `· son rendu` ;
2. `u` est une touche **réglable** de l'étage pédale (`KeySpec::Tuner`, `State::tuner_key`) :
   `pedal_owns` est donc une méthode, et la scène verrouillée la laisse passer ;
3. **le gris se pose sur le tampon**, pas dans le thème : `ui::render` dessine tout, puis
   `tuner::grey_out`, puis l'accordeur, la ligne d'écoute et le bandeau. Le test
   `behind_the_tuner_everything_is_grey` vérifie qu'aucune couleur d'espace ne survit.

## Ce que l'écran dit — `State::message`

Ce que l'écran répond est un `crate::notice::Notice` (ADR 0015) : ses champs sont privés, et il ne
s'écrit que par ses entrées. **Un message a un ton et une cible** :

- `message.say(ton, cible, &entrée, self.now)` : l'éclat sur la cible, puis la ligne du bas.
  L'entrée vient du **catalogue** de l'écran — pour la scène, `state/set/says.rs` ; pour la
  Chaîne, ses presets et sa banque, `state/chain/says.rs` ; pour l'instrument sans carte,
  `state/midi/says.rs` — jamais d'un `format!` sur place ;
- `message.flash(ton, cible, self.now)` : l'éclat seul. C'est la réponse d'un geste **sans effet**
  (`Tone::Bump` : bout de liste, touche refusée par un mode) et d'un changement qu'un signal montre
  déjà (`Tone::Info` : le son ou le morceau qui change).

L'instant est toujours `State::now`, l'horloge fournie. `tick` appelle `message.expire`, qui retire
l'éclat et efface la ligne selon son ton ; `on_key` et le geste au pied (`midi/foot.rs`) appellent
`message.gesture`, « le geste suivant » des durées. **Le dessin ne calcule aucune couleur** :
`notice::ui::style(&s.message, s.now(), cibles, style au repos)` rend le style d'un élément, et
`ui/tests/said.rs` exige que chaque `Target` soit allumée par au moins un écran.

**La vue de jeu est reprise une fois, pour la scène et l'espace Set** (`regles-interface.md` § 8
et § 10) : les fonctions qu'elles partagent (`step_set`, `step_set_song`, `play_set`, `set_key`,
`aim_step`, `step_prompt`, `toggle_beat`) répondent selon les règles, et le tap, le clic, le retour
au jeu et les messages MIDI d'un set aussi, dans les trois espaces. Le catalogue de ces messages
est `state/set/says.rs`. **Aucun choix de message ne lit `locked`** : ses lectures (la liste
blanche, l'en-tête et la barre de la scène, ce qui ne s'édite pas sur scène) sont des faits de la
scène. Dans les trois espaces, `Échap` sans rien à fermer allume `q quitter` dans la barre, et la
touche de l'espace où l'on est déjà allume son nom dans l'en-tête (`Target::Space`) ; dans une
fenêtre, cette touche la referme et se tait. **La Chaîne est reprise** (§ 14) : ses gestes, ses
fenêtres (catalogue, sélecteur, banque, nom du preset) et l'enregistrement d'un preset répondent
selon les règles. L'édition du set, le choix d'un set, les écrans vides du Set, les gestes
d'instrument et les Program Change vers la banque gardent leurs phrases tant que leur écran n'est
pas repris. Un son
qui ne se charge pas arrive par la boucle (`mod.rs`,
`Built::Err`) et par un preset illisible (`play_set`) : `State::sound_not_loaded` le dit sur le
son, avec celui qui sonne encore (`ActiveSet::heard`, mis à jour par `sound_installed` quand une
chaîne s'installe).

`legacy` dit un message sans ton, sans cible et sans durée : il reste à l'écran jusqu'au suivant
ou jusqu'à un `clear()`. Ses appels sont comptés par zone dans
`crates/namfoop/src/notice/legacy.txt`, qui dit quels fichiers font une zone, et
`scripts/check-arch.sh` exige ces comptes : **un message nouveau ne passe pas par `legacy`**, et
retirer un appel baisse le compte de sa zone dans le même commit — les tests comptent aussi. Un
argument qui emprunte tout l'état (`self.add_branch()`) se calcule dans un `let` avant l'appel :
`message` est déjà emprunté quand l'argument s'évalue.

## L'exécution des actions — `actions/`

`state` **décide** et c'est testé sans terminal ni carte ; `actions/` **exécute**. La frontière est
la structure `Ctx` : elle énumère ce qu'une action a le droit de toucher (la bibliothèque, la
config, le thread de construction, la ligne d'état, le terminal), si bien qu'en voir un de plus
signale une décision en train de descendre dans l'exécution. Une famille par fichier — `sound.rs`
(la chaîne demandée, le grain), `files.rs` (correction d'un modèle, preset, mélange), `set.rs` (le
fichier du set, ses prompteurs, `$EDITOR`, le set du moment) — et un `match` **exhaustif** dans
`actions::run` : une action nouvelle ne compile pas sans dire qui la prend.

Chaque action rend un `Flow` : finir le tour, passer au suivant (rien n'a changé à l'écran), ou
quitter. La boucle n'a donc ni `continue` ni `return` en son milieu.

## Les presets — `state/preset/`

Conversion chaîne ↔ `dsp::preset::PresetSpec` (index de la bibliothèque ↔ chemins relatifs +
identifiant en filet), la banque `P` (presets déjà convertis : charger ne lit aucun fichier), `S`
(nom proposé, écrit par `mod.rs` via `Action::SavePreset`), l'indicateur de l'en-tête (`unsaved()`,
dont le preset est la référence : `mark_preset_saved`), `t` le TOML replié, la bascule qui demande
une fois (`confirm_switch`) et `n` la **chaîne vierge** (chaîne vide, preset **détaché** pour que
`S` propose un nom neuf, `mark_start` sur la chaîne vide). Les deux passent par
`pending_switch: Option<Pending>` (`Preset(i)` | `New`), que `mod.rs` reprend après l'écriture.

**Deux tempos distincts** : `fx.chain.tempo_bpm` est le tempo **enregistré** (ce que `S` écrit, ce
que `unsaved()` compare ; seuls un tap et un chargement de preset le changent — un tap de
l'espace Set l'écrit aussi dans `start_fx`, la référence, pour ne rien rendre « non enregistré »), et
`State::heard_tempo_bpm()` le tempo **entendu**, celui de l'arbitre `engine::tempo::Arbiter` que
`State` possède. C'est l'entendu qui va dans la case et à l'écran, et les deux diffèrent dès qu'une
horloge MIDI tourne. `*` = tap (`State::tap_tempo`), et `tick()` appelle `Arbiter::poll` pour voir
une horloge qui se tait. `*` fait **deux** choses, qui ne se refusent pas ensemble : écrire le tempo
(seulement hors du banc d'essai — la Bibliothèque n'est pas un preset) et recaler le **temps 1**, qui
ne touche à aucun preset et agit donc **partout** (`Arbiter::realign_downbeat`). Les refuser tous
deux laisserait un clic qu'on ne pourrait plus recaler, le clic s'allumant lui depuis n'importe
quel écran.

**Les brouillons** (`State::drafts`, `pilotage-au-pied.md` § 9) : la chaîne de travail de
chaque preset quitté sans être enregistré, par fichier, en mémoire seulement. `load_preset` range
celle du preset qu'on quitte (`stash_draft` : rangée si elle diffère de `start_fx`, retirée sinon —
une comparaison d'états, pas un drapeau) et reprend celle du preset qu'on charge, `start_fx`
restant la chaîne **enregistrée** : un brouillon retrouvé reste `●`. `replace_chain` ne demande
plus que pour une chaîne **sans nom** modifiée (`Context::ConfirmSwitch`, une Question). `d` pose
`Context::AskRevert` ; `Action::SaveAllThenQuit` (« Quitter ? » › `S`) écrit `draft_specs()` puis
le set (`actions/files.rs`), et fait nommer une chaîne sans nom avant de quitter. Sur scène,
jamais de brouillon.

## Le set — `state/set/`

`mod.rs` : `ActiveSet` porte le `SetSpec` lu par `library::set` et, pour chaque son, sa place dans
`State::presets` (`None` : preset introuvable, le son est **sauté**). `flat()` est la liste à plat
du § 5 ; `step()` / `step_song()` **ne bouclent pas** (on ne rejoue pas le premier morceau par
mégarde en fin de set) ; `distinct_slots()` donne la banque du set — **une** place par preset
distinct, parce que le volume et le tempo sont vivants, donc hors de l'identité d'une demande de
chaîne : un preset joué dans dix morceaux n'occupe qu'une place et ne rebâtit rien d'un morceau à
l'autre (vérifiable dans la trace : `place=0/1/2`, `préchargée`). `play_set_sound` ajoute le volume
du morceau à celui du preset et passe son tempo à l'arbitre comme le ferait un preset.
`load_preset` ne quitte **pas** l'espace Set : jouer un son du set ne sort pas de l'écran de concert.

`screen.rs` — l'espace Set : le curseur (**viser n'est pas jouer** : `↑↓` ne changent rien à
l'oreille, `Entrée` joue le morceau visé sur son son 1), `i` (plusieurs morceaux peuvent rester
dépliés), **les touches du pied** (`PgDn` / `PgUp` = morceau suivant / précédent, à lier **ici**,
parce que `step_preset` n'est atteint que par `fx_key`, qui ne tourne que dans l'espace Chaîne) et
la fenêtre `L`, qui rend `Action::ListSets` puis `OpenSet` / `SetChanged` — la boucle seule voit la
bibliothèque. Le set actif est retenu dans `[set] default` de la config, que `run --set` sans
argument prend aussi : une seule notion de « set du moment ».

`edit.rs` — l'édition du set (§ 8) : `e` l'ouvre, `S` y **éclipse** le `S` du preset et rend
`Action::SaveSet(stem)` que la boucle écrit. `ActiveSet::saved` est la référence du `●`
(`unsaved()`), `resync()` refait la correspondance son -> place de banque après chaque édition, et
`songs_using(slot)` compte les morceaux qui jouent un preset (le titre de la Chaîne : « preset
utilisé par N morceaux de ce set »). Trois choses à ne pas casser :

1. ses **sous-modes** (saisie, liste des presets, confirmation de `X`) sont appelés à l'étage des
   **modes**, donc avant la pédale — sinon taper `1` dans un titre change d'espace et `q` quitte au
   milieu d'un nom ;
2. la **table** de l'édition reste à l'étage de l'espace et ne laisse **rien** tomber sur les
   touches de la vue scène (sinon `L` y change de set en abandonnant les modifications sans rien
   demander) ; seules `PgDn` / `PgUp` passent, le geste du pied ne se bloque jamais ;
3. `↑↓` dans la liste des presets **écrivent** l'essai dans le son (c'est ce qui le fait entendre),
   donc `Échap` a quelque chose à défaire : `Picking::was` garde le preset d'avant. Le sélecteur de
   la Chaîne, lui, n'a pas ce problème — son essai n'est posé que par `plan()`.

`beat.rs` — **la battue** (§ 11) : la position dans le temps du morceau (`Beat` : la mesure, le
tick, et si elle avance ; la **section** est `prompt_section`, parce que le texte et la battue
avancent ensemble et que deux champs se désaligneraient), et `State::band()`, les **faits** que la
bande montre — `ui/set.rs` les dessine, il ne les calcule pas. La carte des mesures est pure et
vit dans `library::bars`. Quatre choses à ne pas casser :

1. **l'horloge est fournie** (`advance_beat(now_ms)`, appelée par `tick`) et **rien ne descend dans
   le fil audio** ; mais dès qu'une horloge MIDI est verrouillée, ce n'est plus le temps qui la fait
   avancer, ce sont les **tops** (`State::clock_elapsed_ticks`, un comptage depuis l'ancre de
   l'arbitre) : une position absolue ne dérive pas, là où intégrer un tempo mesuré transformerait la
   moindre erreur de période en décalage définitif. Les trois
   recalages (`restart`, `realign`, `seek`) prennent donc **les deux** repères, et le compilateur
   l'impose plutôt que de laisser l'un s'oublier : le tempo d'une section entre dans l'arbitre par `set_section_tempo`, comme
   celui d'un preset, et **seulement au passage d'une section à l'autre et seulement s'il change** —
   sinon chaque mesure annulerait le tap, que le § 11 veut plus fort que le fichier. Il ne touche
   pas à `fx.chain.tempo_bpm` : un morceau qui module n'a pas à rendre son preset « non
   enregistré » ;
2. **en marche la position suit le temps, à l'arrêt elle suit le son** (§ 10, § 14) : c'est
   `follow_prompt` qui rend la main quand la battue tourne, et c'est tout le mécanisme ;
3. le rattrapage est **borné** (`CATCH_UP_TICKS`) : une image en retard ne perd pas de temps, mais
   une pause longue (`$EDITOR`, un modèle qui se charge) se **recale** sur l'horloge au lieu de
   faire défiler le morceau en accéléré ;
4. `Espace` est une touche **réglable** (`[set] prompt_play`), donc une variante de `KeySpec` comme
   les quatre autres : déclarée dans la **table** (`bindings/set.rs` et `bindings/stage.rs`), sans
   quoi les deux jointures de `keyboard.rs` échouent. `all_keys()` la trouve d'elle-même.

`prompt.rs` — le prompteur (§ 10) : la lecture du ChordPro est dans `library::prompt`, ici il n'y a
que la **position** (`ActiveSet::prompt_section` / `prompt_line`, et `prompt_bar`, la mesure dans
une ligne de grille) et ce qui la déplace — tout saut repasse par `place_prompt`, qui demande la
ligne à la carte des mesures : une section en grille commence à sa première **mesure**, pas à sa
cue. Ce qui la déplace : le son
(`follow_prompt`, appelé par `play_set_sound` **avant** de bouger `at`, parce que la règle dépend de
si l'on change de morceau ou seulement de son) et `Fin` / `Début` (`step_prompt`, réglables par
`[set] prompt_next` / `prompt_prev`, **permises** sur scène : elles ne changent rien). Les
prompteurs sont dans `State::prompts`, **indexés par chemin** et non par numéro de morceau —
l'édition d'un set déplace les morceaux, une liste parallèle se désalignerait au premier `[`. `t`
rend `Action::EditPrompt` : la boucle seule touche aux fichiers et au terminal.

## Les autres panneaux — `state/`

Chacun porte son contrat dans son en-tête `//!` ; voici la carte, et ce qui ne s'y trouve pas.

- `send/` : de la Bibliothèque vers la chaîne (§ 4) — fenêtre « quel bloc remplacer », case « avec
  son IR », mode pose. `heard_bench` / `chain_text` donnent la ligne d'écoute.
- `picker/` : le sélecteur sur place d'un bloc `nam` / `ir` (§ 5) — **l'essai n'écrit rien**, il
  n'est posé que par `plan()`, donc `unsaved()` l'ignore et `Échap` n'a rien à défaire.
- `fx.rs` : l'onglet Effets — catalogue, réglages de l'élément sous le curseur (effet, parallèle ou
  branche), écoute différée, `v` les vumètres. La fenêtre du catalogue est dessinée **en dernier**
  par `ui/fx.rs`, après le panneau du bas, sinon elle disparaît sur un bloc `nam` / `ir`.
  `State::field_help` explique le réglage sous le curseur : la colonne de valeur ne fait que
  **9 caractères**, donc tout ce qui doit s'expliquer va dans cette ligne.
- `bands.rs` : les 7 zones de `library::profile::ZONES` pour la chaîne **écoutée**, ou l'écart avec
  la référence ◆. `WIDE_COLUMNS` = 128 est la source unique de `SPECTRUM_MIN_WIDTH`, et
  `show_bands()` suit `z`, ou à défaut la largeur de l'écran.
- `meters.rs` : les vumètres du synoptique et `level_align_db`, **l'alignement sur le DI**. Il
  annule tout bloc `gain` : `ui/synoptic.rs::corner` le montre dans le coin du cadre, avec le volume
  du preset, et les réglages du `gain` portent `! aligné sur le DI`
  (`State::gain_cancelled_by_alignment`).
- `compare.rs` l'A/B `b` / `r` et la référence `c` ; `editor.rs` l'éditeur `e` (écoute du gain,
  grain remesuré) ; `blend.rs` les mélanges ; `lists.rs` les listes des onglets Modèles / IR.
- `quit.rs` : `unsaved()` (**tout**, y compris le set édité — la question de `q`) est séparée de
  `chain_unsaved()` (**la chaîne seule** — la question d'un remplacement de chaîne : `PgDn`, la
  banque, `n`) ; dans le même sac, chaque essai de preset pendant l'édition d'un set ouvre la
  fenêtre « non enregistré » et rend l'édition impraticable.

## Le dessin — `ui/`

Ratatui, testé sur `TestBackend` : un fichier par zone (`mod.rs` listes et barre d'état,
`header.rs` (le tempo, sa source, le clic, l'instrument), `measures.rs` (la ligne de mesures),
`synoptic.rs`, `spectrum.rs`, `bands.rs`, `rows.rs`, `picker.rs`, `set.rs`, `prompt.rs` (le
prompteur et ses grilles), `editor.rs`, `fx.rs`, `footer.rs`, `windows.rs`). Ce qui ne se devine
pas en les lisant :

- **les emplacements communs sont dessinés une fois**, par `mod.rs::render`, pour la Bibliothèque,
  la Chaîne, le Set et la scène : l'en-tête, la ligne d'écoute, la ligne de mesures, la ligne de
  message, la barre. Un écran n'y apporte que ses données (`docs/design/regles-interface.md` § 3) ;
- **la ligne de mesures** (`measures.rs`, § 7) : ses indicateurs sont des **données**
  (`INDICATORS` : nom, mesure lue dans `Status`, seuil, couleur de l'aplat) et le dessin est le
  même pour tous. La charge en a **deux** : au repos la médiane des buffers de la dernière seconde
  (`Status::load`, lue par la boucle sur `engine::Engine::load_summary`, remise à zéro chaque
  `LOAD_WINDOW_MS`), hors du normal la pointe tenue (`Status::load_peak`) — avec `schedutil`, le
  buffer le plus lent vaut deux à quatre fois la médiane sans qu'aucun craquement ne suive. La
  ligne ne coupe rien, quelque chose cède : `→ modèle`, la largeur des barres, les indicateurs
  **au repos** (`YIELDS`), puis les niveaux eux-mêmes ; un indicateur hors du normal ne cède
  jamais. `LOAD_PERCENT`, le seuil de charge, n'est pas mesuré sur le Pi ;
- **les états de l'en-tête** (`header.rs`, § 7) : c'est le dessin qui tait la source `Preset`,
  `engine::tempo::TempoSource::label` les nomme toutes pour `run` et la trace. À l'étroit, le nom
  du programme cède sa place avant que le tempo et `HORLOGE PERDUE` ne soient coupés ;
- **la barre** : `footer.rs` rend des données — les entrées et les sorties
  (`bindings::Binding::is_exit` : l'aide, les autres espaces, quitter), ou ce que font les quatre
  switchs — et `crate::bar` les met en page, comme pour tout écran : les sorties à droite de la
  première ligne, des entrées retirées entières, quatre colonnes au pédalier ;
- **tout nombre affiché avec son unité passe par `crate::num`** (`−17,3 dB`, `86 %`). Les messages
  (`State::message`) n'y passent pas : l'oracle du clavier les fige ;
- les **largeurs** commandent les panneaux : le Spectre à partir de 128 colonnes (police 10×20 du
  Pi), les Bandes sous lui au-delà de 128 et sous la liste en dessous (±12 dB sur 5 lignes, 3 dB par
  demi-bloc, ▲/▼ hors échelle), la set list sur 44 colonnes au-delà de 100, 30 en dessous et une
  ligne compacte sous 70 ; la **grille passe avant la set list** : 44, sinon 30 si la grille du
  morceau joué tient à côté, sinon la ligne compacte (`list_width`, partagé par la vue scène et la
  colonne de l'accordeur) ;
- **les sections voisines de même nom** sont un seul groupe à l'écran (`state::set::prompt::same_name`,
  la seule règle) : `ui/prompt.rs` y aligne les colonnes de mesures et les repères (`Columns`), et
  `State::band` y compte la mesure (`group_bar`, `ahead`) ;
- la **bande de battue** (`band_lines`, § 11) ne tronque jamais : **quelque chose cède**. Ce qui
  cède, dans l'ordre : l'étiquette de la section (le texte en dessous la marque), puis la mesure
  courante ; la touche qui la lance n'y est jamais (la barre et l'aide la donnent) ; ce qui ne cède jamais, ce
  sont les **temps** — c'est la largeur des cases qui se serre, pour qu'un 7/8 montre ses sept
  croches sur 80 colonnes. « Allumé » est une **inversion** et non une couleur de plus, pour qu'un
  temps qui sonne reste reconnaissable comme temps 1 (jaune) ou comme autre temps (vert) ;
- **aucune couleur en dur** : toute teinte vient d'une fonction de `crate::theme`, nommée par ce
  qu'elle signifie (l'espace, l'état, le vumètre). La règle et sa vérification sont dans
  [`crates/namfoop/CLAUDE.md`](../../CLAUDE.md) ;
- **la vue de jeu** (`ui/set.rs`, scène et espace Set, `regles-interface.md` § 8) : la set list
  titrée `Set`, `▶` sur le curseur, `♪` sur le son qui sonne, le morceau visé en ambre et ses sons
  sous ① ② ③ ; le cadre titré du morceau et du son joués, ce qui vient (ou le morceau visé) dans
  son coin droit, puis la bande et le prompteur du morceau **joué** — viser n'y remplace rien.
  `i` déplie, à droite de chaque son, la valeur du CC de son et le volume, et le Program Change ;
- **l'éclat et le signe gardé** (ADR 0015) viennent de `crate::notice::ui` : `ui/set.rs` dit ce
  qu'est chaque ligne (un morceau, le curseur, un son), `header.rs` le tempo et `clic`,
  `beat.rs` le signe `⏵` / `⏸`, `prompt.rs` le titre de la section, `footer.rs` la case d'un
  switch, `mod.rs` le bandeau `SCÈNE`, la ligne de message et le tour de l'écran — aucun ne
  choisit une teinte ;
- `footer.rs` ne décide rien : il montre les touches de l'écran où l'on est, la première couche qui
  a la main gagne. `windows.rs` dessine l'**overlay d'aide** `h`, contextuel, par-dessus tout.

## Tester

**Chaque écran en texte** : `scripts/ecrans.sh [--width N] [--height N] [dossier]` rend un fichier
par contexte de l'oracle du clavier (`state/keyboard/screens.rs`, un test ignoré par défaut), 111 ×
30 par défaut, sans carte son ni bibliothèque. C'est le point de départ de la colonne
« aujourd'hui » d'une maquette ; un contexte ajouté à l'oracle y apparaît sans rien écrire de plus.
Les couleurs ne sont pas dans le texte.

La logique se teste dans `browse::state`, sans terminal. De bout en bout, `scripts/check-e2e.py`
pilote l'écran dans un pseudo-terminal (`--no-config --backend sim`, bibliothèque **jetable**
`--library <tmp>` : `browse` écrit les mélanges dans `<library>/cabs/`, ne jamais polluer la
bibliothèque de l'utilisateur) ; les pièges du pilotage y sont **implémentés**.

**La boucle elle-même se teste de bout en bout** : un test unitaire qui pilote le clic avec une
phase déjà propre ne voit ni le calcul qui la produit ni l'ordre de la boucle.
`scenario_midi_horloge` nourrit un port simulé depuis un **fil à part** (25 ms, soit 100 BPM : au
rythme de la boucle d'écran, la cadence irait de 40 à 120 ms selon la charge et l'horloge ne se
verrouillerait pas) et exige une phase immobile. Faute de verrou, il **ne conclut pas** au lieu d'échouer.

La **bande de battue** est testée aux deux tailles d'écran du projet (80×25 et 160×50) dans
`ui/tests/beat.rs` : un écran à deux colonnes mêle les deux dans chaque ligne, et la set list
contient elle aussi le tempo du morceau — chercher `♩124` dans la ligne entière mesure donc la
mauvaise colonne. Les bordures `│` les séparent, et c'est le **dernier** segment qui porte la
bande.

`NAMFOOP_BROWSE_TRACE=<fichier>` écrit chaque chaîne réellement installée dans le thread audio
(modèle, IR, entrée, effets pré / post, taille de la table de vumètres), chaque grain mesuré par
l'éditeur, et les cases vivantes quand elles changent — dont `phase=N`, le top qui porte le temps.
Celle-là se trace parce qu'elle doit être **immobile** : une phase qui bouge fait reculer puis
avancer le temps déduit du compteur, et le clic double. C'est ce que vérifie le scénario
`scenario_midi_horloge` de `scripts/check-e2e.py`, et ce qu'on lit en premier quand un clic sonne
faux. **Pour ce qu'on entend, c'est elle qui fait foi** — ratatui n'écrit que les cellules
modifiées, donc chercher une valeur à l'écran retrouve l'ancienne. Chaque ligne est **horodatée**
(ms depuis la première) et écrite en **un seul** appel, sinon les lignes des deux threads se
coupent ; le fichier n'est lu dans l'environnement qu'**une fois**. Une chaîne bâtie puis **jetée**
parce qu'une demande plus récente est arrivée le dit aussi (`JETÉE`). Les **relevés** portent le
mot `relevé` : la charge de chaque fenêtre de `LOAD_WINDOW_MS` (médiane, centiles, xruns) et la
durée de chaque place préchargée. Ils arrivent à leur rythme et non à celui d'un scénario, donc
`check-e2e.py` les écarte de ses comptes de lignes ; pour mesurer une machine, on les lit seuls.

## Faits mesurés

- **Bascule d'un preset** (`PgDn` / `PgUp` ; x86, profil `ci`, backend sim, mesurée en
  pseudo-terminal : de la touche à la ligne `NAMFOOP_BROWSE_TRACE`, écrite quand la chaîne est
  **dans** le thread audio) : **20 à 21 ms** depuis la banque préchargée, pour les trois presets de
  test — y compris le parallèle à **deux** NAM. C'est le fondu, et c'est aussi le plancher de la
  mesure (la boucle d'affichage scrute le clavier toutes les 30 ms). Un preset pas encore préchargé
  passe par la construction complète, que le **chargement des modèles** domine (≈ 80 ms le premier,
  ≈ 120 ms le second) et non le nombre d'effets ; le son ne se coupe ni dans un cas ni dans
  l'autre, la chaîne précédente joue jusqu'au fondu. **Pi 5 non mesuré** ; coût mémoire et détail du
  préchargement : [`crates/engine/CLAUDE.md`](../../../engine/CLAUDE.md).
- **Le tap (`*`) de bout en bout** (pseudo-terminal, bibliothèque jetable, trace) : un preset à
  `tempo_bpm = 92` écrit `tempo=92.0 (preset)`, deux frappes à 522 ms donnent `tempo=114.9 (tap)`,
  une 3ᵉ une seconde plus tard **repart** une séquence (`59.3`, exactement la règle des ±40 %), puis
  des frappes à 750 ms convergent (`67.6`, `70.8`) vers 80 ; l'étoile « non enregistré » apparaît à
  la première frappe mesurée.
- **La bande de battue sur le Pi 5 : non mesurée.** Ce qu'il faut savoir du cadre : la boucle de
  `browse` redessine à chaque tour et scrute le clavier pendant **30 ms**, ce qui est aussi la
  granularité de la position — à ♩ 120 en 4/4 un temps dure 500 ms, et en 7/8 une croche 250 ms.
  L'écart visuel attendu est donc celui du rafraîchissement, pas celui de la battue.
- **Un piège de terminal que le harnais ne peut pas absorber** : `Terminal::clear` de ratatui
  demande au terminal où est le curseur (`ESC [ 6 n`) et **attend** la réponse, donc il échoue au
  bout de deux secondes devant un terminal muet. `Terminal::resize(Rect)` remet le tampon à zéro
  **sans rien demander** : c'est lui qu'on utilise pour « tout redessiner ».
