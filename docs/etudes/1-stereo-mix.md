# Étude 1 · Stéréo et mix libre

**La question.** Comment namfoop passe-t-il de « une basse mono, un rôle par sortie » à des sources et
des sorties mono ou stéréo, dosées librement, sans rien compliquer pour qui a une entrée et une sortie ?

## Le besoin

- **Mono vers mono** et **mono vers stéréo** sont les cas courants.
- **Stéréo vers stéréo ou mono** est occasionnel : un clavier, et une seule entrée libre côté retours.
- Le premier utilisateur est **souvent en mono, faute de canaux**. Il passe en stéréo dès qu'il le peut :
  à la maison pour les longues sessions, en répétition quand il est seul à consommer les AUX, en concert
  si la console a de la place.
- **Mix libre** : une sortie mono vers les ears et une paire vers la console ; ou un musicien seul qui
  branche un clavier et une boîte à rythmes, et envoie un mix différent en façade et dans son retour.

## Ce qu'on sait de namfoop

- L'étage audio traite **un** tampon (`Stage`, dans `crates/dsp/src/lib.rs`), et le routeur donne **une**
  source à chaque sortie, plus le clic (`crates/engine/src/router.rs`, `crates/model/src/routing.rs`).
- L'[ADR 0005](../adr/0005-effets-et-chaines.md) fixe le mono et
  l'[ADR 0006](../adr/0006-chaine-en-blocs-et-parallele.md) exclut le routage stéréo : à amender.
- Une capture NAM est l'essentiel du coût d'une chaîne ; un effet est négligeable
  (`crates/dsp/CLAUDE.md`). Passer en stéréo **après** la capture coûte donc peu ; avant, le coût des
  captures double **[supposé, à mesurer]**.
- Le clic s'ajoute après le limiteur (`crates/engine/CLAUDE.md`) : un mix demande de revoir où se place
  le plafond, sortie par sortie.

## À trancher

1. Où la chaîne devient-elle stéréo : à un bloc précis, automatiquement, ou partout ?
2. Que devient un preset stéréo joué sur une sortie mono ? Quels effets se dégradent à la somme ?
3. Une source stéréo peut-elle être **l'instrument**, avec sa chaîne, ou seulement une source du mix ?
4. Le modèle du mix : une table sources × sorties avec un niveau et un panoramique, ou moins ?
5. Où vivent ces réglages : la carte, l'instrument, le lieu ? Que se passe-t-il quand on change de carte ?
6. Comment namfoop dit-il « il te faudrait une sortie de plus » sans jargon ?
7. Que deviennent les configurations et les presets existants ? Ils doivent sonner à l'identique.

## Où regarder

- **Pédaliers** : blocs mono et stéréo de Helix, grille et sorties du Quad Cortex, mixeur et blocs de
  sortie de Fractal, sommation mono de chacun.
- **Domaines voisins** : consoles numériques et leurs départs AUX, logiciels de contrôle des cartes son
  (matrices de monitoring), petites consoles pour musicien seul, MainStage et Gig Performer.
- **Technique** : loi de panoramique, compatibilité mono, corrélation, élargissement d'une source mono.

## Attendu en plus du livrable commun

- Le tableau « ce que je peux faire » pour 1 × 1, 2 × 2, 4 × 4 et plus.
- Un prototype de mesure jetable si un coût décide d'une option ; il n'est pas versionné.
