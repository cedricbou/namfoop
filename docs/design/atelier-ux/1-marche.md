# Étape 1 · Observer le marché

Ce que font les autres, ce qu'en disent leurs utilisateurs, et ce que cela change pour namfoop.
Lecture du 23 décembre 2026.

**Poids des preuves.** « **Lu** » : la page a été ouverte. « **Extrait** » : seul un résumé de moteur
de recherche a été vu, donc à prendre avec prudence. Les nombres comptent des personnes distinctes
dans les fils lus : ce sont des planchers, pas des proportions, car on écrit sur un forum quand ça va
mal. Presque tous les témoins sont guitaristes ou claviéristes.

## 1. L'essentiel

1. **Le son et la musique vivent dans deux mondes.** Aucun pédalier étudié n'affiche les paroles ou les
   accords d'un morceau, autant qu'on ait pu le voir (vérifié dans le manuel pour le Stadium seul). Les
   prompteurs les affichent, et appellent les sons en MIDI. Des musiciens posent donc une tablette à
   côté du pédalier. Gig Performer relie les deux, à condition de tout construire soi-même.
2. **La première peur est le mauvais appui**, pas le manque de fonctions.
3. **On ne sait pas ce qui est gardé.** La même retouche disparaît ici et s'enregistre là.
4. **On ne sait pas jusqu'où porte un réglage.** Personne ne le dit clairement avant de le faire.
5. **« Un son par morceau » n'est pas la règle.** Les musiciens qui jouent au pied s'en sortent
   surtout avec peu de sons.

## 2. Jouer au pied

