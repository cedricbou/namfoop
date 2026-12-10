#!/usr/bin/env bash
# Sens des dépendances entre crates (docs/architecture.md). Appelé par scripts/check.sh.
# Lit `cargo metadata` et refuse toute arête interdite par la table ci-dessous.
#
# Table des règles, une par ligne :
#   <crate> : interdit <dép> <dép> ...   -> ces dépendances directes sont refusées
#   <crate> : seulement <dép> <dép> ...  -> toute autre dépendance directe est refusée
# Sont vérifiées les dépendances normales et de build ; les dev-dependencies (tests) sont libres.
# Chaque issue qui crée une crate ajoute ici ses règles.
#
# SEULES LES ARÊTES DIRECTES sont lues, et c'est l'intention : `engine` interdit `toml` alors que
# `engine -> model -> toml` existe, parce que `model` ne ré-exporte pas `toml` — `engine` ne peut
# donc pas s'en servir sans le déclarer, et ce serait refusé. Un contrôle transitif signalerait ici
# un non-problème (les types de `model` sont faits pour être partagés) et pousserait à retirer
# `toml` de `model`, qui en a besoin pour les lire.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

RULES='
nam-sys  : seulement thiserror cc
dsp      : interdit alsa clap ratatui libc namfoop audio-io midi-io engine model
audio-io : interdit clap ratatui dsp namfoop toml serde nam-sys engine midi-io
midi-io  : seulement alsa libc log rtrb thiserror
engine   : interdit clap ratatui namfoop toml alsa midi-io
model    : seulement serde toml thiserror
library  : interdit audio-io midi-io engine clap ratatui alsa
'

cargo metadata --format-version 1 --no-deps --offline 2>/dev/null >/dev/null \
  || cargo metadata --format-version 1 --no-deps >/dev/null # télécharge l'index si besoin
cargo metadata --format-version 1 --no-deps --offline 2>/dev/null | RULES=$RULES python3 -c '
import json, os, sys

meta = json.load(sys.stdin)
deps = {
    p["name"]: sorted({d["name"] for d in p["dependencies"] if d["kind"] in (None, "build")})
    for p in meta["packages"]
}
errors = []
for n, line in enumerate(os.environ["RULES"].strip().splitlines(), 1):
    crate, _, rule = (x.strip() for x in line.partition(":"))
    mode, *names = rule.split()
    if crate not in deps:
        errors.append(f"règle {n} : crate « {crate} » inconnue (renommée ? mettre la table à jour)")
        continue
    if mode == "interdit":
        bad = [d for d in deps[crate] if d in names]
    elif mode == "seulement":
        bad = [d for d in deps[crate] if d not in names]
    else:
        errors.append(f"règle {n} : mode « {mode} » inconnu (interdit | seulement)")
        continue
    for d in bad:
        errors.append(f"{crate} -> {d} : dépendance interdite ({line.strip()})")
if errors:
    print("\n".join("✗ " + e for e in errors), file=sys.stderr)
    print("Voir docs/architecture.md : les dépendances ne vont que vers le bas.", file=sys.stderr)
    sys.exit(1)
print(f"{len(deps)} crates, sens des dépendances respecté")
'

# Seule `engine` ouvre la carte : aucun audio_io::start / start_with ailleurs.
if hits=$(grep -rnE 'audio_io::(start|start_with)\b' crates --include='*.rs' \
  | grep -vE '^crates/(engine|audio-io)/'); then
  echo "✗ flux audio ouvert hors d'engine (passer par engine::Engine ou engine::raw) :" >&2
  echo "$hits" >&2
  echo "Voir docs/architecture.md." >&2
  exit 1
fi
echo "carte ouverte seulement par engine"

# Un port MIDI ne s'ouvre qu'à deux endroits : la traduction des options (cli_midi.rs), qui tient la
# règle « un port absent n'empêche jamais de démarrer », et `namfoop midi`, qui affiche l'erreur
# telle quelle. Partout ailleurs, on reçoit un `midi_io::Input` déjà ouvert.
if hits=$(grep -rnE 'midi_io::open\b' crates --include='*.rs' \
  | grep -vE '^crates/(midi-io/|namfoop/src/(cli_midi|midi_cmd)\.rs)'); then
  echo "✗ port MIDI ouvert ailleurs que dans cli_midi.rs ou midi_cmd.rs :" >&2
  echo "$hits" >&2
  echo "Passer par crate::cli_midi::MidiArgs::open, qui ne fait jamais échouer le démarrage." >&2
  exit 1
fi
echo "port MIDI ouvert seulement par les options et « namfoop midi »"

# `dsp` ne crée aucun thread : c'est l'appelant qui décide où le DSP tourne. Jusqu'ici la règle
# était écrite dans docs/architecture.md sans être vérifiée.
if hits=$(grep -rnE '\bstd::thread\b|\bthread::(spawn|Builder)\b' crates/dsp/src --include='*.rs'); then
  echo "✗ dsp crée un thread : c'est à l'appelant (engine) de décider où le DSP tourne :" >&2
  echo "$hits" >&2
  exit 1
fi
echo "dsp sans thread"

# La logique des surfaces de `browse` ne connaît aucun rendu (ADR 0014) : `state/` décide, `ui/`
# dessine. Un second affichage ne touche ainsi que le dessin et la couche des gestes.
# Les commentaires peuvent nommer ratatui ; c'est le code qui ne doit pas s'en servir.
if hits=$(grep -rnE '\b(ratatui|crossterm)\b' crates/namfoop/src/browse/state --include='*.rs' \
  | grep -vE '^[^:]+:[0-9]+:[[:space:]]*//'); then
  echo "✗ browse/state dépend d'un rendu (ratatui, crossterm) :" >&2
  echo "$hits" >&2
  echo "Garder l'état et les commandes sans dessin : le rendu va dans browse/ui. Voir docs/adr/0014." >&2
  exit 1
