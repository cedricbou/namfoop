# Étude 5 · Captures IR et NAM

**La question.** namfoop doit-il aider à capturer son propre matériel, et sous quelle forme : dans
l'application, dans un outil à côté, ou en guidant vers ce qui existe ?

## Le besoin

Fonction phare du Quad Cortex, mais **faible priorité** : le premier utilisateur n'a jamais fait de
capture. L'étude sert à décider de le faire ou non ; « ne pas le faire » est une conclusion valable.

Deux gestes très différents :

| | IR | NAM |
|---|---|---|
| Ce qu'on enregistre | un baffle, une pièce, un corps d'instrument | un ampli ou une pédale |
| Le calcul | court, sur toute machine **[supposé]** | un entraînement de réseau de neurones, lourd sans carte graphique **[supposé]** |
| Le matériel | un micro et un préampli, un ampli de puissance pour un baffle | une sortie vers l'ampli, donc un niveau adapté ; une charge ou un micro |

## Ce qu'on sait de namfoop

- Lire et jouer des NAM et des IR est acquis ; les conseiller et les calibrer aussi.
- `namfoop latency` et `namfoop calibrate` savent déjà émettre, enregistrer et mesurer un aller-retour :
  une base pour une capture.
- La vision dit que namfoop n'est pas fait pour qui cherche seulement à jouer une capture.

## À trancher

1. L'IR seule vaut-elle le coup, comme première marche ?
2. L'entraînement NAM : sur la machine si elle en est capable, sur une autre, ou par un service existant ?
   La fonction peut dépendre du matériel, si namfoop le dit avant de commencer.
3. Combien de temps, sur une machine modeste et sur une bonne ? Une mesure vaut mieux qu'un avis.
4. Quels risques pour le matériel de l'utilisateur : niveaux, alimentation fantôme, ampli à lampes sans
   charge ? Quels garde-fous ?
5. Les droits : capturer son ampli, partager une capture.
6. Dans l'application ou dans un logiciel à part ?

## Où regarder

- **Appareils** : Quad Cortex et ses captures, Kemper et le profilage, Boss, Hotone.
- **NAM** : l'outil d'entraînement officiel, son signal de test, Tone3000 et l'entraînement en ligne.
- **IR** : balayage sinus et déconvolution, outils libres existants, alignement et troncature.
