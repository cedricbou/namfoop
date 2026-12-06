# Cadrage · piloter namfoop au pied

Matériel de travail du cadrage de l'issue 476. Ce dossier vit sur la branche
`cadrage/476-pilotage-au-pied` et ne se fusionne pas tel quel : ce qui est décidé rejoint `docs/design/`
(spécification et maquette retenue) et `docs/adr/` (décisions) par des issues ordinaires. Les règles de
`docs/style-doc.md` ne s'appliquent pas ici, c'est pourquoi le dossier est hors de `docs/`.

## Ce qui fait foi

| Quoi | Où | Statut |
|---|---|---|
| Les décisions | l'issue 476, rubrique « Décisions déjà prises » | à jour |
| Les commandes, et comment on les actionne au clavier, au pied, par les outils | `commandes.md` | fait foi pour la phase 3 ; le vocabulaire (surface, commande, geste, liaison) en tête |
| Le changement de morceau au pied | `maquettes/changer-de-morceau.html` | maquette retenue, réglages par défaut = décisions |
| La couche d'outils et le retour au jeu | `maquettes/outils-et-retour.html` | maquette retenue, réglages par défaut = décisions |
| La surface Question, et le sort des réglages non enregistrés | `maquettes/question.html` | maquette retenue, réglages par défaut = décisions |
| Les listes au pied : Bibliothèque, banque, Set | `maquettes/listes.html` | maquette retenue, réglages par défaut = décisions ; fait foi pour ③ ④ : ④ tap tempo, 3 tenu accordeur (les maquettes 1 à 4 montrent encore l'accordeur sous ④) |
| Les quatre switchs et une banque (menu, pilotage, incidents) | `maquettes/quatre-switchs.html` | première maquette ; dépassée par les deux suivantes |
| L'état de l'art | `recherches/Pilotage des multi effets du marché.md` | synthèse ; les notes par famille sont dans le dossier du même nom |
| Le changement de morceau sur le marché | `recherches/Changer de morceau au pied/` | deux notes |
| Les couches d'outils et le retour au jeu sur le marché | `recherches/Menu de scène et retour au jeu/` | une note |
| La surface Question : non enregistré, confirmations, conventions | `recherches/Surface question/` | deux notes |
| Les longues listes au pied (presets, modèles, IR) sur le marché | `recherches/Listes au pied/` | une note |
| Le point de départ | `contexte-cadrage-pilotage.md` | pré-cadrage hors dépôt, constats vérifiés depuis |

Les maquettes s'ouvrent dans un navigateur, sans connexion. Les touches 1 à 4 font appui et relâcher
comme un pied. Le set, les sons et les textes sont fictifs ; leur JavaScript n'est pas à reprendre.

## Sources et droits

Les notes de recherche citent des manuels, des pages d'aide, des forums et des tests publiés par des
tiers. Chaque fait porte l'adresse de sa source. Les extraits sont courts, au titre du droit de courte
citation, et aucun document n'est reproduit en entier. Les marques citées (Fractal Audio, Neural DSP,
Line 6, Kemper, Boss, Strymon, Hotone, Elektron, Eventide, Empress, MOD Audio, Morningstar, RJM,
Disaster Area, Pirate MIDI, Paint Audio, et les autres) appartiennent à leurs propriétaires et ne
sont nommées que pour désigner leurs produits. Les notes ont été rédigées avec l'aide d'un assistant
et peuvent contenir des erreurs : ce qui compte pour une décision a été relu, le reste est matière
première.
