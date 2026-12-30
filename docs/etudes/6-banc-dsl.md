# Étude 6 · Banc d'essai et DSL d'effets

**La question.** Comment inventer et juger vite un effet ou une simulation d'ampli, sans abaisser le
niveau de sûreté du chemin temps réel ?

## Le besoin

Outil d'atelier, pour qui développe namfoop. Il sert les épiques « plusieurs couleurs pour chaque effet »,
« des overdrives et des fuzz réglables » et « un synthé basse ». Il ne demande rien à l'interface du
musicien.

## Ce qu'on sait de namfoop

- Un effet est une description et un étage ([ADR 0005](../adr/0005-effets-et-chaines.md)) ; l'ajouter
  touche six fichiers de `crates/dsp`, nommés par le compilateur ([architecture](../architecture.md)).
- **Pas de plugins** ([ADR 0002](../adr/0002-pas-de-plugins.md)) : un langage chargé à l'exécution y
  toucherait ; un langage traduit en Rust à la compilation, non.
- `namfoop render` traite un WAV et `namfoop bench` mesure le coût ; les tests génériques vérifient déjà
  l'absence d'allocation et l'indépendance à la taille de bloc.

## À trancher

1. Le manque est-il un **langage**, ou un **banc** : écouter, comparer, mesurer, régler en direct ?
2. Un DSL existant, comme Faust, qui produit du Rust ; un petit DSL Rust maison ; ou rien ?
3. Que mesure le banc : réponse, distorsion, repliement, coût, comparaison à une référence ?
4. Comment recharger un effet en cours d'écriture sans toucher au chemin de scène ?
5. Quelle part un agent peut-il juger seul, et quelle part demande une oreille ?

## Où regarder

- **Langages** : Faust, Cmajor, les bibliothèques Rust de graphes audio.
- **Modélisation** : filtres d'onde, analyse nodale, suréchantillonnage et anti-repliement.
- **Bancs** : les outils de mesure de plugins, les tests de régression audio.
- **Licences** : ce que le code produit par chaque outil impose à namfoop.
