# CLAUDE.md — namfoop

Multi-effet basse temps réel en CLI (Rust) : modèles NAM + IR + effets, sorties sondier / in-ears,
presets MIDI, PC Linux et Raspberry Pi 5. **La fiabilité en live et la latence priment sur tout.**
Doc utilisateur : `README.md`. Architecture : [`docs/architecture.md`](docs/architecture.md) et
décisions [`docs/adr/`](docs/adr/) (ne pas les rouvrir sans nouvelle mesure).

## Carte (chaque crate a son `CLAUDE.md` : le lire avant d'y travailler)

```
crates/nam-sys/   FFI C++ NeuralAmpModelerCore            interdit : tout sauf thiserror (+cc)
crates/dsp/       étages mono, chaîne, swap, analyses     interdit : carte son, clap, ratatui, model
                  RÈGLES TEMPS RÉEL (non négociables) et rendus de référence : crates/dsp/CLAUDE.md
crates/audio-io/  ALSA, carte simulée, priorité RT         interdit : clap, config, dsp, engine
crates/midi-io/   entrée MIDI : port ALSA seq, port simulé  interdit : tout sauf alsa, rtrb, log, libc
crates/model/     types sérialisables (config, routage)   interdit : toute crate du projet, logique
crates/engine/    session audio : seule à ouvrir la carte  interdit : clap, ratatui, alsa direct
crates/library/   bibliothèque, import, profils            interdit : audio-io, engine, clap, ratatui
crates/namfoop/   binaire : CLI, écrans, une fonction par commande ; anyhow
                  les écrans ont le leur : crates/namfoop/src/browse/CLAUDE.md
scripts/          check.sh (avant tout commit), check-docs.sh, check-arch.sh, gen-cli-doc.sh,
                  gen-demarrage.py (refait les images du démarrage rapide, sur la carte simulée),
                  ecrans.sh (chaque écran de browse en texte, pour partir du réel en maquette),
                  check-aarch64.sh (compile la cible du Pi 5), install-hooks.sh, feature.sh,
                  test-feature.sh (le cycle lui-même, hors-ligne, dans un dépôt jetable même lancé
                  depuis un worktree), test-backends.sh (matériel)
docs/             demarrage-rapide.md (le parcours en images ; demarrage/ : ses captures),
                  guide.md, cli.md (généré), architecture.md, adr/, design/ (spécifications d'écran
                  et maquettes), identite/ (charte.md : palette, polices, logo, icône, bannière)
profiles/         profils de carte livrés (TOML, inclus dans le binaire par model::card) ;
                  profiles/midi/ : gabarits MIDI livrés (model::midi_template)
library/, nam/    sons et zips de l'utilisateur : non versionnés, ne pas modifier (tests : copie jetable)
```

Où aller pour quoi : son / étage / chaîne -> `dsp` ; carte, format, latence -> `audio-io` ;
pédalier, horloge d'Ableton -> `midi-io` ; routage, vumètres, changement de chaîne en live ->
`engine` ; config -> `model` ; import, IR conseillées, profils -> `library` ;
enregistrer un fichier de l'utilisateur -> `library::save`, jamais `std::fs::write` ; option, écran,
commande -> `namfoop`.

## Commandes

- Rust est dans `~/.cargo/bin` : `export PATH="$HOME/.cargo/bin:$PATH"`.
- `scripts/check.sh` : fmt, clippy -D warnings, tests (debug), budget de coût par bloc, cible
  aarch64, build, docs, architecture, rendu de chaque modèle de `library/` ; `--quick` sans la
  bibliothèque. Profil `ci` (`NAMFOOP_PROFILE=ci`) : ce que fait la CI (jobs `lint`, `aarch64` et
  `check`, sccache).
