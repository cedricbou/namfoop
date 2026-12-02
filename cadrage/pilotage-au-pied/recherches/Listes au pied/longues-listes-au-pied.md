# Parcourir de longues listes au pied : état de l'art des multi-effets et loaders du marché

Note de recherche du 2026-12-02.

**Objet.** Comment les multi-effets, pédales de modélisation et loaders de captures/IR laissent un musicien
parcourir et choisir dans une **longue liste** (dizaines de presets, centaines de modèles d'ampli ou d'IR)
avec **2 à 4 footswitches**, sans toucher ni écran tactile ni clavier. Cible namfoop : une banque de presets
(dizaines), une bibliothèque NAM (centaines) et une bibliothèque d'IR (centaines), pilotées par un Hotone
Ampero Control à 4 switchs.

**Méthode.** Lecture des manuels officiels (PDF extraits par `pdftotext`, pages HTML des constructeurs) pour
les firmwares récents quand ils existent : Fractal FM3 7.x / FM9 3.x et Footswitch Functions Guide, Neural
DSP CorOS 4.1.1 et Nano Cortex, Line 6 HX Stomp 3.80, HX Effects, Helix LT 2.10, Helix Stadium (manuel en
ligne), Kemper Main Manual 5.5 et Player 11.0, Boss GT-1000 et GX-100 v2, Hotone Ampero II Stomp V2.0.0 et
Ampero Control, Strymon BigSky MX Rev B, Eventide H90 1.9.7, IK ToneX Pedal, Mooer GE200, MOD Dwarf (wiki),
Darkglass Anagram (manuel 2026-10-12), HeadRush Prime 5.2.0, Two notes C.A.B. M+. Puis forums
constructeurs (Fractal, Neural DSP Unity, Line 6, Kemper, Eventide) pour la partie « ce que disent les
utilisateurs ». Les recherches Reddit / TalkBass / TGP ont surtout renvoyé vers ces forums officiels.

**Légende.** **[doc]** fait documenté par le constructeur (citation < 300 caractères, URL) ; **[forum]**
témoignage ou réponse d'un employé sur un forum (URL, auteur, date) ; **[inférence]** déduction de ma part,
sans source. Les notes voisines du dossier sont citées plutôt que répétées : *Changer de morceau au pied /
file-attente-et-apercu.md* (mécanique exacte file d'attente / confirmation), *pratiques-scene-4-switchs.md*
(un preset par morceau ou non) et *Pilotage des multi-effets du marché* (fiches par marque).

---

## 0. Résumé en dix lignes

1. Personne ne fait défiler des **centaines** d'entrées au pied une par une : tout le marché réduit d'abord la
   liste (banques, setlists, performances, vues/favoris), puis la parcourt **à deux niveaux** : un geste
   « liste » (banque ±1, morceau ±1) et un geste « emplacement » (switch A/B/C qui charge immédiatement).
2. Le **pas à pas** existe partout (Preset Up/Down, Rig Next/Previous, Patch ±1, Program Inc/Dec), presque
   toujours comme **réglage alternatif** aux banques, et il charge le son à chaque pas (« écouter en passant »).
3. Le **maintien = défilement** n'est documenté que chez Kemper (Remote, et MIDI CC 48/49 « starts scrolling
   after a while »), Eventide (H90 : « press and hold the A or B Footswitch to scroll through the banks ») et
   Mooer (GE200 : maintien 1 s). Fractal et Line 6 ne l'ont pas ; les utilisateurs le réclament.
4. Les délais sont chiffrés : maintien 0,5 s par défaut (Fractal 0,25–2 s ; Quad Cortex 500–1000 ms) ; file
   d'attente qui expire « after a few seconds » (H90, Kemper « Pending ») ; répétition MIDI 10–2000 ms (Ampero
   Control, mode Hold).
5. **Boucle ou butée** : réglage explicite chez Fractal (« Wrap » + Lower/Upper Limit) et chez Strymon
   (« Active Banks ») ; les autres ne le disent pas, et les utilisateurs Kemper demandent la boucle.
6. **Viser puis confirmer** (bank queue, blinking mode, pre-select, cue) est la norme pour le niveau
   « banque » : la cible s'affiche, le son ne change qu'à l'appui sur l'emplacement ; Hotone (« Initial / Wait »)
   et Kemper (« Performance Load ») laissent choisir entre immédiat et différé.
7. **Raccourcir la liste** : setlists (Helix 8 × 128, QC 256 presets, Fractal Setlists/Songs, HeadRush), vues
   et favoris (Kemper « Favorites », « Just Bass Rigs », tri par auteur/date/gain), limites de banques
   (Fractal, Strymon), performances (Kemper 125 × 5).
8. **Affichage** : nom + position (16B, 7A, n/N), aperçu des noms de la banque visée, LED qui clignotent ou
   demi-allumées pendant la file ; un mode « Stage » en gros caractères (Strymon, Anagram « Name View »).
9. **Coupure au changement** : mesurée 18–80 ms sur Fractal avant le firmware 23 (gapless depuis),
   « typically around 60 milliseconds » sur Nano Cortex ; masquée par le **spillover** des queues de
   delay/reverb (Fractal, Kemper, H90 0–30 s, HeadRush, Strymon) et contournée par scènes/snapshots.
10. **Captures et IR au pied** : seul le Nano Cortex fait défiler captures et IR directement (footswitches
    rotatifs) ; ailleurs la capture/IR est un paramètre d'un bloc, atteint via le preset (ToneX : 150 presets
    = 150 captures ; Anagram : assets chargés par l'application).

---

## 1. Produit par produit

### 1.1 Fractal Audio FM3 / FM9 / FC (Footswitch Functions Guide, FM3 7.x, FM9 3.x)

