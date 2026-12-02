# État édité non enregistré, dialogues de confirmation et motifs « annuler plutôt que confirmer » — pratiques du marché (multi-effets, pédales, logiciels live, outils terminal)

Notes de recherche, 2 décembre 2026. Sources : manuels officiels (versions 2022-2025 sauf mention), forums officiels, code source. Les citations sont dans la langue d'origine, au plus deux phrases. Les déductions sont marquées **[inférence]**. Quand un manuel a été lu en copie locale (PDF converti en texte) sans URL retrouvée, c'est signalé dans « Gaps ».

Légende des comportements observés : **JETTE** = les modifications sont perdues sans question au changement de preset ; **GARDE** = elles survivent (tampon temporaire) jusqu'à un changement plus large ; **DEMANDE** = une fenêtre bloque le changement.

---

## Question 1 — (A) Que fait l'appareil d'un preset édité non enregistré quand le musicien change de preset/scène/banque au pied, au panneau ou par Program Change MIDI ?

### Takeaway
La norme des multi-effets de scène est **JETTE sans demander** (Line 6, Boss, Neural, Hotone, Strymon, Eventide sur la pédale, Kemper dès que le changement vient du pied/MIDI). Deux nuances : Kemper et Fractal distinguent la provenance du changement (panneau/éditeur = édition conservée, pied/MIDI = « temporary tweaks » jetés), et seuls Fractal (option globale, désactivée par défaut, « OFF before performing! ») et Eventide H90 Control (logiciel, pas la pédale) **DEMANDENT**. Aucun appareil ne « parque » explicitement les modifications ; le QC offre un Undo après coup, Kemper et Fractal gardent un tampon temporaire par niveau (Performance / scènes).

### Cited Findings