fi
echo "browse/state sans rendu"

# Toutes les couleurs des écrans viennent de `namfoop::theme` : une teinte s'y change une fois, et
# elle change partout où elle a ce sens. `Color` reste un **type** utilisable (un paramètre, un
# champ) ; c'est nommer une teinte en dur qui est refusé.
if hits=$(grep -rnE 'Color::[A-Za-z]' crates/namfoop/src --include='*.rs' \
  | grep -v '^crates/namfoop/src/theme.rs:'); then
  echo "✗ couleur en dur hors de crates/namfoop/src/theme.rs :" >&2
  echo "$hits" >&2
  echo "Ajouter ou réutiliser une fonction de theme, nommée par ce que la couleur signifie." >&2
  exit 1
fi
echo "couleurs des écrans toutes dans theme"

# Tout ce qu'un écran dit passe par `namfoop::notice`. Les messages sans ton, sans cible et sans
# durée (`legacy(`) y sont comptés par zone, dans notice/legacy.txt : le compte d'une zone ne monte
# jamais, et il baisse dans le commit qui reprend un écran. Le même fichier compte les appels aux
# entrées provisoires par lesquelles une fonction partagée choisit entre la réponse des règles et
# l'ancienne phrase (une ligne dont les champs commencent par `fn:`) : un branchement de plus est
# refusé, et le compte tombe à zéro quand l'écran non repris répond comme l'autre. Le format est
# décrit dans ce fichier.
python3 - crates/namfoop/src crates/namfoop/src/notice/legacy.txt <<'PY'
import pathlib, re, sys

src, table = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
errors, zones = [], []  # zones : (nom, compte inscrit, chemins)
branches = []  # branchements provisoires : (nom, compte inscrit, entrées)
for n, line in enumerate(table.read_text().splitlines(), 1):
    fields = line.split("#")[0].split()
    if not fields:
        continue
    if len(fields) < 3 or not fields[0].isdigit():
        errors.append(f"{table}:{n} : attendu « compte nom chemin… » ou « compte nom fn:entrée… »")
        continue
    if any(f.startswith("fn:") for f in fields[2:]):
        if not all(re.fullmatch(r"fn:[a-z_][a-z0-9_]*", f) for f in fields[2:]):
            errors.append(f"{table}:{n} : une ligne d'entrées ne porte que des « fn:nom »")
            continue
        branches.append((fields[1], int(fields[0]), [f[3:] for f in fields[2:]]))
        continue
    for path in fields[2:]:
        if not (src / path).exists():
            errors.append(f"{table}:{n} : « {path} » introuvable sous {src}")
    zones.append((fields[1], int(fields[0]), fields[2:]))

# Un appel, pas la définition : `fn legacy(` est l'entrée elle-même.
call = re.compile(r"(?<!fn )\blegacy\(")
found = {name: 0 for name, _, _ in zones}
for file in sorted(src.rglob("*.rs")):
    rel = file.relative_to(src).as_posix()
    if rel.startswith("notice/"):
        continue
    calls = len(call.findall(file.read_text()))
    if not calls:
        continue
    owners = [(len(p), name) for name, _, paths in zones for p in paths if rel == p or rel.startswith(p + "/")]
    if owners:
        found[max(owners)[1]] += calls
    else:
        errors.append(f"{src}/{rel} : {calls} appel(s) à legacy( hors de toute zone de {table}")
for name, written, _ in zones:
    if found[name] > written:
        errors.append(
            f"zone « {name} » : {found[name]} appels à legacy( pour {written} inscrits. "
            "Un message nouveau ne passe pas par legacy : le compte d'une zone ne monte pas."
        )
    elif found[name] < written:
        errors.append(
            f"zone « {name} » : {found[name]} appels à legacy( pour {written} inscrits. "
            f"Baisser le compte à {found[name]} dans {table}, dans le même commit."
        )
# Les branchements provisoires : les appels aux entrées nommées, définitions exclues, dans tout
# le binaire. Sans ligne `fn:`, il n'y a plus rien à compter : la règle a fini son travail.
sources = [f.read_text() for f in sorted(src.rglob("*.rs"))]
seen = []
for name, written, entries in branches:
    uses = re.compile(r"(?<!fn )\b(?:" + "|".join(entries) + r")\(")
    calls = sum(len(uses.findall(text)) for text in sources)
    for entry in entries:
        if not any(re.search(r"\bfn " + entry + r"\(", text) for text in sources):
            errors.append(f"{table} : l'entrée « {entry} » de « {name} » n'existe pas sous {src}")
    seen.append(f"{name} {calls}")
    if calls > written:
        errors.append(
            f"branchements « {name} » : {calls} appels à {' / '.join(entries)} pour {written} inscrits. "
            "Un branchement provisoire de plus est refusé : l'écran répond selon les règles "
            "(Notice::say, Notice::flash), ou il n'est pas repris."
        )
    elif calls < written:
        errors.append(
            f"branchements « {name} » : {calls} appels à {' / '.join(entries)} pour {written} inscrits. "
            f"Baisser le compte à {calls} dans {table}, dans le même commit."
        )
if errors:
    print("\n".join("✗ " + e for e in errors), file=sys.stderr)
    print(f"Voir {table} et crates/namfoop/src/notice/mod.rs.", file=sys.stderr)
    sys.exit(1)
detail = ", ".join(f"{name} {found[name]}" for name, _, _ in zones)
print(f"messages par legacy : {sum(found.values())} ({detail}), aucun compte dépassé")
if seen:
    print(f"branchements provisoires « règles ou ancienne phrase » : {', '.join(seen)}, aucun de plus")
PY
