# Charte graphique de namfoop

Le logo, les couleurs, les polices et le ton de la nouvelle identité. Elle se voit dans [`7-charte.html`](7-charte.html) ;
le chemin qui y mène est dans [`7-identite.md`](7-identite.md). **[`charte.md`](../../identite/charte.md) reste en
vigueur** jusqu'à l'installation de celle-ci dans le projet ; l'utilisateur l'a validée.

## 1. L'essence

**Profiter d'un multi-effets moderne avec ce que tu as déjà, jusque sur scène.** Un ordinateur et une carte son
suffisent. namfoop se partage, fait resservir du matériel qui dort, et reste taillé pour le concert. L'émotion à laisser est celle de l'instant juste avant le premier morceau.

L'identité ne doit jamais faire dire « minitel », « AS400 » ni « années 80 ».

**L'accroche**, à voir dans [`7-accroches.html`](7-accroches.html) :

| Langue | Accroche | Ligne du dessous |
|---|---|---|
| Français, choisie par l'utilisateur | **Il dormait dans un tiroir. Ce soir, il joue.** | namfoop fait de l'ordinateur et de la carte son que tu as déjà un multi-effets de scène, amplis compris. Logiciel libre. |
| Anglais, conseillée, à valider | **Asleep in a drawer. Live tonight.** | namfoop turns the computer and audio interface you already own into a stage-ready amp modeler and multi-effects. Free and open source. |

L'accroche ne nomme pas l'appareil : elle ne s'emploie jamais sans sa ligne du dessous, sauf sur un objet.

**Le nom de la chose.** En français, « multi-effets », avec un « s » : le mot des magasins et des forums (Thomann,
Audiofanzine), même pour un Helix. En anglais, « amp modeler » et « multi-effects » ensemble : la presse emploie les
deux pour les mêmes appareils (Guitar World, MusicRadar). « Modéliseur » et « simulateur d'ampli » ne disent que l'ampli ;
« pédalier » peut se confondre avec le pédalier MIDI.

La phrase d'explication cite l'ordinateur et la carte son. Le Raspberry Pi n'y entre que quand il est pris en charge.

## 2. Le logo

Le « n » est une arche, comme l'ouverture d'une scène ; un astre s'y lève. Les images sont dans [`7-logo/`](7-logo/).

| Fichier | Où s'en servir |
|---|---|
| `mot-sombre.svg`, `signe-sombre.svg` | nuit violette, ou le ciel du logo |
| `mot-clair.svg`, `signe-clair.svg` | fond clair |
| `mot-creme.svg`, `signe-creme.svg` | fond de couleur imposé, bleu compris |
| `mot-noir.svg`, `mot-blanc.svg`, `signe-noir.svg`, `signe-blanc.svg` | gravure, tampon, impression à une encre |
| `icone.svg` | lanceur, profil, à partir de 64 pixels |
| `icone-petite.svg` | 32 et 16 pixels |
| `banniere.svg` | haut de la page du dépôt |
| `astre-*.svg` | les douze astres, sur fond sombre |

- **Zone libre** : la hauteur du « n », tout autour.
- **Taille minimale du mot** : 100 pixels, ou 25 mm imprimé **[supposé]**, à vérifier sur un vrai tirage. En dessous, l'icône.
- **Jamais** : du doré sur un bleu uni ; étirer ; plusieurs astres sous une arche ; retaper le mot dans une police ou y
  mettre des majuscules ; le disque irisé, qui dit ce qui joue.

**L'astre.** Dans l'application, il suit le thème et prend la couleur du morceau : soleil pour Ciels, méduse pour Fonds
marins, planète pour Espace, boule à facettes pour Soirée. Ailleurs, le logo garde le soleil doré. Les huit autres
astres vivent sur les objets : lune, étoile, poisson, queue de baleine, fusée, soucoupe, micro, fleur.

**Au lancement**, l'astre monte dans l'arche pendant que namfoop se prépare. Il ne retarde jamais le son, et reste
immobile si le système demande moins d'animations.

## 3. Les couleurs

### L'identité

| Couleur | Code | Usage |
|---|---|---|
| Nuit violette | `#2a1a63` | fond du logo |
| Crème | `#fdf6e6` | lettres sur fond sombre |
| Or | `#f3c969` | le soleil |
| Violet vif | `#43298f` | fond des petites icônes |
| Encre | `#231552` | lettres sur fond clair |
| Or foncé | `#d98e0c` | le soleil sur fond clair |

Le ciel du logo va de `#0a1050` à `#2a2590`, puis `#9a5aa0` à l'horizon.

### L'application

Le fond reste le bleu nuit du [socle](socle.md), `hsl(233 76% 17%)`, soit `#0a124c`. La couleur vive vient du morceau :
aube `#ffb585`, plein jour `#7fd6ff`, soir `#ff9fc8`, nuit `#f3c969`, aurore `#8df2c4`. Le ciel du lancement, bleu en
haut et violet à l'horizon, relie l'application au logo.

Familles de réglages, toujours avec un signe ou un mot : niveau `#ffe08a`, grain `#ffb0a0`, timbre `#a5e4ff`,
temps `#b4f7d2`.

### Contrastes **[mesuré]**

| Texte ou signe | Fond | Contraste |
|---|---|---|
| Crème | nuit violette | 13,7 |
| Crème | bleu nuit | 16,2 |
| Or | nuit violette | 9,4 |
| Encre | crème | 15,0 |
| Or foncé | crème | 2,5 : pour le soleil seulement, jamais pour un texte |

## 4. Les polices

| Police | Rôle |
|---|---|
| **Young Serif** | ce qui se nomme ou se chante : titres, morceaux, paroles |
| **Rubik 900** | ce qui se joue : accords, nombres, valeurs |
| **Figtree** | tout le reste : boutons, explications, documentation |

## 5. Le ton

Un musicien qui parle à un musicien. On tutoie, on dit quoi faire, on ne vend rien. Sur scène, trois mots au plus.

| On écrit | Plutôt que |
|---|---|
| Fuzz dans 2 | Changement de preset imminent (2 mesures) |
| Carte son introuvable. Vérifie le câble. | Erreur : périphérique audio indisponible |
| Tu commences avec ce que tu as. | La solution révolutionnaire pour ton rig ! |

## 6. Avant de l'installer

- Chercher si une marque existante ressemble trop au logo : **pas fait**.
- Montrer le logo à des proches sans rien expliquer : **pas fait**.
- Décider des couleurs du **terminal**, qui suivent la charte en vigueur : les garder tant que la fenêtre n'existe pas,
  par défaut.
- Définir les couleurs d'alerte de l'application (saturation, basse coupée) avec les ateliers UX.
- Exporter les images en points (icônes, favicon), puis remplacer celles de `docs/identite/`.
- Reprendre la licence des images de la charte en vigueur : tous droits réservés, sauf avis contraire de l'utilisateur.
