# Étude 2 · More me

**La question.** Comment un musicien s'entend-il bien, longtemps et sans danger, en recevant le mix de la
console et en y ajoutant lui-même sa basse ? S'appuie sur l'[étude 1](1-stereo-mix.md).

## Le vécu

Le premier utilisateur joue **toujours en in-ear**, dans un milieu amateur, le plus souvent sans
ingénieur du son. Son matériel : un ampli casque RockBoard HA1, des écouteurs Shure ou Aful. D'autres
écoutent sur des bains de pied : l'étude les couvre aussi.

| Situation | Ce qu'il reçoit | Ce qu'il veut |
|---|---|---|
| **A. Le groupe est en ears**, il a la main sur son mix | le mix, **sans sa basse** | ajouter sa basse depuis namfoop |
| **B. Le groupe joue sans ears**, peu de sonorisation | un AUX de la console, et un ou deux micros d'ambiance pour la batterie et les amplis | tout mélanger dans namfoop ; sa basse va à la console, mais pas dans cet AUX |
| **C. Le retour est partagé** : sa basse y reste | le mix, **avec sa basse** | privilégier celle de namfoop, atténuer l'autre, régler phase et retard |

Les gênes rapportées :

- sa basse arrive très compressée, égalisée pour les caissons, dans un grave que des ears ne rendent pas ;
- un gain changé à la console fait saturer ou disparaître son retour ;
- la basse se perd dans le mix ;
- un effet de peigne avec les haut-parleurs de scène.

Ce qu'il demande : **choisir le son de basse qu'il entend**, garder sa dynamique, lui faire une place dans
le mix, et entendre ses effets pleinement, en retrait ou pas du tout.

## Ce qu'on sait

- **Deux copies décalées se creusent.** À niveau égal et même polarité, le premier creux tombe à
  1 / (2 × retard) : pour les 5,1 ms d'aller-retour mesurés sur la Signature 12 MTK
  (`crates/audio-io/CLAUDE.md`), **près de 98 Hz, en plein dans la basse**. Le cas C est donc physique,
  pas un réglage de confort. Le vrai retard dépend du trajet dans la console.
- **On ne peut pas retirer proprement une basse déjà mélangée** quand la console l'a compressée et
  égalisée **[supposé, à étayer]** : dire ce qu'apportent phase, retard et EQ, et ce qu'ils ne font pas.
- **Retarder sa propre basse** l'aligne, mais ajoute la latence qu'on cherche à éviter.
- **Le mix traverse namfoop** : si namfoop s'arrête, le musicien n'a plus de retour.
- Une story existe pour un micro chant traité dans les retours : même mécanisme, à relier.

## À trancher

1. La version la plus simple, sur une carte **2 × 2** : basse et AUX mono en entrée, ears et console en
   sortie. Suffit-elle à la situation A ?
2. Deux sons de ma basse, façade et oreilles : un dosage direct / traité et une EQ par sortie, ou plus ?
3. Quels traitements sur le mix entrant pour faire de la place : une EQ, un léger effacement quand je
   joue ? Lesquels fatiguent ?
4. Comment encaisser un gain changé à la console sans pompage ni surprise ?
5. **La sécurité des oreilles** : plafond, montée progressive, comportement au démarrage, au
   débranchement et à l'arrêt. namfoop ne connaît pas le niveau réel dans l'oreille : que peut-il
   promettre honnêtement ?
6. La parade si namfoop s'arrête : un branchement conseillé, le monitoring direct de la carte ?
7. Un guide de branchement par situation, que l'interface puisse montrer.

## Où regarder

- **« More me »** : les appareils qui ajoutent soi-même au mix reçu, les mixeurs personnels de scène, les
  applications de mix par musicien des consoles numériques.
- **Pédaliers** : Helix Stadium et ses EQ par sortie, entrées auxiliaires et retours de Quad Cortex, Boss
  et Kemper.
- **Technique** : masquage fréquentiel, courbes d'égale sonie, effet d'occlusion, exposition sonore et
  recommandations de santé (citer les sources d'origine), limiteurs, micros d'ambiance et leur retard.
- **Usages** : forums de bassistes et de sondiers amateurs, avec le poids de chaque avis.