Sources : [Footswitch Functions Guide (FFG)](https://www.fractalaudio.com/downloads/manuals/fas-guides/Fractal-Audio-Footswitch-Functions-Guide.pdf) (page d'accès : [fas-ffg](https://www.fractalaudio.com/fas-ffg)) ;
[FM3 Owner's Manual 7.x](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf) ;
[FM9 Owner's Manual 3.x](https://www.fractalaudio.com/downloads/manuals/FM9/FM9-Owners-Manual.pdf).

- **[doc] Banque = subdivision dynamique de toute la liste.** FFG p. 3 : « a Bank is something very different.
  In this case, it is simply a subdivision of the total number of presets that is created on the fly to allow
  dynamic “Preset within Bank” switches. These can access every preset in your unit without the need to program
  hundreds of individual switches. »
- **[doc] Taille de banque réglable.** FFG p. 3 : « You can set bank size to anything from 1 to 12. Remember
  that whenever you change Bank Size the number of banks will change, and the presets contained in each
  numbered bank will shift. » FM9 p. 89 : « Bank Size should typically correspond to the number of “Preset in
  Bank” switches in your layout(s). » Le mot « Scenes/Presets per bank » du cahier des charges n'apparaît pas :
  le terme Fractal est **Bank Size**.
- **[doc] Bank Inc/Dec : wrap, limites, et ce qui se charge.** FFG p. 4 : « Wrap – Determines whether the banks
  wrap around when you get to the either end of the list. Lower Limit, Upper Limit – These set the lowest and
  highest bank that can be accessed using this switch ». Et « Preset Load – … None: No preset from the new bank
  will be loaded until you select one yourself. First: The first preset in the new bank will be loaded
  automatically. Current: Whichever “Preset Within Bank” switch is active will remain active. » Les limites
  sont désactivées par défaut (« Bank Switch Limits are now globally disabled by default »).
- **[doc] Preset Inc/Dec (pas à pas).** FFG p. 5 : « “Inc / Dec” functions allow you to scroll through a list,
  stepping up or down. … Wrap – Determines whether the list of presets wraps around when you get to the end.
  Lower Limit, Upper Limit – These set the lowest and highest preset that can be accessed using the switch ».
  Le pas est réglable (+1, −1, ou plus : « Designates the step size, up or down »).
- **[doc] Pas de défilement en maintien : le Hold tire une fois.** FM9 p. 72 : « If you’re still holding after
  a short (and configurable) time delay, the Hold function fires. If you release the switch before the time
  runs out, the Tap function fires. » Délai : « Press and Hold Timeout (½ second by default) », réglable
  « 0.25–2.00 seconds » (p. 89) ; mode « SWITCH UP » pour tirer le hold au relâchement « granting precise
  control over the timing ». **[forum]** Confirmé sur le forum : « the hold function fires once after the
  switch has been held for a set time, and there's no function to "scroll" currently » —
  [Preset increment issue](https://forum.fractalaudio.com/threads/preset-increment-issue.175588/post-2130240)
  (fil consulté via résumé de recherche, page refusée au chargement).
- **[doc] Layout FM3 à 3 switchs : trois presets par banque, banque en maintien.** FM3 p. 121 : « P1 P2 P3 —
  Hold for Bank Down — Hold for Bank Up » ; FM3 p. 31 : « Press and hold the left switch to show the previous
  bank of three presets. Press and hold the right switch to show the next bank of three presets. » Conseil :
  « Put your favorites in groups of three so you’ll have what you need without a lot of bank changes! » ; le
  FM9 dit « groups of five ».
- **[doc] La banque comme morceau.** FFG p. 6 : « Think of each bank as a Song and arrange the presets in the
  order you need them. » Layout FM3 « Perform » : « View 2 allows you to change presets. (The idea is that you
  might use one preset per song.) »
- **[doc] Setlists & Songs (firmware 3.0 FM9).** FM9 p. 110 : « Up to 128 songs can be created in total » ;
  chaque song a « six numbered Sections », chacune « a designation of one Preset and one Scene ». FFG p. 20 :
  « A single “Setlist +1” footswitch can be used to access all four setlists in order. (Set the Mini-Display to
  “Current Name”.) »
- **[doc] Affichage par switch.** Options du mini-écran, FFG p. 4 : « Number or Destination – Shows the bank
  number that will load when the switch is activated. Current – Shows the number of the current Bank. … Action
  – Shows the action of the switch and the step size. Ex: Bank +1 ».
- **[doc] Coupure et spillover.** FM9 p. 89 : « Spillover — Allows delay and reverb “tails” to ring out or
  spill over across Preset changes. … OFF/DELAY/REVERB/BOTH ». « Ignore Redundant PC — … whether the FM9
  should ignore an incoming PC message that would reload the current preset. » **[forum]** Mesures (Axe-Fx III
  MK2 Turbo, fw 22.01) : « There's always a sound gap when switching presets, I've measured it between 18ms
  (switching to an empty preset) to ~80ms » ; mise à jour : la bêta 23.00 annonce « Preset, Scene and Channel
  changes are now gapless. » — BobXX,
  [Get rid of switching audio gaps](https://forum.fractalaudio.com/threads/get-rid-of-audio-gaps-switching-scenes-channels-part-1-of-2-technical-measurements-and-info.195653),
  3 juil. 2023 (mis à jour oct. 2023).

### 1.2 Neural DSP Quad Cortex / Quad Cortex Mini / Nano Cortex

Sources : [Quad Cortex User Manual (CorOS 4.1.1)](https://neuraldsp.com/manual/quad-cortex) ;
[Nano Cortex manual](https://neuraldsp.com/manual/nano-cortex) ;
[QC Mini manual](https://neuraldsp.com/manual/quad-cortex-mini).

- **[doc] Banques de huit, file « Blinking Mode », annulation.** « Presets are organized into Banks of eight.
  Press either BANK UP or BANK DOWN to navigate Banks in PRESET Mode. » ; « While in 'Blinking Mode', keep
  pressing BANK UP or BANK DOWN to navigate Preset Banks » ; « Press A, B, C, D, E, F, G or H to recall a
  Preset. » ; « Press TEMPO to cancel 'Blinking Mode' and return to the currently loaded Preset. »
- **[doc] Les mêmes switchs deviennent pas à pas hors mode Preset.** « Pressing BANK UP or BANK DOWN in SCENE
  or STOMP mode will navigate Presets Up or Down, respectively. » (chargement immédiat, pas de file).
- **[doc] Setlists.** « Presets are organized into Setlists, folders capable of storing up to 256 Presets. »
  MIDI : CC#32 « determines the Setlist » (0–12), CC#0 « Value 0: Presets 0-127 » / « Value 1: Presets 128-256 ».
- **[doc] Maintien.** Hold timing « how long a footswitch must be held to trigger its assigned HOLD action »,
  500 à 1000 ms. Aucun « hold to scroll » dans le manuel.
- **[doc] Gig View.** « While in PRESET Mode, Gig View displays Preset assignments for each footswitch. »
- **[forum] Coupure au changement de preset, scènes comme contournement.** « it takes time for the processor
  to set up the new signal chain in memory, interrupting audio flow » (alec.lee, 9 avr. 2021) ; « there are
  bigger gaps between more complex presets than between simpler ones » (himself, même jour) —
  [Gapless preset switching](https://unity.neuraldsp.com/t/gapless-preset-switching/4180). Aucune mesure
  chiffrée dans le fil.
- **[forum] Demande de défilement sur QC Mini.** « would be handy to scroll through presets by turning the
  top-right footswitch (bank up) when not in editing mode » —
  [Preset Scrolling on Mini](https://unity.neuraldsp.com/t/preset-scrolling-on-mini/21230/3), 12 fév. 2026 ;
  fil connexe « Scroll function for the up & down switches » (janv. 2026).
- **[doc] Nano Cortex : captures et IR défilent au pied.** « Turn Footswitch I clockwise or counterclockwise to
  navigate Capture slots. » ; « Turn Footswitch II clockwise or counterclockwise to navigate IR slots. » ;
  « Press BANK to cycle through Capture banks. » ; « Nano Cortex includes 25 Factory Neural Captures organized
  in 5 banks » ; « can store up to 256 User Neural Captures » et « up to 256 User Impulse Responses ».
  Chargement au relâchement : « Presets on Nano Cortex are recalled when the footswitches are released, not
  when pressed. » **[forum]** FAQ NDSP citée par un utilisateur : « The gap is minimal, typically around 60
  milliseconds. » (NanOS 2.0.0) — Anxel, 8 mai 2025,
  [Sound cut during switching preset on Nanocortex](https://unity.neuraldsp.com/t/sound-cut-during-switching-preset-on-nanocortex/18183/5).

### 1.3 Line 6 HX Stomp / HX Effects / Helix LT / Helix Stadium

Sources : [HX Stomp Owner's Manual 3.80](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf) ;
[HX Effects Owner's Manual](https://www.adorama.com/col/productManuals/LIHXEFFECTS.pdf) ;
[Helix LT Owner's Manual 2.10](https://images.static-thomann.de/pics/atg/atgdata/document/manual/410901_helix_lt_owners_manual_english_.pdf) ;
[Helix Stadium : Top panel and footswitches](https://manuals.line6.com/en/helix-stadium/live/top-panel-and-footswitches).

- **[doc] HX Stomp (3 switchs) : quatre modes, dont un mode pas à pas.** « HX Stomp stores 42 banks of three
  presets (A, B, and C) for a total of 126 presets. » Mode Preset : « Step on a footswitch to select a preset
  (A, B, or C). Step on FS1+FS2 to queue the previous bank of presets. Step on FS2+FS3 to queue the next bank
  of presets. » ; « The bank’s presets flash, indicating they are ready to load ». Mode **Scroll** : « Step on
  FS1 to select the previous preset. Step on FS2 to select the next preset. Hold FS1+FS2 to toggle between
  Preset Up/Down and Snapshot Up/Down ». Switchs externes : « FS4 Function … Choose from TAP/Tuner, Stomp 4,
  Bank Up, Bank Down, Preset Up, Preset Down, Snapshot Up, Snapshot Down, Next Footswitch Mode ».
- **[doc] HX Effects / Helix : pas à pas « without a bank queue ».** HX Effects, Global Settings : « When set
  to "Preset" or "Snapsht," FS1 (BANK) and FS4 (BANK) change to PRESET / or SNAPSHOT /, where pressing either
  switch instantly selects the next/previous preset or snapshot, without a bank queue. This is useful if you've
  programmed a fixed set list for your show ». Helix LT : « SHORTCUT: At any time, press and hold both FS1 and
  FS7 to cycle through BANK /, PRESET /, and SNAPSHOT / . »
- **[doc] Setlists Helix.** « Helix LT stores eight setlists, each containing 32 banks of four presets (A, B,
  C, and D). … a grand total of 1,024 preset locations. » Réglage « Preset Numbering — Determines whether each
  setlist's presets appear as 32 banks of four (A B C D) or are numbered 000-127 ».
- **[doc] Helix Stadium (2025-2026) : même modèle.** « Press FS1 (Bank Up) to display and cue the next two
  banks of presets A~D » ; « Then press the desired preset switch to load it. » ; dossier vide : les
  étiquettes « read "Empty." » Aucun « hold to scroll » ni « Preset Scroll » en maintien dans cette page.
- **[forum] Pas de défilement rapide ; les conseils sont de réduire la liste.** Demande : une bande attend
  pendant qu'on passe « dozens of presets » un par un (RedWolff, 26 sept. 2023). Réponse datacommando : pas de
  fast scroll, « arrange your presets into a more manageable list in HX Edit », ou passer en mode Bank (quatre
  par quatre) ; DunedinDragon exporte ses presets et les réimporte « in performance order » dans une setlist
  dédiée — [HX Stomp XL fast preset scroll](https://line6.com/support/topic/67157-hx-stomp-xl-fast-preset-scroll/).
- **[forum] Le mode Scroll charge au relâchement, pas à l'appui.** « in Scroll Mode, the Preset Up and Preset
  Down only activate when the footswitch is pressed _and then released_ » ; « makes it very difficult to get
  timing right for smooth transitions between sounds » — conorfahy, 26 janv. 2019,
  [HX Stomp scroll mode](https://line6.com/support/topic/40121-hx-stomp-scroll-mode-is-it-possible-to-move-updown-preset-when-pressing-the-footswitch-rather-than-releasing).
  **[inférence]** C'est le prix de la combinaison FS1+FS2 : on doit attendre le relâchement pour savoir si un
  second switch arrive (Kemper documente la même latence pour ses « combo functions », voir 1.4).
- **[forum] Un appui raté sur « Bank » en chantant perd le musicien.** « it is so easy to hit the bank button
  instead of the first snapshot button » ; demande : « set the bank selectors to 'press and hold' for a couple
  of seconds before they become active » — vinny199, 9 janv. 2019,
  [I'm desperate for this feature](https://line6.com/support/topic/39027-im-desperate-for-this-feature-it-already-ruined-a-couple-of-gigs).
  Contournement conseillé (silverhead) : mettre Up/Down en mode Snapshot ; soundog pilote les presets par MIDI
  depuis une application de setlist et laisse le Helix en mode Snapshot.
- **[doc] IR Helix : 128 emplacements, pas de défilement au pied documenté.** Les manuels disent « Helix can
  store up to 128 custom or third-party IRs at a time » ; aucune fonction de switch « IR suivante » trouvée.

### 1.4 Kemper Profiler (Stage/Remote) et Profiler Player

Sources : [Main Manual 5.5](https://tcfurlong.com/wp-content/uploads/KEMPER-PROFILER-Main-Manual-5.5-English.pdf)
(copie ; manuels à jour sur [kemper-amps.com/downloads](https://www.kemper-amps.com/downloads)) ;
[Profiler Player Main Manual 11.0](https://allfordj.ru/upload/iblock/dbb/a6837dv638v473zaornlpfsx0npfoi47/rukovodstvo_polzovatelya_kemper_profiler_player.pdf) (copie).

- **[doc] Browse : pas à pas ou par groupes, chargement immédiat.** « Press left/right to advance in single
  steps, or up/down to jump to the next group. … The advantage of using the BROWSE knob method is that it
  allows you to view eight Rigs at once ». « Left and right buttons will switch sequentially, while the up and
  down buttons will change in larger steps. A newly selected Rig is instantly recalled. »
- **[doc] Remote : maintien = défilement ; groupe de 5 ou un par un.** « A short tap will step up or down to
  the next Performance. Holding will initiate scrolling. » ; « In Browser Mode, you can step or scroll through
  Rigs in your browse pool according to the selected View and Sort Order criteria. The option “Group of 5/Single
  Rig” … determines, if the Up/Down Buttons step through the Rigs individually or by groups of five ».
- **[doc] Même chose par MIDI, avec démarrage du défilement.** CC #48 : « In Performance Mode: Value 1 steps one
  Performance up and starts scrolling after a while. Value 0 stops scrolling, or steps only one Performance up.
  In Browser Mode value 0 steps one Rig up, value 1 steps five Rigs up, value 2 steps to first Rig of next
  higher bank of five. » (#49 symétrique vers le bas).
- **[doc] Performance Load : file d'attente avec expiration.** « The default setting “Pending” means that the
  current Rigs stay loaded and the PROFILER keeps waiting a few seconds for your Slot selection. “Slot 1” and
  “Keep Slot” load these Slots automatically. » 125 performances × 5 slots ; les slots désactivés « will be
  skipped automatically » par un double switch « Rig up / Rig down ».
- **[doc] Vues et tri = raccourcir la liste.** « This will restrict the list of Rigs in the browse pool to a
  specific subset of your choosing. » Vues : All Rigs, Current Author, Favorites, Last Imported, My Rigs,
  Non-Favorites, « Just Bass Rigs — Only shows the Rigs in which the tag “Instrument” is set to “Bass”. »
  « Auto Favorite — … each time you store a Rig it will assigned as a favorite automatically ». Tri « by date
  or author » au panneau ; « Since hundreds of Rigs can be stored in the browse pool … it is crucial to tag your
  Rigs with meaningful information. »
- **[doc] Spillover par rig.** « Rig Spillover Off — … their delay and reverb tails will be cut as soon as the
  Rig is changed, rather than decaying. »
- **[doc] Player (3 switchs, 10 banques × 5 = 50 rigs).** Défaut : switch 1 « Rig Previous – steps leftwards
  through the Rigs and the banks; the LEDs above the BANK and Rig buttons provide orientation », switch 3 « Rig
  Next ». Coût des combos : « a single button hit cannot be distinguished immediately … the assigned function –
  e.g., loading another Rig – doesn’t happen when you hit the single button but after a short timeout! … This
  is also why no combo functions are assigned by default. » Bouton BANK : « Hit this button briefly to step
  through the ten Rig banks. Hold this button to directly select one of five banks. »
- **[forum] Le pas dépend du tri : « sauts » perçus comme des bugs.** Burkhard (Kemper, 3 déc. 2023) : « If you
  sort by author, the up button skips Rigs of the same author and jumps to the next author. » ; « By default
  the Bank Up botton moves five Rig forward » —
  [Browse mode skipping profiles](https://forum.kemper-amps.com/forum/thread/62135-browse-mode-skipping-profiles-when-using-the-buttons-on-the-toaster-or-remote).
- **[forum] Le défilement en maintien : lent, sans boucle, parfois cassé.** « the scrolling is extremely tedious
  and takes a long time » ; « you can only increment in steps of five, which makes it a royal pain »
  (nightlight, 1 août 2019) ; « it would also make fast location much easier if you could scroll round in a
  loop » (Wheresthedug, 9 mars 2021) —
  [Speed scroll in browse mode](https://forum.kemper-amps.com/forum/thread/45095-speed-scroll-in-browse-mode-through-performances-using-floorboard).
  Régression OS 8 : « I can no longer scroll through my performances by holding down the up or down buttons »
  (Posinator, 1 fév. 2021), « this is a bug that will be fixed in the next update » (Kemper Support) ; option
  demandée pour désactiver le scroll après un appui accidentel en concert ; timo (Kemper) : « You can always
  cancel the scrolling by hitting TAP. » —
  [Holding Up/Down no longer scrolls](https://forum.kemper-amps.com/forum/thread/52819-holding-up-down-no-longer-scrolls).
- **[forum] Setlists réclamées (125 performances, 80–120 morceaux par groupe).** « every time when changing the
  band I have to manually edit and sort the performances in the right order » ; « Right now I calculate the
  bank and program change in an excel sheet » (2 août 2021) —
  [what about set lists?](https://forum.kemper-amps.com/forum/thread/54821-what-about-set-lists).
- **[forum] Pas de MIDI Rig Up/Down sur le Player.** Burkhard, 14 juin 2024 : « I'm afraid there is no MIDI
  comand for Rig Up/Rig Down at the Player. » —
  [Player MIDI commands for Rig Next](https://forum.kemper-amps.com/forum/thread/63692-player-midi-commands-for-rig-next-and-rig-last).

### 1.5 Boss GT-1000 / GT-1000CORE / GX-100

Sources : [GT-1000 Owner's Manual](https://www.adorama.com/col/productManuals/BSGT1000.pdf) (copie) ;
[GT-1000CORE Parameter Guide](https://static.roland.com/assets/media/pdf/GT-1000CORE_eng03_W.pdf) ;
[GX-100 Parameter Guide v2 — Control function](https://static.roland.com/manuals/gx-100_parameter_v200/en-US/9156404396069131.html).

- **[doc] Banque + numéro.** GT-1000 : « User patch (U01-1–U50-5) » ; « 1. Use the [BANK▼] and [BANK▲]
  switches to select a bank. 2. Use the [1]–[5] switches to select a patch within the selected bank. »
- **[doc] Pas à pas assignable.** GT-1000CORE : « PATCH +1 — Switches to the next patch number. PATCH -1 —
  Switches to the previous patch number. » GX-100 : « MEMORY +1: Switches to the next memory number. »,
  « BANK ▲: Switches to the next BANK number. » (ces fonctions ne sont pas assignables aux switchs [1]–[4]).
- **[doc] Coupure masquée.** GT-1000 : « The GT-1000 is equipped with a new type of high-speed patch switching
  system, allowing you to switch patches with minimal interruption of the sound. » Conseil : « Avoid changing
  the position of blocks within the chain. »
- Non trouvé : un réglage « bank change : wait / immediate » dans les guides GT-1000/GX-100 consultés (une
  page d'aide Roland pour le GX-10 décrit l'assignation BANK ▼/▲ aux CTL 2/3 mais a refusé le chargement).

### 1.6 Hotone Ampero II Stomp / Ampero II Stage / Ampero Control

Sources : [Ampero II Stomp manual, firmware V2.0.0](https://images.static-thomann.de/pics/atg/atgdata/document/manual/529004_en.pdf) (copie) ;
[Ampero II Stage online manual 1.5.1](https://res.hotoneaudio.com/prod/support/Ampero%20II%20Stage_Online%20Manual_EN_Firmware%20V1.5.1.1761815404453.pdf) ;
[Ampero Control manual](https://images.equipboard.com/uploads/item/manual/109846/hotone-ampero-control-4-button-bluetooth-midi-controller-manual.pdf) (copie).

- **[doc] Ampero II Stomp : 100 banques × 3 = 300 patches, combos pour les banques.** « Use footswitch 1-3 to
  select between patch 1-3 in the current bank » ; « press footswitches 1 and 2 together to go to the previous
  bank, press footswitches 2 and 3 together to go to the next bank ». Stage : « A set of 5 patches is called a
  “bank”. Ampero II Stage has a total of 60 banks ».
- **[doc] Le réglage le plus explicite du marché : « BANK SEL MODE » Initial / Wait.** « Initial: Ampero II Stomp
  will jump to a new patch immediately after switching a bank. » ; « Wait: When switching banks, the unit will
  enter patch pre-select menu … the current patch you’re using won’t be changed (footswitch LEDs on Ampero II
  Stomp will keep flashing) until you tap a footswitch again to confirm your selection. » « This affects both
  built-in and external footswitches ». La liste complète des patches n'est accessible qu'à l'écran : « press
  patch number to enter patch list … browse through and jump to a patch directly ».
- **[doc] Ampero Control : le maintien peut répéter un message à intervalle réglé.** Mode « Hold: Hold the
  footswitch to send one MIDI message (or a group of messages) repeatedly at regular intervals. … you can set
  the interval between sending each MIDI message in 10ms steps, ranging from 10ms-2000ms (1-200), with the
  default being 10ms (1). » Les modes Single et Toggle envoient au relâchement (« MIDI message (s) will be sent
  when the footswitch is released ») ; Momentary envoie A à l'appui, B au relâchement. 100 banques de
  contrôleur (00–99), bank up/down par FS 3+4 / FS 1+2.
- Non trouvé : un « hold to scroll » des patches sur l'Ampero II lui-même.

### 1.7 Strymon BigSky MX (Rev B)

Source : [BigSky MX User Manual Rev B](https://www.strymon.net/manuals/BigSky_MX_UserManual_RevB.pdf).

- **[doc] 150 banques × A/B = 300 presets ; banque visée affichée, puis confirmée.** « BigSky MX includes 150
  banks with A and B preset locations within each bank. » ; « press … footswitches A and B simultaneously to
  select the previous bank, or B and INFINITE for the next bank. The queued bank’s A and B preset names are
  shown on the display for reference. Pressing either footswitch A or B from this screen will then load the
  respective preset. »
- **[doc] Limiter la plage pour un concert.** « Active Banks — Allows BigSky MX to display and scroll through all
  150 preset banks (default), or limits the range of banks that can be selected. Useful if you prefer only to
  access banks that you might want to use for a particular gig or set. »
- **[doc] Deux navigations à l'encodeur : directe ou en liste.** « Direct (default setting) navigates directly
  to the next/previous presets when turning VALUE. » ; « List displays a preset menu list when turning VALUE.
  Navigate the menu list by turning VALUE to select and queue a preset, then push VALUE to load the preset. »
  Affichage « Stage shows the current bank/preset location and the first several characters of the preset
  name in large letters, more suitable for live use. »
- **[doc] Pas à pas via MultiSwitch Plus.** « Footswitch A (left footswitch) - Preset down … Footswitch C (right
  footswitch) - Preset up » (mode Preset) ou « Bank down / Toggles between the A and B presets / Bank up »
  (mode Bank). Spillover : « Global Spillover option to persist reverb “trails” across preset changes ».
- Non trouvé : un maintien qui fait défiler.

### 1.8 Eventide H90 (1.9.7)

Sources : [H90 manual 1.9.7, Select Mode](https://cdn.eventideaudio.com/manuals/h90/1.9.7/content/play-modes/select.html) ;
[PDF complet](https://cdn.eventideaudio.com/manuals/h90/1.9.7/_static/141385_EventideH90Manual_v1.9.7.pdf).

- **[doc] Viser puis confirmer, avec expiration.** « Turn the Select Knob or press the A or B Footswitch to
  scroll up and down through the Playlist. » ; « Press the P (Active) Footswitch, or the Select Knob, to load
  the highlighted Program. The Active LED and the Program Number will blink until the selection is confirmed.
  The highlight will revert after a few seconds if the Active Footswitch or the Select Knob are not pressed. »
- **[doc] Banques de trois et maintien = défilement.** « Bank Select Mode displays three Programs at a time by
  dividing the Playlist of 99 Programs into 33 banks of three Programs each. » ; « Turn the Select Knob, or
  press and hold the A or B Footswitch to scroll through the banks. » ; « Press and hold the P Footswitch to go
  to Bank 1. »
- **[doc] Playlist = la liste active (99), choisie parmi des User Lists.** « Lists contain up to 99 Programs each
  … The currently active List is referred to as your Playlist. » MIDI : « Increment — Increment and cue up a new
  Program », « Inc + Load — Increment Program and load immediately ».
- **[doc] Spillover réglé en secondes.** « Switching between Programs is instantaneous, and features spillover » ;
  « Spillover Time — This determines how long the bypass tails will be enabled when switching Programs.
  Configurable from 0 to 30 seconds. »
- **[forum] Le prédécesseur H9 était critiqué pour l'absence de pas à pas.** « endlessly frustrating in live
  performance » (theolovejoy) ; « I've constantly made mistakes live as I'm futzing w/it to get to the preset
  I want » (smj) — [changing presets with foot](https://eventideaudio.com/?p=141274), oct. 2015.

### 1.9 IK Multimedia TONEX Pedal / TONEX One

Sources : [TONEX Pedal User Manual](https://www.bax-shop.nl/downloads/products/9000-0147-0278/tonex_pedal_user_manual_english.pdf) (copie) ;
[Morningstar : MIDI control ToneX One](https://www.morningstar.io/post/how-to-midi-control-tonex-one-and-access-all-20-presets).

- **[doc] 50 banques × 3 = 150 presets, combos de banque, affichage de la banque.** « Press A+B to move a bank
  down. Press B+C to move a bank up. Press A+C to display the current bank. » ; « 1. Press A + C to access the
  BANK navigation mode in the current BANK (the LEDs blink amber). »
- **[doc] Relâchement ou appui : un choix global qui coûte les combos.** « RELEASE: Footswitches work at
  release, press A+B to move a bank down, press B+C to move a bank up. PRESS: Footswitches work at press, bank
  up and down can still be performed with an external double switch pedal. »
- **[doc] Pas à pas et banques par double switch externe ou MIDI.** « DUAL SWITCH MODE and choose BANK, if you
  want to use your double switch pedal to move among BANKs or PRESET, if you want it to move among PRESETs. »
  MIDI CC : « PRESET DOWN 86 … PRESET UP 87 … BANK DOWN 89 … BANK UP 90 ».
- **[forum/presse] TONEX One.** « The ToneX One+ has 20 preset slots, but without MIDI you can only switch
  between 2 of them » (mode A/B) ; « Connect a MIDI foot controller and all 20 preset slots open up. »
- **[inférence]** Sur le TONEX Pedal, un « Tone Model » (capture) n'est qu'un paramètre du preset : parcourir
  150 captures au pied = parcourir 150 presets ; il n'existe pas de défilement des captures indépendant du
  preset.

### 1.10 Mooer GE200 / GE300

Sources : [GE200 manual (manualslib) p. 9](https://www.manualslib.com/manual/2011581/Mooer-Ge200.html?page=9) et
[p. 12](https://www.manualslib.com/manual/2011581/Mooer-Ge200.html?page=12).

- **[doc] Pas à pas, maintien rapide, et un mode « sélection puis confirmation ».** Switchs ▼/▲ : « Preset DOWN
  and UP in PLAY menu and CHAIN menu » ; CTRL/TAP : « Press to confirm preset selection in footswitch mode 2 ».
  La p. 12 indique (texte extrait mal segmenté, paraphrase) qu'un maintien d'une seconde sur ▲ ou ▼ enclenche le
  changement rapide ; 200 presets dont « P151-P200 Blank patches ».
- GE300 : banques par switchs BANK UP/DOWN et presets A–D, « SYSTEM > FS MODE » pour le comportement (résumé de
  recherche, manuel non chargé).

### 1.11 MOD Dwarf (3 switchs)

Source : [MOD Dwarf User Guide](https://wiki.mod.audio/wiki/MOD_Dwarf_User_Guide).

- **[doc] Mode navigation : B+C entre, B monte, C descend, et chaque pas charge.** « You can access the
  Navigation Mode by simultaneously pressing the footswitches B and C on your MOD Dwarf. » ; « In Navigation
  Mode, you push Footswitch B to move up on the list and Footswitch C to move down. » ; A « cycles between views
  in Navigation Mode (pedalboard or snapshots list) ». En défilant au pied « you will automatically load the
  pedalboard or snapshot » ; à l'encodeur on peut « check the list entries without loading them », puis « press
  the encoder » pour charger. Banques : « accessing a different Bank does not automatically activate it. »

### 1.12 Darkglass Anagram (3 switchs, basse, NAM)

Source : [Anagram Manual (2026-10-12)](https://api.darkglass.com/static/Anagram-Manual.pdf).

- **[doc] 42 banques × 3 = 126 presets ; combos différents selon le mode.** « A bank is a group of three presets.
  Anagram organizes presets into banks to make navigation with footswitches fast and predictable. You can store
  up to 42 banks, giving you access to 126 presets in total. » Mode Preset : « Pressing A + B simultaneously
  opens a screen showing the presets in the previous bank. » (file : on voit, puis on choisit A/B/C). Modes
  Stomp et Scene : « Pressing A + B simultaneously loads the previous preset. » (pas à pas immédiat). « Each
  preset can hold up to three scenes. » ; « cycle through the modes by long-pressing Footswitch C. »
- **[doc] Écran de scène.** « Name View … displays the active preset name in a large, easily readable font, along
  with the footswitch assignments for the current mode. » Preset Manager : « Swipe horizontally or vertically
  to scroll through available banks and slots. »
- **[doc] Les modèles NAM et IR sont des « assets » hors liste au pied.** « An asset is any user-loaded file that
  can be used inside a block. This includes NAM or AIDA-X models, cabinet IRs … Assets are added to the device
  using the Suite App and used by the Loader blocks. » **[inférence]** Aucune fonction de switch ne fait
  défiler les assets : le modèle se change dans le bloc Loader (écran) ou en changeant de preset/scène.

### 1.13 HeadRush Prime (5.2.0)

Source : [HeadRush Prime User Guide v5.2.0](https://cdn.inmusicbrands.com/Software/SGEE/52/HeadRush%20Prime%20-%20User%20Guide%20-%20v5.2.0.pdf).

- **[doc] Cinq modes de switchs, dont Setlist et Song.** « Rig Mode … Press a footswitch to load its rig. To show
  the previous or next four rigs, press the upper-left (Bank) or lower-left (Bank) footswitch. » En Stomp Mode,
  Rig ▲/▼ « load the previous or next rig immediately ». « Setlist Mode — The middle eight footswitches
  correspond to setlists you have saved. » « Song Mode — … To select the previous or next song, press the
  upper-left (Song) or lower-left (Song) footswitch. »
- **[doc] Pourquoi une setlist.** « you could save a setlist with only those rigs so that you don’t have to spend
  time searching through all of your rigs while performing. » Spillover : « the effect(s) will continue to decay
  after switching to the second rig » ; bascule par maintien du switch Rig ▲ « for one second ».
- **[inférence]** Les « Amp Clones » et IR sont des fichiers choisis dans un bloc (« Clone File: Tap here to
  select ») : pas de défilement au pied documenté, hormis le « Hands-Free Mode » qui édite les paramètres d'un
  bloc aux switchs.

### 1.14 Two notes Torpedo C.A.B. M+, Dimehead NAM Player, NUX

- **[doc] C.A.B. M+ : pas de footswitch, 6 presets à l'encodeur, 512 IR.** « There is up to 512 memory slots for
  3rd party IRs in the pedal. » ; Torpedo Remote : « Move the presets up and down to change their order … The
  first 6 slots are accessible by the PRESET knob at the front of the unit. » —
  [C.A.B. M+ user guide](https://media.two-notes.com/product_manuals/en/legacy/hardware/torpedo/torpedo_cab_m_plus_user_guide.pdf).
  L'IR se change au panneau ou par preset (MIDI), pas au pied.
- **Dimehead NAM Player** : aucun manuel trouvé en ligne ; la page Tone3000 ne renvoie qu'à une vidéo
  ([Tone3000, 27 mai 2024](https://www.tone3000.com/blog/nam-in-a-pedal-it-s-here-it-s-alive-it-s-great)).
- **NUX Amp Academy (NGS-6)** : un preset par ampli avec trois scènes, maintien 1,5 s = sauvegarde ; rien sur le
  défilement d'une longue liste (résumés de recherche, manuels non chargés).

---

## 2. Mécaniques génériques

### 2.1 Pas à pas ou par banque : les deux, presque toujours au choix

- **Par banque (défaut quasi universel)** : N switchs = N emplacements, deux gestes « banque ±1 » (combos sur les
  3 switchs : HX Stomp FS1+FS2 / FS2+FS3, ToneX A+B / B+C, Ampero II 1+2 / 2+3, Anagram A+B / B+C, BigSky A+B /
  B+INF ; maintien sur le FM3 ; switchs dédiés sur Helix, QC, GT-1000, HeadRush). Taille de banque = nombre de
  switchs disponibles (3 à 8) ; Fractal la rend réglable (« 1 to 12 »).
- **Pas à pas (réglage alternatif)** : Fractal « Preset Inc/Dec », Line 6 « Preset Up/Down … without a bank
  queue », QC « BANK UP/DOWN in SCENE or STOMP mode will navigate Presets », Kemper « Rig Next/Previous »,
  Boss « PATCH +1/−1 », Strymon « Preset up/down » (MultiSwitch), H90 « Increment / Inc + Load », MOD « B/C ».
  Le pas à pas est présenté comme le mode d'une **setlist fixe** (« if you've programmed a fixed set list for
  your show ») et il **charge à chaque pas**.
- **Pas plus grand** : Kemper (« Group of 5 », « steps five Rigs up », croix ↑↓ « larger steps »), Fractal (step
  size libre), H90 (banques de 3 en maintien).

### 2.2 Maintien = défilement : rare, lent, et chiffré

| Produit | Maintien fait défiler ? | Chiffres documentés |
|---|---|---|
| Kemper Remote/Stage | Oui : « Holding will initiate scrolling » ; MIDI « starts scrolling after a while » | pas de vitesse publiée ; annulation par TAP (forum) |
| Eventide H90 | Oui, pour les banques : « press and hold the A or B Footswitch to scroll through the banks » | expiration de la file « after a few seconds » |
| Mooer GE200 | Oui : maintien ≈ 1 s puis changement rapide (p. 12, paraphrase) | 1 s |
| Fractal FM3/FM9 | Non : le Hold tire une fois | timeout 0,5 s par défaut, 0,25–2 s |
| Neural QC | Non documenté | Hold timing 500–1000 ms |
| Line 6 HX/Helix | Non ; demandé par les utilisateurs | FS1+FS7 tenus « for two seconds » changent le mode |
| Hotone Ampero Control | Oui au niveau MIDI : mode Hold répète un message | intervalle 10–2000 ms, défaut 10 ms |

- **[inférence]** Aucun manuel ne documente d'**accélération** (vitesse qui augmente avec la durée du maintien).
  Les plaintes Kemper (« extremely tedious », « mighty slow now ») montrent qu'une vitesse fixe, sans boucle,
  ne suffit pas pour des centaines d'entrées.

### 2.3 Boucle en fin de liste ou butée

- **[doc]** Fractal expose la question : « Wrap – Determines whether the banks wrap around when you get to the
  either end of the list. » (banques, presets, scènes, setlists, canaux) et des limites haute/basse.
- **[doc]** Strymon borne la liste plutôt que de la boucler (« Active Banks … limits the range of banks »).
- **[forum]** Les utilisateurs Kemper demandent la boucle pour le live : « it would also make fast location
  much easier if you could scroll round in a loop ». Les autres manuels sont muets.

### 2.4 « Écouter en passant » ou « viser puis confirmer »

- Niveau **emplacement** (A/B/C, slot, scène) : toujours immédiat, en un appui.
- Niveau **liste** (banque, performance, programme) : **file d'attente** (vocabulaire : Line 6 « queue » /
  « bank queue », Neural « Blinking Mode », Hotone « patch pre-select menu » / « Wait », Eventide « cue up »,
  Kemper « Pending », Fractal « Preset Load: None »). Le son courant reste, la cible s'affiche, les LED
  clignotent, et une **expiration** ramène au son courant chez Eventide (« a few seconds ») et Kemper (« keeps
  waiting a few seconds ») ; un **geste d'annulation** existe chez Neural (« Press TEMPO to cancel ») et Kemper
  (TAP arrête le scroll).
- Deux produits laissent choisir : Hotone « Initial / Wait », Kemper « Performance Load : Pending / Slot 1 /
  Keep Slot », Fractal « Preset Load : None / First / Current ». Le pas à pas, lui, est toujours « écouter en
  passant » (QC hors mode Preset, Line 6 Scroll, Kemper Rig Next, MOD navigation au pied).
- Détail de la mécanique et des annulations : voir *Changer de morceau au pied / file-attente-et-apercu.md*.

### 2.5 Raccourcir la liste : favoris, setlists, dossiers, vues, filtres

- **Setlists / dossiers ordonnés** : Helix (8 × 128), QC (setlists de 256, « folders, setlists, and
  subfolders »), Fractal (Setlists → Songs → Sections, 128 songs), HeadRush (setlists → songs → rigs), H90
  (User Lists de 99, une seule Playlist active), Kemper (125 performances × 5, pas de setlist : réclamée).
- **Vues / favoris / tags** : Kemper est le seul à filtrer une liste de **centaines** au pied : vue « Favorites »,
  « Just Bass Rigs », « Current Author », « Last Imported », tri par nom/auteur/date/gain, « Auto Favorite » ; le
  pas à pas suit la vue et le tri (« according to the selected View and Sort Order »).
- **Limites de plage** : Fractal (Lower/Upper Limit), Strymon (Active Banks « for a particular gig or set »).
- **Réordonner pour le concert** : conseil récurrent (Fractal « drag and drop presets … into any order » ; Line 6
  « arrange your presets into a more manageable list » ; HeadRush « save a setlist with only those rigs »).

### 2.6 Ce que montre l'écran pendant le parcours

- **Position + nom** : Helix « 16B Dream Rig Duet », Strymon « 7A BANK 7 », ToneX « BNK+NAME » ou « PC+NAME »,
  Kemper croix de navigation sur une liste de « eight Rigs at once ».
- **Aperçu de la cible avant chargement** : Strymon « The queued bank’s A and B preset names are shown on the
  display for reference » ; HX Stomp : la banque visée clignote avec ses trois noms ; Anagram « opens a screen
  showing the presets in the previous bank » ; H90 « The Program’s two Algorithm and Preset names will be
  displayed while scrolling ».
- **Par switch** : mini-écrans Fractal (« Destination », « Current », « Action … Bank +1 »), QC Gig View, Anagram
  Name View ; LED codées couleur + position sur le Kemper Player (10 banques sans écran).
- **Mode scène** : Strymon « Stage … in large letters », Anagram « Name View … large, easily readable font ».

### 2.7 Temps de chargement pendant le parcours, et comment on le masque

- **Mesures** : Fractal 18–80 ms (avant fw 23, gapless annoncé ensuite) ; Nano Cortex « typically around 60
  milliseconds » (NanOS 2.0) ; QC : « bigger gaps between more complex presets » (pas de chiffre) ; Boss
  « minimal interruption of the sound » (pas de chiffre).
- **Masquage** : spillover des queues delay/reverb (Fractal OFF/DELAY/REVERB/BOTH ; H90 0–30 s ; Kemper par rig ;
  HeadRush par rig ou par effet ; Strymon global) ; « Ignore Redundant PC » (Fractal) ; et surtout le **niveau
  intermédiaire** sans coupure (scènes, snapshots, canaux) que tous conseillent pour l'intra-morceau.
- **[inférence]** La file d'attente (2.4) est aussi un masquage : tant qu'on vise, rien ne se charge, donc aucun
  gap n'est audible pendant le parcours ; le pas à pas « écouter en passant » cumule un gap par pas.

---

## 3. Loaders de captures / IR : peut-on faire défiler au pied ?

| Produit | Liste parcourue au pied | Comment on trie / réduit |
|---|---|---|
| Nano Cortex | **Oui** : tourner FS I = captures (5 banques × 5 usine + 256 utilisateur), FS II = IR (10 + 256) | banques de captures (bouton BANK), Cortex Cloud |
| TONEX Pedal | Indirect : 150 presets (= 150 captures) par A/B/C + banques ; MIDI Preset Up/Down | renommage des banques, ordre dans le TONEX Editor |
| TONEX One | 2 presets en A/B sans MIDI ; 20 avec MIDI | — |
| Kemper (Rig pool) | **Oui** : Rig Next/Previous, groupes de 5, Remote scroll ; des centaines de rigs | vues (Favorites, Just Bass…), tri (nom/auteur/date/gain), tags |
| Darkglass Anagram | Non : NAM/IR = assets d'un bloc Loader ; au pied on change de preset (126) ou de scène (3) | Suite App |
| Line 6 Helix/HX | Non documenté : 128 IR par appareil, choisies dans le bloc IR | HX Edit |
| HeadRush Prime | Non documenté : clone/IR = fichier d'un bloc ; Hands-Free édite les paramètres au pied | setlists de rigs |
| Two notes C.A.B. M+ | Non : pas de footswitch ; 6 presets à l'encodeur, 512 IR | Torpedo Remote |
| Dimehead NAM Player | Inconnu (manuel introuvable) | — |

**[inférence]** Le marché traite une liste de centaines de captures/IR comme une **bibliothèque** (triée,
taguée, filtrée sur ordinateur ou au panneau) dont on extrait quelques dizaines de **presets** pour le pied ;
seul le Nano Cortex, avec deux footswitches rotatifs, fait du défilement direct de captures/IR, et il le fait
avec un encodeur, pas un switch à répétition.

---

## 4. Ce que disent les utilisateurs

**Ce qui agace**
- Le pas à pas sur des dizaines de presets, le groupe attend : « dozens of presets » un par un, « It's a shame »
  qu'il n'y ait pas de fast scroll (Line 6, 2023).
- Le défilement en maintien trop lent et sans boucle (Kemper : « extremely tedious », « royal pain », « scroll
  round in a loop »), et qui démarre par accident en concert (« Could you possibly make it an option not to
  scroll? »).
- Le pas qui « saute » des entrées parce qu'il suit le tri (Kemper : « skips Rigs of the same author »).
- Le changement au relâchement qui casse le timing (Line 6 Scroll Mode : « very difficult to get timing right »),
  et la latence des combos (Kemper : « after a short timeout »).
- L'appui raté sur Bank qui perd le musicien (« it is so easy to hit the bank button instead of the first
  snapshot button ») et la coupure à chaque changement de preset (QC : « inevitable gap », FM9 cité en exemple
  gapless).
- Se perdre dans des centaines de performances sans setlist (Kemper : tri manuel à chaque groupe, Excel pour les
  numéros de banque).

**Ce qu'ils aiment / recommandent**
- Préparer la liste : setlist en ordre de concert (Line 6 « import them into a live setlist in performance
  order »), « 1 bank = 1 song » (Ampero Control, Fractal « Think of each bank as a Song »), favoris groupés par 3
  ou 5 (Fractal).
- Le mode banque pour avancer 4 par 4 puis choisir (Line 6), les vues/favoris (Kemper), le « Pending » / « Wait »
  qui laisse viser sans changer le son, l'annulation (TEMPO, TAP).
- Les scènes/snapshots pour l'intra-morceau, les presets pour l'inter-morceau ; le MIDI depuis une application
  de setlist pour supprimer le défilement (Line 6 soundog, Kemper Band Helper/OnSong).

---

## 5. Manques (non trouvés ou non vérifiés)

- Fractal : aucune mention de « Scenes/Presets per bank » ; le terme est « Bank Size ». Pas d'accélération en
  maintien ; le fil « Preset increment issue » n'a été lu que via un résumé de recherche (page refusée).
- Neural DSP : la page d'aide « Switching Modes / preset mode » renvoie 404 ; le détail « press the blinking
  footswitch again to confirm » n'est connu que par résumé de recherche. Aucune mesure officielle du gap QC.
- Line 6 : rien de documenté sur un « Preset Scroll » en maintien ni sur une IR suivante au pied ; manuel Helix
  LT lu en version 2.10 (le 3.x existe, même mécanique selon la page Stadium).
- Kemper : Main Manual lu en 5.5 (ancien) ; la mécanique Remote/Views est confirmée par un employé en 2023 mais
  la vitesse de scroll et l'éventuelle accélération ne sont publiées nulle part ; Player : combos « greyed out »
  signalés (forum, non vérifié ici).
- Boss : pas de réglage « bank wait/immediate » trouvé pour GT-1000/GX-100 ; page GX-10 refusée.
- Hotone : le manuel Ampero II Stomp est une copie Thomann (V2.0.0) ; pas de « hold to scroll » des patches.
- Mooer : GE200 lu via manualslib (texte mal segmenté, paraphrase pour le maintien 1 s) ; GE300 non lu.
- Strymon : pas de maintien-défilement trouvé ; pas de wrap documenté.
- Dimehead NAM Player : aucun manuel ; NUX Amp Academy : rien sur les longues listes ; Two notes : pas de
  footswitch sur le C.A.B. M+.
- Reddit / TalkBass / TGP : les recherches ont surtout ramené des forums constructeurs ; la synthèse « ce que
  disent les utilisateurs » repose donc sur Line 6, Kemper, Neural, Eventide, Fractal.

---

## 6. Synthèse : ce qui converge, le vocabulaire, ce qui diverge

**Sept mécaniques qui convergent**

1. **Deux niveaux, toujours** : un geste « liste » (banque, performance, morceau, programme) et un geste
   « emplacement » (A/B/C, slot, scène) ; l'emplacement se charge en un appui, immédiatement.
   Vocabulaire : *Bank / Bank Up / Bank Down*, *Preset within Bank* (Fractal), *Slot* (Kemper), *Rig*,
   *Program* (Eventide), *Patch / Memory* (Boss, Hotone), *Pedalboard* (MOD).
2. **La banque visée est une file d'attente** : la cible s'affiche (noms, LED clignotantes), le son ne change
   qu'à l'appui sur l'emplacement ; une **expiration** (quelques secondes) ou un **geste d'annulation** (TEMPO,
   TAP) ramène au son courant. Vocabulaire : *queue / bank queue* (Line 6), *cue up* (Eventide), *Blinking
   Mode* (Neural), *Pending* (Kemper), *Wait / pre-select* (Hotone), *Preset Load: None* (Fractal).
3. **Le pas à pas est un mode alternatif, pour une setlist fixe**, et il charge à chaque pas. Vocabulaire :
   *Preset Up/Down*, *Inc/Dec* (Fractal, Eventide), *Rig Next/Previous* (Kemper), *Patch +1/−1* (Boss), *Scroll
   Mode* (Line 6), *without a bank queue*.
4. **On réduit la liste avant de la parcourir** : *Setlist* (Line 6, Neural, Fractal, HeadRush), *Playlist /
   User List* (Eventide), *Performance* (Kemper), *Views / Favorites / Sort Order / Tags* (Kemper), *Active
   Banks* (Strymon), *Lower/Upper Limit* (Fractal). Le conseil unanime : préparer l'ordre du concert.
5. **La position s'affiche comme « banque + lettre » ou « n/N » avec le nom**, et le switch montre sa
   destination (*Destination*, *Current*, *Bank +1*) ; un mode grand format pour la scène (*Stage*, *Name View*,
   *Gig View*).
6. **Le maintien a un sens établi** : 0,5 s environ (Fractal 0,25–2 s, Neural 0,5–1 s), fonction secondaire
   (banque, accordeur, mode) ; il **ne fait défiler que chez Kemper, Eventide et Mooer**, sans accélération
   documentée. Vocabulaire : *Hold / Hold function / Press and Hold Timeout*, *Holding will initiate scrolling*.
7. **La coupure au changement est admise et masquée** : *Spillover / Trails / Tail* des delays et reverbs
   (0–30 s chez Eventide), *Ignore Redundant PC*, et un niveau intermédiaire sans coupure (*Scene*, *Snapshot*,
   *Channel*) pour l'intra-morceau. Ordres de grandeur : 18–80 ms (Fractal avant fw 23), ≈ 60 ms (Nano Cortex).

**Ce qui diverge**

- **Boucle ou butée** : Fractal propose les deux (*Wrap*), Strymon borne, les autres ne disent rien ; les
  utilisateurs Kemper veulent la boucle.
- **Appui ou relâchement** : relâchement par défaut quand des combos existent (Line 6 Scroll, ToneX RELEASE,
  Nano Cortex, Kemper combos), avec la latence que les joueurs dénoncent ; Fractal tire le Tap à l'appui quand
  aucun Hold n'est assigné, et offre *SWITCH UP* pour tirer le Hold au relâchement.
- **Immédiat ou différé au changement de banque** : choix explicite chez Hotone (*Initial / Wait*), Kemper
  (*Performance Load*) et Fractal (*Preset Load*) ; imposé ailleurs (file chez Line 6/Neural/Strymon/Anagram en
  mode Preset, immédiat chez MOD et HeadRush Stomp Mode).
- **Captures/IR au pied** : seul le Nano Cortex les fait défiler directement (encodeurs au pied) ; partout
  ailleurs la capture est un paramètre de preset, et la bibliothèque se trie sur ordinateur.
- **Taille de banque** : fixée par le nombre de switchs (3 à 8) sauf Fractal (1–12) ; Kemper fait varier le
  pas (1 ou 5) plutôt que la banque.

**Pour un pédalier à 4 switchs (lecture de l'auteur, [inférence])** : le marché ne sait pas parcourir des
centaines d'entrées au pied autrement qu'en les réduisant d'abord (favoris, vue, setlist) puis en avançant par
groupes de la taille du pédalier avec aperçu et confirmation ; le pas à pas et le maintien-défilement servent
les listes de quelques dizaines, et ils doivent dire clairement s'ils chargent en passant ou seulement en
visant.
