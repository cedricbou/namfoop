# Style des issues

La backlog se lit **sans ouvrir le code**. Une issue dit ce que le bassiste pourra faire et à quoi
on verra que c'est fait ; le détail technique vit à côté, dans un commentaire. Ces règles valent
pour toute issue créée ou modifiée, par un humain ou par un agent, et `scripts/feature.sh` refuse
celles qui se mécanisent.

## Quatre types, une étiquette chacun

| Étiquette | Ce que c'est | Se code ? |
|---|---|---|
| `epic` | une key feature : elle regroupe des stories et dit où on en est | non, on code ses stories |
| `story` | ce que le bassiste veut pouvoir faire ; une issue, une branche, une PR | oui |
| `chore` | atelier : outillage, CI, documentation, sans effet pour le bassiste | oui |
| `bug` | un comportement incorrect | oui |

Une issue porte **exactement une** de ces étiquettes. Deux autres s'y ajoutent au besoin :
`hardware-test` quand un essai sur la carte reste dû, `needs-refinement` quand l'issue est à cadrer.

## Le titre

Ce que je peux faire, ou le résultat visé, **dans les mots de celui qui joue** : « Entendre un
réglage d'effet au moment où je le tourne », pas « set_param en direct sans rebâtir la chaîne ».
Ni nom de crate en préfixe, ni nom de fonction, ni chemin de fichier. Une commande ou une touche que
le bassiste tape est permise.

## Le corps

**Story**

```markdown
**En tant que** bassiste <situation>, **je veux** <ce que je fais>, **afin de** <le bénéfice>.

## Aujourd'hui
2 à 4 phrases : ce qui gêne, vécu, avec le chiffre parlant s'il existe.

## Terminé quand
- [ ] 3 à 6 critères observables (ce que je vois, entends, fais)
- [ ] l'essai sur la carte, en ALSA, s'il y en a un

## Hors périmètre
## À trancher        (seulement s'il reste une vraie décision)
## Liens             (épique, dépend de, débloque)
```

