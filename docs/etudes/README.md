# Pré-études

Préparer les grandes fonctions qui viendront **après** la refonte de l'interface : ce qu'elles
demandent, ce que font les autres, ce qu'elles coûtent à namfoop, et surtout **ce que la refonte doit
prévoir pour elles**. Une étude ne code rien et ne crée aucune issue.

À lire avant toute étude : la [vision](../vision.md), ce fichier, puis
[ce que la refonte doit prévoir](ux.md) et le brief de l'étude.

## Les études, dans l'ordre

L'ordre suit l'influence sur l'interface, pas l'ordre de réalisation.

| | Étude | Influence sur l'interface | Besoin |
|---|---|---|---|
| 1 | [Stéréo et mix libre](1-stereo-mix.md) | très forte | indispensable |
| 2 | [More me](2-more-me.md) | forte | indispensable |
| 3 | [Pédale d'expression](3-expression.md) | moyenne | indispensable |
| 4 | [Looper](4-looper.md) | moyenne, sur scène | bienvenu |
| 5 | [Captures IR et NAM](5-captures.md) | faible, un parcours à part | bienvenu, faible priorité |
| 6 | [Banc d'essai et DSL d'effets](6-banc-dsl.md) | presque nulle | atelier |

Ordre de réalisation proposé après les études 1 à 4 :

1. la pédale de volume, qui ne dépend de rien ;
2. le mix par sortie, puis More me, et « plus de moi » au pied ;
3. les réglages d'effet vivants, puis la pédale sur un réglage du preset ; indépendants du mix, ils peuvent passer avant ;
4. la stéréo de la chaîne ;
5. le reste. Le looper n'est pas prévu : une pédale de boucle derrière la carte son suffit ; à rouvrir après le mix.

## Le cadre commun

- **On fait avec ce qu'on a.** L'utilisateur adapte sa configuration à son matériel ; namfoop l'aide à
  en connaître les limites, et lui dit ce qu'il faudrait pour aller plus loin. Aucune fonction ne
  suppose une carte précise.

  | Carte (entrées × sorties) | Fréquence | Repère |
  |---|---|---|
  | 1 × 1 | le minimum | l'instrument, une sortie |
  | 2 × 2 | le cas courant | PreSonus AudioBox iTwo |
  | 4 × 4 | la cible de scène du premier utilisateur | Behringer UMC404HD |
  | davantage | rare | Soundcraft Signature 12 MTK, chez le premier utilisateur |

  **Chaque étude dit ce qu'elle offre à chacune de ces lignes**, y compris « rien ».
- **Un instrument à la fois** porte la chaîne et les presets, mono, un jour stéréo. Les autres entrées
  se mélangent, sans chaîne d'effets. C'est une décision des ateliers UX.
- **La machine modeste est la référence** : tout coût se chiffre pour elle. Le Raspberry Pi 5 n'est pas
  mesuré ; ne pas en déduire un chiffre depuis un PC.
- **Les écoutes sont diverses** : in-ears, bains de pied, casque. Un conseil dit à quoi il s'applique.
- **Une décision d'ADR se rouvre au grand jour** : l'étude nomme l'ADR et propose l'amendement.
- **Le spectacle de juin 2027 se joue avec la version actuelle.** Rien ici ne la fragilise.

## Le lien avec les ateliers UX

Ils vivent sur la branche `docs/atelier-ux`, dans le dossier des spécifications d'écran. Lire au moins
le journal, les objets et la partie « Le mix : lui garder sa place » du squelette
(`git fetch origin docs/atelier-ux`, puis `git show FETCH_HEAD:<chemin>`).

- Reprendre leurs mots : source, sortie, AUX, volume, niveau, capture, menu.
- **Ne pas écrire dans leur dossier** : une étude leur parle par [ux.md](ux.md).
- Une étude ne dessine pas d'écran. Elle dit quels états, objets et gestes l'écran doit accueillir.

## Le déroulé d'une étude

1. **Le besoin** : reprendre le vécu du brief ; trois questions au plus, avec une réponse par défaut.
2. **L'état de l'art** : le principe, les algorithmes connus, les limites physiques.
3. **Les pédaliers** : Quad Cortex, Helix et Helix Stadium, Fractal, Kemper, Boss, Hotone, Anagram.
4. **Les domaines voisins**, nommés dans chaque brief.
5. **namfoop** : ce que le code permet, ce qui bloque, le coût mesuré ou estimé, les ADR touchés.
6. **Trois options** au plus, dont la plus petite qui serve vraiment, et une recommandation.
7. **L'interface** : mettre à jour [ux.md](ux.md).
8. **La suite** : le découpage en stories pressenti, les essais matériels à demander, ce qu'on ne fera pas.

**Livrable** : le document de l'étude, à la place de son brief, trois à cinq pages. Il se lit sur un
téléphone et commence par la recommandation.

## Les preuves

- Chaque affirmation porte son statut : **lu** (avec le lien), **extrait** (vu dans un résultat de
  recherche seulement), **mesuré** (avec la commande) ou **supposé**.
- Une source illisible se dit. Un site bloqué par le réseau se demande à l'utilisateur, hôte par hôte.
- Une seule session à la fois écrit dans ce dossier.
