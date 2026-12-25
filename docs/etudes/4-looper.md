# Étude 4 · Looper

**La question.** Quel looper servirait un musicien sur scène et à la maison sans faire de namfoop un
studio d'enregistrement ?

## Le besoin

Bienvenu, pas indispensable. Le premier utilisateur s'en sert rarement :

- **une boucle de basse simple**, pour jouer librement par-dessus ;
- **improviser et composer en direct** avec une boîte à rythmes. Le rêve : un duo à la El Ten Eleven,
  où la boucle porte le morceau.

**La tension à résoudre** : la [vision](../vision.md) dit que namfoop n'est pas un studio, et le carnet
d'idées du projet écarte « jouer par-dessus une piste ». L'étude dit où passe la limite.

## Ce qu'on sait

- Les ateliers penchent pour une commande attachée à un switch, au-dessus des sons : la boucle **survit au
  changement de son**, donc à la chaîne qui l'a produite.
- Un looper se joue à l'appui. Les switchs de namfoop portent aussi un maintien et agissent au lever :
  un vrai conflit de geste, à étudier avec quatre switchs.
- namfoop connaît le tempo et l'horloge MIDI ([ADR 0008](../adr/0008-tempo-et-divisions.md)) : une boucle
  peut se caler dessus.
- Le fil audio n'alloue pas : la mémoire d'une boucle se réserve d'avance.

## À trancher

1. La plus petite version utile : une boucle, enregistrer, superposer, arrêter ?
2. Où prend-elle le son : avant les effets, après, au choix ? Vers quelles sorties la rend-elle, selon
   l'[étude 1](1-stereo-mix.md) ?
3. Boucle libre ou calée sur la mesure ? Avec une boîte à rythmes, qui donne le tempo ?
4. Plusieurs boucles, une par section du morceau ? À partir de quand est-ce un autre produit ?
5. Que garde-t-on à la fin : rien, ou un fichier ? Une boucle peut-elle appartenir à un morceau ?
6. Mono ou stéréo, et combien de minutes sur une machine modeste ?

## Où regarder

- **Loopers** : Boss RC, Sheeran Loopers, Electro-Harmonix, TC Ditto ; loopers intégrés de Quad Cortex,
  Helix et Fractal.
- **Domaines voisins** : Ableton Live et son Looper, logiciels libres de boucle, jeu en direct
  d'El Ten Eleven (les interviews et le matériel).
- **Technique** : raccord sans clic, compensation de latence, dérive face à une horloge externe,
  dégradation à la superposition.
