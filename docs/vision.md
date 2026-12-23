# Vision de namfoop

Pour qui namfoop existe, ce qu'il promet, et ce qui sert à trancher quand deux idées se
concurrencent.

## La vision

**Un son de scène ne devrait pas dépendre du prix de ton matériel.**

Un ordinateur qui dort dans un placard a assez de puissance pour faire tourner des amplis capturés
par réseau de neurones. Une petite carte son suffit pour y brancher un instrument. Ce qui manque, c'est
le logiciel qui fait de cet ensemble un instrument : prêt vite, joué au pied, et digne de confiance
devant un public.

namfoop est ce logiciel. Tu commences avec ce que tu as, et ton installation grandit avec toi sans
que tu refasses tes sons.

## D'où il vient

namfoop est né du besoin d'un bassiste qui joue dans plusieurs groupes et dans un spectacle où la
musique, la lumière et la vidéo s'enchaînent en MIDI. Il lui fallait un son par morceau, une basse
présente grâce à une part de signal laissée sans effet, sa set list et son aide-mémoire sous les
yeux, et le même outil pour travailler à la maison.

Les pédaliers qui savent faire tout cela coûtent cher. Un portable et une carte son, eux, étaient
déjà là. namfoop part de ce constat et reste fidèle à cet usage : **il sert d'abord à jouer de vrais
concerts.**

## L'ambition

**Un logiciel libre, ouvert à tous et accueillant.** Il n'est pas à vendre, et il ne cherche pas le
plus grand nombre. Il est réussi quand :

- il tient un spectacle entier sans qu'on pense à lui ;
- celui qui tombe dessus a envie de l'essayer, et y arrive sans aide ;
- celui qui l'adopte y retrouve ses groupes, ses sons et ses morceaux, à la maison comme sur scène.

## Pour qui

**Le musicien qui joue en groupe et rêve d'un Quad Cortex, d'un Helix Stadium, d'un Fractal ou d'un
Anagram, sans en avoir le budget.** Il lui faut des chaînes d'effets, des presets, une set list et un
pédalier, pas seulement un bon son d'ampli. Il a un ordinateur et une carte son, ou presque.

**Basse, guitare, et tout ce qui se branche.** Le socle est le même pour tous les instruments. La
basse est le premier terrain : les pédaliers y sont moins fournis, et c'est l'instrument sur lequel
namfoop se joue et se juge. Chaque instrument a droit à ses sons de départ et à ses conseils.

**Pas pour** qui cherche seulement à jouer une capture NAM, ou veut un appareil fini à sortir de sa
boîte : un pédalier du commerce le servira mieux.

## Ce qui le distingue

**Un pédalier virtuel pense en effets ; namfoop pense en concert.**

- **Le morceau est au centre.** La set list porte les sons, le tempo et les paroles de chaque
  morceau, et tout se conduit au pied.
- **Il s'intègre au spectacle.** Un séquenceur peut appeler en MIDI le morceau et le son, et donner
  le tempo ; sans MIDI, le même set se joue au pied.
- **Le son direct reste là.** Une branche sans effet se mélange au son traité, pour garder l'attaque
  et le grave.
- **Un seul logiciel.** Le moteur, les effets, la set list, le prompteur et l'accordeur sont faits
  ensemble : rien à assembler, pas de plugin qui lâche en plein morceau.
- **Le son arrive au bon niveau.** Chaque instrument est calibré sur chaque carte, et les sons
  s'alignent entre eux.
- **La tenue sur scène se mesure.** Latence, charge et décrochages se lisent sur ta machine.

## La promesse

1. **Avec ce que tu as.** Un ordinateur, une carte son avec une entrée instrument, une sortie vers
   l'ampli ou la console.
2. **Tu peux monter sur scène avec.** Le son ne se coupe pas, les changements se font au pied,
   l'écran se lit de loin.
3. **Des chiffres, pas des adjectifs.** La latence et la charge se mesurent sur ta machine, et les
   configurations conseillées ont été essayées.
