# Ce que la refonte doit prévoir

Ce que les futures fonctions demandent à l'interface, à garder sous les yeux pendant qu'on la conçoit.
Il s'agit de **ne pas fermer de porte**, pas de dessiner ces fonctions maintenant.

Chaque ligne porte un statut : **posé** (décidé par l'utilisateur ou les ateliers), **besoin**
(rapporté par l'utilisateur, forme ouverte), **étudié** (recommandé par l'étude citée, à valider par
l'utilisateur), **supposé** (à confirmer par l'étude citée).

## Le mix : à retenir dès le squelette

Tiré de l'[étude 1](1-stereo-mix.md). Huit points qui coûteraient cher à rattraper :

1. **On part de la sortie.** Le contexte Mix a une page par sortie, une ligne par source. Une paire stéréo
   compte pour une seule page ou une seule ligne. Pas de grille.
2. **Aucun écran ne dit « la sortie » ou « le niveau de sortie » au singulier** : un vumètre, une alerte, un
   muet ou une EQ nomme la sortie concernée.
3. **Trois niveaux à ne pas confondre**, chacun avec sa portée écrite : volume du preset (partout où il
   joue), volume du son dans le morceau (ce morceau), niveau dans le mix (cette sortie).
4. **Le mix se règle sans quitter Jouer** par une ligne du menu, et **s'enregistre comme un preset**, avec les
   mêmes gestes et la même marque « modifié ». L'écran dit toujours **lequel des deux** est modifié et ce
   qu'on enregistre : le preset, ou le mix.
5. **Réglages dit quelle prise est quoi, seule ou en paire ; Mix dose.** Une prise non branchée n'apparaît
   pas dans Mix.
6. **La chaîne peut être stéréo dès l'entrée, ou se dédoubler en cours de route** : prévoir la place d'une
   marque mono, stéréo ou « × 2 » sur un bloc, et d'un trait simple qui devient double.
7. **Avec une seule sortie et une seule entrée, Mix tient en une page de trois lignes** : ma basse, ma basse
   directe, le clic. Rien ne parle de paire ni de balance.
8. **L'instrument n'est pas toujours une basse, ni toujours mono** : un clavier stéréo a sa chaîne et ses
   presets. Vumètre d'entrée, calibration et accordeur ne supposent pas une seule prise.

## Mes oreilles : à retenir dès le squelette

Tiré de l'[étude 2](2-more-me.md). Six points :

1. **Une sortie a ses propres réglages de son**, en plus de son mix : une tranche, un plafond, et pour ma basse un
   blend entre le son traité (*wet*) et le DI. L'écran dit « mes ears », jamais « mon son » : la façade ne change pas.
2. **Chaque entrée et chaque sortie a une tranche**, comme sur une console : coupe-bas, gate (entrées seulement), EQ,
   compresseur. Toujours les mêmes réglages, dans le même ordre, éteints au départ. Ce n'est pas une chaîne.
3. **« Moi devant » est la fonction phare.** Le geste qui fixe la référence, « ce mix me va » ou autre, se choisira à la
   conception, après une étude du marché. Garder la place d'un état marche ou arrêt, d'une intensité, et d'une trace
   discrète qui dit si namfoop agit ou attend. Bouger un niveau à la main reste toujours possible.
4. **Aucun mot ne promet la sécurité.** On écrit « plafond » et « 3 dB de plus qu'au début », jamais « sans danger ».
5. **Un modèle de branchement porte un guide** : les câbles, la phrase à dire au sondier, quoi faire si namfoop
   s'arrête. Il se relit à l'installation, pas sur scène.
6. **Le cas normal est un seul retour mélangé.** L'écran dit alors ce que namfoop baisse, « retour −4 dB, surtout les
   médiums », sans prétendre savoir quel instrument déborde. Recevoir un instrument à part est un bonus, proposé au
   branchement ; sa source porte alors son nom.

## La pédale d'expression : à retenir dès le squelette

Tiré de l'[étude 3](3-expression.md). Cinq points :

1. **Bouger la pédale ne marque jamais « modifié ».** Changer ce qu'elle tient, son talon ou sa pointe marque le preset
   **ou** le mix, selon ce qu'elle vise : l'écran dit lequel.
2. **Un réglage tenu a deux valeurs à montrer** : celle qu'on entend, et celle qui est enregistrée.
3. **L'écran nomme ce que la pédale tient** : « Pédale : volume de ma basse ». Un preset peut la prendre, pour un ou plusieurs
   réglages ; elle revient ensuite au réglage commun.
4. **Trois états** : elle tient un réglage, elle n'a encore rien envoyé, ou on l'ignore. Les deux derniers se voient, sans alerte.
5. **Se déclarer en bougeant** : « Balance ta pédale du talon à la pointe ». Ni numéro ni courbe à saisir. Cela se fait dans
   Réglages ; choisir ce qu'elle tient se fait sur la ligne du réglage.

## Le looper : à retenir dès le squelette

Tiré de l'[étude 4](4-looper.md), qui conseille de **ne pas le développer pour l'instant**. Il s'agit de garder sa place. Cinq points, dont le premier compte pour toute l'interface :

1. **Une page peut prendre les switchs, et y supprimer les maintiens.** Un switch qui porte un maintien part au lever : pour une boucle,
   c'est environ 180 ms de trou. La refonte garde donc la possibilité d'une page où ① et ② **partent à l'appui**, sans maintien,
   sans double appui et sans combinaison sur ①. Les switchs de Jouer, eux, ne changent pas.
2. **Le looper est au-dessus des sons**, ni dans une chaîne ni dans un preset. C'est une source du mix.
3. **Une ligne « Looper » dans le menu** ouvre sa page, qui ne se ferme pas seule : ① enregistrer, fermer la boucle, puis superposer, ② jouer et
   arrêter, ③ son suivant, 3 tenu annuler la couche, ④ retour à Jouer, 4 tenu le menu.
4. **Une boucle qui tourne se voit partout**, sur la ligne des états de Jouer et pendant l'accordeur, sans prendre la place d'une alerte.
5. **Changer de son ne l'arrête pas ; changer de morceau l'éteint**, d'où que vienne le changement.

## Structure

| À prévoir | Statut | Étude |
|---|---|---|
| Un sixième contexte, le mix, peut entrer sans rien déplacer | posé | 1 |
| Une sortie peut recevoir plusieurs sources | posé | 1 |
| Une source ou une sortie peut être une paire stéréo | posé | 1 |
| Le mix appartient à la sortie : changer de son ou de morceau ne le bouge pas | posé | 1 |
| **Ma basse dans mes oreilles n'est pas forcément celle de la façade** : même preset, autre EQ, et un blend entre le son traité et le DI ; réglé avec le branchement | posé | 2 |
| Une tranche de base sculpte chaque entrée et chaque sortie, sans la complexité d'une chaîne d'effets | posé | 2 |
| Le cas 1 × 1 ou 2 × 2 ne montre aucune complexité de mix inutile | besoin | 1 |
| Un endroit dit ce que la carte permet, et ce qu'il faudrait pour aller plus loin | besoin | 1 |
| Ce manque se dit **au moment où l'on essaie**, avec le compte et une solution de repli : « Une façade stéréo et un retour demandent 3 sorties. Ta carte en a 2. » | étudié | 1 |
| Mono ou stéréo se déclare une fois, au branchement ; la chaîne et le mix s'adaptent seuls | étudié | 1 |
| Un instrument peut être une paire stéréo, avec sa chaîne et ses presets | besoin | 1 |
| La chaîne est stéréo dès l'entrée, ou à partir du premier effet stéréo ; une capture peut servir les deux côtés (× 2) ou une seule fois en mono, et cela se voit | étudié | 1 |
| **La charge s'explique** : quels blocs la prennent, ce que donnera un changement de son, et comment alléger. namfoop prévient, ne refuse rien, ne coupe rien seul | besoin | 1 |
| Un effet a une version mono et une version stéréo : on passe de l'une à l'autre en gardant ses réglages | étudié | 1 |
| Une source porte un nom, un niveau, un muet, et une balance **seulement** si la sortie est une paire | étudié | 1 |
| Le mix s'enregistre comme un preset : « modifié », enregistrer, revenir à l'enregistré ; un mix modifié survit au changement de preset ou de morceau | posé | 1 |
| Les prises, les paires et le mix se règlent dans namfoop, sans assistant à part ; « façade et in-ears » est le premier scénario à servir | posé | 1 |
| Une carte peut garder plusieurs **branchements** (*live setups* en anglais ; « Maison », « Concert »), créés à partir de **modèles** ; seuls ceux que la carte permet sont proposés | posé | 1 |
| Un seul branchement : l'écran n'en parle pas ; en changer se fait hors du jeu | étudié | 1 |
| Une autre carte arrive avec ses propres branchements : l'écran dit lequel est en service | étudié | 1 |
| Le clic est une source comme une autre, mais aucune sortie ne le reçoit sans qu'on l'ait demandé | posé | 1 |

## En jouant

| À prévoir | Statut | Étude |
|---|---|---|
| « Volume de ma basse (AUX) » a sa place dans le menu de Jouer | posé | 2 |
| Cette ligne vise la sortie déclarée comme AUX ; sans AUX elle n'apparaît pas, avec plusieurs elle nomme celle qu'elle règle | étudié | 1 |
| Chaque sortie a son vumètre et son alerte de plafond ; l'écran de scène ne montre que celles qui posent problème | étudié | 1 |
| Écouter en mono un son stéréo, pour vérifier ce que donnera une façade mono : un geste de réglage, pas de scène | étudié | 1 |
| Accordeur, coupure et alertes disent ce qu'ils touchent : ma basse, ou toute la sortie | posé | 2 |
| Une source qui sature, disparaît ou change brusquement de niveau se voit, et se distingue de ma basse ; trop forte, elle est ramenée ; trop faible, un peu relevée ; disparue, signalée | posé | 2 |
| Le son monte doucement au démarrage et au retour de la carte : l'écran le montre, pour qu'on ne monte pas l'ampli casque pendant ce temps | étudié | 2 |
| Couper d'un geste tout ce qui arrive dans mes oreilles, sans toucher à la façade | étudié | 2 |
| Une pédale reste attachée à une place, menu ouvert ou fermé ; dans un preset, elle peut en tenir plusieurs | posé | 3 |
| Elle a une valeur talon et une valeur pointe : sur ce que la pédale tient, la ligne propose ces deux valeurs au lieu de − + | étudié | 3 |
| Un réglage tenu par une pédale porte une marque, et sa valeur bouge seule ; l'écran suit, il ne commande pas | étudié | 3 |
| « Ignorer la pédale » a sa ligne dans le menu de Jouer : toutes les valeurs enregistrées reviennent | étudié | 3 |
| Le looper est au-dessus des sons : une boucle continue au changement de son, et s'éteint au changement de morceau | étudié | 4 |
| Le looper a un état toujours visible : vide, enregistre, joue, arrêté ; avec la durée ou le nombre de mesures | étudié | 4 |
| **Une commande jouée en rythme, qui s'entend aussitôt, part à l'appui** : sa page ne lui donne ni maintien, ni double appui | étudié | 4 |
| Sa page se joue à quatre switchs, à trois combinables, ou au clavier seul ; un pédalier plus grand déclenche ses commandes sans l'ouvrir | étudié | 4 |
| Le son suivant du morceau se joue depuis la page du looper, sans en sortir | étudié | 4 |
| L'écran dit si la boucle est libre ou calée sur l'horloge, et si elle ne l'est plus | étudié, pour plus tard | 4 |

## Les parcours à part

| À prévoir | Statut | Étude |
|---|---|---|
| Un assistant plein écran peut prendre la carte et arrêter le jeu, comme la calibration | supposé | 5 |
| Un long calcul montre son avancement et n'empêche jamais de jouer sans le dire | supposé | 5 |