| Constat | Preuve | Poids |
|---|---|---|
| Un maintien sur un switch retarde son appui court, qui part au relâcher | [manuel FM3](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf) (2023) ; Quad Cortex mini : fils de [février 2026](https://unity.neuraldsp.com/t/qc-mini-footswitch-press-hold-customization/21434) et [décembre 2026](https://unity.neuraldsp.com/t/quad-cortex-mini-footswitch-activation-on-press-instead-of-release/24174) | lu, 4 personnes gênées ; mais [42 personnes](https://unity.neuraldsp.com/t/hold-secondary-functions-for-foot-switches/3878) discutent d'un fil qui réclame ces doubles fonctions |
| Le switch qui change de preset ou de banque est heurté en plein morceau | Quad Cortex, [2023-2024](https://unity.neuraldsp.com/t/accidentally-select-preset-down-when-changing-modes/9836) et [2026](https://unity.neuraldsp.com/t/option-to-disable-preset-up-down-footswitches-in-stomp-scene-mode/22178) ; [HX Stomp](https://line6.com/support/topic/56135-disable-the-access-to-the-bank-of-presets-in-snapshot-mode/) (2020-2022) | lu, plainte qui revient : au moins 13 personnes ; parades : anneaux ou colliers autour du switch |
| Le garde-fou protège l'écran et oublie le pied | AbleSet, [août](https://forum.ableset.app/t/safe-mode-for-midi-controllers/3747) et [octobre 2026](https://forum.ableset.app/t/boss-fs-5-and-double-press-security-issue/3890) | lu, 3 personnes, dont un morceau arrêté en concert |
| Peu de sons suffisent souvent | [sondage Kemper, septembre 2025](https://forum.kemper-amps.com/forum/thread/66610-poll-how-do-you-use-your-kemper-live/) : 20 % un ensemble de sons par morceau, 69 % un ou quelques ensembles | lu, 104 votes ; tendance inverse chez les claviéristes de Gig Performer (environ 7 contre 3) |
| Un appui qui change de sens selon l'état peut mener un concert | [LivePrompter](https://www.liveprompter.com/help/help-lp2/advanced/keyboard-operation/) (mai 2026) ; [bouton GO d'AbleSet](https://forum.ableset.app/t/theater-style-go-behavior/992) (2024-2026) | lu ; 5 personnes intéressées par le second ; vaut pour le déroulement normal, pas pour se rattraper |

**Mesure.** Dans une expérience de laboratoire, une pédale **tenue** provoque trois fois moins
d'erreurs de mode qu'une pédale à bascule (1,7 contre 5,1 par condition, 15 experts,
[Sellen et al., 1992](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/08/sellen-kurtenbach-buxton-1992.pdf),
lu). Les sujets étaient assis, sans instrument : une piste, pas une règle.

## 3. Suivre le morceau

| Constat | Preuve | Poids |
|---|---|---|
| **Helix Stadium** montre sections nommées, morceau suivant, temps restant et formes d'onde | [manuel 1.5](https://manuals.line6.com/en/helix-stadium/v1.5/the-song-screen) (2026) | lu |
| Il ne montre ni paroles ni accords ; un texte libre existe par **preset**, ouvert au pied, sans lien avec l'endroit du morceau | [manuel 1.5](https://manuals.line6.com/en/helix-stadium/v1.5/the-preset-info-panel) ; [un utilisateur](https://line6.com/support/topic/72127-any-way-to-automate-song-lyrics-with-showcase/) ajoute un iPad pour les paroles (juillet 2026) | lu ; notes de version 1.5 non lues |
| **OnSong** écrit chaque section une fois et l'ordre à part ; la structure reste affichée et la section en cours est surlignée | [Flow](https://onsongapp.com/docs/features/formats/onsong/metadata/flow/), [bandeau](https://onsongapp.com/docs/interface/menubar/additions-menu/widgets/flow/) | lu, documentation de l'éditeur |
| On peut s'y recaler au pied : section d'avant, d'après, par nom | [OnSong](https://onsongapp.com/docs/interface/menubar/utilities-menu/editors/actions/menu/navigation/) (2025) | lu ; aucun geste unique « on est ici » trouvé |
| Une note accrochée à un endroit de la page se perd | [MobileSheets](https://www.zubersoft.com/mobilesheets/forum/thread-8033.html) (2021) ; OnSong permet qu'elle **suive sa section** depuis [décembre 2026](https://onsongapp.com/releases/2026.5/) | lu, avis isolé, et corrections répétées de l'éditeur |
| Le défilement automatique n'est jamais à la bonne vitesse | [forum de guitare acoustique](https://www.acousticguitarforum.com/forums/showthread.php?t=522682&page=2) | extrait, au moins 3 personnes ; d'autres en sont contents |
| En fin de morceau, OnSong annonce le changement et demande un appui de plus | [version 2018.1](https://onsongapp.com/releases/2018.1/) | lu ; réglable, car [d'autres](https://www.zubersoft.com/mobilesheets/forum/thread-7120.html) veulent enchaîner |

**Les accords écrits dans les cases du Quad Cortex.** L'utilisateur l'a vu faire dans son groupe :
facile à lire en jouant, mais sans structure du morceau. Aucune trace publique de cet usage n'a été
trouvée. C'est une observation isolée, cohérente avec le constat n° 1.

**Gammes et manche.** Des applications de travail les affichent sur un accompagnement (extrait).
Aucune application de scène trouvée ne le fait ; la recherche ne suffit pas à prouver l'absence.

## 4. Passer du jeu au réglage, et corriger

| Constat | Preuve | Poids |
|---|---|---|
| Une vue de jeu distincte est partout : Quad Cortex, Stadium, MainStage, Gig Performer | manuels | lu, sauf MainStage (extrait) |
| Une vue de jeu ne protège pas à elle seule : un clic peut réassigner le son d'un morceau | [Gig Performer](https://community.gigperformer.com/t/problem-with-rackspace-and-selections-in-setlist-song-mode/8253) | extrait, avis isolé |
| **Gig Performer** : on essaie, on **capture** pour cette partie du morceau, puis on **pousse** vers l'original si on le veut ; un voyant montre l'écart capturé | [manuel](https://gigperformer.com/docs_5_0/UserManualOnline/how-to-capture-variation-edits.html) | lu ; sans capture, la retouche est perdue |
| Dans la même application, une retouche est [perdue](https://community.gigperformer.com/t/widget-returning-to-saved-value-everytime-i-change-song-part/15712) dans une vue et [gardée](https://community.gigperformer.com/t/autosave-variations/10664) dans l'autre | fils de 2022 à 2026 | lu, 5 personnes surprises, dans les deux sens |
| Au pied, Kemper rappelle toujours le son enregistré | [fil de 2013](https://forum.kemper-amps.com/forum/thread/11093-kemper-not-remembering-my-pedal-choices-when-changing-slots-in-performance-mode/) | lu, 2 personnes défendent cette règle, d'autres s'y perdent |
| Revenir au point sauvé d'un geste est aimé sur scène, et détruit du travail quand ce retour ne s'annule pas | [Elektron, 2018-2023](https://www.elektronauts.com/t/no-undo/53681) et [2021-2026](https://www.elektronauts.com/t/pattern-reload-undo/159380) | lu, au moins 8 personnes ; 5 refusent qu'on alourdisse le geste |
| Régler au pied existe sur Helix, un réglage à la fois | [manuel 3.80](https://line6.com/data/6/0a00051afda2673ccc1cc8e68/application/pdf/Helix%203.80%20Owner's%20Manual%20-%20English%20.pdf) | lu ; l'éditeur le présente comme un dépannage |

## 5. La portée d'un réglage

| Constat | Preuve | Poids |
|---|---|---|
| Set list par **copie** : corriger un son laisse les autres copies fausses | [Quad Cortex, 2021-2024](https://unity.neuraldsp.com/t/create-setlist-with-link-to-songs/5607) | lu, 12 personnes au fil, demande de liens ouverte |
| Set list par **lien** : corriger un son le change partout | [Stadium](https://manuals.line6.com/en/helix-stadium/v1.5/presets) | lu ; l'effet à distance est le défaut inverse |
| Un réglage partagé sans être annoncé surprend | [Octatrack, 2017-2024](https://www.elektronauts.com/t/parts-changing-my-patterns/47446) | lu, au moins 6 personnes sur plusieurs fils |
| Un avertissement à chaque enregistrement ne sert plus à rien | [Kemper, 2020](https://forum.kemper-amps.com/forum/thread/51592-locked-effects-warning/) | lu, avis isolé |
| **Les aigus trop forts en sono** sont un problème commun | [2023](https://unity.neuraldsp.com/t/how-are-you-monitoring-at-home-when-setting-up-sounds-on-the-qc/10880), [2025](https://forum.kemper-amps.com/forum/thread/66575-low-cut-in-the-cab-output-section/) | lu, au moins 7 personnes, surtout des guitaristes ; aucune valeur trouvée pour la basse |
| Une correction pour la salle, à part des sons, est bien vue | mêmes forums | lu, au moins 5 personnes ; 3 réserves : la mettre sur son seul retour, prévenir le sonorisateur |
| Une EQ par sortie, ou des EQ qui ont un nom, existent déjà | [Stadium](https://manuals.line6.com/en/helix-stadium/v1.5/global-eq) pour l'une, [Quad Cortex 4.2.0](https://neuraldsp.com/manual/quad-cortex) pour l'autre | lu ; les deux ensemble : non trouvé |
| Une correction de salle peut se couper toute seule | [Quad Cortex 4.2.0](https://neuraldsp.com/manual/quad-cortex), avec un preset trop lourd | lu |

## 6. Trouver et créer un son

- **Perdre sa place dans la liste** en essayant une capture est la plainte la plus nette : quatre
  demandes sur le [plugin Tone3000](https://github.com/tone-3000/tone3000-plugin/issues/370)
  (septembre à décembre 2026, lu). La correction : écouter depuis la liste, sans la quitter.
- **Trop de choix fatigue** : au moins 5 avis (extrait). Parades citées : un but par séance, une banque
  sûre et une banque d'essais.
- **Comparer à niveau égal** aide pour un ampli, et trompe pour une pédale, dont la poussée fait partie
  du son ([avis isolé](https://github.com/tone-3000/tone3000-feature-requests/issues/20), octobre 2026,
  lu).
- **Un son proposé par une IA** est jugé bon comme point de départ, à retoucher ensuite (extrait,
  quelques tests).

## 7. À reprendre, à fuir

| À reprendre, comme idée | À fuir |
|---|---|
| La même disposition à l'écran et sous les pieds | Un switch dont le sens dépend d'une page qu'on ne voit pas |
| Montrer **ce que fera le prochain appui** | Placer « changer de morceau » à côté d'un son, sans protection |
| Essayer, puis décider **ensuite** jusqu'où ça porte | Garder ou jeter une retouche sans le dire |
| Un retour au son enregistré, immédiat **et annulable** | Un retour qui détruit |
| Une note attachée à sa section | Une note attachée à un endroit de l'écran |
| Écouter un son sans quitter la liste | Refermer la liste à chaque essai |
| Une correction de salle visible, à part des sons | Une correction oubliée ou coupée en silence |

## 8. Ce qu'on n'a trouvé bien fait nulle part

Dans ce qui a été lu, donc sans garantie :

1. **Dire la portée avant d'agir** : « ce réglage touche 6 morceaux ».
2. **Retrouver à la maison** ce qu'on a retouché ou signalé en jouant.
3. **Prendre le son d'un autre morceau** en gardant les accords du sien.
4. **Une correction de salle qui rappelle qu'elle est active.**
5. **Son, structure, accords et gamme au même endroit**, sans construire son propre système.

## 9. Ce que cela change pour nos hypothèses

| Hypothèse de l'[écoute](0-ecoute.md) | Après l'étape 1 |
|---|---|
| Plusieurs points de départ, un seul langage | **Compatible** : les vues séparées sont la norme, mais aucune étude ne prouve qu'un langage unique y suffit |
| Prendre là-bas, poser ici | **Ni confirmée ni démentie** : un manque du marché, sans modèle à suivre |
| Tout réglage a une portée | **Renforcée** : c'est l'incompréhension la plus répandue, sur des appareils très différents |

Et pour ce que namfoop fait déjà :

- **Les sons 1 à 3 partent au relâcher**, à cause de leurs maintiens
  ([`pilotage-au-pied.md`](../pilotage-au-pied.md) § 3). C'est la gêne décrite au § 2, mais
  l'utilisateur ne la ressent pas et tient aux maintiens : à garder.
- **Viser un morceau puis le jouer** protège déjà du mauvais appui. À garder.
- **Un morceau pointe vers un preset**, comme sur le Stadium : un son corrigé change partout. Il manque
  l'annonce de cette portée.
- **Le brouillon gardé jusqu'à l'extinction** répond à la moitié du problème : la retouche survit au
  changement de son, pas à la fin de la répétition si l'on n'enregistre pas.

## 10. Ce qu'on n'a pas pu lire

- **Forum Fractal et TalkBass** : ils refusent les lectures automatiques. Un concert entier mené avec
  les trois switchs d'un FM3 n'est donc connu que par extrait, et l'avis des bassistes sur ce qu'ils
  veulent sous les yeux **manque**.
- **Reddit, avis d'App Store, vidéos, The Gear Page, notes de version du Stadium 1.5** : non lus.
- **Peu couverts** : Boss GX-10 et GT-1000, Valeton GP-150, SongbookPro, consoles Yamaha et Behringer
  Wing.
- **Aucune mesure trouvée** de lisibilité sur une scène sombre, ni de geste au pied debout avec un
  instrument. Seul un essai réel y répondra.