- Toujours `--no-config` pour des résultats reproductibles (n'écrit rien non plus).
- Audio : tout changement doit marcher sur **ALSA** (matériel) et **sim** (agents). Un
  agent ne branche pas de câble : demander à l'utilisateur, prévenir avant de prendre la carte ;
  jamais de `run` audible sans accord (`--master-db -120`). Détails : `crates/audio-io/CLAUDE.md`.

## Cycle de développement (obligatoire)

**issue -> branche -> PR -> CI verte -> squash merge -> main à jour**, imposé par
`scripts/feature.sh`, les hooks (`scripts/install-hooks.sh`) et la CI `pr-rules`.

```sh
scripts/feature.sh issue story "Titre" corps.md cadrage.md   # crée l'issue, cadrage en commentaire
scripts/feature.sh start 12        # contrôle le style de l'issue ; branche feat/12-...
scripts/feature.sh pr              # check.sh complet, push, PR « Closes #12 » (--refs : reste ouverte)
scripts/feature.sh merge           # attend la CI, squash merge, main à jour
```

**Les issues s'écrivent pour le bassiste, pas pour l'agent** : [`docs/style-issues.md`](docs/style-issues.md),
skill `ecrire-issue`. Une issue porte une étiquette de type — `epic` (une key feature), `story` (ce
que le bassiste veut pouvoir faire), `chore` (atelier) ou `bug` — un titre et un corps **sans nom de
crate, de fonction ni de fichier source**, et des critères « Terminé quand » qui s'observent en
jouant. Le détail technique (crates, ADR, pistes, tests, mesures) va dans un **commentaire
`## Cadrage technique`** : le lire avant de coder, avec les autres commentaires de l'issue.
`feature.sh issue` et `start` refusent une issue hors style.

**Une issue `needs-refinement` est à cadrer, pas à coder** : `start` la refuse. On décide avec
l'utilisateur les points de sa rubrique « À trancher » (une proposition par question, jamais seul),
on reporte chaque décision dans l'issue, puis on retire l'étiquette. Une story ou une épique dont
le besoin reste flou naît ainsi (`feature.sh issue --refine …`) ; `feature.sh refine` les liste.

- jamais de commit ni de push sur `main` (`NAMFOOP_ALLOW_MAIN=1` : urgence demandée par l'utilisateur) ;
- une branche = une issue (`feat|fix|docs/<n°>-...`) ; plusieurs agents en parallèle : un
  `git worktree` chacun, avec son propre `CARGO_TARGET_DIR` (un dossier `target` partagé les
  sérialise) ; la PR met à jour `CHANGELOG.md` si elle
  touche au code ; `Refs #n` tant que des tests matériels restent (label `hardware-test`, à
  demander à l'utilisateur) ;
- une PR de déplacement ne change aucun comportement ; une issue touche au plus deux crates (le
  cadrage technique le dit) ;
- les limites découvertes deviennent des issues du même style : une `story` si le bassiste la
  subit, un `chore` sinon ; une story se rattache à son épique, qui gagne une case ;
- une issue livrée dont il ne reste qu'un essai à l'oreille se ferme : l'essai devient une case de
  l'issue de session d'essais ouverte.

## Documentation (vérifiée par `scripts/check-docs.sh`)

En français : `README.md` (chaque sous-commande), `docs/guide.md` (chaque option, le pourquoi, un
exemple ```sh), `docs/cli.md` (généré par `scripts/gen-cli-doc.sh`), `CHANGELOG.md` (« Non
publié »). Pour une fonctionnalité visible : aide clap, cli.md, guide (+ README), changelog, dans le
même commit. check-docs vérifie aussi les exemples, l'absence de sons versionnés, un `CLAUDE.md`
par crate cité ici et dans `docs/architecture.md`, la taille des fichiers (> 600 lignes :
avertissement, > 1 000 : échec) et les règles mécanisables de `docs/style-doc.md`, qui **refusent le
commit** : numéro d'issue dans un commentaire ou une chaîne, mot-signal temporel, chemin cité qui
n'existe plus.

**Publier une version**, dans cet ordre : **relire une zone du corpus** (voir ci-dessous), rouler
« Non publié » dans une section `## X.Y.Z — AAAA-MM-JJ`, aligner `version` de
`[workspace.package]` — sans quoi `namfoop --version` ment —, puis poser un tag **annoté** `vX.Y.Z`
dont le message dit ce que la version apporte (`git tag -a v0.6.0 -m "namfoop 0.6.0 — …"`). Sauter
l'une des deux étapes du milieu rend les entrées du changelog irrattribuables : on ne peut plus les
replacer sans deviner.

**Une zone relue par version**, en tournant, avec la skill `relire-docs` (`.claude/skills/`) :
les `CLAUDE.md` de crate → `docs/architecture.md` et les ADR → `docs/guide.md` et le README →
`docs/design/` → les commentaires d'une crate → et on recommence. `check-docs.sh` refuse au commit
ce qui s'écrit en expression régulière ; cette relecture attrape le reste — la duplication, la mesure
qui s'empile, le récit, l'état d'avancement, le fait devenu faux sans que son chemin change.

## Conventions

- Messages, logs, docs, commentaires en **français** ; identifiants en anglais.
- **Style de ce qu'on écrit à côté du code** : [`docs/style-doc.md`](docs/style-doc.md). En deux
  rappels : une PR ne laisse **aucun numéro d'issue dans le code** (l'historique est dans git et le
  changelog), et un fait mesuré **remplace** le précédent au lieu de s'empiler.
- Erreurs : `anyhow` dans le binaire, types d'erreur propres (`thiserror`) dans les bibliothèques.
- `rustfmt.toml` largeur 110, clippy sans warning, toolchain épinglée.
- Ne jamais versionner `library/`, `nam/` ni de fichiers audio (droits Tone3000 non établis).
- Tenir à jour le `CLAUDE.md` de la crate touchée (fichiers, règles, faits mesurés, dette).

## Feuille de route (`gh issue list --label epic`)

1. ✅ Base : ALSA direct et carte simulée, `setup`, `latency`.
2. ✅ NAM + IR, calibration, niveau « match », limiteur.
3. ✅ Effets : gate, compresseur, EQ, crossover LR4, chorus, delay, reverb.
4. ✅ Presets TOML + banque préchargée + changement de chaîne sans glitch.

La suite se lit dans les **épiques**, chacune avec ses stories et son état : piloter namfoop au pied
et depuis Ableton (MIDI), jouer un concert avec une set list, emmener namfoop sur scène avec le
Pi 5, régler un son vite et en confiance, des chaînes parallèles plus riches, des effets calés sur
le tempo.