4. **Tes sons t'appartiennent.** Des fichiers lisibles, un logiciel libre, une bibliothèque qui
   passe d'une machine à l'autre.

## Le chemin de l'utilisateur

| Étape | Ce qu'il ajoute | Ce qu'il y gagne |
|---|---|---|
| **Essayer** | rien : son ordinateur, sa carte son | jouer ses premiers sons à la maison |
| **Répéter** | un pédalier MIDI | changer de son sans lâcher l'instrument |
| **Jouer** | un écran déporté | sa set list et ses paroles sous les yeux |
| **Alléger** | un Raspberry Pi | laisser l'ordinateur à la maison |
| **Intégrer** | un HAT audio pour le Pi | un seul boîtier, une latence plus courte, des switchs en option |

Chaque étape est facultative, et chacune garde les sons, les presets et les sets de la précédente.

## Ce que l'interface doit faire sentir

namfoop est **une vraie fenêtre**, pas un terminal ni une page web. Elle se juge sur ces points :

- **« C'est un instrument. »** Au premier regard, on voit un appareil de scène, pas un outil
  d'informaticien.
- **Un son tout de suite.** Le premier lancement demande la langue, l'instrument et la carte son,
  puis fait jouer un son prêt. Rien d'autre n'est obligatoire.
- **Deux moments, deux visages.** À la maison, on explore et on règle : la chaîne se voit et se
  manipule. Sur scène, il ne reste que le morceau, le son joué, ce qui vient, les paroles et les
  alertes.
- **Lisible debout, à deux mètres.** L'écran de scène vaut pour un vieux portable de 15 pouces
  comme pour un petit écran déporté.
- **Quatre façons de jouer, un seul langage.** Pied, clavier, souris et doigt déclenchent les mêmes
  gestes et reçoivent la même réponse à l'écran. Un concert entier se conduit sans toucher
  l'ordinateur.
- **Le concert se prépare aussi bien qu'il se joue.** Monter la set list est un moment central, au
  même rang que régler un son.
- **Le même écran pour toutes les langues et tous les instruments.** Aucun texte n'est figé dans
  une image, et les mots tiennent quand ils s'allongent.
- **L'image ne vole jamais le son.** Pas d'animation gratuite : sur la machine modeste, l'affichage
  passe après l'audio.

## Les principes qui tranchent

- **La fiabilité passe avant la fonction.** Un effet de plus ne vaut pas un craquement.
- **La machine modeste est la référence.** Ce qui ne tient pas sur le vieux portable d'essai n'est
  pas fini.
- **Le premier son passe avant le centième réglage.** Ce qui raccourcit le trajet entre
  l'installation et la première note est prioritaire.
- **On annonce ce qu'on a mesuré.** Une carte est « compatible » quand elle a été essayée, avec sa
  latence et son réglage.
- **Le matériel est une option, jamais un ticket d'entrée.**

## Ce que namfoop n'est pas

Un hôte de plugins, un studio d'enregistrement, un catalogue d'effets qui court après celui de
Fractal, ni un clone de Quad Cortex.

## Le pitch

**En une phrase.** namfoop transforme l'ordinateur et la carte son que tu as déjà en multi-effet pour la
scène.

**En trente secondes.** Les modeleurs haut de gamme ont changé la vie des musiciens : leurs amplis,
leurs effets et tout leur concert dans un seul appareil. Mais il faut souvent y mettre plus de mille
euros. Or tu as sans doute déjà l'essentiel chez toi : un ordinateur et une carte son. namfoop en
fait un multi-effet de scène : des amplis capturés par réseau de neurones, des chaînes d'effets, ta
set list avec les paroles, et tout au pied. Un seul logiciel, libre, avec environ 5 ms de latence
mesurées sur une carte son grand public. Tu commences ce soir avec ce que tu as ; le pédalier,
l'écran et le Raspberry Pi viendront si tu en as envie.

**Pour la page du dépôt.**

> **Ton vieux portable est un multi-effet de scène.**
> Branche ta basse ou ta guitare, charge tes amplis NAM, joue ton set au pied. Libre, environ 5 ms de latence.