**Kemper Profiler (Head/Rack/Stage, mode Performance) — GARDE au panneau, JETTE au pied/MIDI, jamais de question**
- Manuel principal (passage identique dans le Main Manual 5.5 p. 189-190, copie locale, et cité par le modérateur Kemper Burkhard) : « While navigating Slots within a Performance via the left and right RIG navigation cross buttons, any modifications (e.g. loading another Rig, or cranking up Gain) are interpreted as editing, and will be retained until you move to another Performance. Don't forget to store before you load another Performance, if you want to make those modifications permanent. » — [Forum Kemper, thread 48185, citation du manuel par Burkhard, 16/02/2020](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Même manuel, paragraphe suivant (copie locale 5.5 p. 190) : « As soon as you load another Slot from your foot controller, any former modifications within that Performance are interpreted as temporary tweaks during a live performance, and will be discarded immediately. [...] This way, you can always be sure that Slots will be loaded in their original, predictable state during live performances. » — résumé concordant dans les résultats de recherche renvoyant aux threads [50715](https://forum.kemper-amps.com/forum/thread/50715-slot-loading-behavior-using-remote-within-a-performance) et [48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Rationale officiel (Burkhard, modérateur Kemper, 16/02/2020) : « The intend is, that you don't always have to press STORE before you move to another Slot ». Et : « Your original stored Performance doesn't change before you press STORE again. » — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Le simple fait de tourner BROWSE charge un autre Rig dans le tampon temporaire du slot, ce que des utilisateurs vivent comme un écrasement : steinweiner (14/02/2020) « In performance mode, if I accidentally turn the browse button, it instantly saves whatever profile comes up » ; « There is no "undo" when this happens ». Burkhard répond : « A load of another Rig via BROWSE knob just changes the temporary edit buffer. » — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Rig Manager connecté change le comportement : Kellerblues (16/03/2023) « Disconnect Rig Manager and it will do it. While connected the system assume you're editing and keep temporarily the changes » — [Forum Kemper 59643](https://forum.kemper-amps.com/forum/thread/59643-is-there-a-way-to-have-setting-revert-back-when-changing-between-performance-slo)
- Aucun dialogue « non enregistré » n'existe sur le Profiler : la seule protection est le bouton STORE et UNDO/REDO (voir Q3).

**Line 6 Helix / HX Stomp (firmware 3.80) — JETTE sans question au changement de preset ; réglage global pour les snapshots**
- Manuel HX Stomp 3.80 : « TIP: To retain your changes, remember to Save after making edits before switching to a different preset (see next section). Once a preset change is made, all edited settings in an unsaved preset are discarded. » — [HX Stomp 3.80 Owner's Manual (Rev D), p. 16](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- Snapshots, réglage « Global Settings > Preferences > Snapshot Edits » : « Recall—Any snapshot edits are recalled when jumping from snapshot to snapshot » / « Discard—Any snapshot edits are discarded when jumping from snapshot to snapshot and appear as the preset was last saved. If you want to save changes made to the current snapshot while Snapshot Edits is set to "Discard," press the [VIEW] and ACTION buttons together twice to save before selecting another snapshot. » — [HX Stomp 3.80 manual, p. 44](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- Indicateur du réglage : « The camera icon on the Play screen shows you the Snapshot Edits setting at a glance—When set to "Recall," the camera is gray; when set to "Discard," the camera is red. » — [HX Stomp 3.80 manual, p. 44](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- Même en mode Recall, le changement de preset efface tout : « NOTE: Don't forget to save before changing to a different preset to store all your snapshot settings! » — [HX Stomp 3.80 manual, p. 44](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- Confirmation forum (silverhead, 06/02/2023) : « When you leave a preset without saving it any edits to the preset are lost. » — [Line 6 forum 37324](https://line6.com/support/topic/37324-easy-way-to-revert-back-or-undo-preset-changes/)
- Pratique communautaire : Recall pour éditer, Discard pour jouer ; raccourci « press ACTION and <PAGE to quickly switch Preferences > Snapshot Edit behavior between RECALL (gray) and DISCARD (red) » — [Line 6 forum 36656](https://line6.com/support/topic/36656-hx-stomp-only%E2%80%94shortcut-press-action-andpreferences-snapshot-edits-value)

**Fractal Audio FM3/FM9/Axe-Fx III — JETTE par défaut ; option « Prompt on Edited Preset Change » (OFF conseillé en concert) ; scènes = tampon temporaire ; « Scene Revert »**
- « When you change the current preset in any way, the front panel "EDITED" LED lights until you STORE or load a new preset. » — [FM3 Owner's Manual (firmware 7.x), p. 53](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Option globale : « Prompt on Edited Preset Change — When set to ON the unit will prompt before changing presets if the current preset has been edited. This spares you from accidentally losing your edits. NOTE: Be sure to change this to OFF before performing! » — [FM3 manual, Setup > Global, p. ~99](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Scènes (changement pied/MIDI) : « Scene changes typically persist until you either save them or discard them by loading a different preset. However, changes made via footswitches or MIDI can behave differently, depending on a global setting called Scene Revert. With Scene Revert turned ON, scene changes are discarded as soon as you load a new Scene via footswitches or MIDI message. » — [FM3 manual, p. 58](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Même source, tableau Setup : « "OFF" (Default): Scene edits are RETAINED across Scene changes as long as you do not change PRESETS. [...] "ON": Scene edits are LOST if you change the Scene without saving. [...] This makes Scene changes feel more like traditional preset changes. » et « IMPORTANT: Scene Revert does NOT apply to scene changes from FM3-Edit or the front panel. » — [FM3 manual, p. 58 et 105](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Historique : le réglage « Prompt on Edited Preset Change » est apparu avec le firmware Axe-Fx III 1.09 ; la note de version conseille déjà de le couper avant de jouer — [Axe-Fx III release notes (forum Fractal)](https://forum.fractalaudio.com/goto/post?id=1654896)

**Neural DSP Quad Cortex — JETTE sans question ; Undo possible juste après**
- Manuel officiel : « When a Preset has unsaved changes, its name will appear in italic text. » ; redémarrage : « Any unsaved changes will be lost. » — [Quad Cortex manual, Saving Presets / Power & Locking](https://neuraldsp.com/manual/quad-cortex)
- Le manuel ne décrit aucun avertissement au changement de preset ; le forum le confirme (devillesparky, 17/06/2026) : « Currently it just lets you switch presets with unsaved changes » ; « I lose changes I make while distracted and at practice all the time this way. » — [Neural Unity 22480](https://unity.neuraldsp.com/t/switching-presets-with-unsaved-changes/22480)
- Récupération par Undo (xush, 07/08/2025) : « the QC lets you UNDO a change, even if that change was moving to a different preset and losing your work up to that point. » — [Neural Unity 19149](https://unity.neuraldsp.com/t/offer-to-save-presets-with-unsaved-changes-before-just-letting-you-switch-presets-and-lose-your-changes/19149)
- Opposition à un prompt sur scène (youthbass, 07/08/2025) : « I wouldn't want an extra screen slowing down the transition to another patch when I'm on stage. » — [Neural Unity 19149](https://unity.neuraldsp.com/t/offer-to-save-presets-with-unsaved-changes-before-just-letting-you-switch-presets-and-lose-your-changes/19149)

**Boss GT-1000 / GT-1000CORE — JETTE sans question**
- « When you want to save a patch you have created, save it as a user patch by following the procedure below. If you do not save the patch, the edited settings will be lost when you turn off the power or switch to another patch. » — [GT-1000 Owner's Manual, p. 8](https://www.adorama.com/col/productManuals/BSGT1000.pdf) ; même phrase dans le [GT-1000CORE Parameter Guide, p. 56](https://static.roland.com/assets/media/pdf/GT-1000CORE_parameter_eng05_W.pdf)
- Exception : le mode PEDALBOARD n'a pas de patch, donc rien à perdre : « In pedalboard mode, there is no concept of patches or memories; the content of your editing is remembered without requiring you to execute a Write operation. » — [GT-1000 Owner's Manual, p. 5](https://www.adorama.com/col/productManuals/BSGT1000.pdf)
- BOSS Tone Studio : « saving edits overwrites the patch in the GT-1000 unit. The previous settings cannot be recovered. » — [Roland, BTS GT-1000 guide](https://static.roland.com/assets/media/pdf/BTS_GT-1000_eng05_W.pdf)

**Strymon BigSky MX / TimeLine — JETTE (pas de dialogue), indicateur LED ambre**
- Le manuel BigSky MX ne contient aucune phrase sur la perte des réglages au changement de preset (recherche « unsaved / without saving / discard » sans résultat dans le PDF) ; il insiste sur la sauvegarde : « Once you've dialed in all the knobs and parameters for the current preset, be sure to Save and optionally rename the preset to retain all settings. » — [BigSky MX User Manual Rev B, p. 15](https://www.strymon.net/manuals/BigSky_MX_UserManual_RevB.pdf)
- **[inférence]** Pas de tampon ni de question : changer de preset/banque au pied ou par PC recharge le preset enregistré, les modifications (LED ambre) sont perdues.

**Eventide H90 — pédale : JETTE (astérisque) ; logiciel H90 Control : DEMANDE (Yes/No/Cancel)**
- H90 Control : « If your current Program has unsaved changes, you will be prompted to save it before the new Program is loaded. • Click "Yes" to load the new Program after saving the changes. • Click "No" to load the new Program without saving the changes. • Click "Cancel" to stay on the current Program. » — [H90 Manual v1.9.7, §10 H90 Control, « Unsaved Changes »](https://cdn.eventideaudio.com/manuals/h90/1.9.7/_static/141385_EventideH90Manual_v1.9.7.pdf)
- Sur la pédale, seul l'astérisque avertit : « Just like the pedal, you will see an asterisk whenever any parameter is changed next to to Program's name indicating unsaved changes. » — [H90 Control, Edit Menu](https://cdn.eventideaudio.com/manuals/h90/1.9.7/content/h90-control/edit.html)
- **[inférence]** Le manuel de la pédale ne décrit aucune question à la sélection d'un Program au pied ou par PC : la pédale jette, seul l'éditeur demande.

**Hotone Ampero II Stomp — JETTE, rappel répété dans le manuel**
- « Remember that turning the effect slots on/off and adjusting parameters will change the current patch. If you switch patches or turn the unit off before saving your changes, the changes will be lost. » — [Ampero II Stomp Online Manual (firmware 1.0.2-1.1.0), p. 26](https://www.qloud.ar/SITES/IMG/casa-libertella-03-2020/156428-ampero-ii-stomp_online-nbsp;manual_en_firmware-v1.0.2-v1.1.0.1661501776262.pdf)
- Scènes = tampon temporaire dans le patch : « 1. Scene 2/3 settings will be temporarily saved when you switch to another scene in current patch. 2. After editing a scene, if you switch to another patch, all scene settings will be lost. Please remember to save first. » — [Ampero II Stomp manual, p. 51](https://www.qloud.ar/SITES/IMG/casa-libertella-03-2020/156428-ampero-ii-stomp_online-nbsp;manual_en_firmware-v1.0.2-v1.1.0.1661501776262.pdf)

**Empress ZOIA — JETTE (pas d'indicateur, pas de question au changement de patch)**
- « Whether a module is selected or not, you can save your patch by pressing save. It is always a good idea to save often. » et conseil de versionner les noms « to prevent accidental overwriting. (ie. Hot Fuzz 3) » — [ZOIA manual, p. 24](https://assets.empresseffects.com/manuals/ZOIA.pdf)
- Seul le menu Config demande : « Save and exit?: Press this to save any changes you have made and return. If you press back instead, your changes will not be saved. » — [ZOIA manual, Config Menu](https://assets.empresseffects.com/manuals/ZOIA.pdf)

**MOD Dwarf — snapshots en mémoire seulement ; le GUI web DEMANDE, l'appareil ne demande pas**
- Rapport de perte (bug report) : « if you overwrite an existing snapshot or save a new snapshot with a new name, your changes will get lost when you change to another pedalboard » ; « there's no 'save pedalboard' command on the LCD UI » — [Forum MOD 10755](https://forum.mod.audio/t/data-loss-overwriting-creating-a-new-snapshot-on-the-device-is-forgotten/10755)
- Rationale de l'équipe MOD pour ne pas enregistrer le snapshot courant avec le pedalboard : « so that you can experiment with the current snapshot and don't save it by mistake » — [Forum MOD 6073](https://forum.moddevices.com/t/main-save-pedalboard-does-not-affect-snapshots/6073)
- Le GUI web affiche un message « unsaved changes » quand on charge/crée un pedalboard, parfois à tort (unbracketed, 02/03/2023, release 1.13.0) ; falkTX (dev) attribue le faux positif à un plugin qui modifie son propre paramètre — [Forum MOD 9277](https://forum.mod.audio/t/new-pedalboard-switch-pedalboard-always-prompts-to-save-changes/9277)

### Inferences
- **[inférence]** Le marché converge : le changement de son au pied/MIDI est un geste de concert et ne doit jamais être bloqué ; la perte des modifications est le prix accepté, compensé par (a) un indicateur visible, (b) un geste de sauvegarde court (double SAVE, hold), (c) parfois un Undo.
- **[inférence]** La seule exception « DEMANDE » matérielle (Fractal) est livrée désactivée et documentée comme à couper avant le concert ; les témoignages (Q5) la jugent impraticable dès qu'on utilise des scènes.
- **[inférence]** Le modèle « tampon temporaire par niveau » (Kemper : édits gardés en changeant de slot au panneau, jetés au pied ; Fractal : édits de scène gardés tant qu'on reste dans le preset ; Ampero : idem) est le compromis le plus proche de « parquer » : il distingue *naviguer en éditant* (on garde) de *jouer* (on recharge propre).

### Gaps
- Manuel principal Kemper OS 11 (Stage/Head) : URL non retrouvée (page downloads chargée dynamiquement) ; le texte cité provient du Main Manual 5.5 (copie locale) et d'une citation du manuel par un modérateur Kemper en 2020. Le Player Main Manual OS 11.0 (copie locale, p. 33) dit : « Remember – any unsaved edits will disappear as soon as you load another Rig! » — URL non retrouvée.
- Manuel FM9 (copie locale, firmware 3.x) : même réglage, reformulé « This may save you from accidentally losing your edits. NOTE: Be sure to change this to OFF before performing! » — URL non vérifiée.
- Strymon : aucune phrase explicite du manuel MX sur la perte à la sélection ; comportement déduit.
- Chase Bliss et Mooer : rien de probant trouvé (une recherche, résultats hors sujet).

---

## Question 2 — (B) Quels dialogues de confirmation existent, avec quel texte, quelle touche répond, quel défaut, un pied peut-il répondre, y a-t-il un délai, un PC entrant les ferme-t-il ?

### Takeaway
Les dialogues des multi-effets sont rares, courts (« Clear all blocks? » / « Cancel OK » ; « Press ENTER to confirm » ; « ARE YOU SURE TO CONTINUE? ») et réservés aux opérations destructrices d'atelier (effacer, réinitialiser, écraser un nom existant). Ils se répondent au **panneau** (bouton/encodeur), jamais au pied, sauf le H90 où la sélection d'un Program au pied se confirme au pied ou se **désélectionne d'elle-même après quelques secondes** (seul délai documenté). La sauvegarde elle-même ne demande pas de confirmation : elle *est* la confirmation (appuyer SAVE/STORE/WRITE deux fois).

### Cited Findings

**Line 6 HX Stomp 3.80 (dialogues au panneau : Knob 3 = OK, Knob = Cancel)**
- « Clear all blocks? » avec boutons « Cancel » / « OK » : « 3. Press Knob 3 (OK). » — [HX Stomp 3.80 manual, p. 16](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- « Clear all assignments? », « Clear all controllers? », « Clear all Commands? » (même mise en page Cancel / OK) — [HX Stomp 3.80 manual, p. 46, 48, 53](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- Sauvegarde = double appui, sans dialogue : « SHORTCUT: To quickly save any changes to the current preset, press [VIEW] and ACTION together twice. Remember the mantra—save early and save often! » — [HX Stomp 3.80 manual, p. 17](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)
- Helix Stadium (2025) : écraser un *autre* preset ouvre un avertissement « permanently deleted » avec bouton de confirmation « Yes, Overwrite » ; sauvegarde rapide « press Save twice » ou footswitch « FS4 (Quick Save) » en mode More — [Helix Stadium manual, Saving Presets](https://manuals.line6.com/en/helix-stadium/live/saving-presets-preset-templates)
- Pas de « Discard changes? » trouvé dans le manuel HX Stomp 3.80 ni les threads ; la communauté note que le Helix écrase sans demander (zooey, 06/01/2017 : « is arguably poor UI interaction, but might not exactly be called a bug. ») — [Line 6 forum 24951](https://line6.com/support/topic/24951-helix-overwriting-presets-without-prompting/)

**Fractal FM3/FM9 (ENTER confirme, EXIT annule ; aucune réponse au pied documentée)**
- Édition : « Press ENTER to confirm or EXIT to cancel changes. » — [FM3 manual, p. 44](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Réinitialisations : « Reset System Parameters [...] You will be prompted to press ENTER to confirm. Clear All Presets [...] You will be prompted to press ENTER to confirm. » — [FM3 manual, Utilities, p. ~108](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Store : « Press STORE to show the STORE page. Turn the VALUE wheel or B knob if you wish to save to a different location. » puis ENTER — [FM3 manual, p. 53](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Le prompt « edited preset » (option ON) bloque le changement : Guitarsolo (12/01/2021) décrit « a reddish warning window that the preset contains unsaved changes » qui « forces me to select either ENTER or EXIT in order to proceed ». IronSean : désactiver le réglage, « highly impractical for live use » avec les scènes — [Forum Fractal 169151](https://forum.fractalaudio.com/threads/changing-preset-after-a-scene-change.169151/)
- Note sur « Volume Increment/Decrement » (fonctions footswitch qui *sauvegardent*) : « IMPORTANT! Any unsaved changes such as altered effect parameters or bypass states will also be stored when either of these functions is triggered! » — [FM3 manual, p. ~107](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)

**Kemper (STORE = trois soft buttons, pas de question)**
- « Pressing Store in Browser Mode will offer you three different options via the soft buttons: "Replace" will overwrite the currently selected Rig with the new version while keeping the original name, "Store as" will save the Rig under a new name and won't delete the original Rig. "Rename" will allow you to change the name of the current Rig. » — Main Manual 5.5 p. 31 (copie locale) ; mode opératoire concordant [Forum Kemper 61385](https://forum.kemper-amps.com/forum/thread/61385-how-to-save-changes-to-a-profile)
- Rig Manager n'a pas de bouton Store (Burkhard, 14/02/2020 : « Rig Manager has no STORE button. ») ; l'Editor en a — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)

**Boss GT-1000 (WRITE deux fois ; EXIT annule ; pas de « Are you sure »)**
- « 1. Press the [WRITE] button. 2. Press knob [1] to select "WRITE" (PATCH WRITE). 3. Use knob [1] to select the save-destination (U01-1–U50-5). [...] 4. Press the [WRITE] button once again. » — [GT-1000 Owner's Manual, p. 8](https://www.adorama.com/col/productManuals/BSGT1000.pdf)
- Pour les opérations EXCHANGE/INITIALIZE/INSERT : « If you decide to cancel without exchanging, press the [EXIT] button a several times. You'll be returned to the Play screen. » — [GT-1000CORE Parameter Guide, p. 56](https://static.roland.com/assets/media/pdf/GT-1000CORE_parameter_eng05_W.pdf)

**Neural DSP Quad Cortex (écran tactile)**
- Save : « Tap the SAVE icon in the top-right corner to save your changes and overwrite the existing Preset configuration. » ; « Save as… » via le menu contextuel « to keep the original Preset unchanged » — [QC manual, Saving Presets](https://neuraldsp.com/manual/quad-cortex)
- Factory reset : « FACTORY RESET: Restore to factory settings and/or remove user data from the device. » ; Recovery : « Actions made in the Recovery Options menu are permanent and cannot be undone. » — [QC manual, Device Settings / Recovery](https://neuraldsp.com/manual/quad-cortex)
- MIDI : « IGNORE DUPLICATE PC — When enabled, prevents Presets from being reloaded if the same MIDI Program Change (PC) message is received repeatedly. » — [QC manual, MIDI Settings](https://neuraldsp.com/manual/quad-cortex)

**Strymon BigSky MX (hold = Save, push = confirmer ; reset par geste à l'allumage)**
- « 1 Push and hold the TYPE encoder for two seconds to enter the Save screen. 2 To save to the current location, skip to step 3. » — [BigSky MX manual Rev B, p. 15](https://www.strymon.net/manuals/BigSky_MX_UserManual_RevB.pdf) ; QuickStart : « To save to the current preset location - Push and release TYPE. » — [BigSky MX QuickStart](https://www.strymon.net/manuals/BigSkyMX_QuickStart_RevB.pdf)
- Reset global sans dialogue, par geste : « disconnect the power from BigSky MX, then hold the TYPE encoder while connecting power until you see the RESET GLOBALS message appear on the display. » — [BigSky MX manual, p. 54](https://www.strymon.net/manuals/BigSky_MX_UserManual_RevB.pdf)
- « Performing the Reset Presets action restores all BigSky MX factory presets. » — [Strymon support BigSky MX](https://www.strymon.net/support/bigsky-mx/)

**Eventide H90 (hold = Save ; confirmations par Quick Knob ; délai documenté)**
- « Press and hold the Programs Button to save a Program. » ; « Press and hold the Presets Button to save a Preset. » ; « If a preset already exists with the name you have chosen, you will be prompted to overwrite the existing preset. » — [H90 Manual v1.9.7, §6.1.1 et §6.3](https://cdn.eventideaudio.com/manuals/h90/1.9.7/_static/141385_EventideH90Manual_v1.9.7.pdf)
- Confirmation d'un changement global : « A prompt will appear to confirm or cancel the change. Press Quick Knob 3 to confirm, or press Quick Knob 1 to cancel. » — [H90 Manual, §7 System Menu](https://cdn.eventideaudio.com/manuals/h90/1.9.7/_static/141385_EventideH90Manual_v1.9.7.pdf)
- **Sélection au pied avec délai** (Select Mode) : « Press the P (Active) Footswitch, or the Select Knob, to load the highlighted Program. The Active LED and the Program Number will blink until the selection is confirmed. The highlight will revert after a few seconds if the Active Footswitch or the Select Knob are not pressed. » — [H90 Manual, §5 Select Mode](https://cdn.eventideaudio.com/manuals/h90/1.9.7/_static/141385_EventideH90Manual_v1.9.7.pdf)

**Hotone Ampero II Stomp (dialogue de reset en capitales)**
- Après Factory Reset : « P01-1~P21-5 WILL BE RESET. ARE YOU SURE TO CONTINUE? » / « ALL DATA WILL BE RESET. ARE YOU SURE TO CONTINUE? » — [Ampero II Stomp manual, Factory Reset](https://www.qloud.ar/SITES/IMG/casa-libertella-03-2020/156428-ampero-ii-stomp_online-nbsp;manual_en_firmware-v1.0.2-v1.1.0.1661501776262.pdf)
- Save Menu tactile avec icônes « Confirm saving » et « Cancel saving and exit » — [Ampero II Stomp manual, p. 55-56](https://www.qloud.ar/SITES/IMG/casa-libertella-03-2020/156428-ampero-ii-stomp_online-nbsp;manual_en_firmware-v1.0.2-v1.1.0.1661501776262.pdf)

**Empress ZOIA (save continue, back annule)**
- « DELETE A PATCH — Scroll to a patch from the patch list and press delete. A confirmation screen will come up. Press save to continue or back to abort. » — [ZOIA manual, p. 25](https://assets.empresseffects.com/manuals/ZOIA.pdf)

### Inferences
- **[inférence]** Convention transversale : la touche qui a *ouvert* l'action la confirme (SAVE/WRITE/STORE une seconde fois, « save to continue »), et la touche de sortie (EXIT/back/Cancel/Knob 1) annule. Le défaut implicite est donc « annuler » : ne rien faire ou appuyer sur la touche de sortie ne détruit rien.
- **[inférence]** Aucun manuel ne documente qu'un footswitch réponde à un dialogue d'écrasement ou de reset ; les seuls gestes de confirmation au pied sont (a) le H90 Select Mode (le même switch confirme, l'inaction annule par délai) et (b) les « Quick Save » dédiés (Helix Stadium FS4).
- **[inférence]** Aucun manuel ne décrit ce qu'un PC MIDI entrant fait à un dialogue ouvert ; le FM3 note que « Scene Revert does NOT apply to scene changes from FM3-Edit or the front panel », signe que la provenance (pied/MIDI vs panneau) est une dimension explicitement modélisée.

### Gaps
- Texte exact de la fenêtre Fractal « Prompt on Edited Preset Change » : non trouvé dans les manuels (seulement la description « reddish warning window » et « ENTER or EXIT » par un utilisateur).
- Texte exact du prompt web MOD (« unsaved changes ») : capture d'écran non reproduite dans le thread ; wiki MOD inaccessible (404).
- Délais : aucun autre délai que le H90 Select Mode n'a été trouvé ; le QC n'en documente pas.

---

## Question 3 — (C) Motifs « annuler plutôt que confirmer » et affichage de l'état modifié

### Takeaway
Quatre mécanismes remplacent la question : (1) **recharger le preset enregistré** par le même geste (Fractal « Ignore Redundant PC » OFF, Helix tourner le sélecteur, Kemper changer de Performance) ; (2) **« 2nd Press = Previous »** pour revenir au preset/banque/scène/canal précédent (Fractal) ; (3) **Undo/Redo** (Kemper boutons dédiés, QC Undo même après changement de preset, HX Edit) ; (4) **tampon temporaire par niveau** (Kemper, Fractal scènes, Ampero scènes, MainStage « Keep current value »). L'état modifié s'affiche par LED (Fractal « EDITED », Strymon vert→ambre), par signe typographique (« E » Line 6, « * » Eventide/QC, italique QC), par couleur de ligne (Kemper Rig Manager vert→rouge) ou par bouton allumé (Helix Stadium Save blanc vif).

### Cited Findings

**Revert par re-sélection / PC redondant**
- Fractal : « Ignore Redundant PC — [...] With this setting "OFF", a preset will be reloaded—all changes discarded—when it is selected again via PC. This allows you, for instance, to load a preset, use various "Instant Access" switches to bypass effects, and then stomp the footswitch that originally selected the preset to have it revert to its saved state. » — [FM3 manual, Setup > MIDI/Remote, p. 106](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Helix (silverhead, 16/11/2018) : tourner le sélecteur d'un cran et revenir : « The second rotation reloads the original preset and changes are gone. » ; reginaldStjohn : « If you load another preset and then go back to the one you were editing your changes should be gone. » — [Line 6 forum 37324](https://line6.com/support/topic/37324-easy-way-to-revert-back-or-undo-preset-changes/)
- Kemper (musicmad, 15/02/2020) : « You need to navigate to another rig in another performance and back in order the revert they changes. » — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- QC : « IGNORE DUPLICATE PC [...] prevents Presets from being reloaded if the same MIDI Program Change (PC) message is received repeatedly. » (donc OFF = recharge) — [QC manual, MIDI Settings](https://neuraldsp.com/manual/quad-cortex)

**« 2nd Press = Previous » (Fractal, Footswitch Functions Guide v1.3, avril 2022)**
- Preset : « 2nd Press = Previous – When turned on, allows you to switch back to the previous preset — whichever one was loaded prior to activating this footswitch. » — [Fractal Footswitch Functions Guide, p. 5](https://www.fractalaudio.com/fas-ffg)
- Banque : « 2nd Press = Previous – When turned on, allows you to switch back to the "Previous" bank. » ; Scène : « 2nd Press = Previous Scene – When turned on, allows you to tap again to toggle back to the previous scene. » ; Canal : « The other option for 2nd Press is "Previous Channel". This allows toggling back to whichever channel was selected prior to using this footswitch to change it. » — [Fractal FFG, p. 3, 7, 8](https://www.fractalaudio.com/fas-ffg)
- LED associée : « The LED ring is bright when the designated preset is loaded, otherwise dim. » — [Fractal FFG, p. 5](https://www.fractalaudio.com/fas-ffg)

**Undo / Redo / Compare**
- Kemper, boutons physiques : « With the UNDO and REDO buttons you can revise, or step back-and-forth through any modifications you have made to the settings within the current Rig. » et « If you changed a parameter setting, but want to return to the previous value, you can use the UNDO button [...] this is a great way to compare two settings. » — Main Manual 5.5 p. 31 et 15 (copie locale) ; thread concordant [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- QC : Undo restaure tout le preset perdu si pressé juste après le changement (xush, 2025) — [Neural Unity 19149](https://unity.neuraldsp.com/t/offer-to-save-presets-with-unsaved-changes-before-just-letting-you-switch-presets-and-lose-your-changes/19149) ; Cortex Control : « UNDO ACTION » (Cmd/Ctrl+Z), « REDO ACTION » — [QC manual, Keyboard Shortcuts](https://neuraldsp.com/manual/quad-cortex)
- Helix : « We now have an "undo" feature, which is great. » (jfk049, 29/03/2020) et « You can still Cancel with Mode footswitch to take you back into the preset you were editing » (phil_m) — [Line 6 forum 54837](https://line6.com/support/topic/54837-save-prompt-on-helix/)
- Strymon BigSky MX, repère de la valeur enregistrée (compare visuel) : « Additionally, for all "menu" and "slider" type parameters, an outline arrow symbol appears indicating the last-saved value for reference. » — [BigSky MX manual, p. 18](https://www.strymon.net/manuals/BigSky_MX_UserManual_RevB.pdf)
- Line 6 snapshots comme outil de comparaison : « Worried that further tweaking might make your tone worse, not better? Snapshots are a great way to compare minor changes between tones without having to take your hands off the guitar. » — [HX Stomp 3.80 manual, p. 44](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)

**Tampon temporaire / « parquer »**
- Kemper : édits retenus « until you move to another Performance » (voir Q1) — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Fractal scènes : « Scene edits are RETAINED across Scene changes as long as you do not change PRESETS. » — [FM3 manual, p. 105](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Cantabile (proposition du développeur Brad, 18/07/2018) : « So I'm thinking of changing things so that songs can be closed, without being saved and without losing any changes. » — modifications gardées dans une copie de travail, « File -> Revert » pour revenir à l'enregistré — [Cantabile RFC 3116](https://community.cantabilesoftware.com/t/rfc-removing-prompt-to-save/3116)
- MainStage : réglage « On Patch Change » = « Reset to saved value » ou « Keep current value » ; « To preserve changes to parameter values when you change patches, choose "Keep current value." » ; retour arrière : « File > Revert to Saved » — [MainStage User Guide, How saving affects parameter values](https://support.apple.com/en-gw/guide/mainstage/mstg2ab24b77/mac)
- git (modèle « stash ») : refus de changer de branche avec modifications locales : « Your local changes to the following files would be overwritten by checkout:\n%%s » + « Please commit your changes or stash them before you switch branches. » — [git/unpack-trees.c](https://raw.githubusercontent.com/git/git/master/unpack-trees.c)

**Indicateurs d'état modifié**
- Line 6 : « Whenever a preset has been edited from its last-saved state, a small "E" indicator appears to the preset title's right, in both the Play and Edit view screens. » — [HX Stomp 3.80 manual, p. 17](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf) ; le « E » concerne le preset, pas le snapshot — [Line 6 forum 23051](https://line6.com/support/topic/23051-why-do-some-patches-always-show-e-edited)
- Helix Stadium : bouton Save « lights bright white » quand le preset est édité, « dims again » après sauvegarde — [Helix Stadium manual](https://manuals.line6.com/en/helix-stadium/live/saving-presets-preset-templates)
- Fractal : LED « Edited lights whenever the current preset has been altered but not saved. » ; option « Indicate Edited on Scene Change — This determines whether or not the EDITED top panel LED (and corresponding graphic in the editor) is triggered by Scene changes or not. » — [FM3 manual, p. 21 et 99](https://www.fractalaudio.com/downloads/manuals/FM3/FM3-Owners-Manual.pdf)
- Strymon BigSky MX : « Whenever a preset's knob or parameter value has been changed, the currently lit A or B footswitch LED will change color from bright GREEN to AMBER to indicate that the preset is currently in an edited state. » — [BigSky MX manual, p. 18](https://www.strymon.net/manuals/BigSky_MX_UserManual_RevB.pdf) ; BigSky/TimeLine d'origine : « A & B LEDS: Green if active. Amber if the preset has been edited. Off if bypassed. » — [BigSky User Manual Rev D](https://www.tubesoundbcn.com/img/manual/BigSky_UserManual_RevD.pdf)
- Neural QC : nom en italique (manuel) et astérisque (forum) : Doublehelix (23/09/2025) « It shows the preset name in italics and shows an asterisk next to the preset name. » ; onesecondglance : « Changing scene marks the preset as "edited" » — [Neural Unity 19666](https://unity.neuraldsp.com/t/screen-shows-asterisk-when-changing-scenes/19666)
- Eventide H90 : astérisque à côté du nom du Program (pédale et logiciel) — [H90 Control Edit Menu](https://cdn.eventideaudio.com/manuals/h90/1.9.7/content/h90-control/edit.html)
- Kemper Player / Rig Manager : « Edits to a Rig are indicated by the corresponding line in the Rig Manager list changing its color from green to red, and are not yet permanent. » — Player Main Manual OS 11.0 p. 33 (copie locale, URL non retrouvée, voir Gaps)
- Faux positifs fréquents : pédale d'expression qui frétille (Helix, silverhead 06/02/2023 : « Hence the 'E'. ») — [Line 6 forum 37324](https://line6.com/support/topic/37324-easy-way-to-revert-back-or-undo-preset-changes/) ; changement de scène (QC, Fractal) ; plugin auto-modifiant (MOD, falkTX) — [Forum MOD 9277](https://forum.mod.audio/t/new-pedalboard-switch-pedalboard-always-prompts-to-save-changes/9277)

### Inferences
- **[inférence]** « 2nd Press = Previous » et « Ignore Redundant PC = OFF » sont les deux seuls motifs documentés qui donnent au **pied** un pouvoir d'annulation : revenir au son d'avant, ou recharger le son propre. Aucun ne protège les modifications ; ils rendent la perte volontaire et réversible côté *son*, pas côté *édition*.
- **[inférence]** Le problème récurrent des indicateurs est le faux positif (scène, expression, plugin) : un indicateur qui s'allume trop souvent perd sa valeur d'alerte, et un prompt déclenché par ce faux positif devient insupportable (cf. Fractal Q5). Fractal a dû ajouter « Indicate Edited on Scene Change » pour ça.

### Gaps
- Aucun produit matériel trouvé qui « parque » explicitement les modifications d'un preset pour les retrouver après avoir joué un autre preset (hors Undo immédiat du QC et tampon par Performance de Kemper). Cantabile l'a proposé (2018) puis abandonné le RFC.
- Kemper Player manual OS 11.0 : URL non retrouvée (copie locale uniquement).

---

## Question 4 — Logiciels live et outils terminal : prompts à la fermeture, options, et réponse par MIDI

### Takeaway
Les hôtes live documentent explicitement le conflit « prompt vs télécommande » : Cantabile offre un réglage Yes/No/Prompt et son développeur a tranché que **toute demande d'origine distante (réseau, MIDI binding) ne doit jamais afficher de prompt** ; Gig Performer demande à la fermeture (« a dialog will ask you if you want to save ») mais jette silencieusement les changements de widgets en setlist ; MainStage remplace la question par un réglage « On Patch Change » et « Revert to Saved ». Les outils terminal posent la question **avec le défaut sûr** : vim refuse (E37) et exige `!`, nano demande « Save modified buffer? » avec Y/N/^C, git refuse et suggère `stash`.

### Cited Findings

**Cantabile**
- Options → General → Save And Load, trois valeurs : « Yes: The file will be saved without prompting - changes will be preserved. » / « No: The file will never be saved - changes will be lost. » / « Prompt: You'll be prompted whether to save or not (and given the chance to cancel) » ; motivation : les prompts par défaut sont « completely unwanted » en concert — [Cantabile guide « Prompt to Save »](https://www.cantabilesoftware.com/guides/promptToSave)
- RFC du développeur Brad (18/07/2018) : « The VST spec doesn't include a concept of a "modified plugin". » ; en usage distant/headless, « prompting to save a changed song is problematic. » ; décision (20-23/07/2018) : « if the request to switch songs comes from the network api then just always save or always discard » ; Neil_Durant : « the same should maybe also apply if the request to switch songs is coming from a binding. » — [Cantabile RFC 3116](https://community.cantabilesoftware.com/t/rfc-removing-prompt-to-save/3116)
- Objection (JimboKeys, 07/08/2018) : « Could we at least bring back the "Prompt" option for MIDI song change? » ; Ade : « What's more disastrous? Having your live show hiccup? » ; Brad : « having prompts appear in any sort of remote control situation where the UI isn't visible » — [Cantabile RFC 3116](https://community.cantabilesoftware.com/t/rfc-removing-prompt-to-save/3116)
- Utilisateur désactivant le prompt (Roland_Robertson) : « I usually don't want to save those transient song changes that I make when playing live. » — [Cantabile RFC 3116](https://community.cantabilesoftware.com/t/rfc-removing-prompt-to-save/3116)

**Gig Performer**
- Guide 1.8 (2017) : « If you have any unsaved work, a dialog will ask you if you want to save your data first. » — [Gig Performer User Guide 1.8](https://www.gigperformer.com/downloads/docs/Gig%20Performer%20User%20Guide%201.8.pdf)
- En setlist, les changements de widgets ne sont pas sauvés (Musichandyman_Oscar, 08/07/2022) : « Changes made to settings of a rackspace are NOT SAVED when moving to the next song / song part in a setlist. » ; les rackspaces sont sauvés « when you say Yes to save the gig when leaving Gig Performer » — [Forum GP 11013](https://community.gigperformer.com/t/just-a-little-rant-about-saving-what-and-when/11013)
- Revert : pas de commande « Revert » ; en setlist, « When you switch back to it, the reverb value widget is reset to the last saved state. » (brandon, 18/03/2022) ; en mode rackspace, « changing them in the rackspace mode is always learned unless you employ the explicit value option. » — [Forum GP 9995](https://community.gigperformer.com/t/rackspace-revert-to-saved-settings/9995)
- Un utilisateur rapporte qu'après avoir seulement bougé des widgets globaux, « it does not ask me if I want to save the gig », qualifié de « minor bug » par un modérateur — [Forum GP 12762](https://community.gigperformer.com/t/my-global-rackspace-settings-dont-get-saved/12762)

**MainStage (Apple)**
- « If, however, you close the concert without saving, mapped parameters return to their previously saved values when you reopen the concert. » ; « File > Revert to Saved, and all the changes you have made since the last time you saved the concert are lost. » ; réglage « On Patch Change » (« Reset to saved value » / « Keep current value ») — [MainStage User Guide](https://support.apple.com/en-gw/guide/mainstage/mstg2ab24b77/mac)

**Ableton Live**
- Rien de spécifique trouvé sur le dialogue de fermeture ; le manuel documente seulement la restauration des dialogues « Don't Show Again » — [Live 12 manual, First Steps](https://www.ableton.com/en/live-manual/12/first-steps/) ; contournement MIDI → dialogue évoqué via Max for Live (« you've got access to the dialog messages ») — [Forum Ableton](https://forum.ableton.com/viewtopic.php?p=1564934)

**Outils terminal (conventions)**
- vim : « E37: No write since last change (add ! to override) » ; « You are trying to abandon a file that has changes. Vim protects you from losing your work. » ; « You can either write the changed file with ":w", or, if you are sure, abandon it anyway, and lose all the changes. » ; E162 à la sortie : « Careful, make sure you don't throw away changes you really want to keep. » — [vimhelp.org message.txt](https://vimhelp.org/message.txt.html)
- nano : à ^X avec tampon modifié, « Save modified buffer? » suivi de « (Answering "No" will DISCARD changes.) » ; Y = enregistrer (puis nom de fichier + Entrée), N = quitter sans enregistrer, ^C = annuler et revenir à l'édition — [pq.hosting, nano](https://www.pq.hosting/en/help/how-to-save-file-nano-linux) ; ancienne formulation « (ANSWERING "No" WILL DESTROY CHANGES) » — [nano-devel, 12/2015](https://lists.gnu.org/archive/html/nano-devel/2015-12/msg00014.html)
- git : refuse le changement de branche et propose de parquer : « Please commit your changes or stash them before you switch branches. » — [git/unpack-trees.c](https://raw.githubusercontent.com/git/git/master/unpack-trees.c)

### Inferences
- **[inférence]** Les trois conventions terminal partagent le même défaut sûr : *ne rien perdre sans un geste explicite supplémentaire* (`!`, `N`, `stash`/`commit`), et une touche d'annulation qui ramène à l'état courant (^C). Ces outils n'ont pas de contrainte temps réel ; les hôtes live, eux, convergent vers « jamais de prompt sur une commande distante ».
- **[inférence]** La position Cantabile (« la provenance décide : panneau → on peut demander ; MIDI/réseau → on applique une politique fixe, sauver ou jeter ») est la seule doctrine explicite trouvée qui réponde directement au cas « un PC MIDI ne peut pas répondre à une fenêtre ».

### Gaps
- Texte exact du dialogue Gig Performer (versions 4/5) et d'Ableton : non trouvé ; `less` n'a pas de notion d'enregistrement (rien à citer).
- AbleSet : non recherché faute de budget d'appels.

---

## Question 5 — Plaintes des utilisateurs : édits perdus par erreur, dialogues bloquants sur scène, trop de confirmations

### Takeaway
Les deux griefs symétriques coexistent sur chaque forum : « j'ai perdu mes réglages sans avertissement » (QC, Kemper, Helix, MOD) et « une fenêtre m'a bloqué sur scène » (Fractal, Cantabile) ; la réponse communautaire dominante est « save early, save often » plus une **option** (prompt activable, Snapshot Edits, Scene Revert), jamais un prompt imposé.

### Cited Findings
- Perte sans avertissement — QC (devillesparky, 2025-2026) : « I lose changes I make while distracted and at practice all the time this way. » ; demande : « if you try to switch presets with unsaved changes, you get asked if you want to save first. » — [Neural Unity 22480](https://unity.neuraldsp.com/t/switching-presets-with-unsaved-changes/22480)
- Perte sans avertissement — Kemper : SteinbergerHack (15/02/2020) « I found this to be very counter-intuitive, and lost a number of hours' work » ; Zappledan : « This is certainly not intuitive to me, and a bit scary. » ; PIZZA : « I even restored from a backup once to get my original performance back that was overwritten by turning the browse knob » — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Perte sans avertissement — MOD Dwarf, titre du rapport : « DATA LOSS: Overwriting/creating a new snapshot on the device is forgotten » — [Forum MOD 10755](https://forum.mod.audio/t/data-loss-overwriting-creating-a-new-snapshot-on-the-device-is-forgotten/10755)
- Dialogue bloquant sur scène — Fractal (Guitarsolo, 12/01/2021) : « forces me to select either ENTER or EXIT in order to proceed » ; IronSean : « highly impractical for live use » — [Forum Fractal 169151](https://forum.fractalaudio.com/threads/changing-preset-after-a-scene-change.169151/)
- Refus d'un prompt sur scène — Helix (caledoneus, 30/03/2020) : « it give you a save prompt and doesn't switch it could screw you over live » ; « Maybe if you made it an option you could turn on or off in global settings » ; rd2rk : « In TH3/THU there's a LIVE mode that discards changes when ON. » — [Line 6 forum 54837](https://line6.com/support/topic/54837-save-prompt-on-helix/)
- Refus d'un prompt sur scène — QC (youthbass, 07/08/2025) : « I wouldn't want an extra screen slowing down the transition to another patch when I'm on stage. » — [Neural Unity 19149](https://unity.neuraldsp.com/t/offer-to-save-presets-with-unsaved-changes-before-just-letting-you-switch-presets-and-lose-your-changes/19149)
- Trop de sauvegardes manuelles — Kemper (CarloLf, 16/02/2020) : « getting mad to always have to press the Store button. » — [Forum Kemper 48185](https://forum.kemper-amps.com/forum/thread/48185-a-little-frustration-in-performance-mode)
- Faux positifs du prompt — MOD : message « unsaved changes » juste après le démarrage sans rien avoir touché (unbracketed, 02/03/2023) — [Forum MOD 9277](https://forum.mod.audio/t/new-pedalboard-switch-pedalboard-always-prompts-to-save-changes/9277) ; QC : astérisque après simple changement de scène — [Neural Unity 19666](https://unity.neuraldsp.com/t/screen-shows-asterisk-when-changing-scenes/19666)
- Conseil communautaire récurrent — Helix (rd2rk, 29/03/2020) : « SAVE EARLY, SAVE OFTEN! » ; « If you're doing major edits, use HX Edit, no hitting wrong buttons. » — [Line 6 forum 54837](https://line6.com/support/topic/54837-save-prompt-on-helix/) ; Boss : « Remember the mantra—save early and save often! » — [HX Stomp 3.80 manual, p. 17](https://cf3.zzounds.com/media/Line_6_HX_Stomp_Owners_Manual-21bc0c505f3e387877e699d233de93f8.pdf)

### Inferences
- **[inférence]** Pour namfoop, les pratiques du marché plaident pour : au pied/PC MIDI → jamais de fenêtre, appliquer une politique fixe (jeter proprement, ou garder un tampon « édité » récupérable) ; au clavier → question possible avec défaut « rester » (Esc) ; indicateur d'état modifié sobre, non déclenché par les gestes de jeu (scène, expression) ; un geste de sauvegarde court (double touche) ; et un « revenir au son précédent / recharger le son enregistré » au pied plutôt qu'une confirmation.
- **[inférence]** L'option « parquer les modifications et changer de son immédiatement » n'a pas de précédent matériel exact, mais elle est la généralisation de trois précédents : tampon Performance Kemper, Undo-après-changement du QC, et proposition Cantabile 2018 (« closed, without being saved and without losing any changes » + Revert).

### Gaps
- Pas de statistique ni d'enquête quantitative sur la fréquence des pertes ; uniquement des témoignages de forum.
- Aucun thread trouvé où un constructeur justifie publiquement *l'absence* de prompt autrement que Kemper (Burkhard : ne pas avoir à STORE à chaque slot) et MOD (ne pas sauver le snapshot par erreur).
