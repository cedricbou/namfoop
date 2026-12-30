# Journal des ateliers UX

Décisions, raisons et questions ouvertes. Une session neuve commence par le lire, après le
[brief](brief.md).

## Reprendre dans une session neuve

À lire, dans l'ordre : le [brief](brief.md), ce journal, les [objets](2-objets.md), la
[grammaire](3-grammaire.md), le [squelette](4-squelette.md). Le reste au besoin.

Ce que les premières étapes ont appris sur la façon de travailler :

- **Faire manipuler, pas décrire.** Un schéma ou un texte ne suffit pas à l'utilisateur pour juger. Le
  [prototype gris](3-essai.html) l'a permis : des situations à jouer, un verdict par situation, des retours
  à copier. Le reprendre comme base.
- **N'inventer aucun mot**, y compris pour nommer une idée. Prendre celui des musiciens ou des interfaces
  courantes, en français et en anglais.
- **Montrer à quoi sert chaque question** pour l'ensemble de l'application, pas pour un détail.
- **Proposer une réponse par défaut**, trois questions au plus, et des messages lisibles sur un téléphone.
- **Tester à 390 × 660** : ce qui joue, accords compris, doit rester visible menu ouvert.
- **Garder la place des fonctions à venir** : lire la liste des pré-études avant chaque sous-étape, sans les
  concevoir.

Une seule session à la fois écrit dans ce dossier.

## Décisions

| Décision | Raison |
|---|---|
| La logique se juge sur la [carte des parcours et des fonctions](0-parcours.md), pas sur les seuls irritants | l'utilisateur demande de repenser toute l'interface, fonctions futures comprises |
| Le son peut partir au lever du pied | l'utilisateur n'en est pas gêné ; perdre les maintiens lui coûterait bien plus |
| namfoop définit des **commandes** ; chacun choisit les gestes de son pédalier | esprit du projet ; une partie des commandes est critique pour naviguer |
| Étalon : quatre switchs momentanés, sans combinaison. Deuxième cas courant : trois switchs avec combinaisons. Cas à venir : le HAT, trois switchs combinables et quelques boutons rotatifs | choix de l'utilisateur ; toute logique passe par les trois |
| **Proposer une voie sûre, ne jamais bloquer.** Un pédalier à un switch complété par le clavier est permis | faire avec ce qu'on a, comme le dit la [vision](../../vision.md) |
| Les commandes critiques sont posées, et ont toujours un chemin avec les appareils présents | [objets](2-objets.md) § 5 et § 6 |
| Tout se fait au clavier et avec l'étalon à quatre switchs ; trois switchs combinables ne laissent personne de côté. Le tactile et la souris s'y ajoutent librement | choix de l'utilisateur |
| Employer les mots déjà communs aux musiciens et aux sondiers, en français **et** en anglais | choix de l'utilisateur ; [lexique](2-objets.md) § 4 |
| « Preset » et « chaîne » restent ; « son » n'est pas un objet | mots communs du métier |
| Une correction se pose sur une sortie, selon ce qui diffuse ; en concert, à plat | choix de l'utilisateur ; le sondier s'en charge |
| Le même titre dans deux groupes fait deux morceaux indépendants | tempo, breaks, style et sons changent |
| L'ordre d'un groupe change d'un concert à l'autre, parfois juste avant que le batteur compte | cas courant, rapporté par l'utilisateur |
| Un répertoire par groupe porte les morceaux ; une setlist n'est qu'un ordre. Sans setlist, le répertoire fait foi | validé par l'utilisateur ; [objets](2-objets.md) § 3 |
| **IR** est l'objet ; « baffle » dit de quoi elle est l'empreinte | une IR peut aussi venir d'une pièce ou d'un instrument acoustique |
| **AUX** regroupe retours, bains de pied et in-ears quand il faut un seul mot | mot des consoles, donné par l'utilisateur ; évite la confusion avec « retour en arrière » |
| Une sortie est une place : une EQ d'abord, d'autres traitements ensuite | précisé par l'utilisateur |
| Un [prototype gris](3-essai.html) jouable avant l'étape 5, pour comparer les logiques | l'utilisateur ne peut pas les imaginer sur description ; il juge les gestes, pas le dessin |
| Logique retenue : **C, le menu**. Ce qui joue reste à l'écran, le menu change une chose à la fois | [premier essai](3-grammaire.md) § 8 ; reste à confirmer au pied |
| Les mots de l'écran sont ceux que tout le monde connaît : Menu, OK, Annuler, Retour, Fermer, Jouer | les mots inventés ont été la première gêne de l'essai |
| Un menu rangé : accès rapides selon le contexte, dans un ordre fixe, puis tout par familles | [deuxième essai](3-grammaire.md) § 8 |
| Deux chemins : ce qui sert dans l'urgence garde un geste direct, même si le menu le propose aussi | sous stress, l'utilisateur prend l'appui tenu ; au calme, la setlist du menu |
| L'étape 4 se mène en quatre sous-étapes, avec un accord entre chacune | trop de décisions pour un seul accord ; [squelette](4-squelette.md) § 1 |
| L'ordre d'importance : jouer au pied, puis travailler à la maison, puis créer un son | choix de l'utilisateur |
| Le morceau n'est pas le centre de toute l'application | créer un son et importer en masse partent d'ailleurs |
| Cinq contextes, dans cet ordre : Jouer, Presets, Répertoire, Bibliothèque, Réglages | validé après le [prototype](4-contextes.html) ; leur contenu se travaille en 4.3 ; [squelette](4-squelette.md) § 2 |
| « Aller à » reste dans « Plus… » | au pied, changer de contexte doit être rare ; le tactile apporte le confort ; facile à revoir si l'usage le demande |
| Jouer : la vue **Accords**, avec la **frise du morceau toujours visible** | choix de l'utilisateur après l'essai sur l'ordinateur, à affiner à l'usage ; la frise vient de l'écran « Horizon » de l'atelier design ; [squelette](4-squelette.md) § 3 |
| Un geste sans effet s'allume **là où l'on regarde**, sans phrase | demande de l'utilisateur ; [ADR 0015](../../adr/0015-ton-cible-eclat.md) |
| Le prochain morceau visé s'affiche **en jaune, au-dessus du morceau joué** | l'utilisateur confondait les sons, le morceau visé et le morceau joué |
| Mix, retour, pédale d'expression et looper se conçoivent après la refonte, ou avec la configuration pour le mix. D'ici là, **chaque étape vérifie qu'ils pourront s'intégrer**, avec la liste des pré-études | choix de l'utilisateur ; [squelette](4-squelette.md) § 4 |
| **Branchement**, *live setup* en anglais : une installation enregistrée pour une carte | mot choisi par l'utilisateur ; [objets](2-objets.md) § 1 |
| **Un instrument à la fois**, mono, un jour stéréo ; on passe de l'un à l'autre comme aujourd'hui. Les autres entrées se mélangent, sans chaîne d'effets | choix de l'utilisateur, pour ne pas complexifier ; [squelette](4-squelette.md) § 4 |