**Épique** : deux ou trois phrases sur ce que la key feature change, puis `## Où on en est`,
`## Stories` (une case par story, cochée quand elle est livrée), `## Décisions déjà prises` (en mots
simples, avec le lien vers l'ADR ou la spécification), `## Plus tard, peut-être`.

**Chore** : `## Pourquoi`, `## Terminé quand`, `## Liens`.

**Bug** : `## Ce qui se passe`, `## Ce qui devrait se passer`, `## Contexte`.

Les modèles de `.github/ISSUE_TEMPLATE/` portent ces rubriques.

## Ce qui n'entre pas dans le corps

- un nom de crate, de fonction, de type ou de fichier source ;
- la rubrique « Crates touchées », le plan de tests automatiques, les mesures de laboratoire ;
- des consignes à l'agent qui réalise.

Tout cela va dans le **cadrage technique** : un commentaire de l'issue qui commence par
`## Cadrage technique`. C'est lui que lit l'agent avant de coder (crates, ADR, pistes dans le code,
tests, mesures) ; c'est là que les règles d'architecture s'appliquent — une issue touche au plus
deux crates. Une précision qui arrive en cours de route s'ajoute en commentaire, pas dans le corps.

## Une story qui ajoute ou change une commande

Une commande est une chose que le bassiste fait, déclarée par surface
([ADR 0014](adr/0014-commandes-gestes-liaisons.md)). Une story qui en ajoute ou en change une dit,
dans son cadrage technique, sous une rubrique `### Au clavier · au pied · dans les outils · ce que
l'écran dit`, comment chacune s'actionne : un tableau, une ligne par commande, avec la surface, la
touche, le geste au pied, l'entrée des outils, ce que l'écran répond et quand ça part (appui,
relâcher, daté à l'appui, au maintien). Une case vide dit pourquoi : « au pied seul », « clavier
seul ». Une story qui ne touche à aucune commande le dit en une phrase sous la même rubrique.

C'est ce qui empêche une action d'arriver au clavier seul, ou un switch de changer de sens d'un
espace à l'autre, sans que personne l'ait décidé.

## Une story qui change ce qu'un écran dit

Ce qu'un écran montre et dit suit les [règles d'interface](design/regles-interface.md). Une story
qui reprend un écran, ou qui lui ajoute un message ou un signal, s'appuie sur une **maquette
validée** par celui qui joue (§ 10 des règles) : sans elle, la story naît à cadrer.

Son cadrage technique porte, sous la rubrique « ce que l'écran dit », un tableau à une ligne par
événement : ce qui se passe, le texte de la ligne de message (ou « — » quand l'écran ne dit rien),
le **ton** (silence, sans effet, info, fait, attention, erreur, coupé) et la **cible** de l'éclat.
Le tableau de la scène, au § 8 des règles, en est le modèle. Un message qui cite une touche, ou un
refus sans cible, se corrige avant de coder.

## Une issue à cadrer

Une story ou une épique qui n'est pas assez approfondie pour être codée porte, en plus de son type,
l'étiquette `needs-refinement`. Sa rubrique `## À trancher` est alors **obligatoire** : elle liste,
en questions courtes, ce qu'il reste à décider. Une épique à cadrer peut n'avoir encore aucune
story : elles sortent du cadrage.

- **On ne code pas dessus** : `scripts/feature.sh start` la refuse, sans passe-droit.
- **On la cadre avec celui qui joue** : l'agent pose les questions de « À trancher », propose une
  réponse par défaut pour chacune, et ne tranche pas seul.
- **Chaque décision prise quitte « À trancher »** et rejoint le corps : un critère de « Terminé
  quand », une ligne de « Hors périmètre », une entrée de « Décisions déjà prises » pour une
  épique, ou une nouvelle story. Ce qui est technique va dans le cadrage technique.
- **Quand « À trancher » est vide**, la rubrique et l'étiquette se retirent : l'issue se code.

Une rubrique « À trancher » sans l'étiquette reste permise pour un détail qui se décide en codant.
`scripts/feature.sh refine` liste les issues à cadrer.

## Écrire

- Première personne (« je »), phrases simples, vocabulaire du musicien.
- Les faits et chiffres parlants se gardent : « chaque appui coupe le son 150 ms ».
- Un critère de « Terminé quand » s'observe sans lire le code. « Le son suit sans coupure » se
  garde ; « la valeur sort de l'identité de la demande » va dans le cadrage.
- Court : une story tient en 15 à 30 lignes.
- Une story se rattache à une épique quand il en existe une pour son sujet, et l'épique gagne une
  case.

## Le parcours d'une issue

1. Écrire le corps dans un fichier, et le cadrage technique dans un autre.
2. `scripts/feature.sh issue story "Titre" corps.md cadrage.md` : contrôle le style, crée l'issue
   avec son étiquette, et poste le cadrage en commentaire. Avec `--refine` devant le type, l'issue
   naît à cadrer.
3. `scripts/feature.sh start <n°>` : relit le style de l'issue avant d'ouvrir la branche.
   `scripts/feature.sh lint <n°>` fait ce contrôle seul.
4. Une limite découverte en chemin devient une issue du même style : une story si le bassiste la
   subit, un chore sinon.
5. Une issue livrée dont il ne reste qu'un essai à l'oreille se ferme, et l'essai devient une case
   de l'issue de session d'essais ouverte.

## Ce que le script refuse

Un type inconnu ou absent ; un titre préfixé d'une crate ou portant un chemin de source ; un corps
sans les rubriques de son type ou sans case à cocher ; un corps qui nomme une crate, un fichier
`.rs`, un chemin `crates/…`, un chemin Rust à `::`, ou qui porte une rubrique « Crates touchées ».
Une issue `needs-refinement` sans rubrique « À trancher », et le démarrage d'une branche sur une
issue `needs-refinement`. Une story dont le cadrage parle d'une commande sans la rubrique « Au
clavier · au pied · dans les outils · ce que l'écran dit » (« sous-commande », celle de la ligne de
commande, ne compte pas). Le reste — un critère observable, un ton lisible — relève de la relecture.
