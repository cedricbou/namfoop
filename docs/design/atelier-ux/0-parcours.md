# Étape 0 · Les parcours et les fonctions

La carte de tout ce que la fenêtre doit accueillir. Elle sert de liste de contrôle : une logique qui
laisse un parcours ou une fonction de côté est refusée.

Sources : le guide, les commandes, l'oracle des gestes, le carnet d'idées et les épiques du projet,
et l'[écoute](0-ecoute.md). L'ordre d'importance vient de celui qui joue ; les autres fréquences sont
**supposées**.

## 1. Les parcours

| | Parcours | Il part de… | Il est réussi quand… | Fréquence |
|---|---|---|---|---|
| **A** | **Créer un son** | une chaîne : vide, écrite par une IA, ou un son proche | le son plaît, il est enregistré, on sait le retrouver | souvent |
| **B** | **Faire entrer des sons** | une pile de fichiers | tout est rangé, vérifié, avec un baffle conseillé, prêt à essayer | rare, mais long |
| **C** | **Préparer un concert** | une liste de morceaux | chaque morceau a ses sons, son tempo, son texte | avant chaque date |
| **D** | **Répéter en groupe** | le morceau joué | on a joué, et ce qui n'allait pas est corrigé ou noté | chaque semaine |
| **E** | **Jouer un concert au pied** | la set list | on n'a pensé qu'à la musique | à chaque date |
| **F** | **Jouer piloté** par un séquenceur | le séquenceur | tout suit, et l'on peut reprendre la main | à chaque spectacle |
| **G** | **Installer et brancher** | du matériel | on joue au bon niveau, le pédalier répond | rare, parfois juste avant de jouer |
| **H** | **Travailler à la maison** | l'instrument branché, en son direct | on a joué tout de suite, et la texture vient quand on la veut | souvent |
| **I** | **Mettre à l'abri, changer de machine** | toute la bibliothèque | rien n'est perdu, l'autre machine est prête | rare |

**Aucun objet n'est au centre de tout.** A part d'une chaîne, B d'une pile de fichiers, C d'une liste,
D et E d'un instant, G d'un appareil. Une logique qui impose un seul point de départ gêne les autres.

### L'ordre d'importance

1. **Jouer au pied**, en concert comme en répétition de groupe (E, D, et F pour le spectacle).
2. **Travailler à la maison** (H), dans les limites ci-dessous.
3. **Créer ou ajuster un son** (A).

**Rare ne veut pas dire petit.** L'import et la calibration des captures (B) arrivent quand on achète
ou cherche un nouveau son ; on y passe alors longtemps, puis on n'y revient pas. C'est un vrai plan de
travail, qui reste discret le reste du temps.

### La limite de namfoop à la maison

Les pistes d'accompagnement, leur lecture et l'analyse des morceaux vivent dans un autre logiciel de
l'utilisateur, qui fait bien ce travail. namfoop donne le son. Des **ponts** entre les deux sont
souhaités, et restent à définir : le morceau, avec sa structure, ses accords et son tempo, est le
candidat évident **[supposé]**.

## 2. Les passages d'un parcours à l'autre

La plupart des irritants racontés pendant l'écoute se trouvent sur un passage, pas dans un écran.

| Passage | Ce qui coince |
|---|---|
| D → A : une correction entendue en répétition | rien ne la note, elle s'oublie |
| D → D : prendre le son d'un autre morceau | il faut quitter son morceau, donc ses accords |
| A → E : un son réglé à la maison, joué dans une sono | les aigus changent, sur tous les sons |
| C → E : une note préparée, à lire en jouant | elle sort de l'écran sans prévenir |
| IA → A : une chaîne écrite ailleurs | elle passe par des fichiers |
| A → C : modifier un son utilisé par plusieurs morceaux | il change partout où il est joué |
| H → A : du son direct à une texture | à la maison, on part sans effet, puis on choisit ou on ajuste une chaîne |
| autre logiciel → C, D, H : un morceau analysé ailleurs | seul le fichier du morceau fait le lien |
| G → tout : une carte ou un pédalier nouveau | il faut quitter `browse` pour une autre commande |

## 3. Les fonctions, par famille

« Existe » : disponible, à l'écran ou en ligne de commande. « Prévu » : une épique ou une story est
ouverte. « Imaginé » : le carnet d'idées, le brief ou l'écoute.

| Famille | Existe | Prévu | Imaginé | Parcours |
|---|---|---|---|---|
| **Bibliothèque** | importer en masse, revoir, filtrer, écouter au banc, comparer A/B, spectre et bandes, IR conseillées, mélange d'IR, corriger une fiche | conseils pour les captures de pédale | chaîne écrite par une IA | B, A |
| **Chaîne** | blocs, réglages, parallèle de 2 à 4 branches, crossover, couper, solo, avec / sans effets, vumètres | crossover avec des parallèles, niveau de sortie du parallèle, entendre un réglage en le tournant | bascule A/B au pied, branche vers une autre sortie | A |
| **Effets** | gate, compresseur, EQ et filtres, chorus, delay, réverbe | plusieurs couleurs par effet, saturations réglables, calage sur le tempo, synthé basse | boucleur | A |
| **Presets** | enregistrer, banque, brouillon gardé, revenir à l'enregistré, volume | — | annuler, versions, emprunter un son, « à revoir » | A, C, D |
| **Set** | morceaux, sons, volume par morceau, tempo, Program Change, choix du set | son par section, ajout depuis un prompteur | — | C, E, F |
| **Prompteur** | paroles, accords, grilles, sections, cues, battue | lecture de loin | notes toujours visibles, gammes, manche | D, E, H |
| **Jeu** | sons et morceaux au pied, morceau visé, outils, accordeur, tap, clic | pédale d'expression | six switchs | D, E |
| **MIDI** | suivre un séquenceur, canaux, gabarits, fiche pour le groupe | annoncer ses changements au groupe | Open Sound Control | F, G |
| **Matériel et niveaux** | carte, entrées, sorties, instruments, calibration, latence, charge | accompagnement du premier lancement | correction par lieu, deux instruments à la fois | G |
| **Retours** | son traité, son direct, micro brut et clic vers chaque sortie | micro traité | mixer ses retours | G, E |
| **Machine** | export et import de la bibliothèque | démarrage seul sur le Pi, mise à jour | sauvegarde complète, pilotage à distance | I, G |

## 4. Ce que la logique doit réussir

1. **Chaque parcours a son point de départ naturel**, atteint sans détour.
2. **Chaque passage du § 2 se fait sans perdre sa place** : on revient là où l'on était.
3. **Ce qui sert rarement ne gêne pas ce qui sert souvent.**
4. **Une fonction prévue ou imaginée du § 3 a déjà une place évidente**, avant d'être dessinée.
5. **Le même geste vaut dans tous les parcours**, même quand l'objet change.
