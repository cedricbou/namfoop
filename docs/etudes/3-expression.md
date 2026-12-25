# Étude 3 · Pédale d'expression

**La question.** Comment une pédale fait-elle vivre un son sans clic, sans surprise au changement de son,
et sans configuration pénible ?

## Le besoin

- Le premier utilisateur a une pédale Boss, à brancher sur un Hotone Ampero Control. **Chacun aura la
  sienne** : la pédale arrive en **MIDI**, par un pédalier ou un convertisseur.
- Un futur HAT pourra l'accueillir directement : ne pas l'empêcher, ne pas le concevoir.
- Une story existe, à cadrer : volume, filtre ou dose d'un effet, valeur talon et valeur pointe,
  affectation retrouvée avec le preset, valeur gardée si la pédale est débranchée.

## Ce qu'on sait de namfoop

- L'entrée MIDI reçoit les CC (`crates/midi-io/src/lib.rs`) ; les liaisons par appareil suivent
  l'[ADR 0014](../adr/0014-commandes-gestes-liaisons.md), pensées pour des appuis, pas pour un geste continu.
- **Le verrou** : changer un réglage d'effet reconstruit la chaîne. Une pédale enverrait des dizaines de
  changements par seconde. Le remède est l'extension des paramètres vivants de
  l'[ADR 0007](../adr/0007-parametres-vivants.md), qui sert aussi le réglage à l'oreille.
- Le MIDI est lu par la boucle d'écran, pas par le fil audio : mesurer le retard et la régularité que cela
  donne à un geste continu.

## À trancher

1. Que pilote-t-elle d'abord ? Proposition : le volume, puis tout réglage continu.
2. L'affectation : par preset, avec un défaut commun ? Plusieurs réglages à la fois ?
3. Au changement de son, la position physique ne correspond pas à la valeur enregistrée : sauter,
   attendre le croisement, ou suivre la pédale ?
4. Quelle courbe, quelle zone morte, quelle calibration du talon et de la pointe ?
5. Faut-il un wah ? Une bascule en bout de course ?
6. Quelle résolution : 128 pas suffisent-ils avec un lissage, pour un volume et pour un filtre ?
7. Peut-elle régler « plus de moi » dans le retour, donc une valeur qui n'est pas dans le preset ?

## Où regarder

- **Pédaliers** : affectation, minimum et maximum, courbes et position au rappel chez Helix, Quad Cortex,
  Fractal (modificateurs), Boss, Hotone.
- **Domaines voisins** : reprise de valeur des surfaces de contrôle et des synthétiseurs, apprentissage
  MIDI d'Ableton et de MainStage.
- **Technique** : MIDI 14 bits, lissage, câblage des pédales TRS (différent selon les marques).