## Propositions en attente de l'utilisateur

| Proposition | Raison |
|---|---|
| Ajouter au banc d'épreuve « voir le manche et les notes jouables à cet instant du morceau » | une fonction imaginée par l'utilisateur, qui éprouve une vue liée au temps et la place à l'écran |
| Ajouter au banc d'épreuve « le groupe saute ou répète une partie » et « corriger les aigus pour la salle » | deux cas réels que l'[étude du marché](1-marche.md) montre mal résolus |
| Une EQ est un preset d'effet : copié dans une chaîne, relié à une sortie | [objets](2-objets.md) § 3 ; idée de l'utilisateur |
| Au pied, OK vaut pour ce morceau et se range dans « à revoir » | corriger sans crainte, décider de la portée à la maison |
| Faire jouer le prototype à d'autres musiciens avant l'étape 4 | l'étape 6 arrive après dix ateliers, trop tard pour changer la logique |
| namfoop s'ouvre sur Jouer, là où l'on s'était arrêté ; les trois presets de la maison sont choisis d'avance ; pas de contexte « Répéter » | réponses par défaut, sans avis de l'utilisateur ; [squelette](4-squelette.md) § 2 |
| Dans un contexte, ④ ramène à Jouer quand il n'y a rien à remonter | le switch serait sans effet ; plus court que le menu |

## Questions ouvertes

| Question | Vient de |
|---|---|
| Quels ponts avec le logiciel qui gère les pistes et analyse les morceaux ? | [parcours](0-parcours.md) § 1 |
| Que veulent voir d'autres bassistes pendant un concert ? | [marché](1-marche.md) § 10, forum illisible |
| Quelle place pour une chaîne écrite avec une IA ? | écoute, tensions |
| Quel geste du pied libérer pour ce qui manque ? | [`pilotage-au-pied.md`](../pilotage-au-pied.md) § 4 |
| Le boucleur est-il dans un son, ou au-dessus ? | [objets](2-objets.md) § 8 |
| Après un saut dans la setlist, que veut dire « suivant » ? | [objets](2-objets.md) § 3 |
| Le menu se ferme-t-il seul sur scène ? Quelles lignes en premier, selon le contexte ? Où ranger le recalage sur une section et le boucleur ? | [grammaire](3-grammaire.md) § 7 |
| Que montrer sur 600 pixels de haut, lu à 2 m ? | brief, § 3 |
| Quitte-t-on souvent Jouer au pied, et pour quoi ? Si c'est toujours pour la même chose, elle manque peut-être au menu de Jouer | essai des contextes ; [squelette](4-squelette.md) § 2 |
| Le menu qui se ferme seul après six secondes, le tempo gardé sur ④ : est-ce bon à l'usage ? | réponses par défaut ; [squelette](4-squelette.md) § 3 |
| Le refrain qui arrive pendant un réglage : jugé debout, au pied, basse en main ? | l'utilisateur a essayé sur l'ordinateur, sans préciser s'il jouait au pied |
