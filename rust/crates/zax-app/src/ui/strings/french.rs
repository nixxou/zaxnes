//! The French table of AMD-035.

use crate::ui::keys;

pub(super) const FRENCH: &[(&str, &str)] = &[
    // --------------------------------------------------------- menu bar
    (keys::MENU_FILE, "Fichier"),
    (keys::MENU_EMULATION, "Émulation"),
    (keys::MENU_VIDEO, "Vidéo"),
    (keys::MENU_AUDIO, "Audio"),
    (keys::MENU_TOOLS, "Outils"),
    (keys::MENU_RECENT_ROMS, "ROMs récentes"),
    (keys::MENU_LOAD_STATE, "Charger un état"),
    (keys::MENU_SAVE_STATE, "Sauvegarder l'état"),
    (keys::MENU_DELETE_STATE, "Supprimer un état"),
    (keys::MENU_SPEED, "Vitesse"),
    (keys::MENU_REGION, "Région"),
    (keys::MENU_CONSOLE_MODEL, "Modèle de console"),
    (keys::MENU_CAMERA_MODE, "Mode caméra"),
    (keys::MENU_VOLUME, "Volume"),
    (keys::MENU_NOTHING_HERE, "(vide)"),
    (keys::MENU_REGION_AUTO, "Auto"),
    (keys::MENU_CAMERA_ORBITAL, "Orbitale (TPV)"),
    (keys::MENU_CAMERA_FIRST_PERSON, "Première personne (FPV)"),
    (keys::SLOT_EMPTY, "vide"),
    (keys::SLOT_OTHER_PATCH, "faite avec les patchs intégrés réglés autrement"),
    (keys::SLOT_OTHER_HACK_VERSION, "faite avec une autre version du hack intégré"),
    (keys::SLOT_ENGINE, "moteur : {engine}"),
    (keys::SLOT_OTHER_ENGINE, "faite avec le moteur {engine} : choisissez le moteur {engine} pour ce jeu pour la charger"),
    (keys::MENU_MOVIES, "Lire un film"),
    (keys::WINDOW_MOVIE_NOTE, "Note sur cette frame"),
    (keys::MOVIE_NOTE_WRITE, "Écrire"),
    (keys::WINDOW_ROMS_FOLDER, "Dossier des ROM de la liste console"),
    (keys::BUTTON_BROWSE, "Parcourir…"),
    (keys::ROMS_FOLDER_HINT, "Les jeux que montre la liste console. Vide : {0}"),
    (keys::SLOT_QUICK, "État rapide"),
    (keys::SLOT_AUTO, "Sauvegarde auto"),
    (keys::SLOT_PREFIX, "Emplacement"),
    // ----------------------------------------------------- window titles
    (keys::WINDOW_OPTIONS, "Options"),
    (keys::WINDOW_ABOUT, "À propos"),
    (keys::WINDOW_PROFILE_CHOOSER, "Choisir le profil 3D"),
    (keys::WINDOW_OPEN_ROM, "Ouvrir une ROM"),
    (keys::WINDOW_OPEN_MOVIE, "Ouvrir un film"),
    (keys::WINDOW_IMPORT_PROFILE, "Importer un profil 3D"),
    (keys::WINDOW_IMPORT_COVER, "Importer une jaquette"),
    (keys::WINDOW_IMPORT_THREE_DSEN, "Importer depuis 3dSen"),
    // ----------------------------------------------------------- buttons
    (keys::BUTTON_CLOSE, "Fermer"),
    (keys::BUTTON_CANCEL, "Annuler"),
    (keys::BUTTON_OPEN, "Ouvrir"),
    (keys::BUTTON_LAUNCH, "Lancer"),
    (keys::BUTTON_PARENT_FOLDER, "Dossier parent"),
    (keys::BUTTON_RESET_DEFAULTS, "Valeurs par défaut"),
    (keys::BUTTON_YES, "Oui"),
    (keys::BUTTON_NO, "Non"),
    // AMD-056 REQ-UI-214 : les boutons des trois dialogues d'import. « OK » ne se traduit pas ;
    // « Replace » nomme l'action, donc « Remplacer » et non « Oui ».
    (keys::BUTTON_OK, "OK"),
    (keys::BUTTON_REPLACE, "Remplacer"),
    // ------------------- les dialogues d'import d'AMD-056 REQ-UI-214. Rien pour un import
    //                     réussi : il n'affiche ni notification ni dialogue, et l'entrée
    //                     « Profil importé : … » de REQ-UI-212 a disparu.
    (keys::DIALOG_IMPORT_REFUSED_TITLE, "Impossible d'importer ce fichier"),
    (keys::DIALOG_IMPORT_REFUSED_BODY, "{0} : {1}"),
    (keys::DIALOG_IMPORT_BUILT_IN_TITLE, "Déjà dans Zaxnes"),
    (keys::DIALOG_IMPORT_BUILT_IN_BODY, "{0} est un profil embarqué ; {1} n'a pas été importé."),
    (keys::DIALOG_IMPORT_REPLACE_TITLE, "Remplacer {0} ?"),
    (keys::DIALOG_IMPORT_REPLACE_BODY, "Le profil sera remplacé par celui de {0}. La ROM, la jaquette et les sauvegardes d'état seront conservées."),
    // ------------------------ notifications de SPEC-10 REQ-UI-082 à REQ-UI-084
    (keys::NOTIFY_ROLL_BACK, "Retour arrière"),
    (keys::NOTIFY_FAST_FORWARD, "Avance rapide"),
    (keys::NOTIFY_QUICK_SAVE, "Sauvegarde rapide"),
    (keys::NOTIFY_QUICK_LOAD, "Chargement rapide"),
    (keys::NOTIFY_CORRUPTED_ZIP, "Archive zip corrompue"),
    (keys::NOTIFY_STATE_OTHER_PATCH, "Cette sauvegarde a été faite avec les patchs de ROM intégrés réglés autrement."),
    (keys::NOTIFY_STATE_OTHER_HACK_VERSION, "Cette sauvegarde a été faite avec une autre version du hack intégré : elle ne peut pas être chargée."),
    (keys::CONFIRM_TURN_HACK_ON, "Pour jouer à cette sauvegarde, le hack intégré va être activé : le jeu sera rechargé, puis la sauvegarde chargée. Continuer ?"),
    (keys::CONFIRM_TURN_HACK_OFF, "Pour jouer à cette sauvegarde, le hack intégré va être désactivé : le jeu sera rechargé, puis la sauvegarde chargée. Continuer ?"),
    (keys::CONFIRM_OTHER_COMPONENTS, "Cette sauvegarde a été faite avec d'autres éléments du hack intégré (le widescreen, les aides) que ceux réglés maintenant. La charger avec les éléments actuels, ou régler ceux de la sauvegarde (le jeu sera rechargé) ?"),
    (keys::BUTTON_LOAD_AS_SET, "Éléments actuels"),
    (keys::BUTTON_LOAD_ALIGNED, "Ceux de la sauvegarde"),
    (keys::NOTIFY_UNCOMPRESSION_FAILED, "La décompression a échoué"),
    (keys::NOTIFY_INVALID_ROM, "Fichier ROM invalide."),
    (keys::NOTIFY_GAME_MISSING, "Le profil du jeu n'existe plus."),
    (keys::NOTIFY_LOADING_TIMED_OUT, "Délai de chargement dépassé."),
    (keys::NOTIFY_FOREIGN_CORE, "La sauvegarde d'état vient d'un autre cœur."),
    (keys::NOTIFY_NOT_A3DN_FILE, "Ce fichier n'est pas un fichier 3dn"),
    (keys::NOTIFY_UNSUPPORTED3DN_VERSION, "La version {0} du format 3dn n'est pas prise en charge"),
    (keys::NOTIFY_OBSOLETE_PROFILE_FORMAT, "{0} a un format de profil obsolète ou incorrect. Ce profil n'est pas compatible avec la version actuelle de Zaxnes."),
    // ------------- notifications des fichiers persistants (REQ-PERS-022, REQ-PERS-024)
    (keys::NOTIFY_SETTINGS_UNREADABLE, "Le fichier de réglages était illisible et a été réinitialisé."),
    (keys::NOTIFY_SETTINGS_NEWER_VERSION, "Les réglages ont été créés par une version plus récente."),
    (keys::NOTIFY_GAME_LIST_UNREADABLE, "La liste des jeux était illisible et a été réinitialisée."),
    (keys::NOTIFY_GAME_LIST_NEWER_VERSION, "La liste des jeux a été créée par une version plus récente."),
    (keys::NOTIFY_BINDINGS_UNREADABLE, "Les affectations de touches étaient illisibles et ont été réinitialisées."),
    (keys::NOTIFY_BINDINGS_NEWER_VERSION, "Les affectations de touches ont été créées par une version plus récente."),
    (keys::NOTIFY_THREE_DSEN_SUMMARY, "3dSen : {0} profil(s) importé(s), {1} déjà présent(s), {2} en échec."),
    // ------------------- confirmations de REQ-PERS-042 et REQ-PERS-054
    (keys::CONFIRM_DELETE_GAME, "Voulez-vous supprimer le jeu et ses sauvegardes d'état ?"),
    (keys::CONFIRM_DELETE_SLOT, "Voulez-vous supprimer l'emplacement {0} ?"),
    // ------------------------------------------------------------- hints
    (keys::HINT_IMPORT_THREE_DSEN, "Choisissez le dossier d'installation de 3dSen (celui qui contient 3dSen.exe), ou directement le fichier .bundle des profils."),
    (keys::HINT_RES_SCALE_DIRECT, "(sans effet en rendu direct : résolution native)"),
    (keys::HINT_RUN_AHEAD_FORCED, "(forcé à 0 : les scripts de ce jeu écrivent dans le cœur)"),
    (keys::HINT_AT_NEXT_START, "(au prochain démarrage)"),
    (keys::HINT_AT_NEXT_LOAD, "(au prochain chargement)"),
    (keys::HINT_PROFILE_SETTING, "(réglage de profil)"),
    // ---------------------------- RO-1 : les groupes de la fenêtre d'options
    (keys::GROUP_RESOLUTION, "Résolution"),
    (keys::GROUP_PERFORMANCE, "Performances"),
    (keys::GROUP_OVERSCAN, "Overscan"),
    (keys::GROUP_WIDESCREEN, "Écran large"),
    (keys::GROUP_REGION, "Région vidéo"),
    (keys::GROUP_ADVANCED, "Avancé"),
    // ---------------- RO-3 : les pages et les titres de groupe de l'arbre d'options console
    (keys::PAGE_ENHANCED_EFFECTS, "Effets améliorés"),
    (keys::PAGE_GEOMETRY, "Géométrie (courbure)"),
    (keys::GROUP_REFLECTIONS, "Réflexions"),
    (keys::GROUP_AMBIENT_OCCLUSION, "Occlusion ambiante"),
    // -------------- RO-1 point 6 : les deux lignes compactes des marges d'overscan, et la légende
    //                de chacune des quatre valeurs qu'une ligne compacte porte côte à côte.
    (keys::COMPACT_OVERSCAN_NTSC, "Overscan NTSC"),
    (keys::COMPACT_OVERSCAN_PAL, "Overscan PAL"),
    (keys::CAPTION_TOP, "haut"),
    (keys::CAPTION_BOTTOM, "bas"),
    (keys::CAPTION_LEFT, "gauche"),
    (keys::CAPTION_RIGHT, "droite"),
    // ------------- RO-1 point 1 : pourquoi une ligne est grisée. Chacune nomme le réglage qu'il
    //               faut changer pour que la ligne agisse de nouveau ; la valeur est conservée.
    (keys::HINT_RES_SCALE_AUTOMATIC, "(sans effet : la résolution automatique la choisit)"),
    (keys::HINT_NEEDS_SHADOWS, "(sans effet : les ombres sont désactivées)"),
    (keys::HINT_NEEDS_LUA_OPTIMIZED, "(sans effet : le Lua optimisé est désactivé)"),
    (keys::HINT_BG_COLOR_UNUSED, "(sans effet : ce fond est tiré des couleurs du jeu)"),
    (keys::HINT_NEEDS_ARC, "(sans effet : Arc horizontal est à 0)"),
    (keys::HINT_NEEDS_CURVATURE, "(sans effet : aucune courbure n'est réglée)"),
    (keys::HINT_REGION_AUTOMATIC, "(fixée par la détection au prochain chargement de ROM)"),
    (keys::HINT_SINGLE_CORE, "(cette version n'a qu'un cœur : la valeur est toujours 0)"),
    (keys::HINT_FCEUX_NO_WIDESCREEN, "(ce moteur n'a pas de panoramique : choisissez le moteur Zaxnes pour ce jeu)"),
    (keys::HINT_FCEUX_NO_HACKS, "(ce moteur n'applique aucun pack de hack : choisissez le moteur Zaxnes pour ce jeu)"),
    (keys::HINT_FCEUX_NO_SPRITE_LIMIT, "(ce moteur garde les 8 sprites par ligne : choisissez le moteur Zaxnes pour ce jeu)"),
    (keys::HINT_FCEUX_NO_RUN_AHEAD, "(l'avance de trames n'est pas implémentée sur ce moteur)"),
    (keys::STATUS_ENGINE_FCEUX, "moteur FCEUX"),
    (keys::STATUS_ENGINE_NESHAWK, "moteur NesHawk"),
    (keys::HINT_FCEUX_VALIDATED, "(cette ROM est validée pour la 3D sur le moteur FCEUX)"),
    (keys::HINT_FCEUX_NOT_VALIDATED, "(cette ROM n'est pas validée pour la 3D sur le moteur FCEUX : la 3D peut différer de celle de Zaxnes)"),
    (keys::HINT_CLASSIC_AUDIO, "(sans effet : la sortie audio classique a sa propre réserve fixe)"),
    (keys::HINT_NEEDS_ACHIEVEMENTS, "(sans effet : RetroAchievements est désactivé)"),
    (keys::HINT_STYLE_CLASSIC, "Style = Classic : ces effets sont désactivés."),
    (keys::HINT_MENU_BUTTON_UNUSED, "(conservé pour 3dSen : Zaxnes n'en tient pas compte)"),
    // ---------------------------------------------------- fields, columns
    (keys::FIELD_SEARCH, "Rechercher"),
    // ---------------------------------------------------- welcome screen
    (keys::WELCOME_HINT, "Fichier ▸ Ouvrir une ROM"),
    (keys::WELCOME_RECENT, "ROMs récentes"),
    (keys::WELCOME_NO_RECENT, "Aucune ROM n'a encore été ouverte."),
    // -------------------------------------------------------- about block
    (keys::ABOUT_LICENCE, "GPL v3"),
    (keys::ABOUT_CREDIT_INSPIRED, "Projet indépendant inspiré de 3dSen (Geod Studio) ;"),
    (keys::ABOUT_CREDIT_ADAPTED, "contient du code adapté de 3DNes_Engine (Geod Studio, GPL v3)."),
    (keys::ABOUT_CREDIT_DISCLAIMER, "Sans lien avec Geod Studio ni Nintendo."),
    (keys::ABOUT_VERSION_PREFIX, "Version"),
    // -------------------------------------------------- options window tabs
    (keys::TAB_DISPLAY, "Affichage"),
    (keys::TAB_NES_PICTURE, "Image NES"),
    (keys::TAB_RENDER_3D, "Rendu 3D"),
    (keys::TAB_CAMERA, "Caméra"),
    (keys::TAB_LIGHT, "Lumière et ombres"),
    (keys::TAB_AUDIO, "Audio"),
    (keys::TAB_EMULATION, "Émulation"),
    (keys::TAB_INTERFACE, "Interface"),
    // ---------------------------------------- key configuration sections
    // ------------------------------------------------------ file browser
    (keys::BROWSER_COMPUTER, "Poste de travail"),
    (keys::BROWSER_FILTER_NES_ROMS, "ROMs NES (*.nes, *.unf, *.studybox, *.fds, *.zip, *.7z)"),
    (keys::BROWSER_FILTER_NES_FILES, "Fichiers .nes, .unf, .studybox et .fds"),
    (keys::BROWSER_FILTER_MOVIES, "Films (.fm2, .fcm, .bk2, .mv)"),
    (keys::MOVIE_BAR_PLAY, "Lecture"),
    (keys::MOVIE_BAR_PAUSE, "Pause"),
    (keys::MOVIE_BAR_SEEKING, "vers"),
    (keys::PENS_HAND, "Main : le pointeur tourne la caméra"),
    (keys::PENS_UNDO, "Annuler"),
    (keys::PENS_CLEAR, "Effacer"),
    (keys::PENS_RED, "Stylo rouge"),
    (keys::PENS_BLUE, "Stylo bleu"),
    (keys::PENS_BLACK, "Stylo noir"),
    (keys::PENS_WHITE, "Stylo blanc"),
    (keys::PENS_VIEW_2D, "2D : l'image NES"),
    (keys::PENS_VIEW_ZAXNES, "3D telle que Zaxnes la dessine"),
    (keys::PENS_VIEW_3DSEN, "3D telle que 3dSen la dessine (sans les blocs Zaxnes des scripts)"),
    (keys::PENS_VIEW_HANDHELD, "3D telle que Zaxnes la dessine sur une console portable"),
    (keys::BROWSER_FILTER_ZIP, "Archives .zip et .7z"),
    (keys::BROWSER_FILTER_PROFILES, "Profils 3D (*.3dn, *.3dh)"),
    (keys::BROWSER_FILTER_BUNDLE, "Bundle de profils 3dSen (*.bundle)"),
    (keys::BROWSER_FILTER_PNG, "Images PNG (*.png)"),
    (keys::BROWSER_FILTER_ALL, "Tous les fichiers"),
    // ---------------------------------------------------- profile chooser
    (keys::PROFILE_TWO_DIMENSIONAL, "2D Mode"),
    (keys::PROFILE_SOURCE_TWO_DIMENSIONAL, "sans conversion 3D"),
    (keys::PROFILE_SOURCE_DEFAULT_THREE_D, "3D par défaut, démarre en 2D"),
    (keys::PROFILE_NONE, "Aucun profil"),
    (keys::PROFILE_SOURCE_BUILT_IN, "profil intégré"),
    (keys::PROFILE_SOURCE_PROGRAM_FOLDER, "profil du dossier du programme"),
    (keys::PROFILE_SOURCE_USER, "profil utilisateur"),
    // ---------------------------------------------------------- shortcuts
    (keys::SHORTCUT_ALT_ENTER, "Alt+Entrée"),
    (keys::SHORTCUT_SHIFT_PREFIX, "Maj"),
    (keys::SHORTCUT_QUICK_SAVE, "raccourci QuickSave"),
    (keys::SHORTCUT_QUICK_LOAD, "raccourci QuickLoad"),
    (keys::SHORTCUT_FAST_FORWARD, "."),
    (keys::SHORTCUT_ROLLBACK, ","),
    (keys::SHORTCUT_SAVE_SLOTS, "Maj+F1…F10"),
    (keys::SHORTCUT_LOAD_SLOTS, "Ctrl+F1…F10"),
    (keys::SHORTCUT_LONG_PRESS_MENU, "Échap maintenu"),
    // ------------------------------------------- commands of REQ-UI-205
    ("cmd.file.open_rom", "Ouvrir une ROM…"),
    ("cmd.file.open_recent_rom", "ROMs récentes"),
    ("cmd.file.choose_profile", "Choisir le profil 3D…"),
    ("cmd.file.import_profile", "Importer un profil…"),
    ("cmd.file.import_3dsen", "Depuis un dossier de 3dSen…"),
    ("cmd.file.import_3dsen_steam", "Depuis 3dSen installé par Steam"),
    ("cmd.file.import_3dsen_bundle", "Depuis le fichier de profils (.bundle)…"),
    ("cmd.file.import_3dsen_archive", "Depuis une archive (.zip, .7z)…"),
    ("menu.import_3dsen", "Importer depuis 3dSen"),
    ("import_3dsen.steam_missing", "3dSen n'a pas été trouvé dans les bibliothèques de Steam."),
    ("import_3dsen.bundle_title", "Fichier de profils de 3dSen"),
    ("import_3dsen.archive_title", "Archive contenant 3dSen ou ses profils"),
    ("cmd.file.launch_game", "Lancer le jeu"),
    ("cmd.file.delete_game", "Supprimer le jeu…"),
    ("cmd.file.create_game_art", "Créer la jaquette"),
    ("cmd.file.import_cover", "Importer une jaquette…"),
    // AMD-053 §4 : les quatre commandes de REQ-UI-210, REQ-UI-211 et REQ-LOOP-076.
    ("cmd.resume.last", "Reprendre"),
    ("cmd.favorite.toggle", "Favori"),
    ("cmd.library.filter_favorites", "Favoris seulement"),
    ("cmd.library.search", "Rechercher"),
    ("cmd.app.quit", "Quitter"),
    ("cmd.state.save_slot", "Sauvegarder l'état"),
    ("cmd.state.load_slot", "Charger un état"),
    ("cmd.state.quick_save", "État rapide : sauvegarder"),
    ("cmd.state.quick_load", "État rapide : charger"),
    ("cmd.state.delete_slot", "Supprimer l'état"),
    ("cmd.state.save_current_slot", "Sauvegarder sur le slot courant"),
    ("cmd.state.load_current_slot", "Charger le slot courant"),
    ("cmd.state.previous_slot", "Slot précédent"),
    ("cmd.state.next_slot", "Slot suivant"),
    ("cmd.video.next_shader", "Shader suivant"),
    ("cmd.cheats.previous", "Triche précédente"),
    ("cmd.cheats.next", "Triche suivante"),
    ("cmd.cheats.toggle", "Activer / désactiver la triche"),
    ("cmd.video.previous_shader", "Shader précédent"),
    ("cmd.video.screenshot", "Capture d'écran"),
    ("cmd.emulation.pause_resume", "Pause / Reprise"),
    ("cmd.emulation.pause", "Pause"),
    ("cmd.emulation.resume", "Reprise"),
    // AMD-044 §3 : les deux resets voisinent, le dur reçoit donc son nom.
    ("cmd.emulation.reset", "Reset complet"),
    ("cmd.emulation.soft_reset", "Reset doux"),
    ("cmd.emulation.insert_coin_1", "Insérer une pièce (fente 1)"),
    ("cmd.emulation.insert_coin_2", "Insérer une pièce (fente 2)"),
    ("cmd.emulation.vs_service", "Bouton service (VS. System)"),
    ("cmd.emulation.switch_disk_side", "Changer de face (Disk System)"),
    ("cmd.emulation.insert_next_disk", "Disque suivant (Disk System)"),
    ("cmd.emulation.eject_disk", "Éjecter le disque (Disk System)"),
    ("cmd.emulation.stop", "Arrêter"),
    ("cmd.emulation.fast_forward", "Avance rapide"),
    ("cmd.emulation.rollback", "Rollback"),
    ("cmd.emulation.frame_back", "Image précédente"),
    ("cmd.emulation.frame_advance", "Image suivante"),
    ("cmd.emulation.set_speed", "Vitesse"),
    ("cmd.emulation.speed_up", "Plus vite"),
    ("cmd.emulation.speed_down", "Moins vite"),
    ("cmd.emulation.set_region", "Région"),
    ("cmd.emulation.set_console_model", "Modèle de console"),
    ("cmd.emulation.auto_region", "Région : Auto"),
    ("cmd.emulation.set_port_type", "Type de port"),
    ("cmd.video.toggle_2d", "Mode 3D / Mode 2D"),
    ("cmd.video.reset_view", "Réinitialiser la vue"),
    ("cmd.video.set_camera_mode", "Mode caméra"),
    ("cmd.video.toggle_local_camera", "Vue de dessus"),
    ("cmd.video.set_skybox", "Skybox"),
    ("cmd.video.toggle_shadows", "Ombres"),
    ("cmd.video.robot_camera", "Commandes de caméra sur la vue de R.O.B."),
    ("cmd.video.toggle_reflections", "Reflets"),
    ("cmd.video.toggle_hack_option", "Option du hack"),
    ("cmd.video.toggle_fullscreen", "Plein écran"),
    ("cmd.video.toggle_fps", "Afficher les FPS"),
    ("cmd.audio.set_volume", "Volume"),
    ("cmd.audio.volume_up", "Volume +"),
    ("cmd.audio.volume_down", "Volume −"),
    ("cmd.audio.toggle_mute", "Muet"),
    ("cmd.audio.toggle_menu_music", "Musique de menu"),
    ("cmd.tools.options", "Options…"),
    ("cmd.tools.key_config", "Configuration des touches…"),
    ("cmd.tools.data_folder", "Dossier des données"),
    ("cmd.tools.about", "À propos"),
    ("cmd.tools.record_movie", "Enregistrer un film"),
    ("cmd.tools.play_movie", "Lire un film"),
    ("cmd.tools.stop_movie", "Arrêter le film"),
    ("cmd.tools.seek_movie", "Aller à une frame du film"),
    ("cmd.tools.reload_script", "Recharger les scripts du profil"),
    ("cmd.tools.open_movie", "Ouvrir un fichier de film..."),
    ("cmd.tools.annotate_movie", "Note sur cette frame…"),
    ("cmd.tools.editor_mode", "Mode éditeur"),
    ("cmd.tools.new_lua_profile", "Nouveau profil Lua pour ce jeu"),
    ("cmd.tools.copy_agent_prompt", "Copier le prompt pour l'agent IA"),
    ("cmd.ui.cancel_modal", "Fermer la fenêtre modale"),
    ("cmd.ui.toggle_debug_overlay", "Panneau de statistiques"),
    ("cmd.ui.close_windows", "Fermer les fenêtres"),
    ("cmd.ui.toggle_console", "Menu console"),
    ("cmd.ui.save_states", "Sauvegarder un état…"),
    ("cmd.ui.load_states", "Charger un état…"),
    // RO-2 part 1 : l'entrée nomme la fonction, le menu qui la porte ne la nomme plus.
    ("cmd.ui.achievements_account", "Compte et options RetroAchievements…"),
    // ------------------------------------------- labels of SPEC-09 settings
    ("setting.video.frame_rate", "Fréquence de rendu"),
    // AMD-052 §3 point 10 : juste après « Fréquence de rendu », dans le groupe Vidéo.
    ("setting.video.max_queued_frames", "Frames en file GPU"),
    ("setting.video.skip_frame", "Rendu accéléré (saut d'images)"),
    ("setting.video.vsync", "Synchronisation verticale"),
    ("setting.video.render_method", "Méthode de rendu"),
    ("setting.video.res_scale", "Échelle de résolution"),
    ("setting.video.anti_alias", "Anticrénelage (3D)"),
    ("setting.render.mesh_algo", "Algorithme de maillage"),
    ("setting.render.shadow", "Ombres"),
    // AMD-049 REQ-SCN-075, un réglage propre à Zaxnes : le backdrop que le script d'un profil
    // place derrière la scène est éclairé avec le modèle presque mat de l'original, sauf si ce
    // réglage est désactivé.
    ("setting.render.backdrop_lighting", "Éclairage du backdrop"),
    (
        "help.render.backdrop_lighting",
        "Éclaire le fond placé derrière la scène avec un léger reflet, comme 3dSen. Désactivez-le \
         pour un éclairage diffus simple, un peu moins coûteux sur une petite machine. Seuls \
         certains profils affichent un fond.",
    ),
    ("setting.camera.fov", "Champ de vision (degrés)"),
    ("setting.camera.frame_picture", "Cadrage 3D comme l'image 2D"),
    ("setting.light.intensity", "Intensité lumineuse"),
    ("setting.scene.skybox", "Fond (skybox)"),
    ("setting.scene.custom_bg_color", "Couleur de fond"),
    // Le groupe « Style » d'AMD-055 §3 point 6 : les treize libellés et les treize aides de son
    // §4, tels que l'amendement les écrit. Le groupe vient juste après la ligne Skybox, où
    // SPEC-10 REQ-UI-061 amendée le place.
    ("group.style", "Style"),
    ("setting.render.visual_style", "Style"),
    (
        "help.render.visual_style",
        "Classic garde l'aspect d'origine. Enhanced ajoute des effets optionnels.",
    ),
    ("setting.render.style.ao", "Occlusion ambiante"),
    (
        "help.render.style.ao",
        "Ombre douce dans les coins et les creux.",
    ),
    ("option.MSVO", "MSVO"),
    ("option.Depth", "Depth"),
    ("setting.render.style.ao_strength", "Force"),
    (
        "help.render.style.ao_strength",
        "Intensité de l'assombrissement.",
    ),
    ("setting.render.style.ao_radius", "Rayon"),
    (
        "help.render.style.ao_radius",
        "Portée de l'assombrissement.",
    ),
    ("setting.render.style.ao_thickness", "Épaisseur"),
    (
        "help.render.style.ao_thickness",
        "Sans effet avec l'occlusion Depth.",
    ),
    (
        "hint.style.thickness_no_effect",
        "sans effet avec l'occlusion Depth",
    ),
    ("setting.render.style.ao_quality", "Qualité de l'occlusion"),
    (
        "help.render.style.ao_quality",
        "Plus d'échantillons, ombre plus lisse.",
    ),
    ("option.Low", "Faible"),
    ("option.Medium", "Moyenne"),
    ("option.High", "Élevée"),
    ("option.Ultra", "Ultra"),
    ("setting.render.style.pixel_shadow", "Ombres pixel"),
    (
        "help.render.style.pixel_shadow",
        "Des ombres qui suivent la grille de pixels du jeu.",
    ),
    ("setting.render.style.voxel_grid", "Grille de voxels"),
    (
        "help.render.style.voxel_grid",
        "Des rainures tous les 2, 4 ou 8 voxels, comme des briques de jouet.",
    ),
    ("option.Every 2 voxels", "Tous les 2 voxels"),
    ("option.Every 4 voxels", "Tous les 4 voxels"),
    ("option.Every 8 voxels", "Tous les 8 voxels"),
    ("setting.render.style.reflections", "Reflets"),
    (
        "help.render.style.reflections",
        "Le sol reflète la scène comme une surface polie.",
    ),
    ("setting.render.style.ssr_shine", "Brillance du sol"),
    ("help.render.style.ssr_shine", "Intensité du reflet."),
    ("setting.render.style.ssr_clarity", "Netteté"),
    (
        "help.render.style.ssr_clarity",
        "Une valeur élevée garde le reflet net.",
    ),
    ("setting.render.style.ssr_length", "Longueur"),
    ("help.render.style.ssr_length", "Portée du reflet."),
    ("setting.render.style.ssr_quality", "Qualité des reflets"),
    (
        "help.render.style.ssr_quality",
        "Plus de pas, moins de trous dans le reflet.",
    ),
    // Le groupe « Géométrie » d'AMD-043 §6 et d'AMD-046 §3 : les libellés et les aides, tels que
    // les deux amendements les écrivent.
    ("group.geometry", "Géométrie"),
    ("setting.scene.bend_lr", "Courbure gauche-droite"),
    (
        "help.scene.bend_lr",
        "Courbe la scène horizontalement. Une valeur positive la bombe comme un écran \
         cathodique ; une valeur négative l'enroule autour du joueur.",
    ),
    ("setting.scene.bend_tb", "Courbure haut-bas"),
    (
        "help.scene.bend_tb",
        "Courbe la scène verticalement. Une valeur positive la bombe ; une valeur négative \
         l'enroule autour du joueur.",
    ),
    ("setting.scene.arc_h", "Arc horizontal"),
    (
        "help.scene.arc_h",
        "Pose le niveau sur un arc, comme sur une toute petite planète. Idéal pour les jeux à \
         défilement horizontal.",
    ),
    ("setting.scene.arc_center", "Centre de l'arc"),
    (
        "help.scene.arc_center",
        // La phrase d'AMD-043 §6, à laquelle RO-5 partie 2 ajoute les quarts sans la remplacer.
        "Autour de quoi l'arc se courbe : le centre de l'écran, son bord bas, ou l'un des quarts \
         entre les deux.",
    ),
    ("option.Screen Center", "Centre de l'écran"),
    ("option.Screen Edge", "Bord de l'écran"),
    // RO-5 partie 2 : les trois quarts entre ces deux hauteurs.
    ("option.25%", "25 %"),
    ("option.50%", "50 %"),
    ("option.75%", "75 %"),
    // AMD-046 §3, réglage propre à Zaxnes : l'image plate du mode 2D suit la courbure
    // d'AMD-043 sauf si on le désactive.
    ("setting.scene.bend_2d_mode", "Courber le mode 2D"),
    (
        "help.scene.bend_2d_mode",
        "Applique aussi la courbure à l'image plate du mode 2D. Désactivez-le pour garder \
         l'image plate.",
    ),
    ("setting.emu.game_speed", "Vitesse de jeu"),
    ("setting.emu.auto_tv_mode", "Région détectée automatiquement"),
    ("setting.emu.catch_up", "Rattrapage en cas de retard (frames)"),
    // AMD-041 §3 : le titre et les quatre valeurs de la liste Run-ahead.
    ("setting.emu.run_ahead", "Run-ahead"),
    ("option.Run-ahead off", "Désactivé"),
    ("option.1 frame (Recommended)", "1 frame (recommandé)"),
    ("option.2 frames", "2 frames"),
    ("option.3 frames", "3 frames"),
    ("option.10 frames", "10 frames"),
    ("option.9 frames", "9 frames"),
    ("option.8 frames", "8 frames"),
    ("option.7 frames", "7 frames"),
    ("option.6 frames", "6 frames"),
    ("option.5 frames", "5 frames"),
    ("option.4 frames", "4 frames"),
    ("setting.emu.lua_smooth_gc", "Nettoyage mémoire Lua lissé"),
    ("setting.emu.lua_optimized", "Lua optimisé (unsafe)"),
    (
        "setting.emu.lua_experimental",
        "Optimisation Lua expérimentale (nécessite Lua optimisé)",
    ),
    ("setting.emu.pipeline", "Scripts en parallèle du dessin"),
    ("setting.emu.pause_3d_in_2d", "3D en pause en 2D"),
    ("setting.emu.catch_up_last_3d", "Rattrapage : 3D de l'image affichée seulement"),
    ("setting.video.half_rate_3d", "3D à 30 i/s (jeu à pleine vitesse)"),
    ("setting.video.sbs_3d", "3D côte à côte (SBS)"),
    ("setting.video.sbs_famicom_3d", "Famicom 3D System côte à côte (SBS)"),
    ("setting.video.sbs_3d_strength", "Intensité de la 3D côte à côte"),
    ("hint.needs_sbs_3d", "(sans effet : la 3D côte à côte est désactivée)"),
    ("hint.needs_integer_scaling", "(sans effet : la mise à l'échelle n'est pas entière)"),
    ("setting.video.dynamic_resolution", "Résolution automatique"),
    ("setting.video.shader_resolution", "Résolution du shader"),
    (
        "detail.video.shader_resolution",
        "La part de l'écran à laquelle les shaders slang dessinent, étirée ensuite sur l'écran : \
         50 % coûte environ quatre fois moins au processeur graphique (Mega Bezel fluide sur un \
         téléphone), pour un masque CRT et des lignes de balayage plus doux. Par défaut : 100 %.",
    ),
    ("setting.video.backend", "API graphique (au prochain démarrage)"),
    ("setting.video.widescreen", "Écran large (ROM prévues pour)"),
    ("setting.video.widescreen_extra", "Largeur supplémentaire de l'écran large"),
    (
        "setting.video.widescreen_strict_edges",
        "Écran large en 3D : attendre les objets entiers aux bords dessinés",
    ),
    (
        "setting.emu.smooth_scroll_ahead",
        "Défilement lissé (interpolé par run-ahead)",
    ),
    (
        "setting.emu.smooth_scroll_hack",
        "Défilement lissé par la caméra du jeu (hacks qui l'ont)",
    ),
    ("setting.emu.smooth_scroll_3d", "Défilement lissé aussi en 3D"),
    (
        "setting.emu.smooth_scroll_view",
        "Afficher la zone du défilement lissé (rouge, sprites fixes en vert)",
    ),
    (
        "setting.video.remove_sprite_limit",
        "Supprimer la limite de 8 sprites par ligne",
    ),
    ("setting.video.overscan_ntsc_top", "Overscan NTSC : haut"),
    ("setting.video.overscan_ntsc_bottom", "Overscan NTSC : bas"),
    ("setting.video.overscan_ntsc_left", "Overscan NTSC : gauche"),
    ("setting.video.overscan_ntsc_right", "Overscan NTSC : droite"),
    ("setting.video.overscan_pal_top", "Overscan PAL : haut"),
    ("setting.video.overscan_pal_bottom", "Overscan PAL : bas"),
    ("setting.video.overscan_pal_left", "Overscan PAL : gauche"),
    ("setting.video.overscan_pal_right", "Overscan PAL : droite"),
    ("setting.video.overscan_top", "Overscan : haut"),
    ("setting.video.overscan_bottom", "Overscan : bas"),
    ("setting.video.overscan_left", "Overscan : gauche"),
    ("setting.video.overscan_right", "Overscan : droite"),
    ("setting.video.overscan_mode", "Overscan : fit (bords masqués) ou resize (agrandi)"),
    ("setting.video.nes_palette", "Palette de couleurs NES"),
    ("setting.video.composite_signal", "Signal composite"),
    ("setting.video.emphasis_3d", "Accentuation des couleurs en 3D"),
    ("setting.video.hd_pack_2d", "Pack HD en 2D"),
    ("setting.video.bezel", "Bezel en 2D"),
    ("bezels.download_all", "Télécharger tous les bezels"),
    ("bezels.download_stop", "Arrêter le téléchargement des bezels"),
    ("bezels.download_started", "Bezels : téléchargement de ceux qui manquent"),
    ("bezels.downloading", "Bezels : {0} sur {1}"),
    ("bezels.downloaded", "Bezels : les {0} sont là"),
    ("bezels.download_failed", "Bezels : {0} sur {1} n'ont pas pu être téléchargés"),
    ("bezels.download_stopped", "Bezels : téléchargement arrêté"),
    ("bezels.confirm_title", "Télécharger tous les bezels"),
    (
        "bezels.confirm_message",
        "Cela télécharge tous les bezels NES et Famicom du Bezel Project : {0} images, environ \
         {1} Mo, pas seulement ceux des jeux que vous avez. Cela peut être long selon votre \
         connexion. Ceux déjà téléchargés sont sautés, et vous pouvez arrêter à tout moment.",
    ),
    ("bezels.confirm_download", "Télécharger"),
    ("bezels.window_title", "Téléchargement des bezels"),
    ("bezels.window_progress", "{0} sur {1}"),
    ("bezels.window_failed", "{0} n'ont pas pu être téléchargés (réessayés la prochaine fois)."),
    ("bezels.window_stopping", "Arrêt après les bezels en cours de téléchargement..."),
    (
        "bezels.window_resume",
        "Relancer le téléchargement reprend là où il s'est arrêté : les bezels déjà là sont sautés.",
    ),
    ("setting.video.bezel_rim", "Rebord du bezel"),
    ("setting.video.bezel_3d", "Bezel en 3D"),
    ("setting.video.rob", "R.O.B. : avec les jeux faits pour lui"),
    ("controls.rob", "R.O.B."),
    ("controls.microphone", "Micro Famicom"),
    ("controls.microphone.intro", "La seconde manette de la Famicom a un micro, que certains jeux japonais écoutent : souffler sur les Pols Voice de Zelda, marchander dans Kid Icarus, chanter dans Takeshi no Chousenjou. Il sert aussi de micro à la cartouche Karaoke Studio de Bandai."),
    ("controls.microphone.game_uses", "Le jeu en cours écoute le micro."),
    ("controls.microphone.game_ignores", "Le jeu en cours n'est pas connu pour écouter le micro."),
    ("controls.microphone.held", "Maintiens la touche ou le contrôle de manette ci-dessous pour parler dans le micro. Dans les jeux qui l'écoutent, son contrôle de manette est celui du micro, comme une gâchette de Zapper : un raccourci sur le même contrôle passe à Hotkey + contrôle dans ces jeux. Le menu en jeu propose aussi « Souffler dans le micro » pour eux."),
    ("controls.microphone.moves", "Passent à Hotkey + contrôle dans les jeux à micro : {0}"),
    ("controls.microphone.shake", "Secouer la manette souffle"),
    ("controls.microphone.shake_strength", "Force"),
    ("controls.microphone.shake_now", "Secousse la plus forte : {0} g"),
    ("controls.microphone.no_sensor", "Aucune manette avec accéléromètre (DualShock 4, DualSense, manettes Switch, Wiimote) n'est branchée."),
    ("controls.microphone.voice", "Le micro de l'ordinateur entend pour lui"),
    ("controls.microphone.voice_level", "Volume"),
    ("controls.microphone.voice_error", "Le micro n'a pas pu s'ouvrir : {0}"),
    ("controls.rob.none", "Absent"),
    ("controls.rob.gyro", "Kit toupies (Gyromite)"),
    ("controls.rob.blocks", "Kit blocs (Stack-Up)"),
    ("controls.rob.intro", "R.O.B. n'est branché sur rien : il est posé devant l'écran, lit les flashs du jeu et appuie sur A et B de la manette 2 avec ses plateaux. Zaxnes le dessine à droite du jeu."),
    ("controls.rob.enabled", "Poser R.O.B. devant les jeux faits pour lui (Gyromite, Stack-Up)"),
    ("controls.rob.now", "Ce jeu : {0}."),
    ("controls.rob.per_game", "Se choisit par jeu dans « Ce jeu »."),
    ("controls.rob.room", "Sa pièce"),
    ("controls.rob.help", "Sur le robot : glisser pour tourner autour, molette pour s'approcher ; le gant ramasse une toupie ou un bloc tombé et le repose."),
    ("setting.video.rob_invert_turn", "R.O.B. : inverser gauche/droite de son bras"),
    ("handheld.menu.robot_camera", "Commandes de caméra"),
    ("handheld.menu.robot_camera.game", "< Jeu >"),
    ("handheld.menu.robot_camera.robot", "< R.O.B. >"),
    ("handheld.menu.microphone", "Souffler dans le micro"),
    ("setting.video.rob_speed", "R.O.B. : vitesse de ses moteurs (1 = le vrai robot)"),
    ("cmd.emulation.rob_put_back", "R.O.B. : remettre une toupie tombée"),
    ("controls.rob.put_back.help", "Aussi un raccourci (G par défaut), à assigner dans les raccourcis."),
    ("controls.rob.speed", "Vitesse de ses moteurs"),
    ("controls.rob.speed.real", "x1.0 : la vitesse du vrai R.O.B."),
    ("controls.rob.speed.warning", "ATTENTION : ce n'est PAS la vitesse du vrai R.O.B. Ses mouvements et la mise en rotation des toupies sont plus rapides que sur un vrai robot ; les jeux ont été réglés pour x1.0."),
    ("setting.video.rob_room", "R.O.B. : pièce"),
    ("setting.video.rob_tv", "R.O.B. : télévision"),
    ("setting.video.rob_tv_screen", "R.O.B. : jeu sur la télévision"),
    ("setting.video.rob_room_light", "R.O.B. : lumière de la pièce"),
    ("setting.video.rob_tv_light", "R.O.B. : lumière de la télévision"),
    ("setting.video.rob_flash_light", "R.O.B. : les flashs éclairent la pièce"),
    ("setting.video.rob_stem_marker", "R.O.B. : point sous la toupie tenue"),
    ("option.Around the picture", "Autour de l'image"),
    ("option.Over the picture", "Sur l'image"),
    ("option.Hidden", "Masqué"),
    ("setting.video.pixel_aspect", "Proportions des pixels"),
    ("menu.video.picture_2d", "Image 2D"),
    ("menu.video.bezels", "Bezels"),
    ("menu.video.rob", "R.O.B. virtuel"),
    ("menu.video.scene_3d", "Scène 3D"),
    ("menu.video.relief", "Côte à côte (relief)"),
    ("menu.video.render_2d", "Rendu de l'image 2D"),
    ("menu.video.render_builtin", "Intégré"),
    ("menu.video.render_shader", "Shader RetroArch (slang)"),
    ("menu.video.replaced_by_shader", "(remplacé par le shader)"),
    ("menu.video.shader_needs_wgpu", "(les shaders demandent Vulkan ou DirectX 12)"),
    ("menu.video.choose_shader", "Choisir un shader..."),
    ("menu.video.shader_not_on_gl", "Non disponible en OpenGL : demande Vulkan ou DirectX 12"),
    ("menu.video.potato_gl_only", "OpenGL seulement : en Vulkan, prendre le shader Mega Bezel"),
    ("menu.video.replaced_by_potato", "Remplacés par le rendu téléviseur CRT"),
    ("menu.video.beam_not_on_gl", "Non disponible en OpenGL : demande Vulkan ou DirectX 12"),
    ("menu.video.for_both", "Pour les deux"),
    (
        "menu.video.bezel_with_shader",
        "  avec un shader : fond du Mega Bezel",
    ),
    ("overscan.preset", "Préréglage"),
    ("overscan.preset.global", "Global (celui de sa région)"),
    ("overscan.preset.none", "Aucun (240 lignes)"),
    ("overscan.preset.television", "Téléviseur NTSC (224 lignes)"),
    ("overscan.preset.safe", "Téléviseur prudent (8 de chaque côté)"),
    ("overscan.preset.custom", "Personnalisé"),
    ("option.Auto (console)", "Auto (console)"),
    ("option.8:7 (NTSC)", "8:7 (NTSC)"),
    ("option.Square pixels", "Pixels carrés"),
    ("option.4:3", "4:3"),
    ("option.Stretch to the window", "Étirer à la fenêtre"),
    ("setting.video.scaling", "Mise à l'échelle de l'image 2D"),
    ("option.Sharp rows, soft columns", "Lignes nettes, colonnes douces"),
    ("option.Robidoux Soft", "Robidoux Soft"),
    ("option.Integer (rows)", "Entier (lignes)"),
    ("option.Integer (rows and columns)", "Entier (lignes et colonnes)"),
    ("option.Nearest", "Plus proche"),
    ("option.Bilinear", "Bilinéaire"),
    (
        "setting.video.scaling_fill_height",
        "Échelle entière : couper des lignes pour remplir la hauteur",
    ),
    ("setting.video.scanlines", "Scanlines"),
    ("setting.video.scanlines_shape", "Forme des scanlines"),
    ("setting.scene.skybox_2d", "Fond en 2D"),
    ("setting.scene.custom_bg_color_2d", "Couleur de fond en 2D"),
    ("option.Same as in 3D", "Comme en 3D"),
    ("option.NES background colour", "Couleur de fond de la NES"),
    ("option.Own colour", "Couleur choisie"),
    ("option.Light lines", "Légères"),
    ("option.Sine", "Sinus"),
    ("option.Gaussian beam", "Faisceau gaussien"),
    ("option.Hard lines", "Dures"),
    ("option.Black lines", "Noires"),
    ("menu.video.scanlines_off", "Désactivées"),
    ("menu.video.scanlines_sets", "Modèles de télé"),
    ("setting.video.frame_blend", "Fusion d'images (tous les jeux)"),
    ("setting.video.crt_beam", "Simulateur de faisceau CRT"),
    ("setting.video.potato", "Rendu téléviseur CRT (OpenGL)"),
    ("setting.video.hd_pack_3d", "Pack HD en 3D"),
    ("setting.emu.builtin_patches", "Patchs de ROM intégrés (au prochain chargement)"),
    ("setting.emu.tv_mode", "Région vidéo"),
    ("setting.emu.core", "Cœur d'émulation"),
    ("setting.emu.engine", "Moteur d'émulation (ce jeu)"),
    ("setting.emu.cartridge_db", "Base de cartouches"),
    ("setting.emu.nes20_header", "En-têtes NES 2.0"),
    ("setting.emu.cartridge_switches", "Interrupteurs de cartouche"),
    ("option.ROM header first", "L'en-tête de la ROM d'abord"),
    ("option.Database first", "La base d'abord"),
    ("setting.emu.oam_corruption", "Corruption OAM"),
    ("setting.emu.ppu_bus_conflicts", "Conflits de bus PPU"),
    ("setting.emu.oamaddr_bug", "Défaut OAMADDR (2C02G)"),
    ("setting.emu.oam_decay", "Effacement de l'OAM"),
    ("setting.emu.rainbow_network", "Réseau de la carte Rainbow"),
    ("setting.emu.everdrive", "EverDrive N8 Pro"),
    ("setting.emu.mxm_flicker_fix", "Anti-scintillement MXM (mappers 800, 801)"),
    ("setting.emu.mxm_fast", "Accélération MXM (mappers 800, 801)"),
    ("setting.emu.vs_dip_1", "DIP switch 1 du VS. System"),
    ("setting.emu.vs_dip_2", "DIP switch 2 du VS. System"),
    ("setting.emu.vs_dip_3", "DIP switch 3 du VS. System"),
    ("setting.emu.vs_dip_4", "DIP switch 4 du VS. System"),
    ("setting.emu.vs_dip_5", "DIP switch 5 du VS. System"),
    ("setting.emu.vs_dip_6", "DIP switch 6 du VS. System"),
    ("setting.emu.vs_dip_7", "DIP switch 7 du VS. System"),
    ("setting.emu.vs_dip_8", "DIP switch 8 du VS. System"),
    ("setting.emu.power_on_top", "Allumage en haut de l'image"),
    ("setting.emu.ppu_2006_delay", "Délai de chargement $2006"),
    ("setting.emu.ppu_2006_glitch", "Glitch de défilement $2006"),
    ("setting.emu.ppu_2000_glitch", "Glitch bus ouvert $2000/$2005"),
    ("setting.emu.palette_corruption", "Corruption de palette"),
    ("setting.emu.ppu_reset_line", "Reset du PPU"),
    ("setting.emu.cpu_ppu_alignment", "Alignement CPU/PPU"),
    ("setting.emu.cpu_apu_parity", "Parité CPU/APU"),
    ("option.Zaxnes", "Zaxnes"),
    ("option.RetroArch", "RetroArch"),
    ("option.2A03 netlist", "Netlist du 2A03"),
    ("setting.emu.fidelity_plus", "Fidélité+"),
    ("options.new.advanced", "Mode avancé"),
    ("options.new.simple_line", "Mode simple : l'essentiel"),
    ("options.new.advanced_line", "Mode avancé : tous les réglages"),
    ("options.new.tab.essentials", "Essentiel"),
    ("options.new.tab.controllers", "Manettes"),
    ("options.new.controllers_line", "Les touches, les manettes de chaque joueur, les accessoires et les raccourcis se règlent dans une seule fenêtre : Contrôles."),
    ("options.new.preset_title", "Performance ou fidélité :"),
    ("options.new.modified", "(modifié)"),
    ("options.new.faster", "Plus rapide (consoles portables)"),
    ("options.new.truer", "Plus fidèle (machine de bureau)"),
    ("options.new.preset_options", "Options de ce préréglage"),
    ("options.new.essentials", "L'essentiel"),
    ("options.new.next_game", "au prochain jeu"),
    ("options.new.shaders_open", "Shaders RetroArch..."),
    ("options.new.page_advanced", "Options avancées de cette page"),
    ("options.new.advanced_row", "Une option du mode avancé"),
    ("options.new.tab.picture_2d", "Image 2D"),
    ("options.new.tab.signal", "Signal et couleurs"),
    ("options.group.relief", "Côte à côte (relief)"),
    ("options.new.next_start", "au prochain démarrage"),
    ("options.new.tab.widescreen", "Écran large et hacks"),
    ("options.new.game_hacks_line", "Le jeu en cours a ses propres réglages :"),
    ("options.new.game_widescreen", "Écran large de ce jeu..."),
    ("options.new.game_hacks", "Hacks de ce jeu..."),
    ("options.new.no_game", "Lancez un jeu pour régler les siens."),
    ("setting.video.signal_kind", "Type de signal"),
    ("setting.video.tv_model", "Téléviseur"),
    ("setting.video.decoder_sharpness", "Netteté du décodeur"),
    ("setting.video.comb_filter", "Filtre en peigne (3 lignes)"),
    ("setting.video.frozen_dot_crawl", "Dot crawl figé"),
    ("setting.video.rf_noise", "RF : neige"),
    ("setting.video.rf_ghost", "RF : image fantôme"),
    ("setting.video.tv_hue", "Teinte (degrés)"),
    ("setting.video.tv_saturation", "Saturation (%)"),
    ("setting.video.tv_contrast", "Contraste (%)"),
    ("setting.video.tv_brightness", "Luminosité"),
    ("detail.video.signal_kind", "Ce que le téléviseur reçoit quand le signal est actif. Composite : le câble jaune, luma et couleur sur un seul fil, d'où les franges et le dot crawl. S-Vidéo : luma et couleur séparées, comme une console modifiée sur une entrée S-Vidéo ; plus de franges, les couleurs du signal. RF : la prise antenne, plus floue, avec de la neige et une faible image fantôme. Par défaut : composite."),
    ("detail.video.tv_model", "Le téléviseur sur lequel l'image est montrée, aussi bien l'image plate (palette ou signal) que la vue 3D. Écran moderne : les couleurs telles quelles. Un tube applique sa courbe gamma mesurée et ses propres phosphores, convertis pour un écran sRGB, comme BeesNES : tube NTSC (RCA ColorTrak de 1989), tube japonais (Toshiba CF2005), tube PAL (Sony Trinitron). Le blanc garde la teinte du tube, un peu bleutée pour les postes américains et japonais. Ne coûte rien. Par défaut : écran moderne."),
    ("detail.video.decoder_sharpness", "La largeur des filtres du décodeur du signal. Douce : bords plus doux, moins de franges. Normale : le décodeur de référence (luma sur un cycle de sous-porteuse, couleur sur deux). Nette : bords plus nets, un léger motif de couleur reste dans les aplats. Par défaut : normale."),
    ("detail.video.comb_filter", "Le filtre en peigne des téléviseurs des années 90, en NTSC : la sous-porteuse de la console avance d'un tiers de cycle par ligne, donc la couleur de trois lignes s'annule là où l'image ne change pas verticalement, ce qui retire la plupart des franges sans flouter. Sans effet en S-Vidéo (déjà séparé) et en PAL (la ligne à retard du poste fait ce travail). Par défaut : activé."),
    ("detail.video.frozen_dot_crawl", "Garde la phase du signal identique d'une image à l'autre : les franges restent fidèles mais ne scintillent plus. Utile pour une capture d'écran ou si le scintillement gêne. Par défaut : désactivé."),
    ("detail.video.rf_noise", "La neige du signal RF, de 0 à 100 : le grain qu'une prise antenne ajoute à l'image, différent à chaque image. Seulement avec le signal RF. Par défaut : 30."),
    ("detail.video.rf_ghost", "L'image fantôme du signal RF, de 0 à 100 : un faible écho de l'image deux pixels et demi à droite, comme le donne un signal d'antenne réfléchi. Seulement avec le signal RF. Par défaut : 15."),
    ("detail.video.tv_hue", "Le bouton de teinte du téléviseur, de -30 à 30 degrés, sur le signal comme sur la palette. Par défaut : 0."),
    ("detail.video.tv_saturation", "Le bouton de couleur du téléviseur, de 0 (noir et blanc) à 200 %. Par défaut : 100 %."),
    ("detail.video.tv_contrast", "Le bouton de contraste (image) du téléviseur, de 50 à 150 %. Par défaut : 100 %."),
    ("detail.video.tv_brightness", "Le bouton de luminosité du téléviseur, de -50 à 50 (centièmes de l'écart noir-blanc). Par défaut : 0."),
    ("option.Composite", "Composite"),
    ("option.S-Video", "S-Vidéo"),
    ("option.RF", "RF (antenne)"),
    ("option.Modern screen", "Écran moderne"),
    ("option.NTSC tube (RCA ColorTrak)", "Tube NTSC (RCA ColorTrak)"),
    ("option.Japanese tube (Toshiba)", "Tube japonais (Toshiba)"),
    ("option.PAL tube (Trinitron)", "Tube PAL (Trinitron)"),
    ("option.Soft", "Douce"),
    ("option.Normal", "Normale"),
    ("option.Sharp", "Nette"),
    ("options.new.signal", "Signal vidéo"),
    ("options.new.signal.help", "Désactivé : les couleurs de la palette. Sinon l'image plate est décodée du signal de la console comme un téléviseur le fait (Fidélité+, un peu de temps processeur par image)."),
    ("options.new.signal.off", "Désactivé (palette)"),
    ("options.new.signal.decoder", "Décodeur"),
    ("options.new.signal.knobs", "Réglages du téléviseur"),
    ("options.new.signal.neutral", "Neutre"),
    ("options.new.signal.palette_note", "Avec le signal actif, l'image plate prend les couleurs du signal ; la palette reste celle de la vue 3D."),
    ("hint.needs_signal", "(sans effet : le signal vidéo est désactivé)"),
    ("hint.comb_svideo", "(sans effet en S-Vidéo : luma et couleur sont déjà séparées)"),
    ("hint.needs_rf", "(sans effet : seulement avec le signal RF)"),
    ("shaders.look.guest", "CRT Guest"),
    ("shaders.look.guest.help", "Le tube de référence : net, lumineux, très réglable."),
    ("shaders.look.mega_bezel", "Mega Bezel (TV)"),
    ("shaders.look.mega_bezel.help", "Une télévision autour de l'image, ou son seul écran."),
    ("shaders.look.crt_light", "CRT léger"),
    ("shaders.look.crt_light.help", "Des tubes légers, pour une petite carte graphique ou une console portable."),
    ("shaders.look.crt_classic", "CRT classique"),
    ("shaders.look.crt_classic.help", "Les tubes classiques : Lottes, Hyllian, Geom, Mattias."),
    ("shaders.look.royale", "CRT Royale"),
    ("shaders.look.royale.help", "Le tube le plus détaillé, et le plus lourd."),
    ("shaders.look.composite", "Signal composite"),
    ("shaders.look.composite.help", "Les couleurs baveuses de la sortie de la console, sans tube."),
    ("shaders.look.lcd", "LCD"),
    ("shaders.look.lcd.help", "L'écran d'une console portable."),
    ("shaders.look.smoothing", "Lissage"),
    ("shaders.look.smoothing.help", "Les pixels lissés, sans tube (devant un tube, c'est le pré-filtre)."),
    ("shaders.look.custom", "Personnalisé"),
    ("shaders.look.choose", "Choisir un style..."),
    ("shaders.look.title", "Style"),
    ("shaders.look.all_presets", "Tous les presets du pack"),
    ("shaders.look.options", "Options du style"),
    ("shaders.option.signal", "Signal"),
    ("shaders.option.frame", "Cadre TV"),
    ("shaders.option.quality", "Qualité"),
    ("shaders.option.model", "Modèle"),
    ("shaders.option.method", "Méthode"),
    ("shaders.option.curvature", "Courbure"),
    ("shaders.option.scanlines", "Lignes de balayage"),
    ("shaders.option.mask", "Grille (masque)"),
    ("shaders.option.brightness", "Luminosité"),
    ("shaders.option.reflections", "Reflets"),
    ("shaders.option.artifacts", "Artefacts couleur"),
    ("shaders.option.sharpness", "Netteté"),
    ("shaders.option.black_level", "Noirs relevés"),
    ("shaders.option.subpixels", "Ordre des sous-pixels"),
    ("shaders.choice.yes", "Oui"),
    ("shaders.choice.no", "Non"),
    ("shaders.choice.light", "Léger"),
    ("shaders.choice.standard", "Standard"),
    ("shaders.choice.advanced", "Avancé"),
    ("shaders.choice.rgb", "RGB"),
    ("shaders.choice.svideo", "S-Vidéo"),
    ("shaders.choice.composite", "Composite"),
    ("shaders.choice.rf", "RF (antenne)"),
    ("shaders.choice.zfast", "zfast"),
    ("shaders.choice.crt_pi", "CRT-Pi"),
    ("shaders.choice.easymode", "Easymode"),
    ("shaders.choice.nes_mini", "NES Mini"),
    ("shaders.choice.fakelottes", "Fake Lottes"),
    ("shaders.choice.lottes", "Lottes"),
    ("shaders.choice.hyllian", "Hyllian"),
    ("shaders.choice.geom", "Geom"),
    ("shaders.choice.mattias", "Mattias"),
    ("shaders.choice.ntsc", "NTSC 256 px"),
    ("shaders.choice.blargg", "Blargg"),
    ("shaders.choice.sharp", "Net"),
    ("shaders.choice.xbrz", "xBRZ"),
    ("shaders.choice.scalefx", "ScaleFX"),
    ("shaders.step.none", "Aucune"),
    ("shaders.step.light", "Légère"),
    ("shaders.step.normal", "Normale"),
    ("shaders.step.strong", "Forte"),
    ("shaders.step.darker", "Plus sombre"),
    ("shaders.step.brighter", "Plus lumineuse"),
    ("shaders.step.fine", "Fine"),
    ("shaders.step.trinitron", "Trinitron"),
    ("shaders.step.slot", "Fente (slot)"),
    ("shaders.step.soft", "Douce"),
    ("shaders.step.sharp", "Nette"),
    ("shaders.step.rgb", "RGB"),
    ("shaders.step.bgr", "BGR"),
    ("shaders.step.custom", "Personnalisée"),
    ("options.new.mode", "Mode des options"),
    ("options.new.mode.simple", "Simple"),
    ("options.new.mode.advanced", "Avancé"),
    ("options.new.widescreen_default", "Écran large activé par défaut"),
    ("options.new.widescreen_ratio", "Format"),
    ("options.new.hack.no_slowdown", "Pas de ralentissements"),
    ("options.new.hack.invincible", "Invincible"),
    ("options.new.hack.level_select", "Sélection du niveau"),
    ("options.new.hack.margin_enemies", "Ennemis dans les marges"),
    ("options.new.hack.margin_freeze", "Ennemis figés dans les marges"),
    ("options.new.hack.margin_freeze_tint", "Ennemis figés en gris"),
    ("options.new.hack.margin_edge_spawns", "Générateurs d'ennemis repoussés au bord de l'écran élargi"),
    ("options.new.hack.attacks_4_3", "Attaques limitées au 4:3"),
    ("options.new.hack.margin_freeze_slotless", "Ennemis figés sans case"),
    ("options.new.hack.margin_reserve", "Place en plus pour les ennemis des marges"),
    ("options.new.section.widescreen", "Écran large"),
    ("options.new.section.hacks", "Hacks"),
    ("options.new.hacks_line", "Aides de test : elles marchent avec ou sans l'écran large."),
    ("options.new.essentials.smooth_hack", "Hack : défilement lissé par la caméra du jeu, si disponible"),
    ("options.new.widescreen_line", "Réglages par défaut de tous les jeux : une option ne s'applique qu'à un jeu dont le hack la propose, et ce que vous réglez pour un jeu dans sa fenêtre passe avant."),
    ("options.preset.fastest.name", "Rapidité max"),
    ("options.preset.fastest.summary", "Pour les consoles portables et les machines modestes. La même console, avec beaucoup moins de calcul : les images et les sons ne changent pas."),
    ("options.preset.fastest.acts", "Cœur rapide (2,5 à 3,5 fois moins de calcul sur les cartes courantes)\nLua optimisé et expérimental\nPas d'anticipation (run-ahead 0)\nScripts en parallèle du dessin (Auto)\nRésolution automatique, pas d'ombres\nRattrapage : seule la dernière image en retard passe en 3D\n3D en pause quand la 2D est affichée\nStyle Classique"),
    ("options.preset.fast.name", "Rapide"),
    ("options.preset.fast.summary", "Le cœur rapide, le reste comme d'habitude."),
    ("options.preset.fast.acts", "Cœur rapide\nRésolution automatique\nRattrapage : seule la dernière image en retard passe en 3D\n3D en pause quand la 2D est affichée\nStyle Classique"),
    ("options.preset.balanced.name", "Équilibré"),
    ("options.preset.balanced.summary", "Les réglages par défaut : le cœur standard, la manette lue en temps réel."),
    ("options.preset.balanced.acts", "Cœur standard\nManette lue en temps réel\nRattrapage : seule la dernière image en retard passe en 3D\nStyle Amélioré, sans reflets ni occlusion"),
    ("options.preset.faithful.name", "Fidèle"),
    ("options.preset.faithful.summary", "Chaque image passe en 3D ; la cadence exacte de la console est proposée."),
    ("options.preset.faithful.acts", "Manette lue en temps réel\nDéfauts matériels courants reproduits\nChaque image convertie en 3D, même en rattrapage\nStyle Amélioré : occlusion, ombres pixel (reflets proposés)"),
    ("options.preset.most_faithful.name", "Fidélité max"),
    ("options.preset.most_faithful.summary", "L'émulation la plus fidèle, sans compromis. Pour une machine de bureau."),
    ("options.preset.most_faithful.acts", "Fidélité+ (CPU et PPU sur les fronts d'horloge)\nCadence exacte de la console\nCorruption à l'écriture d'OAMADDR (certains jeux rares en ont besoin)\nChaque image convertie en 3D, même en rattrapage\nStyle Amélioré : occlusion haute qualité, ombres pixel (reflets proposés)"),
    ("setting.emu.fast_core", "Cœur rapide"),
    ("setting.emu.exact_rate", "Cadence de la console"),
    ("setting.emu.realtime_input", "Manette en temps réel"),
    ("setting.emu.late_present", "Présentation tardive"),
    ("option.Alignment 0", "Alignement 0"),
    ("option.Alignment 1", "Alignement 1"),
    ("option.Alignment 2", "Alignement 2"),
    ("option.Alignment 3", "Alignement 3"),
    ("option.Blargg's console", "Console de blargg"),
    ("option.2C02G", "2C02G"),
    ("option.2C02 before G", "2C02 avant G"),
    ("setting.emu.mmc3_revision", "Révision du MMC3"),
    ("option.The cartridge's", "Celle de la cartouche"),
    ("option.MMC3A / MMC6", "MMC3A / MMC6"),
    ("option.MMC3B / MMC3C", "MMC3B / MMC3C"),
    ("setting.emu.cpu_revision", "Révision du processeur"),
    ("option.RP2A03G and later", "RP2A03G et suivants"),
    ("option.Letterless RP2A03", "RP2A03 sans lettre"),
    ("setting.emu.power_on_ram", "RAM à l'allumage"),
    ("setting.emu.power_on_ppu_ram", "Mémoire vidéo à l'allumage"),
    ("setting.emu.ppu_revision", "Révision de la puce vidéo"),
    ("setting.emu.oamaddr_write_corruption", "Corruption par OAMADDR"),
    ("option.Zeros", "Zéros"),
    ("option.FCEUX pattern", "Motif FCEUX"),
    ("option.All $FF", "Tout à $FF"),
    ("option.Random", "Aléatoire"),
    ("setting.audio.volume", "Volume général"),
    ("setting.audio.bg_music", "Musique de menu"),
    ("setting.audio.mute", "Muet"),
    ("setting.audio.latency_ms", "Latence de sortie (ms)"),
    ("setting.audio.classic_output", "Sortie audio classique (v0.4.2)"),
    ("setting.audio.console_profile", "Profil audio de console"),
    (
        "detail.audio.console_profile",
        "Fait passer le son par les filtres d'une vraie console, mesurés par l'émulateur BeesNES : chaque modèle de NES ou de Famicom, et chaque sortie vidéo, adoucit différemment les aigus et les graves et équilibre un peu différemment les cinq voies. La plus ancienne NES (N0260073) n'a pas non plus le mode de bruit court. Aucun garde le son habituel de Zaxnes. Prend effet immédiatement. Par défaut : aucun.",
    ),
    ("option.NES Front-Loading N0260073", "NES Front-Loading N0260073"),
    ("option.NES Front-Loading N1151667", "NES Front-Loading N1151667"),
    ("option.NES Front-Loading N13721267", "NES Front-Loading N13721267"),
    ("option.NES Front-Loading N20914398, Sunsoft 5B", "NES Front-Loading N20914398, Sunsoft 5B"),
    ("option.NES Front-Loading N32670105", "NES Front-Loading N32670105"),
    ("option.NES Front-Loading N34169630", "NES Front-Loading N34169630"),
    ("option.NES Front-Loading N8869725, NESRGB", "NES Front-Loading N8869725, NESRGB"),
    ("option.NES Front-Loading N8869725, NESRGB, stock RCA", "NES Front-Loading N8869725, NESRGB, stock RCA"),
    ("option.NES Top-Loading NN101255729, NESRGB", "NES Top-Loading NN101255729, NESRGB"),
    ("option.Twin Famicom 441850, stock RCA", "Twin Famicom 441850, stock RCA"),
    ("option.Twin Famicom 475711, NESRGB, stock RCA", "Twin Famicom 475711, NESRGB, stock RCA"),
    ("option.Twin Famicom 475711, NESRGB, SCART", "Twin Famicom 475711, NESRGB, SCART"),
    ("option.PAL NES NESE-001 (AUS) PM313006", "PAL NES NESE-001 (AUS) PM313006"),
    ("option.PAL NES NESE-001 (GBR) PM608755", "PAL NES NESE-001 (GBR) PM608755"),
    ("help.audio.classic_output", "À utiliser si la nouvelle sortie audio se comporte mal sur cet appareil ; elle a l'ancienne réserve, plus courte, et peut craquer."),
    ("option.System pointer", "Pointeur système"),
    ("option.RawInput device", "Appareil RawInput (pistolet)"),
    ("option.Stick (absolute)", "Stick : sa position est la visée"),
    ("option.Stick (relative)", "Stick : déplace un viseur"),
    ("option.Left stick X", "Stick gauche X"),
    ("option.Left stick Y", "Stick gauche Y"),
    ("option.Right stick X", "Stick droit X"),
    ("option.Right stick Y", "Stick droit Y"),
    // Lot CONTROLLER P3 : les notices des accessoires d'un jeu et d'une manette branchée.
    (
        "notice.ports.zapper",
        "{0} \u{b7} Zapper branché sur le port {1} \u{b7} visée : {2}",
    ),
    (
        "notice.ports.zappers",
        "{0} \u{b7} Zappers branchés sur les ports 1 et 2 \u{b7} visée : {1}",
    ),
    (
        "notice.ports.gun_missing",
        "Ce jeu attend un pistolet : la visée passe par la souris",
    ),
    ("notice.aim.raw_any", "pistolet ou souris RawInput"),
    ("notice.aim.raw", "pistolet {0}"),
    ("notice.aim.stick", "stick de {0}"),
    ("notice.pad.unplugged", "La manette du joueur {0} est partie : jeu en pause. Reprenez quand elle est revenue."),
    ("notice.pad.plugged", "Manette {0} branchée \u{b7} joue J{1}"),
    ("setting.input.emulated_menu_button", "Menu = Select + Start"),
    ("setting.input.touch_pad", "Pad tactile"),
    ("setting.input.touch_scale", "Taille du pad tactile"),
    ("setting.input.touch_haptic_dpad", "Vibration de la croix"),
    ("setting.input.touch_haptic_buttons", "Vibration des boutons"),
    ("setting.input.touch_extra", "Retour arrière et avance rapide"),
    ("setting.input.touch_ab", "Bouton A+B"),
    ("setting.ui.orientation", "Orientation"),
    ("setting.ui.fullscreen", "Plein écran"),
    ("setting.ui.hide_cursor_fullscreen", "Cacher le pointeur en plein écran"),
    ("setting.ui.hide_cursor_show_on_move", "Sauf quand il bouge"),
    ("setting.ui.profiler", "Mesures de performance (journal)"),
    ("setting.ui.editor_mode", "Mode éditeur (serveur MCP, stylos, dossier editor)"),
    ("setting.ui.roms_folder", "Dossier des ROM"),
    ("setting.ui.show_fps", "Afficher les FPS"),
    ("setting.ui.sort_option", "Tri de la bibliothèque"),
    ("setting.ui.key_layout", "Disposition des touches"),
    ("setting.ui.escape_quits", "Échap deux fois pour quitter"),
    ("setting.ui.language", "Langue"),
    // ----------------------------------- labels of the enumerated values
    ("option.Off", "Désactivée"),
    ("option.Half SBS", "Half SBS (TV 3D)"),
    ("option.Full SBS", "Full SBS (lunettes, casque)"),
    ("option.Auto", "Auto"),
    ("option.Light", "Légère"),
    ("option.Strong", "Forte"),
    ("option.Landscape", "Paysage"),
    ("option.Portrait", "Portrait"),
    ("option.Always", "Toujours"),
    ("option.Disabled", "Désactivé"),
    ("option.Palette mix", "Mélange de palette"),
    ("option.Frame blend", "Fusion d'images"),
    ("option.Smart", "Intelligent"),
    ("option.Every refresh", "À chaque rafraîchissement"),
    ("option.Every other refresh", "Un rafraîchissement sur deux"),
    ("option.Global", "Global"),
    ("option.Fit", "Fit (bords masqués)"),
    ("option.Resize", "Resize (agrandi)"),
    ("option.Default", "Par défaut"),
    ("option.Color", "Couleur"),
    ("option.Gradient", "Dégradé"),
    ("option.Fantasy", "Fantaisie"),
    ("option.None", "Aucun"),
    // RO-5 partie 1 : voir le commentaire de `english.rs`. Les deux noms sont les mêmes dans les
    // deux langues, un niveau de multi-échantillonnage n'étant pas un mot. Q-107 §7.
    ("option.FFAA", "MSAA 4×"),
    ("option.SMAA", "MSAA 8×"),
    // AMD-060 §2 : le quatrième niveau, « sous un libellé propre […] sans toucher aux trois
    // libellés existants ». C'est le seul des quatre qui soit vraiment du SMAA, donc le libellé dit
    // de quel SMAA il s'agit plutôt que combien d'échantillons il prend — il en prend un.
    ("option.SMAA_DEPTH", "SMAA (profondeur)"),
    ("option.Native", "Native"),
    ("option.enabled", "activées"),
    ("option.disabled", "désactivées"),
    ("option.A-Z", "A-Z"),
    ("option.Recent", "Récent"),
    ("option.en", "English"),
    ("option.fr", "Français"),
    // ================================================================= RO-1 point 3
    // L'infobulle détaillée de chaque ligne de la fenêtre d'options du bureau : ce que fait le
    // réglage, ce que valent ses valeurs quand ce n'est pas évident, sa valeur par défaut (et celle
    // des consoles portables quand elle diffère), ce qu'il coûte et de quoi il dépend.
    // `ui::options::tooltip_of` place d'abord la phrase courte `help.*` de l'amendement, quand il y
    // en a une, puis ce paragraphe.
    //
    // Bureau seulement : les pages des consoles et Android n'ont pas de survol.

    // ------------------------------------------------------ onglet Affichage
    (
        "detail.ui.hide_cursor_show_on_move",
        "Avec le pointeur caché en plein écran : il apparaît quand la souris bouge et se cache de nouveau quand elle s'arrête. Pas dans un jeu dont le Zapper vise avec un appareil RawInput (un pistolet déplace le pointeur sans arrêt). Par défaut : activé.",
    ),
    (
        "detail.ui.hide_cursor_fullscreen",
        "En plein écran, le pointeur de la souris reste caché pendant le jeu, même quand il bouge (un pistolet le déplace sans cesse). Il revient sur la barre de menus, dans une fenêtre, quand le jeu est en pause, ou quand un Zapper du jeu vise avec le pointeur système (son viseur, s'il est affiché, est dessiné à sa place). Par défaut : activé.",
    ),
    (
        "detail.ui.fullscreen",
        "Dessine la fenêtre sur tout l'écran, sans bordure. Alt+Entrée fait la même chose à tout \
         moment, ainsi que Vidéo ▸ Plein écran. Par défaut : désactivé.",
    ),
    (
        "detail.video.vsync",
        "Lie l'image au rafraîchissement de l'écran. Désactivée, chaque image part dès qu'elle est \
         dessinée : le délai le plus court, et l'image peut se déchirer. À chaque rafraîchissement \
         suit l'écran, ce qui supprime le déchirement et plafonne la cadence de rendu à celle de \
         l'écran (60 images par seconde sur une dalle 60 Hz). Un rafraîchissement sur deux divise \
         encore ce chiffre par deux, pour un écran dont le rafraîchissement dépasse largement ce \
         que la machine peut dessiner. Par défaut : désactivée sur le bureau, à chaque \
         rafraîchissement sur une console portable.",
    ),
    (
        "detail.video.frame_rate",
        "Combien de fois par seconde la scène 3D est redessinée. Ce n'est pas la vitesse du jeu : \
         l'émulation garde la cadence de la console (environ 60 images par seconde pour un jeu \
         NTSC, 50 pour un jeu PAL) quel que soit ce choix. Une cadence plus élevée rend la caméra \
         et le défilement plus fluides et coûte du temps GPU en proportion. La synchronisation \
         verticale réglée sur un rafraîchissement la plafonne à la cadence de l'écran. \
         Par défaut : 90.",
    ),
    (
        "detail.video.render_method",
        "Direct dessine la scène 3D directement dans la fenêtre, toujours à la résolution de \
         celle-ci. Render Tex la dessine d'abord dans une texture puis affiche la texture, ce dont \
         l'échelle de résolution et la résolution automatique ont besoin ; cela coûte une copie \
         plein écran par image. Par défaut : Direct, sur les deux plates-formes.",
    ),
    (
        "detail.video.res_scale",
        "Dessine la scène 3D plus petite que la fenêtre puis l'étire : une façon simple d'acheter \
         de la cadence avec de la netteté. 1/2 représente un quart des pixels, 1/4 un seizième. \
         Nécessite la méthode Render Tex — en Direct la scène est toujours dessinée à la résolution \
         de la fenêtre — et la résolution automatique prend le choix à sa place quand elle est \
         active. Par défaut : Native.",
    ),
    (
        "detail.video.dynamic_resolution",
        "Laisse l'échelle de la scène suivre le temps que prend le GPU, entre native et 1/2, au \
         lieu de l'échelle fixe ci-dessus : l'image s'adoucit là où une scène est lourde et \
         redevient nette ailleurs. Nécessite la méthode Render Tex, le moteur OpenGL et un budget \
         d'image connu, c'est-à-dire la synchronisation verticale ou un plafond de cadence. \
         Par défaut : désactivée, sur les deux plates-formes.",
    ),
    (
        "detail.video.sbs_3d",
        "Montre la scène 3D une fois par œil, côte à côte, pour une télévision 3D, des lunettes          vidéo ou un casque. Half SBS tasse chaque œil dans la moitié de la largeur (une          télévision 3D en mode SBS étire chaque moitié) ; Full SBS garde chaque œil en pleine          résolution, une moitié de fenêtre chacun. Les deux yeux sont deux caméras un peu          écartées qui se rejoignent sur l'écran du jeu : ce qu'un profil met devant sort, ce          qu'il met derrière s'enfonce. L'image 2D d'un jeu est alors montrée dans les deux          moitiés. Coûte environ deux fois le dessin de la scène. Par défaut : désactivé.",
    ),
    (
        "detail.video.sbs_3d_strength",
        "L'écart entre les deux yeux de la 3D côte à côte : plus de relief, mais plus fatigant \
         au-delà de 1,5. 1 correspond à environ 2 degrés de chaque côté de la caméra. Par \
         défaut : 1.",
    ),
    (
        "detail.video.sbs_famicom_3d",
        "Pour les jeux Famicom 3D System (JJ, Cosmic Epsilon, Attack Animal Gakuen…) joués en 2D          avec leur mode 3D activé : l'image propre à chaque œil, telle que le jeu la dessinait          pour ses lunettes, côte à côte (Half SBS ou Full SBS comme pour la 3D). Désactivé, seule          l'image de l'œil gauche est montrée. Par défaut : Half SBS (il n'agit qu'une fois le mode 3D du jeu activé).",
    ),
    (
        "detail.video.bezel",
        "Dessine le bezel du jeu de The Bezel Project autour de l'image 2D, quand le jeu en a \
         un et n'est pas en widescreen. L'image garde sa place et sa taille : le bezel prend \
         la hauteur de la vue et son écran est ajusté à la largeur de l'image, son rebord \
         passant sur les lignes du haut et du bas quand l'image remplit la hauteur. Quand la \
         caméra bouge, le bezel bouge, tourne et zoome avec l'image. Un bezel absent du \
         dossier bezels des données utilisateur est téléchargé la première fois qu'il est \
         montré. Avec un preset de shader Mega Bezel, qui dessine sa propre télévision, les \
         côtés du bezel remplissent à la place l'espace à gauche et à droite de celle-ci (le \
         preset est recompilé quand le jeu change). Réglable pour un seul jeu. Par défaut : \
         désactivé.",
    ),
    (
        "detail.video.pixel_aspect",
        "La forme d'un pixel de la console, en 2D et en 3D. Auto (console) : la forme que le \
         signal de la console lui donnait sur un téléviseur, selon la région du jeu : 8:7 (un \
         pixel 14 % plus large que haut) en NTSC, environ 1,386 en PAL et sur Dendy. 8:7 \
         (NTSC) : 8:7 quelle que soit la région. Pixels carrés : l'image telle que la console \
         la dessine en mémoire, comme 3dSen la montre, et comme certains jeux ont été dessinés. \
         4:3 : l'image visible (ce que laisse l'overscan, sans les marges du widescreen) mise \
         en 4:3. Étirer à la fenêtre : l'image remplit la vue. Un jeu en widescreen remplit la \
         même largeur avec moins de colonnes quand ses pixels sont plus larges. Réglable pour \
         un seul jeu. Par défaut : pixels carrés.",
    ),
    (
        "detail.video.scaling",
        "Comment l'image 2D vue de face est mise à l'échelle de l'écran. Lignes nettes, colonnes douces : elle remplit \
         la hauteur avec des lignes nettes et des colonnes douces, proche d'un téléviseur : les \
         lignes agrandies au plus proche jusqu'à 3 fois puis lissées, les colonnes lissées. \
         Robidoux Soft : elle remplit la hauteur, chaque pixel de l'écran pesé sur les 4 x 4 \
         pixels de la console autour par une cubique douce, le rendu le plus doux, les tramages \
         devenant des couleurs unies. Nette : elle remplit \
         la hauteur, et seuls les pixels de l'écran à cheval sur deux pixels de la console les \
         mélangent, si bien qu'elle reste nette sans bandes noires (sharp-bilinear). Entier \
         (lignes) : chaque ligne de la console fait le même nombre entier de lignes de l'écran, \
         le plus grand qui tient ; la largeur suit les proportions des pixels, donc certaines \
         colonnes ont un pixel d'écran de plus que d'autres. Entier (lignes et colonnes) : \
         entier en largeur aussi, tous les pixels identiques, les proportions arrondies au \
         rapport de deux entiers le plus proche (5:4 pour du 8:7 sur un écran 1080p). Plus \
         proche : elle remplit la hauteur, sans mélange. Bilinéaire : elle remplit la hauteur, \
         lissée. La scène 3D n'est pas concernée. Réglable pour un seul jeu. Par défaut : \
         nette.",
    ),
    (
        "detail.video.scanlines",
        "Des scanlines sur l'image 2D vue de face, dessinées avec elle (sans preset slang, donc \
         aussi en OpenGL et sur Android, avec toutes les mises à l'échelle, proportions et \
         bezels), comme les dessine le shader NES Mini : la moitié basse de chaque ligne de la \
         console assombrie et la moitié haute un peu éclaircie, moins sur une couleur claire. \
         Meilleures avec au moins 3 lignes d'écran par ligne de la console, au mieux en \
         échelle entière. Pas en 3D. Réglable pour un seul jeu. Par défaut : désactivées.",
    ),
    (
        "detail.scene.skybox_2d",
        "Ce qui entoure l'image 2D, à part du fond de la scène 3D : comme en 3D, la couleur de \
         fond de la NES, ou la couleur choisie dessous (noire par défaut, ce qui va bien avec les \
         scanlines). Par défaut : comme en 3D.",
    ),
    (
        "detail.scene.custom_bg_color_2d",
        "La couleur autour de l'image 2D quand Fond en 2D est sur Couleur choisie. Par défaut : \
         noire.",
    ),
    (
        "detail.video.scanlines_shape",
        "La forme des scanlines : légères (celles de la NES Classic Mini), un sinus, un faisceau \
         gaussien qui s'élargit sur les couleurs claires, des lignes dures, des lignes noires \
         comme les doubleurs de lignes, ou le faisceau d'un modèle de télé (Sony PVM 20L4 et \
         2730, JVC TM-H1950CG et série D, Bang & Olufsen MX8000, AEG CTV 4800). Les formes de \
         faisceau demandent quelques pixels d'écran par ligne de la console. Par défaut : \
         légères.",
    ),
    (
        "detail.video.potato",
        "Un rendu de téléviseur CRT pour le moteur OpenGL (la version web, Android et le moteur \
         OpenGL), tiré du préréglage POTATO du Mega Bezel (HyperspaceMadness, le shader CRT de \
         Guest et l'étalonnage de Dogway) : masque de phosphore, lignes de balayage, halo, \
         couleurs d'un vrai téléviseur et une courbure très légère, sans le cadre du téléviseur. \
         En 2D de face seulement, et le réglage de shader n'est pas utilisé quand il est actif. \
         Par défaut : désactivé.",
    ),
    (
        "detail.video.crt_beam",
        "Le simulateur de faisceau CRT de Blur Busters (Mark Rejhon et Timothy Lottes) après le \
         shader choisi : sur un écran à 120 Hz ou plus, chaque image est dessinée sur plusieurs \
         rafraîchissements comme le balayage d'un tube, ce qui réduit le flou de mouvement d'un \
         écran plat. Il faut la synchronisation verticale, pas de rafraîchissement variable et un \
         écran à un multiple entier de la cadence du jeu (120, 180 ou 240 Hz ; à 144 Hz il ne \
         fait rien), et c'est meilleur à 240 Hz ou plus avec le stroboscope de l'écran coupé ; l'image est plus \
         sombre, chaque ligne n'étant allumée qu'une partie du temps. En dessous de deux fois la \
         cadence du jeu, il ne fait rien. Par défaut : désactivé.",
    ),
    (
        "detail.video.scaling_fill_height",
        "Avec une échelle entière, coupe quelques lignes de plus en haut et en bas (12 au plus \
         de chaque côté) quand le multiple entier suivant remplit alors mieux la hauteur : 216 \
         lignes à 5 fois sur un écran 1080p au lieu de 224 à 4 fois. Les valeurs de l'overscan \
         restent telles quelles. Réglable pour un seul jeu. Par défaut : désactivé.",
    ),
    (
        "detail.video.bezel_3d",
        "Dessine le bezel du jeu autour de la scène 3D, comme le bezel en 2D autour de \
         l'image : la hauteur de la vue, son écran ajusté à la largeur du plan de jeu tel que \
         la caméra au repos le montre. Il reste fixe à l'écran quoi que fasse la caméra. Avec \
         un preset de shader Mega Bezel, ses côtés remplissent l'espace à gauche et à droite \
         de la télévision du preset. Réglable pour un seul jeu. Par défaut : désactivé.",
    ),
    (
        "detail.video.rob",
        "Pose le R.O.B. virtuel devant les jeux faits pour lui (Gyromite, Stack-Up), à droite du jeu. Un jeu peut avoir son propre choix dans Contrôles, Ce jeu.",
    ),
    (
        "detail.video.rob_room",
        "Le sol et les murs de la pièce où se tient le R.O.B. virtuel. Désactivé : un simple sol sombre, un peu moins coûteux à dessiner.",
    ),
    (
        "detail.video.rob_tv",
        "Le meuble bas et la télévision que regarde le R.O.B. virtuel, en face de lui dans sa pièce.",
    ),
    (
        "detail.video.rob_tv_screen",
        "Montre le jeu sur la télévision de la pièce du robot. Il n'est calculé que lorsque cet écran est en vue.",
    ),
    (
        "detail.video.rob_room_light",
        "La force de la lumière de la pièce du robot : 1 est la force habituelle, 0 ne laisse que la lueur de la télévision.",
    ),
    (
        "detail.video.rob_tv_light",
        "La force de la lueur de la télévision dans la pièce du robot : 1 est la force habituelle, 0 aucune lueur.",
    ),
    (
        "detail.video.rob_flash_light",
        "Les flashs que le jeu envoie au robot éclairent sa pièce de la couleur de l'écran. Désactivé : la pièce garde une lumière stable.",
    ),
    (
        "detail.video.rob_stem_marker",
        "Un point clignotant sous la tige d'une toupie tenue par le robot, pour voir où elle sera posée.",
    ),
    (
        "detail.video.rob_invert_turn",
        "Le bras tourne dans l'autre sens pour la même commande : gauche va à droite et droite à gauche. Le lanceur, les plateaux et les supports passent de l'autre côté avec lui, pour que le jeu les retrouve. La vue ne change pas.",
    ),
    (
        "detail.video.rob_speed",
        "La vitesse des moteurs du robot. 1 est le vrai R.O.B. Au-dessus de 1, ses mouvements et la mise en rotation des toupies vont autant de fois plus vite : ce n'est PAS la vitesse du vrai robot, et les jeux ont été réglés pour 1. Une toupie lancée ralentit comme toujours.",
    ),
    (
        "detail.video.bezel_rim",
        "Où va le rebord du bezel, le bord de son écran. Autour de l'image : l'écran du \
         bezel est ajusté à l'image jusqu'à l'endroit où le rebord devient opaque, son bord \
         dégradé passant sur l'image, pour qu'aucun creux n'apparaisse entre les deux. Sur l'image : l'image remplit \
         l'écran 4:3 du bezel et le rebord passe sur ses bords, comme sur un téléviseur et \
         dans RetroArch. Masqué : le rebord est retiré et l'image remplit l'écran 4:3. \
         Réglable pour un seul jeu. Par défaut : autour de l'image.",
    ),
    (
        "detail.video.hd_pack_2d",
        "Dessine l'image 2D avec le pack HD de Mesen du jeu (un hires.txt et ses images), s'il \
         en trouve un : dans l'archive du jeu (un de ses dossiers qui contient un hires.txt, \
         choisi pour le jeu comme ses autres fichiers additionnels : son propre nom d'abord, \
         puis ses étiquettes de région, puis un dossier sans étiquette), sinon dans HdPacks à \
         côté de la ROM, puis dans HdPacks des données utilisateur. Réglable pour un seul jeu. \
         Par défaut : désactivé.",
    ),
    (
        "detail.video.anti_alias",
        "Adoucit l'escalier sur les arêtes obliques des formes 3D. Les deux premiers niveaux sont \
         du multi-échantillonnage — 4 et 8 échantillons par pixel — afin que les textures en pixel \
         art restent nettes. 3dSen les nomme FFAA et SMAA, et c'est aussi ce que contiennent le \
         fichier de réglages et l'option libretro ; Zaxnes les affiche pour ce qu'ils sont, MSAA 4× \
         et MSAA 8×. SMAA (profondeur) est un filtre et non des échantillons supplémentaires : la \
         scène est rendue une seule fois et les contours sont cherchés dans la profondeur de \
         l'image, de sorte que les formes sont adoucies sans qu'une texture soit jamais touchée, \
         pour environ le tiers de la mémoire du MSAA 4×. Il laisse le contour de la barre d'état \
         tel quel. Le coût des trois croît avec la résolution. Vue 3D uniquement : l'image 2D n'a \
         pas d'arêtes obliques à adoucir, elle n'est donc jamais anticrénelée. Par défaut : MSAA 4× \
         sur le bureau, Aucun sur une console portable.",
    ),
    (
        "detail.video.skip_frame",
        "Quand l'émulation n'a produit aucune nouvelle image depuis le dernier rendu de la scène, \
         l'image précédente est conservée au lieu de redessiner la même scène. Rien ne change à \
         l'écran — la caméra est la seule exception, aussi désactivez-le si un mouvement de caméra \
         lent doit être plus fluide que la cadence du jeu. Par défaut : activé, sur les deux \
         plates-formes.",
    ),
    (
        "detail.emu.catch_up",
        "Combien d'images émulées une image affichée peut exécuter quand le jeu a pris du retard, \
         afin qu'il rattrape au lieu de ralentir. Aucune ne laisse une image affichée exécuter que \
         les images que le rapport des cadences impose, si bien qu'une machine qui ne suit pas \
         ralentit le jeu. Plus la limite est haute, plus une image en retard peut coûter d'un coup. \
         Par défaut : 2 sur le bureau, 5 sur une console portable.",
    ),
    (
        "detail.emu.catch_up_last_3d",
        "Quand une image affichée exécute plusieurs images émulées, seule la dernière est convertie \
         en 3D : les autres sont bien émulées en entier — le jeu et son son restent exacts — mais \
         elles ne sont pas converties et leurs hooks d'image de script ne sont pas appelés. Cela \
         économise la conversion et le Lua de chaque image ainsi sautée ; un profil dont le script \
         anime quelque chose à chaque image peut saccader. Un profil dont les scripts écrivent dans \
         la console est laissé tel quel : chacune de ses images est convertie. Par défaut : \
         désactivé sur le bureau, activé sur une console portable.",
    ),
    (
        "detail.emu.pause_3d_in_2d",
        "Pendant que l'image 2D plate est à l'écran, rien de la scène 3D ne l'est, donc ni la \
         conversion ni les hooks d'image de script ne sont exécutés ; l'image montrée au retour de \
         la 3D est convertie d'abord. Un profil dont les scripts écrivent dans la console est \
         laissé tel quel. Par défaut : désactivé sur le bureau, activé sur une console portable.",
    ),
    (
        "detail.emu.lua_smooth_gc",
        "Règle le ramasse-miettes des scripts de profil pour qu'il travaille un peu à chaque image \
         au lieu de s'arrêter de temps en temps pour une longue collecte — des collectes de 100 à \
         300 ms ont été mesurées sans cela. La seule différence qu'un script puisse voir est le \
         chiffre que renvoie collectgarbage(\"count\"). Par défaut : activé, sur les deux \
         plates-formes.",
    ),
    (
        "detail.emu.lua_optimized",
        "Fait passer les liaisons de script par des chemins optimisés qui emploient du code unsafe : \
         les valeurs de l'hôte sont atteintes par des métaméthodes C au lieu des enveloppes sûres, \
         pour les mêmes résultats et moins de temps par accès. Désactivé, seuls les chemins sûrs \
         sont employés. Les images en pipeline et l'optimisation expérimentale ci-dessous en ont \
         besoin toutes les deux. Prend effet au prochain chargement de jeu. Par défaut : désactivé \
         sur le bureau, activé sur une console portable.",
    ),
    (
        "detail.emu.pipeline",
        "Exécute les scripts et la conversion 3D d'une image sur un fil d'exécution propre pendant \
         que l'image précédente est dessinée, ce qui affiche l'image un rendu plus tard. Désactivé \
         ne le fait jamais ; Auto ne le fait que lorsque les images sont en retard ; Toujours le \
         fait dès que le jeu le permet. Nécessite le Lua optimisé — une image en pipeline confie le \
         moteur de script à un autre fil — et reste simplement désactivé sans lui. Par défaut : \
         désactivé sur le bureau, Auto sur une console portable.",
    ),
    (
        "detail.emu.lua_experimental",
        "Par-dessus le Lua optimisé : un hook UpdateS dont la source ne lit que des champs de shape \
         reçoit un shape allégé et pas de shape2D. Quels hooks sont dans ce cas est lu dans le \
         script au chargement du profil, et cette lecture est une heuristique — un profil qu'elle \
         juge mal peut mal se comporter, et c'est ce qui rend l'option expérimentale. Prend effet au \
         prochain chargement de jeu. Nécessite le Lua optimisé. Par défaut : désactivé sur le \
         bureau, activé sur une console portable.",
    ),
    (
        "detail.video.backend",
        "Avec quelle API graphique la fenêtre dessine, lue une seule fois au démarrage de Zaxnes. \
         OpenGL 3.3 est la valeur par défaut et le seul choix sur une console portable. Vulkan \
         permet à des outils de post-traitement comme ReShade de lire la profondeur de la scène \
         3D ; DirectX 12 est réservé à Windows et ne fonctionne pas encore avec ReShade. Ni Vulkan \
         ni DirectX 12 ne dessine les effets du style Enhanced, et aucun des deux n'applique la \
         résolution automatique. Par défaut : OpenGL.",
    ),
    (
        "detail.video.max_queued_frames",
        "Combien d'images dessinées le pilote graphique peut encore avoir en chantier avant que \
         Zaxnes attende la plus ancienne. 2 laisse le processeur prendre une image d'avance sur la \
         carte graphique, ce qui est le plus fluide ; 1 attend chaque image, ce qui coûte des \
         images par seconde et raccourcit le délai entre l'appui sur un bouton et l'image. Cela \
         concerne le moteur OpenGL — Vulkan et DirectX 12 ont leur propre file — et sur une console \
         portable rien n'est attendu à 2. Par défaut : 2.",
    ),

    // ----------------------------------------------------- onglet Image NES
    (
        "detail.video.emphasis_3d",
        "Certains jeux teintent ou assombrissent tout l'écran grâce à l'accentuation des couleurs de la console (une pause, un fondu, un éclair, un niveau sous l'eau) : la console affaiblit son signal vidéo sur deux des trois couleurs. L'image plate l'affiche toujours ; ceci l'affiche aussi dans la vue 3D, toute la scène prenant la teinte que le jeu demande. Un jeu qui change l'accentuation au milieu de l'écran donne sa teinte la plus fréquente à toute la scène. Par défaut : désactivé.",
    ),
    (
        "detail.video.composite_signal",
        "Fidélité+ : l'image plate faite comme une télévision la faisait à partir du signal composite de la console, généré pixel par pixel comme la puce vidéo le génère, puis décodé : les couleurs bavent un peu au bord des objets et les franges ondulent d'une image à l'autre, comme sur un téléviseur branché avec le câble jaune. Les couleurs des grandes surfaces sont celles du signal de la console, pas celles de la palette. Coûte un peu de temps processeur par image. La vue 3D n'est pas concernée. Par défaut : désactivé.",
    ),
    (
        "detail.video.nes_palette",
        "Dans quelle table de couleurs RVB les 64 couleurs de la console sont montrées, aussi bien \
         dans l'image plate que dans la vue 3D. La console émet un signal composite, que chaque \
         émulateur décode en une table qui lui est propre ; la première entrée est la table de \
         3dSen, les autres celles des principaux émulateurs et de quelques téléviseurs mesurés. \
         Rien d'autre que les couleurs ne change. Par défaut : Mesen.",
    ),
    (
        "detail.video.remove_sprite_limit",
        "La console ne pouvait dessiner que huit sprites sur une même ligne de balayage, ce qui \
         explique le clignotement de certains jeux : ils montrent leurs sprites une image sur deux \
         pour se partager la ligne. Désactivé garde la limite et le clignotement, Toujours les \
         dessine tous, et Intelligent garde la limite sur une ligne où un jeu empile volontairement \
         huit sprites pour cacher ceux qui sont derrière — ce que fait Mesen. Cela ne change que \
         l'image 2D plate : la vue 3D a tous les sprites quel que soit ce choix. Par défaut : \
         Intelligent.",
    ),
    (
        "detail.video.overscan_mode",
        "Ce que devient la place libérée par les marges d'overscan. Fit laisse à l'image la taille \
         qu'elle avait et ne dessine simplement pas les bords coupés, si bien que le fond de la \
         scène apparaît là. Resize agrandit ce qui reste jusqu'à remplir de nouveau la vue, en 2D. \
         En 3D, les tuiles des bords coupés ne sont pas dessinées et la vue ne change pas. Par \
         défaut : Resize.",
    ),
    (
        "detail.video.overscan_ntsc_top",
        "Combien de rangées de pixels sont coupées en haut de l'image d'un jeu NTSC. Un téléviseur \
         masquait les rangées extrêmes, et beaucoup de jeux y laissent des déchets de défilement. \
         De 0 à 32 pixels ; 8 est la valeur usuelle pour le haut et le bas. Ce qui arrive à la place \
         libérée est réglé par la ligne Overscan ci-dessus. Un jeu peut régler ses quatre marges \
         dans ses options, qui l'emportent alors sur celles-ci. Par défaut : 8, comme la plupart des émulateurs.",
    ),
    (
        "detail.video.overscan_ntsc_bottom",
        "Combien de rangées de pixels sont coupées en bas de l'image d'un jeu NTSC. Un téléviseur \
         masquait les rangées extrêmes, et beaucoup de jeux y laissent des déchets de défilement. \
         De 0 à 32 pixels ; 8 est la valeur usuelle pour le haut et le bas. Un jeu peut régler ses \
         quatre marges dans ses options, qui l'emportent alors sur celles-ci. Par défaut : 8, \
         comme la plupart des émulateurs.",
    ),
    (
        "detail.video.overscan_ntsc_left",
        "Combien de colonnes de pixels sont coupées à gauche de l'image d'un jeu NTSC. De 0 à 32 \
         pixels ; les côtés demandent en général moins que le haut et le bas. Une marge d'écran \
         large n'est jamais coupée : l'image supplémentaire continue au-delà de ce bord. Un jeu \
         peut régler ses quatre marges dans ses options, qui l'emportent alors sur celles-ci. \
         Par défaut : 0 — toute l'image.",
    ),
    (
        "detail.video.overscan_ntsc_right",
        "Combien de colonnes de pixels sont coupées à droite de l'image d'un jeu NTSC. De 0 à 32 \
         pixels ; les côtés demandent en général moins que le haut et le bas. Une marge d'écran \
         large n'est jamais coupée : l'image supplémentaire continue au-delà de ce bord. Un jeu \
         peut régler ses quatre marges dans ses options, qui l'emportent alors sur celles-ci. \
         Par défaut : 0 — toute l'image.",
    ),
    (
        "detail.video.overscan_pal_top",
        "Combien de rangées de pixels sont coupées en haut de l'image d'un jeu PAL. Un téléviseur \
         PAL montrait davantage de l'image qu'un téléviseur NTSC, aussi ces quatre marges sont-elles \
         tenues à part de celles du NTSC ; laquelle des deux paires sert suit la région vidéo de \
         l'onglet Émulation. De 0 à 32 pixels. Par défaut : 0 — toute l'image.",
    ),
    (
        "detail.video.overscan_pal_bottom",
        "Combien de rangées de pixels sont coupées en bas de l'image d'un jeu PAL. Un téléviseur \
         PAL montrait davantage de l'image qu'un téléviseur NTSC, aussi ces quatre marges sont-elles \
         tenues à part de celles du NTSC ; laquelle des deux paires sert suit la région vidéo de \
         l'onglet Émulation. De 0 à 32 pixels. Par défaut : 0 — toute l'image.",
    ),
    (
        "detail.video.overscan_pal_left",
        "Combien de colonnes de pixels sont coupées à gauche de l'image d'un jeu PAL. Laquelle des \
         deux paires de marges sert suit la région vidéo de l'onglet Émulation. Une marge d'écran \
         large n'est jamais coupée : l'image supplémentaire continue au-delà de ce bord. De 0 à 32 \
         pixels. Par défaut : 0 — toute l'image.",
    ),
    (
        "detail.video.overscan_pal_right",
        "Combien de colonnes de pixels sont coupées à droite de l'image d'un jeu PAL. Laquelle des \
         deux paires de marges sert suit la région vidéo de l'onglet Émulation. Une marge d'écran \
         large n'est jamais coupée : l'image supplémentaire continue au-delà de ce bord. De 0 à 32 \
         pixels. Par défaut : 0 — toute l'image.",
    ),
    (
        "detail.video.widescreen_strict_edges",
        "Réservé à une ROM corrigée pour l'extension d'écran large. Là où le jeu a cessé de \
         dessiner une bande de l'image élargie, les formes coupées y sont laissées inachevées — \
         dessinées avec le motif temporaire — jusqu'au retour de toute la bande, afin que rien \
         n'apparaisse à moitié construit. C'est désactivé par défaut parce qu'un objet d'une seule \
         tuile posé dans une telle bande resterait temporaire tant qu'il y est. Cela ne fait rien \
         tant que le jeu ne produit pas de marge d'écran large ; l'écran large lui-même se règle \
         pour chaque jeu, dans les options de ce jeu. Par défaut : désactivé.",
    ),

    // ------------------------------------------------------ onglet Rendu 3D
    (
        "detail.scene.skybox",
        "Ce qu'il y a derrière la scène 3D. Default prend la couleur de fond du jeu, et se rabat \
         sur la couleur ci-dessous pour un profil qui la désactive. Color remplit le fond avec la \
         couleur ci-dessous. Gradient et Fantasy sont tirés de la couleur de fond et de la palette \
         du jeu, si bien que la couleur ci-dessous ne les atteint pas. Par défaut : Default.",
    ),
    (
        "detail.scene.custom_bg_color",
        "La couleur derrière la scène lorsque le fond ci-dessus est réglé sur Color, et sous le \
         fond Default pour un profil qui désactive la couleur propre du jeu. Les ciels Gradient et \
         Fantasy sont tirés des couleurs du jeu et l'ignorent. Par défaut : noir.",
    ),
    (
        "detail.render.visual_style",
        "Enhanced est ce dont les groupes ci-dessous ont besoin : la grille de voxels et les reflets \
         ici, les ombres pixel et l'occlusion ambiante dans l'onglet Lumière et ombres. À Classic \
         aucun d'eux n'est compilé, aucune passe supplémentaire ne tourne et aucun tampon \
         supplémentaire n'est alloué : toute la famille ne coûte exactement rien. Les moteurs \
         Vulkan et DirectX 12 ne dessinent pas du tout les effets Enhanced. Par défaut : Classic, \
         sur les deux plates-formes.",
    ),
    (
        "detail.render.style.voxel_grid",
        "Creuse un sillon dans les faces de la scène tous les 2, 4 ou 8 voxels, de sorte qu'une \
         forme se lise comme un empilement de blocs et non comme un bloc plein. Plus l'écart est \
         petit, plus il y a de sillons. Un coût par pixel sur toute l'image. Nécessite le style \
         Enhanced. Par défaut : désactivée.",
    ),
    (
        "detail.render.style.reflections",
        "Reflète la scène sur le sol en marchant dans le tampon de profondeur. C'est l'effet le plus \
         coûteux du style Enhanced, et les quatre lignes en dessous décident à quel point. \
         Nécessite le style Enhanced. Par défaut : désactivés.",
    ),
    (
        "detail.render.style.ssr_shine",
        "De 1 à 5 : quelle part de la scène le sol renvoie, du sol à peine humide au miroir. Cela \
         change l'aspect, pas le coût. Nécessite les reflets. Par défaut : 3.",
    ),
    (
        "detail.render.style.ssr_clarity",
        "De 1 à 5 : plus la valeur est haute, plus un reflet reste net en s'éloignant de l'objet \
         auquel il appartient ; une valeur basse le fond dans le sol. Nécessite les reflets. \
         Par défaut : 3.",
    ),
    (
        "detail.render.style.ssr_length",
        "De 1 à 5 : jusqu'où un reflet s'étend sur le sol. Un reflet plus long demande plus de pas \
         de marche, donc celui-ci coûte. Nécessite les reflets. Par défaut : 3.",
    ),
    (
        "detail.render.style.ssr_quality",
        "Combien de pas la marche fait et combien de fois elle affine ce qu'elle trouve, ce qui \
         décide du nombre de trous dans le reflet : Low vaut 12 pas et 2 affinages, High 48 et 5, \
         Ultra davantage encore. C'est la ligne à baisser en premier sur une petite machine. \
         Nécessite les reflets. Par défaut : High sur le bureau, Low sur une console portable.",
    ),
    (
        "detail.scene.bend_lr",
        "En degrés ; 0 donne une scène plate. Les pas sont de 5 degrés entre −30 et 30, là où une \
         légère courbure vaut d'être réglée finement, et de 30 degrés au-delà, jusqu'à ±180. Tout \
         le niveau est courbé, et la caméra comme la visée du Zapper le suivent. Cela coûte un peu \
         par sommet dès qu'un des trois angles n'est pas 0, et rien du tout quand les trois sont 0. \
         Un script y accède sous le nom spl.bend_zx, et l'écriture d'un script tombe sur les mêmes \
         crans que ceux du menu. Par défaut : 0.",
    ),
    (
        "detail.scene.bend_tb",
        "En degrés ; 0 donne une scène plate. Les pas sont de 5 degrés entre −30 et 30 et de 30 \
         degrés au-delà, jusqu'à ±180. Cela coûte un peu par sommet dès qu'un des trois angles \
         n'est pas 0, et rien du tout quand les trois sont 0. Un script y accède sous le nom \
         spl.bend_zy, et l'écriture d'un script tombe sur les mêmes crans que ceux du menu. \
         Par défaut : 0.",
    ),
    (
        "detail.scene.arc_h",
        "En degrés ; 0 donne une scène plate. Les pas sont de 5 degrés entre −30 et 30 et de 30 \
         degrés au-delà, jusqu'à ±180. La ligne Centre de l'arc ci-dessous choisit autour de quoi \
         le niveau se courbe. Un script y accède sous le nom spl.arc_yx, et l'écriture d'un script \
         tombe sur les mêmes crans que ceux du menu. Par défaut : 0.",
    ),
    (
        "detail.scene.arc_center",
        "La hauteur autour de laquelle l'arc se courbe : le milieu de l'écran, son bord inférieur \
         — huit unités sous l'image — ou l'un des trois quarts entre les deux, qui placent le \
         pivot d'autant plus bas. Cela ne fait rien tant qu'Arc horizontal vaut 0. Un script y \
         accède sous le nom spl.arc_center, où 0 et 1 sont les deux extrêmes, exactement comme \
         dans 3dSen, et une valeur intermédiaire tombe sur le quart le plus proche. \
         Par défaut : centre de l'écran.",
    ),
    (
        "detail.scene.bend_2d_mode",
        "Un réglage propre à Zaxnes : 3dSen courbe toujours le rectangle plat du mode 2D avec la \
         scène, et c'est ainsi que l'on garde ce rectangle plat pendant que la scène 3D reste \
         courbée. Cela ne fait rien en mode 3D, ni quand les trois angles valent 0. Aucun script n'y \
         accède — le programme d'origine n'a pas ce réglage. Par défaut : activé, sur les deux \
         plates-formes.",
    ),
    (
        "detail.render.mesh_algo",
        "Comment les voxels d'une tuile deviennent un maillage. GREEDY fusionne les faces voisines \
         en les plus grands rectangles possibles sans regarder leur couleur, ce qui donne le moins \
         de triangles ; GREEDY_MULTICOLOR ne fusionne que des faces de même couleur ; MARCHING \
         construit une surface lissée par marching cubes, ce qui arrondit les formes et coûte le \
         plus cher. La forme d'un profil peut demander son propre algorithme, qui l'emporte alors \
         sur celui-ci. Par défaut : GREEDY.",
    ),

    // --------------------------------------------- onglet Lumière et ombres
    (
        "detail.light.intensity",
        "La force de l'unique lumière directionnelle de la scène. Le curseur va de 0,5 à 1,5, 1 \
         étant la lumière telle que le profil l'a réglée ; un script ou un profil importé peut en \
         demander davantage, et une valeur de 2 réglée ici survit à un chargement de profil. La \
         direction et la couleur de la lumière appartiennent au profil et n'ont pas de ligne. \
         Par défaut : 1.",
    ),
    (
        "detail.render.shadow",
        "Projette l'ombre des formes de la scène depuis la lumière, au moyen d'une seule carte \
         d'ombres. Désactivées, la passe d'ombres n'est pas exécutée du tout et rien ne reçoit \
         d'ombre, ce qui laisse aussi les ombres pixel ci-dessous sans rien à modifier. Quels \
         calques projettent et lesquels reçoivent appartient au profil. Par défaut : activées sur \
         le bureau, désactivées sur une console portable, où la passe coûte l'image qu'elle vaut.",
    ),
    (
        "detail.render.backdrop_lighting",
        "Seuls certains profils placent un décor derrière la scène — il est allumé par un script, \
         et éteint par défaut — si bien que sur la plupart des jeux cet interrupteur ne montre \
         rien. Là où il y en a un, le lustre fait passer une surface noire à environ sRGB 26 et lui \
         donne la teinte de la lumière. C'est un coût par fragment sur une surface qui peut remplir \
         l'image : gratuit dans le bruit de mesure sur un GPU de bureau en 640 × 480 et 1280 × 720, \
         d'où la valeur par défaut plus économe des consoles portables. Par défaut : activé sur le \
         bureau, désactivé sur une console portable.",
    ),
    (
        "detail.render.style.pixel_shadow",
        "Aligne le bord de l'ombre sur la grille de pixels du jeu au lieu de le laisser tomber là \
         où la géométrie le veut, si bien que l'ombre a l'air dessinée plutôt que calculée. Cela \
         n'ajoute pas d'ombre : cela change la façon de dessiner les ombres que l'interrupteur \
         ci-dessus projette, et n'a rien à faire quand celles-ci sont désactivées. Nécessite le \
         style Enhanced. Par défaut : désactivées.",
    ),
    (
        "detail.render.style.ao",
        "Assombrit les coins et les creux que la lumière n'atteint pas vraiment, ce qui est un \
         effet différent des ombres ci-dessus — il n'a besoin ni d'une direction de lumière ni \
         d'une carte d'ombres. Désactivée, elle ne coûte rien. MSVO est la méthode du programme \
         d'origine et Depth une méthode moins chère qui travaille depuis le tampon de profondeur ; \
         cette version dessine les deux comme Depth, et c'est pourquoi Épaisseur ci-dessous est \
         grisée. Nécessite le style Enhanced. Par défaut : désactivée.",
    ),
    (
        "detail.render.style.ao_strength",
        "De 1 à 5 : à quel point le coin le plus sombre s'assombrit. Cela change l'aspect, pas le \
         coût. Nécessite l'occlusion ambiante. Par défaut : 3.",
    ),
    (
        "detail.render.style.ao_radius",
        "De 1 à 5 : jusqu'à quelle distance d'un coin l'assombrissement porte encore. Un rayon plus \
         grand étale les mêmes échantillons plus loin, si bien que l'assombrissement devient plus \
         grossier plutôt que plus coûteux. Nécessite l'occlusion ambiante. Par défaut : 3.",
    ),
    (
        "detail.render.style.ao_thickness",
        "De 1 à 5 : quelle épaisseur on suppose à une surface pour décider si elle masque ce qui \
         est derrière elle. Seule la méthode MSVO s'en sert, et cette version dessine MSVO comme \
         Depth : la ligne est donc grisée, la valeur étant tout de même conservée et enregistrée. \
         Par défaut : 3.",
    ),
    (
        "detail.render.style.ao_quality",
        "Combien d'échantillons chaque pixel prend et à quelle résolution, ce qui est le coût réel \
         de l'occlusion : Low vaut 6 échantillons en demi-résolution, Medium 10. C'est la ligne à \
         baisser en premier sur une petite machine. Nécessite l'occlusion ambiante. Par défaut : \
         Medium sur le bureau, Low sur une console portable.",
    ),

    // ---------------------------------------------------------- onglet Caméra
    (
        "detail.camera.fov",
        "Le champ de vision de la caméra 3D, en degrés : un angle faible aplatit la scène, un angle \
         large exagère sa profondeur. Le curseur va de 45 à 95 par pas de 5 ; un script peut \
         demander n'importe quoi entre 10 et 150. Le changer ne joue pas le son de validation, la \
         valeur bougeant continûment sous la souris. Par défaut : 70.",
    ),
    (
        "detail.camera.frame_picture",
        "La vue 3D, au début d'une partie et quand on la recentre, cadre l'image comme la vue 2D : \
         passer de la 2D à la 3D ne fait plus reculer la caméra. Désactivé : le cadrage de 3dSen, \
         l'image sur environ les neuf dixièmes de la hauteur. Par défaut : activé.",
    ),

    // ----------------------------------------------------------- onglet Audio
    (
        "detail.audio.volume",
        "Le gain appliqué à tout ce que Zaxnes joue, de 0,00 à 1,00. Muet, dans le menu Audio, \
         coupe le son sans toucher à cette valeur, si bien que désactiver Muet rend le même volume. \
         Le changer ne joue pas le son de validation. Par défaut : 1,00.",
    ),
    (
        "detail.audio.latency_ms",
        "La quantité de son tenue en réserve devant le périphérique, de 20 à 200 millisecondes. Une \
         valeur élevée encaisse un à-coup plus long du fil principal sans craquement et retarde \
         d'autant le son d'un appui sur un bouton ; une valeur basse est plus immédiate et moins \
         indulgente. Au-delà de ce que l'anneau d'échantillons du cœur peut contenir — environ \
         138 ms à 48 kHz — elle est bornée et le journal le dit. La changer vide la réserve et la \
         remplit de nouveau, ce qui fait un bref creux. Elle ne concerne que la sortie par \
         défaut : la sortie classique ci-dessous a sa propre réserve fixe, et la ligne est grisée \
         tant qu'elle est active. Par défaut : 60 ms.",
    ),
    (
        "detail.audio.classic_output",
        "Rétablit la sortie audio que Zaxnes avait en version 0.4.2 : une réserve de sortie de \
         quatre blocs de 512 trames, environ 43 ms, réalimentée par le fil principal une fois \
         par image dessinée. À utiliser si la nouvelle sortie se comporte mal sur cet appareil. \
         C'est la plus courte des deux réserves, et elle émet un bloc de silence chaque fois que \
         l'émulation est en retard sur ses échantillons : elle peut donc craquer — ce que la \
         nouvelle sortie a justement été écrite pour empêcher. Le réglage de latence de sortie et \
         les compteurs de latence, de correction et de ruptures du panneau de performance \
         appartiennent à la nouvelle sortie et ne font rien ici. Le choix prend effet à la \
         réouverture du périphérique audio, ce que cocher cette case fait aussitôt. Par défaut : \
         désactivé.",
    ),

    // -------------------------------------------------------- onglet Émulation
    (
        "detail.emu.game_speed",
        "Fait tourner le jeu plus vite ou plus lentement, 0 étant sa vitesse normale. L'échelle \
         n'est pas symétrique : le facteur vaut 1 + s/4 au-dessus de 0 et 1 / (1 − s/4) en dessous, \
         si bien que +8 va trois fois plus vite et −8 trois fois moins. Le son suit. Il n'y a pas de \
         mode ralenti séparé — la moitié négative en tient lieu — et le raccourci Avance rapide \
         emploie toujours son propre +2 (une fois et demie), quoi qu'il y ait ici. La valeur revient \
         à 0 à la fin d'une partie. Le changer ne joue pas le son de validation. Par défaut : 0.",
    ),
    (
        "detail.emu.run_ahead",
        "Masque le délai d'entrée de la console en émulant une, deux ou trois images au-delà de \
         celle affichée et en montrant la dernière, si bien qu'un appui sur un bouton agit plus \
         tôt. Chaque image demandée coûte une image émulée de plus, plus un état sauvegardé et \
         rechargé, à chaque image affichée — d'où la désactivation sur une console portable. Un jeu \
         dont les scripts de profil écrivent dans la console est maintenu à 0 pendant qu'il tourne, \
         et la ligne l'indique à côté. Par défaut : 1 image sur le bureau, désactivé sur une \
         console portable.",
    ),
    (
        "detail.emu.smooth_scroll_hack",
        "Les jeux dont le hack lit la caméra dans leur mémoire (Kirby's Adventure, Former Dawn, les Mario, Metroid, Castlevania) défilent en douceur grâce à elle sur un écran plus rapide que la console : stable, et exact à la fraction de pixel près. Il ne demande ni run-ahead ni son défilement lissé. C'est la valeur par défaut de l'option « Défilement lissé (RAM du jeu) » de ces hacks ; ce que vous réglez pour un jeu dans son menu Hacks reste prioritaire. Par défaut : activé.",
    ),
    (
        "detail.emu.smooth_scroll_ahead",
        "Expérimental. Sur un affichage plus rapide que la console, dessine la partie qui défile \
         de l'image entre deux images émulées : l'image est montrée ramenée au défilement que \
         l'image réelle du run-ahead a dessiné, puis glisse vers le sien au fil de l'image, ce qui \
         dépense une des images de latence du run-ahead en un mouvement plus fluide. Les barres \
         d'état et les sprites qui suivent la caméra restent où ils sont. Sans run-ahead ou à 60 \
         images par seconde ou moins, rien ne se passe. Un jeu dont le pack de hacks rapporte sa \
         propre caméra utilise celle-ci à la place. La scène 3D ne suit qu'avec le réglage \
         suivant. Pendant qu'il fait glisser l'image, les côtés gauche et droit de l'overscan \
         sont coupés à une place fixe de l'écran plutôt qu'avec l'image, et la bande que le \
         glissement découvre du côté que la caméra quitte est remplie avec l'image précédente ; \
         un léger overscan gauche et droit (quelques pixels) peut être nécessaire pour un bord \
         net. Par défaut : activé, quel que soit le préréglage.",
    ),
    (
        "detail.emu.smooth_scroll_3d",
        "Expérimental. Le défilement lissé, qu'il vienne du run-ahead ou d'un pack de hacks qui \
         rapporte sa caméra, fait aussi glisser la partie qui défile de la scène 3D, pas \
         seulement de l'image 2D. La 3D est alors dessinée au rythme de l'écran (120 ou 144 fois \
         par seconde au lieu de 60), ce qui coûte sur les machines modestes. À 60 images par \
         seconde ou moins, rien ne se passe. Par défaut : désactivé, quel que soit le \
         préréglage.",
    ),
    (
        "detail.emu.smooth_scroll_view",
        "Une vue de mise au point du réglage ci-dessus : la bande de lignes que le défilement \
         lissé fait glisser est teintée en rouge et les sprites qu'il laisse immobiles en vert, de \
         sorte qu'on voit d'un coup d'œil ce qu'il déplace et ce qu'il laisse en place. Rien n'est \
         teinté tant que le défilement lissé ne fait rien. Par défaut : désactivé.",
    ),
    (
        "detail.emu.auto_tv_mode",
        "Lit la région dans l'en-tête de la ROM au chargement d'un jeu et l'écrit dans la ligne \
         ci-dessous, de sorte qu'un dump européen tourne de lui-même à 50 Hz. C'est une valeur par \
         défaut propre à Zaxnes — 3dSen l'a désactivée — et la désactiver est ce qui rend la ligne \
         ci-dessous à votre main. Prend effet au prochain chargement de ROM. Par défaut : activée.",
    ),
    (
        "detail.emu.tv_mode",
        "En quelle console le jeu est émulé. NTSC tourne à environ 60 images par seconde et PAL à \
         50, avec le minutage et le son qui vont avec ; MULTI est exécuté comme NTSC ; Dendy est le \
         clone soviétique, qui tourne à 50 avec un minutage qui lui est propre. Cela choisit aussi \
         laquelle des deux séries de marges d'overscan s'applique. C'est un réglage de profil : \
         charger un profil l'écrase, et la détection automatique ci-dessus aussi tant qu'elle est \
         active.",
    ),
    (
        "detail.input.emulated_menu_button",
        "Un réglage de 3dSen que Zaxnes conserve afin qu'un fichier de réglages et un script écrits \
         pour 3dSen relisent exactement ce qu'ils ont écrit. Rien dans Zaxnes n'en tient compte : \
         l'interface des consoles atteint son menu en maintenant Select et Start, ce qui n'est pas \
         ce réglage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.core",
        "Quel cœur d'émulation exécute le jeu, dans une version qui en aurait plusieurs. Celle-ci \
         n'en a qu'un, si bien que la valeur est prise modulo 1 : tout ce qu'on écrit ici se relit \
         comme 0 et rien ne s'en sert. La ligne est conservée parce que la clé fait partie du \
         fichier de réglages et de la surface de script (Setting.Core). Par défaut : 0.",
    ),
    (
        "detail.emu.cartridge_db",
        "Complète ce qu'un ancien en-tête iNES ne peut pas dire d'une cartouche, d'après une base d'environ 10 000 dumps : la révision de la puce (une MMC3A ou une MMC1A, par exemple), le sous-mappeur, la vraie RAM de sauvegarde, la pile, la région. Elle ne change jamais le numéro de mappeur, sauf pour les quelques dumps dont il est prouvé qu'ils ne tournent qu'avec celui de la base. Un en-tête NES 2.0 suit le réglage En-têtes NES 2.0. Prend effet au prochain chargement. Par défaut : activée.",
    ),
    (
        "detail.emu.nes20_header",
        "Ce qui se passe quand une ROM a un en-tête NES 2.0 et que la base de cartouches connaît le même dump avec d'autres valeurs. Intelligent, par défaut : la plupart des en-têtes NES 2.0 ont été écrits par un outil à partir de la base NES 2.0 de leur époque, qui s'est corrigée depuis ; un champ qui vaut exactement ce que disait la base de 2021 est une copie et prend la valeur d'aujourd'hui, alors que toute autre valeur est un choix de l'auteur du dump (une pile ajoutée à un hack, une région) et reste. L'en-tête de la ROM d'abord : l'en-tête est utilisé tel quel. La base d'abord : les valeurs de la base remplacent celles de l'en-tête. Quel que soit le choix, une pile n'est jamais retirée et aucune RAM ne diminue, donc aucune sauvegarde n'est perdue. Chaque changement est écrit dans le journal. Réglable par jeu. Prend effet au prochain chargement. Par défaut : Intelligent.",
    ),
    (
        "detail.emu.oam_corruption",
        "Un défaut de la vraie console : couper l'image au milieu d'une ligne abîme une rangée de la mémoire des sprites quand l'image revient, et quelques sprites peuvent manquer pendant une image. Les jeux écrits pour la console l'évitent ou s'en accommodent. Le modèle suit des mesures faites sur une console (AccuracyCoin) ; avec le démarrage en haut de l'image, il passe tous les programmes de test connus. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.ppu_bus_conflicts",
        "Un défaut de la vraie console : un jeu qui lit la mémoire vidéo pendant que l'image est dessinée entre en collision avec ce que la puce vidéo lit à cet instant, et la valeur obtenue, ou une tuile du décor, vient du mauvais endroit. La plupart des jeux l'évitent ; Super Mario Bros. 3 le montre sur la ligne au-dessus du sol de son écran titre, comme la console. Des programmes de test le vérifient. Le délai d'une nouvelle adresse vidéo a son propre réglage. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.oamaddr_bug",
        "Un défaut de la puce vidéo de la NES et de la Famicom (2C02G et suivantes) : si un jeu laisse l'adresse de la mémoire des sprites à 8 ou plus quand l'image commence, huit octets de cette mémoire sont recopiés sur les huit premiers, et un ou deux sprites peuvent en remplacer d'autres pendant une image. Les jeux écrits pour la console remettent cette adresse à zéro et ne le montrent jamais. Une console PAL n'a pas ce défaut : il ne s'y applique jamais. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.vs_dip_1",
        "Interrupteur 1 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_2",
        "Interrupteur 2 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_3",
        "Interrupteur 3 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_4",
        "Interrupteur 4 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_5",
        "Interrupteur 5 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_6",
        "Interrupteur 6 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_7",
        "Interrupteur 7 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.vs_dip_8",
        "Interrupteur 8 des huit DIP switches d'une borne d'arcade VS. System. Chaque jeu leur donne son propre sens : difficulté, nombre de vies, pièces par crédit, parfois la langue ou un mode de test ; le manuel du jeu ou la fiche de l'exploitant les liste. Seulement pour les jeux VS. System. Prend effet au prochain chargement, comme sur une borne, qui les lit à l'allumage. Par défaut : désactivé.",
    ),
    (
        "detail.emu.everdrive",
        "Quelques jeux homebrew lisent et écrivent des fichiers sur la carte SD d'un EverDrive N8 Pro, la cartouche flash pour laquelle ils ont été faits (Former Dawn y charge ses mondes, Bad Apple sa vidéo). Zaxnes joue cette carte : c'est le dossier systems/everdrive/sd de vos données Zaxnes, où mettre les fichiers du jeu comme sur la vraie carte. Un jeu ne peut rien atteindre hors de ce dossier. Auto ne répond qu'à un jeu qui s'adresse d'abord à la cartouche ; Toujours répond dès la mise sous tension ; Désactivé jamais. Prend effet au prochain chargement. Par défaut : Auto.",
    ),
    (
        "detail.emu.mxm_flicker_fix",
        "Les cartes de Something Nerdy (MXM, mappers 800 et 801, Former Dawn ; aussi 128.0 et 220.1) permettent à un jeu d'alterner deux moitiés de son image à chaque trame pour obtenir des couleurs que la NES n'a pas : sur un téléviseur cathodique l'œil les fond, sur un écran plat elles scintillent. Seuls les jeux de ces cartes sont touchés ; tous les autres restent tels quels. Mélange de palette : tant que la carte montre le jeu en train d'alterner ses moitiés (8 trames de suite ; 8 sans bascule l'arrêtent), l'image 2D montre les deux mélangées : chaque pixel de sprite avec la couleur de son entrée de palette dans l'autre moitié, chaque pixel du décor avec le même point du décor dans l'autre moitié, si bien que rien ne tremble pendant les défilements (sur 128.0 et 220.1, qui ne disent pas leurs moitiés, ce sont les images qui sont mélangées). Le défilement fluide par run-ahead fonctionne avec lui, à l'horizontale seulement. Fusion d'images : les deux dernières images mélangées, comme MesenMXM ; l'image tremble pendant les défilements. Désactivé : le scintillement reste visible. Image 2D seulement. Par défaut : mélange de palette.",
    ),
    (
        "detail.emu.mxm_fast",
        "Fait tourner la carte MXM de Something Nerdy (mappers 800 et 801, Former Dawn) par un code optimisé qui donne exactement la même image, le même son et les mêmes sauvegardes d'état que le code de référence, seulement plus vite. Seuls les jeux de cette carte sont touchés. Désactivé, le code de référence est utilisé : utile si une version ultérieure du jeu ou de la carte montre une différence. Par défaut : activé.",
    ),
    (
        "detail.emu.rainbow_network",
        "Permet aux jeux de la carte Rainbow (mapper 682, Broke Studio) d'utiliser votre réseau par la puce Wi-Fi de la carte : connexion à leur serveur de jeu et téléchargement de fichiers. Désactivé, la puce fonctionne toujours (fichiers, nombres aléatoires) mais n'annonce aucun Wi-Fi, et rien ne sort de l'émulateur. Les sauvegardes d'état, le retour en arrière et les replays ne peuvent pas rétablir une connexion. Prend effet au prochain chargement. Par défaut : désactivé.",
    ),
    (
        "detail.emu.oam_decay",
        "La console garde ses sprites dans une mémoire qui s'efface quand l'image n'est pas dessinée : si un jeu laisse l'écran éteint assez longtemps (environ 8 images ici, cela varie d'une console à l'autre) puis affiche des sprites sans les renvoyer, ils reviennent brouillés. Les jeux écrits pour la console renvoient leurs sprites à chaque image et ne le montrent jamais. Le run-ahead et le retour en arrière relancent ce délai à chaque image : avec eux, l'effacement n'arrive jamais. Prend effet au prochain chargement. Par défaut : désactivé.",
    ),
    (
        "detail.emu.power_on_top",
        "L'endroit où la puce vidéo se trouve dans son image quand on allume la console. La vraie console commence en haut de l'image ; Zaxnes a toujours commencé à la fin, ce qui raccourcit d'une fraction d'image l'attente d'un jeu avant sa première image. Activé, les jeux démarrent comme sur la console, une fraction d'image plus tard qu'avec les anciennes versions de Zaxnes : les enregistrements et les sauvegardes d'état faites juste après l'allumage avec une ancienne version peuvent se décaler. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.ppu_2006_delay",
        "Quand un jeu écrit une nouvelle adresse vidéo pendant l'image, la console ne la prend que trois points plus tard, au milieu d'une lecture, qui peut alors lire brièvement une tuile à une adresse mélangée. Mesuré sur le schéma de la console au niveau des transistors. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.ppu_2006_glitch",
        "Un défaut de la puce vidéo : si cette nouvelle adresse arrive pile au point où la puce passe à la tuile suivante, les deux se mélangent et la position de défilement devient un mélange des deux, jusqu'à ce que le jeu la redonne. Les jeux écrits pour la console l'évitent. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.cpu_ppu_alignment",
        "À l'allumage, le processeur et la puce vidéo de la console calent leurs horloges de l'une de quatre façons (numérotées de 0 à 3, comme la cartouche de test AccuracyCoin), qui change d'un allumage à l'autre. Quelques défauts en dépendent : le moment où arrive une lecture de la mémoire vidéo faite pendant l'image, le glitch de bus ouvert des écritures $2000 et $2005 (alignement 3), le pixel de bord d'une image coupée en milieu de ligne, et l'altération de la mémoire des sprites, qu'une console en alignement 1 ou 2 ne montre pas quand l'image est rallumée en cours d'écran. Les jeux écrits pour la console fonctionnent dans les quatre. L'alignement 3 est celui que Zaxnes a toujours suivi ; Aléatoire en tire un à chaque chargement, comme une console à chaque allumage. Prend effet au prochain chargement. Par défaut : Alignement 3.",
    ),
    (
        "detail.emu.cpu_apu_parity",
        "À l'allumage, le processeur de la console et son unité sonore commencent leur rythme à deux cycles sur l'un ou l'autre cycle, et la minuterie du canal d'échantillons démarre quelque part dans son compte. Cela décide si un transfert de sprites dure 513 ou 514 cycles et où la lecture du canal d'échantillons interrompt une lecture. Zaxnes est le départ qu'il a toujours pris ; Netlist du 2A03 celui du modèle au transistor près de la puce (avec lui le processeur suit ce modèle cycle pour cycle) ; Aléatoire en tire un à chaque chargement, comme une console à chaque allumage. Les jeux écrits pour la console fonctionnent avec tous. Prend effet au prochain chargement. Par défaut : Zaxnes.",
    ),
    (
        "detail.emu.ppu_2000_glitch",
        "Un défaut de la puce vidéo : une écriture dans son registre de contrôle qui commence sur un point précis d'une ligne peut faire dessiner la ligne suivante depuis la moitié gauche de l'écran, et une écriture dans son registre de défilement qui tombe sur la recopie du défilement peut décaler une ligne ou une image de ce qui était sur le bus de données. Cela n'arrive que sur certaines consoles, selon l'alignement des puces à l'allumage. Les jeux écrits pour la console l'évitent. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.exact_rate",
        "Fait tourner les jeux à la cadence propre de la console, 60,0988 images par seconde sur une console NTSC et 50,0070 sur une PAL, au lieu de 60 ou 50 tout rond, et le son avec, à sa vraie hauteur. Sur un écran 60 Hz, une image est montrée deux fois environ toutes les dix secondes ; un écran à fréquence variable les montre toutes. Prend effet tout de suite. Par défaut : désactivé.",
    ),
    (
        "detail.emu.late_present",
        "Avec la manette en temps réel, le temps qui reste avant le rafraîchissement de l'écran sert d'abord à faire avancer la console, et l'image est dessinée juste avant le rafraîchissement, d'après la console à cet instant. Sans elle, l'image est dessinée d'abord et montrée au rafraîchissement suivant, presque un rafraîchissement plus vieille que la console. Un appui apparaît à l'écran jusqu'à un rafraîchissement plus tôt (environ 10 ms à 60 Hz). Demande un ordinateur qui dessine une image bien en deçà d'un rafraîchissement ; si le dessin est en retard, un rafraîchissement est manqué. Seulement avec la manette en temps réel activée et un rafraîchissement à attendre. Prend effet tout de suite. Par défaut : désactivé.",
    ),
    (
        "detail.emu.realtime_input",
        "Lit la manette environ toutes les millisecondes et fait avancer la console par tranches de temps réel entre deux rafraîchissements de l'écran, au lieu de lire la manette une fois par rafraîchissement et de calculer une image entière d'un coup : le jeu voit un bouton environ 9 ms plus tôt en moyenne (jusqu'à 16 ms), et le lit au moment où il le demande, comme sur la console. Pas utilisé avec le run-ahead ni pendant l'enregistrement ou la lecture d'un film : ceux-ci gardent des images entières. Prend effet tout de suite. Par défaut : activé."
    ),
    (
        "detail.emu.fast_core",
        "Fait tourner la console plusieurs fois plus vite sur les cartes commerciales courantes (NROM, MMC1, UxROM, CNROM, AxROM, MMC3) : la puce vidéo dessine une ligne huit points à la fois, les cycles du processeur sont comptés et remis aux puces d'un coup, les boucles d'attente du jeu sont comptées au lieu d'être exécutées. La même console, les mêmes images et les mêmes sons ; les autres cartes tournent comme sans l'option. Pensé pour les consoles portables. Fidélité+ prend le dessus quand les deux sont activés. Prend effet tout de suite. Par défaut : désactivé.",
    ),
    (
        "detail.emu.fidelity_plus",
        "Fait tourner la console dans la machine Fidélité+ : les effets des accès du jeu à la puce vidéo tombent sur les fronts d'horloge mesurés sur le modèle au transistor près des puces, au lieu des délais du cœur standard. Au plus près de la console, plus lent. En construction : consoles NTSC seulement pour l'instant (PAL et Dendy tournent comme sans l'option). Prend effet tout de suite. Par défaut : désactivé.",
    ),
    (
        "detail.emu.ppu_reset_line",
        "Sur la NES de salon, la ligne de reset arrive aussi à la puce vidéo : pendant environ une demi-image après l'allumage ou un appui sur Reset, la puce ignore les écritures du jeu dans ses registres de contrôle, de masque, de défilement et d'adresse, et le bouton Reset ramène l'image à sa première ligne. Désactivé : la NES « top-loader » et la Famicom, dont la puce vidéo ne voit pas le bouton. Les jeux écrits pour la console l'attendent, mais certains homebrews non, et restent alors sur un écran vide. Prend effet au prochain chargement. Par défaut : désactivé.",
    ),
    (
        "detail.emu.palette_corruption",
        "Un défaut de la puce vidéo : couper l'image au milieu d'une ligne, ou faire sortir l'adresse vidéo de la palette, peut changer certaines couleurs de la palette. Modélisé seulement pour les consoles en alignement 2, celui où il a été observé de façon fiable, d'après les mesures de l'auteur d'AccuracyCoin ; les couleurs exactes sont une approximation. Les jeux écrits pour la console l'évitent. Prend effet au prochain chargement. Par défaut : activé.",
    ),
    (
        "detail.emu.cpu_revision",
        "Quelle révision du processeur de la console, qui fait aussi son son. Les RP2A03G et suivants, par défaut, équipent presque toutes les consoles ; le RP2A03 sans lettre des premières Famicom a un canal de bruit plus simple : pas de mode court métallique, et une note la plus grave différente. Seuls les bruitages de certains jeux changent. Prend effet au prochain chargement. Par défaut : RP2A03G et suivants.",
    ),
    (
        "detail.emu.mmc3_revision",
        "Quelle révision de la puce MMC3 contient une cartouche qui l'utilise. Les deux comptent les lignes de l'image un peu différemment quand un jeu met le compte à zéro : le MMC3A et le MMC6 interrompent une fois, le MMC3B et le MMC3C à chaque ligne. Celle de la cartouche, par défaut, prend ce que disent l'en-tête de la ROM et la base de cartouches, c'est-à-dire le MMC3B / MMC3C pour presque tous les jeux. Ne choisissez une révision que pour un programme de test écrit pour elle. Prend effet au prochain chargement. Par défaut : celle de la cartouche.",
    ),
    (
        "detail.emu.ppu_revision",
        "La révision de la puce vidéo de la console. Le 2C02G, par défaut et le plus courant dans les consoles plus récentes, permet à un jeu de relire la palette de couleurs ; les révisions d'avant ne le peuvent pas, et une lecture y rend ce que la puce avait lu avant, comme pour le reste de sa mémoire. Les jeux écrits pour la console ne relisent pas la palette. Prend effet au prochain chargement. Par défaut : 2C02G.",
    ),
    (
        "detail.emu.oamaddr_write_corruption",
        "Un défaut signalé pour la puce vidéo 2C02G : régler l'adresse de la mémoire des sprites recopie une rangée de huit octets de sprites sur la rangée visée. Plusieurs cartouches de test vérifiées sur console passent sans lui, il est donc désactivé ; activez-le pour imiter une console qui le montre. Prend effet au prochain chargement. Par défaut : désactivé.",
    ),
    (
        "detail.emu.power_on_ppu_ram",
        "Ce que contiennent les mémoires propres de la puce vidéo (palette de couleurs, table des sprites et mémoire de fond) à l'allumage. Comme la RAM de travail, elles démarrent avec ce que leurs cellules ont pris, ce qui change d'une console à l'autre. Zéros, par défaut, est ce que faisait toujours cet émulateur ; Console de blargg est la palette qu'attend une ROM de test connue (mesurée sur une console) ; Aléatoire change à chaque allumage. Seules les premières images, avant que le jeu ne pose ses couleurs, peuvent le montrer. Prend effet au prochain chargement. Par défaut : Zéros.",
    ),
    (
        "detail.emu.power_on_ram",
        "Le contenu des 2 Kio de RAM de travail de la console à l'allumage. Une vraie NES démarre avec ce que sa mémoire contient au hasard ; la plupart des jeux l'effacent d'abord, quelques-uns la lisent avant. Le motif FCEUX (00 00 00 00 FF FF FF FF), par défaut, est celui de FCEUX et de BizHawk, dont quelques jeux ont besoin ; Zéros est celui de Mesen ; Aléatoire change à chaque allumage. Prend effet au prochain chargement. Par défaut : motif FCEUX.",
    ),
    (
        "detail.emu.engine",
        "Quel émulateur exécute ce jeu : le cœur de Zaxnes, FCEUX, ou NesHawk. C'est un choix par \
         jeu et non une préférence, parce que la raison de passer à un autre moteur est toujours \
         un jeu précis. FCEUX est là pour la couverture — un jeu que Zaxnes exécute mal, ou dont \
         la carte lui manque. NesHawk est le portage en Rust du cœur de BizHawk, et c'est lui qui \
         fait rejouer un film de BizHawk à l'identique : un .bk2 enregistré sur NesHawk s'y \
         rejoue trame pour trame, ce qu'aucun autre moteur ne peut promettre. Il prend effet au \
         prochain chargement, changer de moteur voulant dire redémarrer la machine. Ni FCEUX ni \
         NesHawk n'a de panoramique, de pack de hack, de réglage de la limite de sprites ni \
         d'avance de trames : ce sont des pièces de la machine de Zaxnes, et leurs lignes le \
         disent tant qu'un autre moteur est choisi. Une sauvegarde d'état faite sur un moteur ne \
         se charge pas sur un autre. Par défaut : Zaxnes.",
    ),

    // -------------------------------------------------------- onglet Interface
    (
        "detail.ui.language",
        "La langue de toute l'interface — les menus, les fenêtres, les notifications et cette \
         infobulle. Le changement s'applique aussitôt, sans redémarrage, et il est conservé pour le \
         prochain lancement. Un texte qui manque à une traduction se rabat sur l'anglais. Le journal \
         de la console et la ligne de commande restent en anglais quel que soit ce choix. \
         Par défaut : la langue du système sur un dossier utilisateur neuf, l'anglais quand ce n'est \
         pas le français.",
    ),
    (
        "detail.ui.roms_folder",
        "Dans quel dossier la liste console prend les jeux. Vide signifie le dossier roms à côté de \
         vos données Zaxnes, ce que le champ montre en gris, et l'option --roms de la ligne de \
         commande l'emporte sur les deux. Il est écrit quand vous appuyez sur Entrée ou quittez le \
         champ ; le bouton à côté ouvre un sélecteur de dossier. Rien d'autre dans Zaxnes ne le lit.",
    ),
    (
        "detail.ui.sort_option",
        "Dans quel ordre la bibliothèque liste les jeux : A-Z par titre, Récents d'abord par la \
         dernière partie jouée, ou Favoris d'abord — les jeux marqués comme favoris en tête, chaque \
         groupe ensuite par titre. Par défaut : A-Z.",
    ),
    (
        "detail.ui.escape_quits",
        "Avec la disposition RetroArch, Échap en jeu avertit, et un second Échap dans les deux          secondes quitte le programme. Désactivé, Échap ne fait rien en jeu ; Ctrl+Q quitte          toujours. Par défaut : activé.",
    ),
    (
        "detail.ui.show_fps",
        "Affiche un compteur d'images dans un coin de l'image : les images affichées par seconde, \
         c'est-à-dire la cadence de rendu et non la vitesse du jeu. Ne coûte rien de mesurable. \
         Par défaut : désactivé.",
    ),
    (
        "detail.ui.profiler",
        "Mesure ce que coûte chaque étape d'une image — le cœur, la conversion, les scripts, la \
         liste de dessin, le rendu — et écrit les chiffres à côté du compteur d'images et dans \
         logs/zaxnes.log toutes les deux secondes. C'est un outil de diagnostic, pas un réglage de \
         confort : la mesure elle-même prend un peu de temps et le journal grossit tant qu'elle est \
         active. Par défaut : désactivé.",
    ),
    (
        "detail.ui.editor_mode",
        "Active ce qu'il faut pour écrire un profil 3D avec un agent IA : le dossier editor de vos \
         données utilisateur est installé avec ses documents et ses modèles, un serveur MCP écoute \
         sur la boucle locale pour que l'agent puisse observer le jeu en cours, et les stylos \
         permettent de désigner un motif à l'écran. Ne change rien à la façon dont un jeu se joue \
         ou s'affiche : c'est pour fabriquer des profils, pas pour jouer. Voir docs/EDITOR.md. \
         Par défaut : désactivé.",
    ),

    // ------------------------------------------------- onglet RetroAchievements
    (
        "detail.achievements.enabled",
        "Active RetroAchievements : la ROM de chaque jeu que vous lancez est identifiée auprès du \
         serveur, ses succès sont récupérés, et les déblocages sont envoyés au fur et à mesure. \
         Zaxnes ne joue qu'en softcore : les sauvegardes d'état, le retour en arrière et l'avance \
         rapide restent permis, et les déblocages comptent comme softcore. Rien ne se passe avant \
         que vous ne soyez connecté, ci-dessus. Les quatre lignes ci-dessous ne font rien tant que \
         ceci est désactivé. Par défaut : désactivé.",
    ),
    (
        "detail.achievements.sound",
        "Joue un son bref au déblocage d'un succès, par-dessus la fenêtre qui l'annonce. Nécessite \
         RetroAchievements. Par défaut : activé.",
    ),
    (
        "detail.achievements.challenges",
        "Affiche une petite icône dans un coin de l'image pour chaque défi que le jeu a entamé — un \
         succès chronométré ou conditionnel dont vous êtes au milieu. Nécessite RetroAchievements. \
         Par défaut : désactivé.",
    ),
    (
        "detail.achievements.unofficial",
        "Charge aussi les succès que le site garde comme non officiels : ceux qui sont à l'essai, \
         ou retirés. Ils peuvent se déclencher à tort, et c'est pourquoi ils ne font pas partie \
         d'une partie normale. Lu au chargement d'un jeu, il faut donc recharger pour en changer. \
         Nécessite RetroAchievements. Par défaut : désactivé.",
    ),
    (
        "detail.achievements.encore",
        "Réarme les succès que vous avez déjà débloqués, de sorte qu'ils se déclenchent une seconde \
         fois quand vous rejouez un jeu. Le serveur en est informé comme d'habitude ; rien n'est \
         perdu. Lu au chargement d'un jeu, il faut donc recharger pour en changer. Nécessite \
         RetroAchievements. Par défaut : désactivé.",
    ),

    // ------------------------------------------- handheld interface (Rust-only)
    (keys::HANDHELD_GAMES_TITLE, "Jeux"),
    (keys::HANDHELD_ROMS_EMPTY, "Aucune ROM trouvée. Copiez des fichiers .nes dans {0}"),
    (keys::HANDHELD_TAG_2D, "2D"),
    (keys::HANDHELD_BACK_TO_LIBRARY, "< Retour à la bibliothèque"),
    (keys::HANDHELD_PROFILE_FOR, "Profil pour {0}"),
    (keys::HANDHELD_HINT_PLAY, "Jouer"),
    (keys::HANDHELD_HINT_PROFILE, "Profil 3D"),
    (keys::HANDHELD_HINT_OPTIONS, "Options"),
    (keys::HANDHELD_HINT_BACK, "Retour"),
    (keys::HANDHELD_HINT_JUMP, "A-Z"),
    (keys::HANDHELD_HINT_CHOOSE, "Choisir"),
    (keys::HANDHELD_HINT_CHANGE, "Modifier"),
    (keys::HANDHELD_HINT_REBIND, "Réassigner"),
    (keys::HANDHELD_HINT_CANCEL, "Annuler"),
    (keys::HANDHELD_EXIT_HOLD, "Maintenez Select + Start pour quitter"),
    (keys::HANDHELD_MENU_TITLE, "Menu"),
    (keys::HANDHELD_MENU_RESUME, "Reprendre"),
    (keys::HANDHELD_STATES_SAVE_TITLE, "SAUVEGARDER — choisir un emplacement"),
    (keys::HANDHELD_STATES_LOAD_TITLE, "CHARGER — choisir un emplacement"),
    (keys::HANDHELD_STATES_NO_PICTURE, "Pas d'aperçu"),
    (keys::HANDHELD_HINT_SAVE_HERE, "Sauvegarder ici"),
    (keys::HANDHELD_HINT_LOAD, "Charger"),
    (keys::HANDHELD_HINT_PAGE, "Page"),
    (keys::HANDHELD_GAME_OPTIONS_TITLE, "Options du jeu — {0}"),
    (keys::HANDHELD_GAME_OPTIONS_RESET, "Tout remettre en global"),
    (keys::HANDHELD_USE_GLOBAL, "Use Global : {0}"),
    (keys::HANDHELD_GLOBAL_VALUE, "Global : {0}"),
    (keys::HANDHELD_OWN_COUNT, "{0} propres"),
    (keys::HANDHELD_RUN_AHEAD_FORCED, "(forcé à 0 : scripts)"),
    (keys::HANDHELD_ZAXNES_ONLY, "(moteur Zaxnes uniquement)"),
    (keys::HANDHELD_HINT_GAME_OPTIONS, "Options du jeu"),
    (keys::HANDHELD_HINT_FAVORITE, "Favori"),
    (keys::HANDHELD_HINT_RESET_ALL, "Tout remettre"),
    (keys::HACKS_TITLE, "Hacks — {0}"),
    (keys::HACKS_NONE, "Aucun hack n'est fait pour ce jeu."),
    (keys::HACKS_PATCH_LIVE_NOTE, "Le patch de la ROM suit l'écran large : activé ou désactivé en cours de partie, il bascule tout de suite et le jeu reprend où il en était."),
    (keys::HACKS_PATCH_NOTE, "Le patch de la ROM suit l'écran large au lancement du jeu : activé ou désactivé en cours de partie, il prend effet au prochain lancement."),
    (keys::HACK_WIDESCREEN, "Écran large"),
    (keys::HACK_RATIO, "Ratio"),
    (keys::HACK_MARGIN, "Marge supplémentaire"),
    (keys::HACK_ADVANCED, "Mode avancé (ennemis dans les marges)"),
    (keys::HACK_ON, "activé"),
    (keys::HACK_FORCE, "Forcer l'activation"),
    (keys::HACKS_FORCED_NOTE, "Le hack écran large de {0}, fait pour la ROM « {1} » (CRC {2}), est forcé sur celle-ci : {3} (CRC {4}). Il prend effet au lancement du jeu ; si le jeu ne fonctionne pas avec, désactivez « Forcer l'activation »."),
    (keys::HACKS_FORCE_QUESTION, "Forcer quand même ? Un hack de la ROM proche de l'original a de bonnes chances de fonctionner ; sinon le jeu peut planter."),
    (keys::HACKS_FORCE_BUTTON, "Forcer"),
    (keys::HACKS_PACK_SIGNATURES, "Elle n'a pas non plus le code que le hack modifie, là où il le modifie : le hack ne peut pas s'y appliquer."),
    (keys::HACK_COMPAT, "Compatibilité du hack"),
    (keys::HACK_COMPAT_ORIGINAL, "ROM d'origine"),
    (keys::HACK_COMPAT_FULL, "Compatible"),
    (keys::HACK_COMPAT_PARTIAL, "Partielle"),
    (keys::HACK_COMPAT_NONE, "Incompatible"),
    (keys::HACKS_COMPAT_ORIGINAL, "ROM d'origine : le hack est fait pour elle (CRC {0}). Il s'applique en entier."),
    (keys::HACKS_COMPAT_FULL, "Compatible - {0}/{1}"),
    (keys::HACKS_COMPAT_FULL_BODY, "Pas la ROM d'origine (CRC {0}), mais tout le code que le hack modifie est là."),
    (keys::HACKS_COMPAT_PARTIAL, "Partielle - {0}/{1}"),
    (keys::HACKS_COMPAT_PARTIAL_BODY, "Une partie ne s'applique pas, le jeu y garde son fonctionnement."),
    (keys::HACKS_COMPAT_NONE, "Le hack ne peut pas s'appliquer à cette ROM."),
    (keys::HACKS_COMPAT_MAPPER, "Mapper {0} : le hack est fait pour {1}."),
    (keys::HACKS_COMPAT_REGION, "ROM {0} : ce pack est fait pour une ROM {1}."),
    (keys::HACKS_COMPAT_PART_DIFFERS, "x {0} {1} : code du jeu différent à {2}"),
    (keys::HACKS_COMPAT_PART_NEEDS, "x {0} : dépend d'une partie qui ne s'applique pas"),
    (keys::HACKS_COMPAT_EXPECTED, "ROM attendue : {0}, CRC {1}"),
    (keys::HACKS_FORCE_SIZE, "Sa taille n'est pas celle pour laquelle le hack est fait : il ne peut pas non plus être forcé."),
    (keys::HACKS_OTHER_ROM, "Le hack écran large de {0} est fait pour la ROM « {1} » (CRC {2}). Cette ROM-ci ne correspond pas : {3} (CRC {4}). L'écran large ne peut pas être activé pour elle."),
    (keys::HACK_OFF, "désactivé"),
    (keys::MENU_HACKS, "Hacks…"),
    (keys::MENU_WIDESCREEN_SETTINGS, "Réglages de l'écran large…"),
    (keys::MENU_AIDS, "Hacks"),
    (keys::MENU_CHEATS, "Triches…"),
    (keys::MENU_RAM_SEARCH, "Recherche RAM…"),
    (keys::HANDHELD_MENU_CHEATS, "Triches"),
    (keys::CHEATS_TITLE, "Triches : {0}"),
    (keys::CHEATS_ALL_ON, "Triches activées"),
    (keys::CHEATS_EMPTY, "Aucune triche pour ce jeu : ajoutez-en une ci-dessous, prenez-en dans la base de triches, ou trouvez une adresse avec la recherche RAM."),
    (keys::CHEATS_GENIE_REFUSED, "Ce moteur ignore les codes Game Genie ; les codes RAM fonctionnent."),
    (keys::CHEATS_DELETE, "Supprimer"),
    (keys::CHEATS_ADD_HEADER, "Ajouter une triche"),
    (keys::CHEATS_DESCRIPTION, "Description"),
    (keys::CHEATS_CODES, "Codes"),
    (keys::CHEATS_CODES_HINT, "Game Genie (6 ou 8 lettres), Pro Action Replay (8 chiffres) ou AAAA:VV et AAAA?CC:VV ; plusieurs, joints par +."),
    (keys::CHEATS_ADD, "Ajouter"),
    (keys::CHEATS_DATABASE_HEADER, "Base de triches"),
    (keys::CHEATS_DATABASE_PATH, "Base"),
    (keys::CHEATS_DATABASE_USE, "Utiliser"),
    (keys::CHEATS_DATABASE_BROWSE, "Parcourir…"),
    (keys::CHEATS_DATABASE_LOOK_UP, "Chercher ce jeu"),
    (keys::CHEATS_BUILTIN_DATABASE, "La base intégrée (BeesNES, 1958 jeux). Choisissez un dossier ou un zip de fiches, une par ROM et à son nom (.json de Mesen ou .cht de libretro), pour en utiliser une autre."),
    (keys::CHEATS_NO_SHEET, "La base n'a pas de fiche pour ce jeu."),
    (keys::CHEATS_SHEET, "Fiche : {0}"),
    (keys::CHEATS_MATCH_EXACT, "Faite pour cette ROM."),
    (keys::CHEATS_MATCH_FILE_NAME, "Trouvée par le nom de fichier de la ROM."),
    (keys::CHEATS_MATCH_SAME_REGION, "Faite pour une autre version du jeu : les codes peuvent ne pas marcher."),
    (keys::CHEATS_MATCH_OTHER_REGION, "Faite pour une autre région du jeu : les codes risquent fort de ne pas marcher."),
    (keys::CHEATS_ADD_ALL, "Tout ajouter (désactivé)"),
    (keys::CHEATS_SKIPPED, "{0} codes de la fiche ne se lisent pas."),
    (keys::CHEATS_DATABASE_ERROR, "La base de triches ne se lit pas : {0}"),
    (keys::CHEATS_NONE_NOTICE, "Aucune triche pour ce jeu"),
    (keys::CHEATS_SELECTED_NOTICE, "Triche {0}/{1} : {2} ({3})"),
    (keys::CHEATS_STATE_ON, "activée"),
    (keys::CHEATS_STATE_OFF, "désactivée"),
    (keys::CHEATS_KEYS_NOTE, "Touches RetroArch : T et Y choisissent une triche, U l'active ou la désactive."),
    (keys::CHEATS_ACHIEVEMENTS_NOTE, "Des triches sont actives avec RetroAchievements : les succès obtenus maintenant le seront avec leur aide."),
    (keys::SEARCH_TITLE, "Recherche RAM"),
    (keys::SEARCH_SIZE, "Taille"),
    (keys::SEARCH_SIZE_BYTE, "1 octet"),
    (keys::SEARCH_SIZE_WORD, "2 octets"),
    (keys::SEARCH_SIZE_BCD, "BCD (2 chiffres par octet)"),
    (keys::SEARCH_SIGNED, "Signé"),
    (keys::SEARCH_START, "Nouvelle recherche"),
    (keys::SEARCH_COUNT, "{0} adresses"),
    (keys::SEARCH_NOT_STARTED, "Lancez une recherche, jouez, puis gardez les adresses dont la valeur a changé comme prévu : une vie perdue, une pièce ramassée."),
    (keys::SEARCH_TO_PREVIOUS, "la valeur précédente"),
    (keys::SEARCH_TO_DELTA, "la valeur précédente plus"),
    (keys::SEARCH_TO_VALUE, "la valeur"),
    (keys::SEARCH_FILTER, "Filtrer"),
    (keys::SEARCH_UNDO, "Annuler"),
    (keys::SEARCH_CHANGED, "Changé"),
    (keys::SEARCH_UNCHANGED, "Inchangé"),
    (keys::SEARCH_INCREASED, "Augmenté"),
    (keys::SEARCH_DECREASED, "Diminué"),
    (keys::SEARCH_ADDRESS, "Adresse"),
    (keys::SEARCH_PREVIOUS, "Avant"),
    (keys::SEARCH_CURRENT, "Maintenant"),
    (keys::SEARCH_SHOWN, "Les {0} premières sont listées."),
    (keys::SEARCH_VALUE, "Valeur"),
    (keys::SEARCH_ADD_CHEAT, "Ajouter comme triche"),
    (keys::SEARCH_ADDED, "Triche ajoutée : {0}"),
    (keys::SEARCH_BAD_VALUE, "Cette valeur ne tient pas dans cette taille."),
    (keys::SEARCH_NO_GAME, "Aucun jeu en cours."),
    (keys::HANDHELD_HOLD_FOR_SETTINGS, "A maintenu : réglages"),
    (keys::HANDHELD_HINT_HACKS, "WideScreen & Hacks"),
    (keys::SHORTCUT_HOME, "Origine"),
    (keys::SHORTCUT_KEYPAD_5, "5 du pavé"),
    (keys::HANDHELD_ARCHIVE_GAMES, "{0} jeux"),
    (keys::HANDHELD_FILTER_HINT, "Filtrer (Ctrl+F)"),
    (keys::SHADER_NONE, "aucun"),
    (keys::SHADER_CHOSEN, "Shader : {0}"),
    (keys::SCREENSHOT_SAVED, "Capture : {0}"),
    (keys::SCREENSHOT_FAILED, "La capture n'a pas pu être écrite"),
    (keys::SHORTCUT_KEYPAD_ADD, "+ du pavé"),
    (keys::SHORTCUT_KEYPAD_SUBTRACT, "- du pavé"),
    (keys::SHORTCUT_ESCAPE, "Échap"),
    (keys::STATE_SLOT_CHOSEN, "Slot {0}"),
    (keys::STATE_SLOT_CHOSEN_EMPTY, "Slot {0} (vide)"),
    (keys::STATE_SAVED_TO_SLOT, "Sauvegardé dans le slot {0}"),
    (keys::STATE_SLOT_LOADED, "Slot {0} chargé"),
    (keys::STATE_SLOT_EMPTY, "Slot {0} vide"),
    (keys::ESCAPE_AGAIN_TO_QUIT, "Appuie encore sur Échap pour quitter"),
    (keys::HANDHELD_MENU_SAVE_STATE, "Sauvegarder l'état"),
    (keys::HANDHELD_MENU_LOAD_STATE, "Charger l'état"),
    (keys::HANDHELD_MENU_GAME_SPEED, "Vitesse de jeu"),
    (keys::HANDHELD_MENU_QUIT_TO_LIST, "Retour à la liste des ROM"),
    (keys::HANDHELD_MENU_EXIT, "Quitter"),
    ("handheld.hold_to_restart", "A maintenu : redémarrer"),
    (keys::HANDHELD_MENU_WEB_OPEN_ROM, "Web : ouvrir une ROM"),
    (keys::HANDHELD_MENU_WEB_IMPORT_PROFILE, "Web : importer un profil 3D"),
    (keys::HANDHELD_MENU_WEB_MANAGE_CACHE, "Web : gérer le stockage"),
    (keys::HANDHELD_OPTION_RENDER_SCALE, "Échelle de rendu"),
    (keys::HANDHELD_OPTION_FRAME_CAP, "Limite d'images"),
    (keys::HANDHELD_OPTION_CAMERA, "Vue de la caméra"),
    (keys::HANDHELD_OPTION_CONTROLS, "Commandes"),
    (keys::HANDHELD_OPTION_REGION, "Région"),
    (keys::HANDHELD_OPTION_OVERSCAN, "Overscan"),
    (keys::HANDHELD_OPTION_CATCH_UP, "Rattrapage"),
    (keys::HANDHELD_OPTION_PIPELINE, "Scripts en parallèle"),
    (keys::HANDHELD_OPTION_OPTIMIZATIONS, "Optimisations"),
    (keys::HANDHELD_REGION_AUTO, "Auto (ROM)"),
    (keys::HANDHELD_OPTION_ADVANCED, "Options avancées"),
    (keys::HANDHELD_OPTION_TOUCH_PAD, "Pad tactile"),
    (keys::HANDHELD_OPTION_TOUCH_SCREEN, "Écran tactile"),
    (keys::HANDHELD_TOUCH_PAD_ON, "Oui"),
    (keys::HANDHELD_TOUCH_PAD_OFF, "Non"),
    (keys::HANDHELD_CAMERA_RESET, "Vue par défaut"),
    (keys::HANDHELD_CAMERA_KEPT, "Caméra mémorisée"),
    (keys::HANDHELD_CAMERA_RESTORED, "Caméra restaurée"),
    // ----------------------------------- RetroAchievements (Rust-only)
    (keys::TAB_NETWORK, "Serveur FNS"),
    (keys::JP_INTRO, "La cartouche JRA-PAT parie sur les courses de chevaux par le Famicom Network System. Le service jrapat du serveur joue ses centres de paris et d'information à partir d'une base de courses que vous fournissez (fichiers CSV, voir docs/JRAPAT-DATA.md), à une date virtuelle."),
    (keys::JP_DATABASE, "Dossier de la base de courses"),
    (keys::JP_DATABASE_NONE, "Pas de base : les centres répondent par des journées vides."),
    (keys::JP_DATABASE_LOADED, "Journées de courses : {0}, courses : {1}, du {2} au {3}."),
    (keys::JP_DATABASE_ERROR, "La base ne se charge pas : {0}"),
    (keys::JP_START, "Début virtuel (aaaa-mm-jj hh:mm)"),
    (keys::JP_START_HINT, "vide : la première journée, 09:00"),
    (keys::JP_SPEED, "Vitesse de l'horloge (1 = temps réel)"),
    (keys::JP_BALANCE, "Solde d'ouverture d'un nouveau compte (yens)"),
    (keys::JP_NOW, "Dernière heure virtuelle atteinte : {0}"),
    (keys::JP_ACCOUNTS, "Comptes"),
    (keys::JP_ACCOUNTS_HINT, "La première inscription ou connexion d'un numéro d'abonné ouvre son compte."),
    (keys::JP_ACCOUNTS_NONE, "Aucun compte pour l'instant."),
    (keys::JP_ACCOUNT_ROW, "{0} : solde {1} yens, limite {2} yens, {3} paris"),
    (keys::JP_CREDIT, "+10 000 yens"),
    (keys::JP_RESET, "Remettre à zéro"),
    (keys::JP_DELETE, "Supprimer"),
    ("jrapat.account.number", "Abonné"),
    ("jrapat.account.password", "Mot de passe"),
    ("jrapat.account.birth", "Date de naissance"),
    ("jrapat.account.balance", "Solde (yens)"),
    ("jrapat.account.limit", "Limite du jour (yens)"),
    ("jrapat.account.bets", "Paris"),
    ("jrapat.account.edit_hint", "Un champ change quand on le quitte ou qu'on appuie sur Entrée : mot de passe 4 chiffres, date de naissance aaaammjj."),
    ("jrapat.account.delete_title", "Supprimer le compte"),
    ("jrapat.account.delete_warning", "Supprimer le compte {0}, son solde et ses paris ? Impossible à annuler."),
    ("jrapat.account.new", "Nouveau compte"),
    ("jrapat.account.add", "Ajouter"),
    ("jrapat.cancel", "Annuler"),
    ("jrapat.erase", "Effacer toutes les données JRA-PAT..."),
    ("jrapat.erase_title", "Effacer toutes les données JRA-PAT"),
    ("jrapat.erase_warning", "Tous les comptes, paris et lignes enregistrées, et l'horloge virtuelle, sont effacés.\nImpossible à annuler."),
    ("jrapat.erase_confirm", "Tout effacer"),
    (keys::JP_RESTART, "Relancer l'horloge depuis le début"),
    (keys::NET_SERVICE_NUMBER, "Numéro"),
    (keys::NET_SERVICE_NUMBER_NONE, "aucun"),
    (keys::NET_SERVICE_NUMBER_NOTE, "Pour les programmes tiers qui appellent ce serveur. À côté du jeu, n'importe quel numéro mène à son service (page Général)."),
    (keys::NET_PAGE_GENERAL, "Général"),
    (keys::NET_SERVER_ALLOWED, "Adresses autorisées"),
    (keys::NET_SERVER_ALLOWED_HINT, "local : cette machine seule ; lan : plus les réseaux privés ; ou des adresses et des plages (203.0.113.0/24), séparées par des virgules."),
    (keys::NET_SERVER_EVERYONE, "Toute adresse peut appeler : quiconque atteint cette machine et le port."),
    (keys::NET_SERVER_WAITING, "Le serveur démarre avec un jeu qui utilise le modem."),
    (keys::NET_SMC_INTRO, "Super Mario Club, le service que Nintendo tenait pour les boutiques et les éditeurs (calendriers de sorties, ventes, notes), reconstruit à partir de sa cartouche. Il sert ses propres pages de 1991, inventées, ou les jeux et les actualités actuels de Nintendo."),
    (keys::NET_SMC_SITE, "Dossier du contenu"),
    (keys::NET_SMC_SITE_HINT, "vide : le contenu intégré"),
    (keys::NET_SMC_SITE_NOTE, "Un dossier organisé comme smc-site (site.json, games.json, publishers.json, stores.json, pages/) change ce qu'il sert sans recompiler."),
    (keys::NET_SMC_PAGES, "Pages"),
    (keys::NET_SMC_OFFLINE, "Intégrées : le Super Mario Club de 1991 (contenu inventé)"),
    (keys::NET_SMC_LIVE, "En ligne : les jeux et les actualités de Nintendo, depuis nintendo.com"),
    (keys::NET_SMC_LIVE_STATE, "Récupéré le {0} : {1} jeux à venir, {2} sorties récentes, {3} actualités."),
    (keys::NET_SMC_LIVE_NONE, "Rien de récupéré pour l'instant : les pages intégrées sont servies jusqu'à la première récupération."),
    (keys::NET_SMC_LIVE_FETCHING, "Récupération depuis nintendo.com..."),
    (keys::NET_SMC_LIVE_ERROR, "La récupération a échoué : {0}"),
    (keys::NET_SMC_REFRESH, "Récupérer maintenant"),
    (keys::NET_SMC_LIVE_NOTE, "Le serveur récupère les listes « bientôt disponible » et « nouveautés » de la boutique et les actualités toutes les 6 heures, et les garde dans les données utilisateur (fns/smc-live.json) ; un appel les prend telles qu'elles sont à son début. Le questionnaire reste. Avec un dossier de contenu, les pages en ligne s'y superposent. La traduction anglaise de la cartouche (ses hacks) rend les menus lisibles."),
    (keys::NET_MODEM_INTRO, "Le modem de l'adaptateur Famicom Network System appelle un serveur au lieu d'une ligne téléphonique : le serveur FNS de ce Zaxnes (voir son onglet dans les options) ou un autre, en ligne."),
    ("state.fns_refused", "Pas de sauvegarde d'état pour les jeux du Famicom Network System : leur modem tient une vraie connexion."),
    ("controls.modem.line", "{0} ; appelle {1}"),
    ("controls.modem.own_server", "le serveur de ce Zaxnes"),
    ("controls.modem.tab", "Modem FNS"),
    ("controls.modem.open", "Réglages du modem"),
    (keys::NET_MODEM_NO_GAME, "Aucun jeu utilisant le modem n'est chargé."),
    (keys::NET_INTRO, "Le modem du Famicom Network System appelle un serveur au lieu d'une ligne téléphonique. Ce Zaxnes peut en faire tourner un, pour lui ou pour d'autres consoles ; le programme autonome zaxnes-fns-server fait de même en ligne."),
    (keys::NET_SERVER_HEADING, "Serveur"),
    (keys::NET_SERVER_LISTEN, "Écoute (adresse:port)"),
    (keys::NET_SERVER_NUMBERS, "Autres numéros (numéro=service ; ...)"),
    (keys::NET_SERVER_SERVICES, "Services : smc (Super Mario Club, reconstruit), echo (renvoie ce qu'il reçoit), jrapat (JRA-PAT, voir sa page). * est tout autre numéro, après les consoles en attente d'appel. 0.0.0.0 ouvre aux autres machines."),
    (keys::NET_SERVER_RUNNING, "Serveur en marche sur {0}"),
    (keys::NET_SERVER_STOPPED, "Serveur arrêté"),
    (keys::NET_SERVER_ERROR, "Le serveur ne peut pas écouter : {0}"),
    (keys::NET_MODEM_HEADING, "Modem (adaptateur Famicom Network System)"),
    (keys::NET_MODEM_SERVER, "Serveur à appeler (adresse:port)"),
    (keys::NET_MODEM_SERVER_HINT, "vide : le serveur de ce Zaxnes"),
    (keys::NET_MODEM_NUMBER, "Numéro de cette console (appels entrants)"),
    (keys::NET_MODEM_IDLE, "Modem : aucun appel"),
    (keys::NET_MODEM_CALLING, "Modem : appel du {0}"),
    (keys::NET_MODEM_WAITING, "Modem : attente d'appels au {0}"),
    (keys::NET_MODEM_CONNECTED, "Modem : connecté"),
    (keys::TAB_ACHIEVEMENTS, "RetroAchievements"),
    (keys::ACH_LIST, "Succès du jeu"),
    (keys::ACH_LIST_EMPTY, "Aucun succès : aucun jeu n'est lancé, ou RetroAchievements ne le connaît pas."),
    (keys::ACH_GRID_STUDYING, "RetroAchievements est interrogé sur ce jeu..."),
    (keys::ACH_GRID_SIGNED_OUT, "Connectez-vous à RetroAchievements (Options > RetroAchievements) pour voir les succès."),
    (keys::ACH_GRID_NONE, "Aucun succès : RetroAchievements ne connaît pas ce jeu, ou n'a pas pu être joint."),
    (keys::ACH_ACCOUNT, "Compte et options..."),
    (keys::ACH_SIGNED_OUT, "Non connecté."),
    (keys::ACH_SIGNING_IN, "Connexion..."),
    (keys::ACH_SIGNED_IN, "Connecté en tant que {0} ({1} points softcore)."),
    (keys::ACH_USERNAME, "Nom d'utilisateur"),
    (keys::ACH_PASSWORD, "Mot de passe"),
    (keys::ACH_SIGN_IN, "Se connecter"),
    (keys::ACH_SIGN_OUT, "Se déconnecter"),
    (keys::ACH_PASSWORD_HINT, "Le mot de passe est envoyé une fois à retroachievements.org et n'est jamais enregistré : un jeton garde la connexion."),
    (keys::ACH_SOFTCORE_HINT, "Mode softcore : sauvegardes d'état, retour en arrière et avance rapide restent permis ; les succès comptent en softcore."),
    (keys::ACH_TURN_ON_HINT, "Activez RetroAchievements pour vous connecter."),
    (keys::ACH_UNLOCKED, "Succès débloqué"),
    (keys::ACH_UNLOCKED_TEXT, "{0} ({1} pts)"),
    (keys::ACH_COMPLETED, "Jeu terminé à 100 % !"),
    (keys::ACH_COMPLETED_TEXT, "Tous les succès de {0} sont débloqués."),
    (keys::ACH_GAME_SUMMARY, "{0} succès débloqués sur {1} ({2}/{3} points, softcore)"),
    (keys::ACH_PERCENT, "{0} %"),
    (keys::ACH_GAME_NO_ACHIEVEMENTS, "Ce jeu n'a pas encore de succès."),
    (keys::ACH_GAME_UNKNOWN, "RetroAchievements ne connaît pas cette ROM."),
    (keys::ACH_GAME_FAILED, "RetroAchievements : les succès du jeu n'ont pas pu être chargés ({0})."),
    (keys::ACH_WELCOME, "RetroAchievements : connecté en tant que {0} ({1} points softcore)."),
    (keys::ACH_SIGN_IN_FAILED, "RetroAchievements : échec de la connexion ({0})."),
    (keys::ACH_SERVER_ERROR, "RetroAchievements : {0}"),
    (keys::ACH_DISCONNECTED, "RetroAchievements : serveur injoignable, les succès seront envoyés plus tard."),
    (keys::ACH_RECONNECTED, "RetroAchievements : les succès en attente sont envoyés."),
    (keys::ACH_CHALLENGE, "Défi"),
    (keys::ACH_POINTS, "{0} pts"),
    (keys::ACH_RARITY, "{0} % des joueurs"),
    (keys::ACH_BUCKET_LOCKED, "Verrouillés"),
    (keys::ACH_BUCKET_UNLOCKED, "Débloqués"),
    (keys::ACH_BUCKET_RECENT, "Débloqués pendant cette partie"),
    (keys::ACH_BUCKET_CHALLENGE, "Défis en cours"),
    (keys::ACH_BUCKET_ALMOST, "Presque débloqués"),
    (keys::ACH_BUCKET_UNOFFICIAL, "Non officiels"),
    (keys::ACH_BUCKET_UNSUPPORTED, "Non pris en charge"),
    (keys::ACH_BUCKET_UNSYNCED, "En attente du serveur"),
    (keys::ACH_KEY_TYPE, "Taper"),
    (keys::ACH_KEY_DELETE, "Effacer"),
    (keys::ACH_KEY_SHIFT, "Maj"),
    (keys::ACH_KEY_SPACE, "Espace"),
    (keys::ACH_KEY_DONE, "OK"),
    ("setting.network.server.enabled", "Faire tourner le serveur Famicom Network System"),
    ("setting.network.server.console_calls", "Permettre aux consoles de s'appeler"),
    ("setting.network.server.only_fns", "Seulement quand un jeu utilisant le modem est chargé"),
    ("setting.network.server.any_number", "N'importe quel numéro mène au service du jeu chargé"),
    ("setting.network.server.restrict", "N'accepter que les adresses autorisées"),
    ("setting.achievements.enabled", "Activer RetroAchievements"),
    ("setting.achievements.encore", "Mode encore (les succès déjà obtenus se redéclenchent)"),
    ("setting.achievements.unofficial", "Tester les succès non officiels"),
    ("setting.achievements.sound", "Son de déblocage"),
    ("setting.achievements.challenges", "Afficher les défis en cours"),
    // --------------------------------------------------------- shaders window
    ("cmd.ui.show_shaders", "Shaders RetroArch…"),
    ("cmd.ui.show_shortcuts", "Raccourcis clavier…"),
    ("cmd.ui.escape_quit", "Échap deux fois pour quitter"),
    ("shaders.title", "Shaders"),
    ("shaders.not_built", "Cette version de Zaxnes n'a pas les shaders slang."),
    ("shaders.pack_missing", "Cette version de Zaxnes a été construite sans son pack de shaders."),
    ("shaders.needs_wgpu", "Les shaders demandent le rendu Vulkan ou DirectX 12 (option API graphique)."),
    ("shaders.use_vulkan", "Passer en Vulkan (après redémarrage)"),
    ("shaders.restart", "Redémarrez Zaxnes pour utiliser le nouveau rendu."),
    ("shaders.slot.2d", "2D"),
    ("shaders.slot.2d_ws", "2D large"),
    ("shaders.slot.3d", "3D"),
    ("shaders.slot.3d_ws", "3D large"),
    ("shaders.slot.on_screen", "{0} (à l'écran)"),
    ("shaders.mode", "Shader"),
    ("shaders.mode.off", "Aucun"),
    ("shaders.mode.preset", "Preset"),
    ("shaders.mode.follow", "Comme {0}"),
    ("shaders.lines", "Lignes de l'image"),
    ("shaders.lines.window", "Celles de la fenêtre"),
    ("shaders.lines.console", "240 (les pixels de la console)"),
    ("shaders.lines.help", "Les lignes de l'image que lit le preset : 240 lui donnent les pixels de la console, pour lesquels les presets CRT et pixel-art sont écrits ; celles de la fenêtre gardent le détail de la scène 3D."),
    ("shaders.frame", "Cadrage"),
    ("shaders.frame.auto", "Auto"),
    ("shaders.frame.window", "Fenêtre entière"),
    ("shaders.frame.picture", "Image du jeu"),
    ("shaders.frame.help", "Ce que le preset lit de la scène 3D : toute la fenêtre, ou la scène cadrée sur l'image du jeu (le format de l'image NES, environ 4:3), pour qu'une TV contienne le jeu seul en grand. Auto cadre sur l'image pour les presets qui dessinent une TV ou un cadre."),
    ("shaders.follows", "Ce mode utilise le shader de l'onglet {0}."),
    ("shaders.none", "Pas de shader dans ce mode."),
    ("shaders.copy", "Copier depuis"),
    ("shaders.copy.none", "—"),
    ("shaders.copy.help", "Reprend le preset, ses paramètres et sa zone d'un autre onglet ; les lignes de l'image restent celles de cet onglet."),
    ("shaders.quick", "Recommandés :"),
    ("shaders.preset", "Preset"),
    ("shaders.preset.choose", "Choisir un preset"),
    ("shaders.menu.recommended", "Recommandés pour ce mode"),
    ("shaders.menu.all", "Tous les presets du pack"),
    ("shaders.menu.empty", "Le pack de shaders n'a pas été écrit dans le dossier utilisateur."),
    ("shaders.family.crt", "TV cathodique"),
    ("shaders.family.composite", "Signal composite (NTSC)"),
    ("shaders.family.bezel", "TV avec cadre (Mega Bezel)"),
    ("shaders.family.lcd", "Écran LCD"),
    ("shaders.family.smoothing", "Lissage / pixels nets"),
    ("shaders.family.combination", "Combinaisons"),
    ("shaders.prefilter", "Pré-filtre"),
    ("shaders.prefilter.help", "Agrandit ou lisse l'image avant le préréglage, comme « Append » de RetroArch : les passes des deux, l'une après l'autre."),
    ("shaders.prefilter.none", "Aucun"),
    ("shaders.prefilter.xbrz2", "xBRZ ×2"),
    ("shaders.prefilter.xbrz4", "xBRZ ×4"),
    ("shaders.prefilter.scalefx", "ScaleFX ×3"),
    ("shaders.prefilter.nnedi3_2", "nnedi3 ×2"),
    ("shaders.prefilter.nnedi3_4", "nnedi3 ×4"),
    ("shaders.backend", "Moteur graphique (au prochain démarrage)"),
    ("shaders.backend.gl", "OpenGL : pas de shaders"),
    ("shaders.backend.vulkan", "Vulkan : shaders"),
    ("shaders.backend.not_built", "OpenGL (cette version n'a pas Vulkan)"),
    ("shaders.cost.light", "léger"),
    ("shaders.cost.medium", "moyen"),
    ("shaders.cost.heavy", "lourd"),
    ("shaders.preset.guest", "CRT Guest Advanced"),
    ("shaders.preset.guest.help", "Le tube cathodique le plus complet : lignes, masque, halo, courbure."),
    ("shaders.preset.easymode", "CRT Easymode"),
    ("shaders.preset.easymode.help", "Un CRT simple et léger."),
    ("shaders.preset.zfast", "zfast CRT"),
    ("shaders.preset.zfast.help", "Le CRT le plus léger, pour les petites cartes."),
    ("shaders.preset.crt_pi", "CRT Pi"),
    ("shaders.preset.crt_pi.help", "Un CRT léger écrit pour le Raspberry Pi."),
    ("shaders.preset.nes_mini", "CRT NES Mini"),
    ("shaders.preset.nes_mini.help", "Les lignes de la NES Classic Mini."),
    ("shaders.preset.lottes", "CRT Lottes"),
    ("shaders.preset.lottes.help", "Le CRT de Timothy Lottes : lignes nettes et masque."),
    ("shaders.preset.hyllian", "CRT Hyllian"),
    ("shaders.preset.hyllian.help", "Un CRT net aux couleurs vives."),
    ("shaders.preset.geom", "CRT Geom"),
    ("shaders.preset.geom.help", "Un écran cathodique courbé."),
    ("shaders.preset.royale", "CRT Royale"),
    ("shaders.preset.royale.help", "Un masque de phosphore très fidèle, pour les grosses cartes."),
    ("shaders.preset.guest_ntsc", "CRT Guest NTSC"),
    ("shaders.preset.guest_ntsc.help", "Le tube Guest branché en composite, comme la NES l'était."),
    ("shaders.preset.ntsc_nes", "Composite NES"),
    ("shaders.preset.ntsc_nes.help", "Le bavement d'un signal composite de 256 pixels, avec lignes."),
    ("shaders.preset.blargg", "Blargg NTSC"),
    ("shaders.preset.blargg.help", "Le filtre NTSC de Blargg, celui de nombreux émulateurs NES."),
    ("shaders.preset.mega_bezel", "Mega Bezel"),
    ("shaders.preset.mega_bezel.help", "Une TV avec son cadre, son reflet et sa pièce, au format de l'image."),
    ("shaders.preset.mega_bezel_light", "Mega Bezel (léger)"),
    ("shaders.preset.mega_bezel_light.help", "La TV Mega Bezel sans le reflet, pour les cartes plus modestes."),
    ("shaders.preset.mega_bezel_reflect", "Mega Bezel (avancé)"),
    ("shaders.preset.mega_bezel_reflect.help", "La TV Mega Bezel avec tous les effets, pour les grosses cartes."),
    ("shaders.preset.mega_bezel_screen", "Écran Mega Bezel"),
    ("shaders.preset.mega_bezel_screen.help", "Le tube Mega Bezel seul sur toute l'image, quelle que soit sa largeur : pas de cadre 4:3 autour d'un jeu en grand écran."),
    ("shaders.preset.mega_bezel_screen_ntsc", "Écran Mega Bezel NTSC"),
    ("shaders.preset.mega_bezel_screen_ntsc.help", "Le tube Mega Bezel seul, branché en composite."),
    ("shaders.preset.mega_bezel_screen_light", "Écran Mega Bezel (léger)"),
    ("shaders.preset.mega_bezel_screen_light.help", "Le tube Mega Bezel léger seul sur toute l'image."),
    ("shaders.preset.lcd", "Grille LCD"),
    ("shaders.preset.lcd.help", "La grille de pixels d'un écran LCD de console portable."),
    ("shaders.preset.sharp", "Pixels nets"),
    ("shaders.preset.sharp.help", "Des pixels carrés sans scintillement à toute taille."),
    ("shaders.preset.xbrz", "xBRZ"),
    ("shaders.preset.xbrz.help", "Le pixel art lissé en courbes."),
    ("shaders.preset.scalefx", "ScaleFX"),
    ("shaders.preset.scalefx.help", "Le pixel art lissé, aux bords nets."),
    ("shaders.preset.scalefx_guest_hd", "ScaleFX + CRT Guest HD"),
    ("shaders.preset.scalefx_guest_hd.help", "Le pixel art lissé par ScaleFX, puis le tube Guest fait pour une image lissée."),
    ("shaders.preset.nnedi3_hyllian", "nnedi3 + CRT Hyllian"),
    ("shaders.preset.nnedi3_hyllian.help", "L'image agrandie quatre fois par nnedi3, puis le tube net Hyllian."),
    ("shaders.preset.nnedi3_easymode", "nnedi3 + CRT Easymode"),
    ("shaders.preset.nnedi3_easymode.help", "L'image agrandie quatre fois par nnedi3, puis le tube simple Easymode."),
    ("shaders.preset.nnedi3_mattias", "nnedi3 + CRT Mattias + lignes (TV 4K)"),
    ("shaders.preset.nnedi3_mattias.help", "L'image agrandie quatre fois par nnedi3, le tube doux Mattias et des lignes de balayage par-dessus : pour un écran 4K."),
    ("shaders.preset.fakelottes", "Fake Lottes"),
    ("shaders.preset.fakelottes.help", "Une version légère du CRT de Lottes."),
    ("shaders.preset.mattias", "CRT Mattias"),
    ("shaders.preset.mattias.help", "Un CRT doux avec une légère lueur."),
    ("shaders.preset.zfast_composite", "zfast CRT composite"),
    ("shaders.preset.zfast_composite.help", "Le CRT léger zfast avec le flou d'un signal composite."),
    ("shaders.preset.fakelottes_ntsc", "Fake Lottes NTSC"),
    ("shaders.preset.fakelottes_ntsc.help", "Le CRT léger de Lottes alimenté par un signal composite."),
    ("shaders.preset.royale_nes_rf", "CRT Royale NES (RF)"),
    ("shaders.preset.royale_nes_rf.help", "Le tube Royale alimenté par la sortie RF de la NES, masque à fentes : le plus fidèle, pour les cartes puissantes."),
    ("shaders.preset.mega_bezel_screen_smooth", "Mega Bezel écran (ScaleFX)"),
    ("shaders.preset.mega_bezel_screen_smooth.help", "Le tube Mega Bezel seul, le pixel art d'abord lissé par ScaleFX."),
    ("shaders.area", "Zone"),
    ("shaders.area.auto", "Auto"),
    ("shaders.area.picture", "Image"),
    ("shaders.area.window", "Fenêtre entière"),
    ("shaders.area.help", "Où dessine le preset : le rectangle de l'image, ou toute la fenêtre pour les presets qui dessinent une TV ou un cadre autour (Auto choisit la fenêtre pour les TV Mega Bezel, koko-aio et uborder)."),
    ("shaders.state.compiling", "Compilation…"),
    ("shaders.state.active", "Actif"),
    ("shaders.state.refused", "Ce preset n'a pas pu être utilisé :"),
    ("shaders.parameters", "Paramètres ({0} modifiés)"),
    ("shaders.parameters.reading", "Lecture des paramètres…"),
    ("shaders.parameters.none", "Ce preset n'a pas de paramètre."),
    ("shaders.parameters.default", "Valeur de départ :"),
    ("shaders.filter", "Filtrer"),
    ("shaders.reset_all", "Tout réinitialiser"),
    ("shaders.reset", "Réinit."),
    // Lot CONTROLLER P4: the shortcuts page (groups, Hotkey button, names).
    ("shortcuts.group.game", "Jeu"),
    ("shortcuts.group.speed", "Vitesse et temps"),
    ("shortcuts.group.camera", "Caméra 3D"),
    ("shortcuts.group.states", "États"),
    ("shortcuts.group.window", "Fenêtre et application"),
    ("shortcuts.group.vs", "Borne VS."),
    ("shortcuts.hotkey.guide", "Guide"),
    ("shortcuts.hotkey.view", "View"),
    ("shortcuts.hotkey.l3", "L3"),
    ("shortcuts.hotkey.none", "(aucun bouton Hotkey)"),
    ("shortcuts.name.Menu", "Menu (appui long : vue par défaut)"),
    ("shortcuts.name.SoftReset", "Reset logiciel (le bouton RESET de la console)"),
    ("shortcuts.name.FastForward", "Avance rapide"),
    ("shortcuts.name.RollBack", "Retour en arrière"),
    ("shortcuts.name.RotLeft", "Caméra : tourner à gauche"),
    ("shortcuts.name.RotRight", "Caméra : tourner à droite"),
    ("shortcuts.name.RotUp", "Caméra : incliner vers le haut"),
    ("shortcuts.name.RotDown", "Caméra : incliner vers le bas"),
    ("shortcuts.name.ZoomIn", "Caméra : zoom avant"),
    ("shortcuts.name.ZoomOut", "Caméra : zoom arrière"),
    ("shortcuts.name.QuickSave", "Sauvegarde rapide"),
    ("shortcuts.name.QuickLoad", "Chargement rapide"),
    ("shortcuts.name.Coin1", "Insérer une pièce (monnayeur 1)"),
    ("shortcuts.name.Coin2", "Insérer une pièce (monnayeur 2)"),
    ("shortcuts.name.Service", "Bouton de service"),
    ("shortcuts.name.Microphone", "Micro de la Famicom (maintenu)"),
    ("shortcuts.name.console.head_on", "Image 2D vue de face"),
    ("shortcuts.name.console.camera_memory", "Mémoire de caméra (maintenir : garder, appui court : rétablir)"),
    // Lot CONTROLLER, P5: the Controls window.
    ("cmd.ui.show_barcode", "Lecteur de codes-barres…"),
    ("cmd.ui.show_cartridge_switches", "Interrupteurs de cartouche…"),
    ("controls.cartridge", "Cartouche"),
    ("cartridge_switches.title", "Interrupteurs de cartouche"),
    ("cartridge_switches.as_sold", "Comme vendue"),
    ("cartridge_switches.reset", "Reset maintenant"),
    ("cartridge_switches.at_reset", "La cartouche lit la plupart de ses interrupteurs au reset (Ctrl+D les affiche par-dessus le jeu)."),
    ("cartridge_switches.none", "Le jeu en cours n'a pas d'interrupteur nommé par la table de NintendulatorNRS."),
    ("cmd.ui.show_systems", "Systèmes…"),
    ("systems.start_missing", "{0} ne peut pas démarrer : mettez son BIOS (ou sa cartouche) dans systems/{1}/bios."),
    ("systems.which_machine", "Pour quelle machine est ce support ? Mettez-le dans le dossier tapes ou floppies de sa machine sous systems, ou installez le BIOS de cette machine."),
    ("notify.untested_board", "Mapper {mapper} : carte écrite d'après NintendulatorNRS, jamais testée sur un vrai dump."),
    ("systems.tape_ready","La cassette est dans le panneau du Data Recorder (Contrôles, clavier) : tapez LOAD, puis cliquez-la pour la lire."),
    ("systems.title", "Systèmes"),
    ("systems.intro", "Les machines qui demandent un BIOS, des cassettes ou des disquettes. Mettez les fichiers de chacune dans son dossier sous systems : le BIOS dans bios, les cassettes dans tapes, les images de disquette (.ima, .img) dans floppies. Une image de disque ou une cassette Study Box trouve aussi son BIOS à côté d'elle."),
    ("systems.refresh", "Actualiser"),
    ("systems.open_root", "Ouvrir le dossier systems"),
    ("systems.running", "allumée"),
    ("systems.bios_missing", "BIOS manquant"),
    ("systems.bios", "BIOS"),
    ("systems.bios_cartridge", "Pas de BIOS : la cartouche de la machine s'ouvre comme un jeu (vous pouvez la ranger dans le dossier bios)."),
    ("systems.present", "Présent"),
    ("systems.missing", "Manquant"),
    ("systems.expected", "Attendu : {0}, {1} octets"),
    ("systems.no_md5", "MD5 : pas encore de dump de référence (reconnu par son nom et sa taille)"),
    ("systems.power_on", "Allumer"),
    ("systems.power_off", "Éteindre"),
    ("systems.unknown_files", "Fichiers non reconnus :"),
    ("systems.open_bios", "Ouvrir le dossier du BIOS"),
    ("systems.tapes", "Cassettes ({0})"),
    ("systems.floppies", "Disquettes ({0})"),
    ("systems.in_drive", "Dans le lecteur : {0}"),
    ("systems.reset_after_insert", "Cliquez une disquette pour la mettre dans le lecteur, puis réinitialisez la machine pour démarrer dessus."),
    ("systems.open_folder", "Ouvrir le dossier"),
    ("barcode.title", "Lecteur de codes-barres"),
    ("barcode.no_reader", "Ce jeu n'a pas de lecteur de codes-barres."),
    ("barcode.hint", "8 ou 13 chiffres"),
    ("barcode.incomplete", "8 ou 13 chiffres (7 ou 12 : le chiffre de contrôle est ajouté)"),
    ("barcode.check_added", "{0} : chiffre de contrôle ajouté"),
    ("barcode.check_ok", "{0} : code valide"),
    ("barcode.check_own", "{0} : son propre chiffre de contrôle (envoyé tel quel)"),
    ("barcode.key.back", "Eff"),
    ("barcode.key.clear", "Vider"),
    ("barcode.random", "Code EAN-13 aléatoire"),
    ("barcode.swipe", "Passer la carte (Entrée)"),
    ("barcode.swiped", "Carte passée : {0}"),
    ("barcode.refused", "Non prise : {0}"),
    ("barcode.camera.none", "Mode caméra, mais aucune caméra trouvée (Contrôles, Accessoires)."),
    ("barcode.camera.opening", "Ouverture de {0}..."),
    ("barcode.camera.live", "Caméra : {0} ({1} x {2})"),
    ("barcode.camera.failed", "{0} : {1}"),
    ("barcode.camera.hint", "Montrez les barres d'une carte dans le cadre rouge ; le clavier marche toujours."),
    ("barcode.known.show", "Cartes connues >>"),
    ("barcode.known.hide", "Cartes connues <<"),
    ("barcode.known.title", "Cartes connues"),
    ("barcode.known.none", "Aucune liste de cartes n'a été publiée pour ce jeu : tape le code imprimé sous les barres, ou n'importe quel code-barres de produit pour les jeux qui lisent ceux du quotidien."),
    ("barcode.known.filter", "Filtrer"),
    ("cmd.ui.show_controls", "Contrôles…"),
    ("controls.title", "Contrôles"),
    ("controls.open", "Contrôles..."),
    ("controls.section.overview", "Vue d'ensemble"),
    ("controls.section.game", "Ce jeu"),
    ("controls.section.players", "Joueurs et manettes"),
    ("controls.section.pads", "Touches des manettes"),
    ("controls.section.accessories", "Accessoires"),
    ("controls.section.shortcuts", "Raccourcis"),
    ("controls.summary.overview", "Les cinq sections et les trois règles."),
    ("controls.summary.game", "Ce que tient chaque port de la console pour le jeu en cours : une manette, un Zapper ou rien, et d'où vient ce choix."),
    ("controls.summary.players", "Quel pad joue le joueur 1 et le joueur 2, la priorité des types de pad, et les périphériques détectés."),
    ("controls.summary.pads", "Les huit boutons NES sur chaque type de pad et au clavier."),
    ("controls.summary.accessories", "Le Zapper : ce qui le vise, sa zone, sa gâchette."),
    ("controls.summary.shortcuts", "Les raccourcis du clavier et des pads, et le bouton Hotkey du pad."),
    ("controls.scope.game", "par jeu"),
    ("controls.scope.players", "global"),
    ("controls.scope.pads", "par type de pad, exceptions par pad"),
    ("controls.scope.accessories", "par type d'accessoire"),
    ("controls.scope.shortcuts", "global"),
    ("controls.overview.intro", "Tout ce qui est un contrôle se règle ici. Chaque section dit à quoi ses réglages s'appliquent."),
    ("controls.rules", "Les trois règles"),
    ("controls.rule.pads", "Les pads se règlent par type : un nouveau pad joue avec les touches de son type, et un joueur en Auto prend le premier pad branché du type le plus haut de la liste de priorité."),
    ("controls.rule.accessories", "Les accessoires se règlent action par action : chaque action (visée, gâchette, tir hors de l'écran) nomme son périphérique et son contrôle."),
    ("controls.rule.shortcuts", "Un raccourci de pad dont un accessoire du jeu prend le contrôle devient Hotkey + contrôle dans ce jeu seulement, et le menu console s'ouvre alors sur un double appui de Guide."),
    ("controls.game.none", "Aucun jeu n'est lancé. Lance un jeu pour choisir ce que tiennent ses ports : le choix est gardé pour ce jeu."),
    ("controls.game.console", "Console"),
    ("controls.game.source", "Source : {0}"),
    ("controls.game.driven_by", "Piloté par : {0}"),
    ("controls.game.all_auto", "Tout est en automatique pour ce jeu : Zaxnes branche ce que demandent la base de jeux, la borne ou le profil."),
    ("controls.game.manual", "Ce jeu a des choix à toi (les lignes sans le badge AUTO)."),
    ("controls.port.auto", "Auto"),
    ("controls.game.four_players.general", "Comme le réglage général ({0})"),
    ("controls.game.four_players.off", "Désactivé pour ce jeu"),
    ("controls.game.four_players.on", "Forcé pour ce jeu"),
    ("controls.game.reset", "Rétablir l'auto pour ce jeu"),
    ("controls.console.auto", "Auto ({0})"),
    ("controls.console.nes", "NES"),
    ("controls.console.famicom", "Famicom"),
    ("controls.console.vs", "VS. System"),
    ("controls.port", "Port {0}"),
    ("controls.auto_badge", "AUTO"),
    ("controls.device.controller", "Manette"),
    ("controls.device.zapper", "Zapper"),
    ("controls.device.nothing", "Rien"),
    ("controls.source.player", "ton choix pour ce jeu"),
    ("controls.source.vs", "câblage de la borne VS."),
    ("controls.source.database", "base de jeux"),
    ("controls.source.profile", "profil 3dSen"),
    ("controls.source.default", "défaut de la console"),
    ("controls.driver.player", "Joueur {0} : {1}"),
    ("controls.driver.keyboard", "clavier"),
    ("controls.driver.nobody", "personne"),
    ("controls.driver.nothing", "rien n'est branché"),
    ("controls.driver.pointer", "la souris (pointeur système)"),
    ("controls.driver.missing", "son périphérique est absent : la souris vise en attendant"),
    ("controls.four_players", "Adaptateur 4 joueurs"),
    ("controls.four_players.auto", "Auto (les jeux qui en prennent un)"),
    ("controls.four_players.off", "Désactivé"),
    ("controls.four_players.on", "Forcé (tous les jeux)"),
    ("controls.four_players.help", "Auto : branché pour les jeux que la base de jeux connaît à quatre joueurs, le Four Score pour un jeu NES, l'adaptateur Famicom pour un jeu japonais. Forcé : branché pour tous les jeux, l'adaptateur de la console du jeu. Jamais avec un Zapper. Les joueurs 3 et 4 n'ont leur manette que lorsqu'un adaptateur est branché."),
    ("controls.four_players.now.none", "Ce jeu : pas d'adaptateur 4 joueurs"),
    ("controls.four_players.now.four_score", "Ce jeu : Four Score branché (joueurs 3 et 4)"),
    ("controls.four_players.now.famicom", "Ce jeu : adaptateur Famicom branché (joueurs 3 et 4)"),
    ("controls.device.paddle", "Raquette Arkanoid"),
    ("controls.device.mouse", "Souris Super NES"),
    ("controls.device.mat", "Tapis (Power Pad, Family Trainer)"),
    ("controls.driver.accessory", "se règle dans Accessoires"),
    ("controls.four_score", "Four Score (joueurs 3 et 4)"),
    ("controls.four_score.zapper", "Indisponible tant qu'un Zapper est branché."),
    ("controls.four_score.later", "Se règle dans Joueurs et périphériques."),
    ("controls.why", "Pourquoi ce choix"),
    ("controls.why.source", "Source, la plus forte d'abord"),
    ("controls.why.retained", "retenu"),
    ("controls.why.nothing", "ne dit rien"),
    ("controls.note.vs_zapper", "Le Zapper VS. n'est pas encore émulé : la borne garde deux manettes."),
    ("controls.note.suggested", "Un jeu de cette multicartouche se joue avec {0} sur le port 2 : choisissez-le ci-dessus pour ce jeu ; les autres gardent leurs deux manettes."),
    ("controls.player", "Joueur {0}"),
    ("controls.player.auto", "Auto : {0}"),
    ("controls.player.auto_none", "Auto (aucun pad pour l'instant)"),
    ("controls.player.auto_plain", "Auto"),
    ("controls.player.nobody", "Personne"),
    ("controls.player.unplugged", "{0} (débranché)"),
    ("controls.players.keyboard", "Le clavier joue aussi le joueur 1"),
    ("controls.players.pause", "Pause quand le pad d'un joueur se débranche"),
    ("controls.lights", "Allumer les pads à la couleur du joueur"),
    ("controls.lights.help", "Les DualShock 4 et DualSense prennent la couleur de leur joueur, et celle d'un pad sans joueur quand elles ne jouent pour personne. Désactivé, le programme ne touche pas aux lumières (pour DS4Windows ou Steam)."),
    ("controls.lights.player", "Lumière du joueur {0}"),
    ("controls.lights.free", "Pad sans joueur"),
    ("controls.lights.red", "Rouge"),
    ("controls.lights.blue", "Bleu"),
    ("controls.lights.green", "Vert"),
    ("controls.lights.pink", "Rose"),
    ("controls.lights.yellow", "Jaune"),
    ("controls.lights.orange", "Orange"),
    ("controls.lights.purple", "Violet"),
    ("controls.lights.cyan", "Cyan"),
    ("controls.lights.white", "Blanc"),
    ("controls.lights.off", "Éteinte"),
    ("controls.priority", "Priorité des pads"),
    ("controls.priority.help", "Un joueur en Auto prend le premier pad branché de l'entrée la plus haute. La liste se lit de haut en bas : la première entrée qui correspond à un pad le prend."),
    ("controls.priority.outside", "Hors de la liste (ne prend un joueur que s'il est utilisé) : {0}"),
    ("controls.priority.take_over", "Un pad mieux classé prend la place d'un pad moins bien classé"),
    ("controls.priority.take_over.help", "Quand un pad mieux classé que celui d'un joueur en Auto est branché, il prend ce joueur et l'autre pad passe au joueur libre suivant. Un pad que le joueur a choisi lui-même est gardé."),
    ("controls.priority.reset", "Priorité par défaut"),
    ("controls.priority.signature", "Signature : {0}"),
    ("controls.priority.never", "jamais atteinte : {0} au-dessus l'attrape"),
    ("controls.priority.never.badge", "JAMAIS ATTEINTE"),
    ("controls.signature.advanced", "Avancé : signatures de pad"),
    ("controls.signature.help", "Une signature distingue certains pads des autres pads de leur type (par leurs identifiants USB, leur nom, ce que XInput en dit), pour qu'ils passent avant ou après eux dans la liste. Elle ne fait que classer le pad : il garde les touches de son type. Une nouvelle signature va en haut de la liste ; sous le type qui correspond aussi à ses pads, elle ne serait jamais atteinte."),
    ("controls.signature.device", "Pad détecté"),
    ("controls.signature.create", "Créer une signature"),
    ("controls.signature.none_detected", "Aucun pad branché : branche le pad dont tu veux faire une signature."),
    ("controls.signature.edit", "Modifier"),
    ("controls.signature.delete", "Supprimer"),
    ("controls.signature.new_title", "Nouvelle signature à partir de {0}"),
    ("controls.signature.edit_title", "Signature en cours de modification"),
    ("controls.signature.facts", "Ce que le système dit de ce pad"),
    ("controls.signature.name", "Nom"),
    ("controls.signature.criteria", "Critères : tous ceux qui sont cochés doivent correspondre ; un fait que le système n'a pas donné ne correspond jamais."),
    ("controls.signature.matches", "Correspond maintenant à : {0}"),
    ("controls.signature.matches_none", "Ne correspond à aucun pad branché"),
    ("controls.signature.save", "Insérer en haut de la liste"),
    ("controls.signature.save_edit", "Enregistrer"),
    ("controls.signature.cancel", "Annuler"),
    ("controls.signature.problem.name", "Donne un nom à la signature."),
    ("controls.signature.problem.criterion", "Coche au moins un critère, avec une valeur."),
    ("controls.signature.problem.id", "{0} : un à quatre chiffres hexadécimaux (054C)."),
    ("controls.signature.handheld", "Les signatures se créent dans la fenêtre Contrôles de la version bureau. Ici, on peut les déplacer et les supprimer."),
    ("controls.signature.handheld.label", "Signatures de pad"),
    ("controls.signature.handheld.count", "{0} dans la liste"),
    ("controls.criterion.sdl_vendor", "VID SDL"),
    ("controls.criterion.sdl_product", "PID SDL"),
    ("controls.criterion.sdl_revision", "REV SDL"),
    ("controls.criterion.name", "Nom SDL contient"),
    ("controls.criterion.guid", "GUID"),
    ("controls.criterion.guid.equals", "vaut exactement"),
    ("controls.criterion.guid.contains", "contient"),
    ("controls.criterion.guid_equals", "GUID vaut"),
    ("controls.criterion.guid_contains", "GUID contient"),
    ("controls.criterion.xinput_vendor", "VID réel XInput"),
    ("controls.criterion.xinput_product", "PID réel XInput"),
    ("controls.criterion.sub_type", "Sous-type XInput"),
    ("controls.criterion.virtual", "Probablement virtuel"),
    ("controls.fact.name", "Nom SDL"),
    ("controls.fact.vendor", "VID SDL"),
    ("controls.fact.product", "PID SDL"),
    ("controls.fact.revision", "REV SDL"),
    ("controls.fact.guid", "GUID"),
    ("controls.fact.path", "Chemin"),
    ("controls.fact.mapped", "Mappage SDL"),
    ("controls.fact.type", "Type de pad"),
    ("controls.fact.player", "Indice de joueur SDL"),
    ("controls.fact.xinput", "XInput"),
    ("controls.fact.not_xinput", "pas connu comme périphérique XInput"),
    ("controls.fact.xslot", "Emplacement XInput"),
    ("controls.fact.xsub", "Sous-type XInput"),
    ("controls.fact.xvendor", "VID réel XInput"),
    ("controls.fact.xproduct", "PID réel XInput"),
    ("controls.fact.xrevision", "REV réelle XInput"),
    ("controls.fact.virtual", "Probablement virtuel"),
    ("controls.fact.unknown", "inconnu"),
    ("controls.fact.yes", "oui"),
    ("controls.fact.no", "non"),
    ("controls.devices", "Périphériques détectés"),
    ("controls.devices.device", "Périphérique"),
    ("controls.devices.type", "Type"),
    ("controls.devices.role", "Rôle actuel"),
    ("controls.test", "Tester"),
    ("controls.test.stop", "Arrêter"),
    ("controls.test.of", "Test de {0} :"),
    ("controls.test.nothing", "appuie sur ses contrôles"),
    ("controls.type.xbox", "Xbox / XInput"),
    ("controls.type.playstation", "PlayStation"),
    ("controls.type.nintendo", "Nintendo"),
    ("controls.type.wiiremote", "Wiimote"),
    ("controls.type.generic", "Pad générique"),
    ("controls.type.unmapped", "Pad sans mapping"),
    ("controls.type.handheld", "Console portable"),
    ("controls.type.keyboard", "Clavier"),
    ("controls.type.mouse", "Souris ou pistolet (RawInput)"),
    ("controls.role.player", "Joueur {0}"),
    ("controls.role.aim", "Vise le Zapper (port {0})"),
    ("controls.role.trigger", "Gâchette du Zapper (port {0})"),
    ("controls.role.shortcuts", "Raccourcis"),
    ("controls.role.none", "\u{2014}"),
    ("controls.mouse.left", "Bouton gauche"),
    ("controls.mouse.right", "Bouton droit"),
    ("controls.mouse.middle", "Bouton du milieu"),
    ("controls.pads.settings_for", "Réglages pour"),
    ("controls.pads.every", "Tous les pads de ce type"),
    ("controls.pads.this_pad", "{0} seulement"),
    ("controls.pads.none_connected", "Aucun pad de ce type n'est branché."),
    ("controls.pads.keyboard_set", "Touches du"),
    ("controls.pads.layout", "Boutons de façade"),
    ("controls.layout.position", "Par position (A à droite, B en bas)"),
    ("controls.layout.label", "Par étiquette (A sur A, B sur B)"),
    ("controls.pads.left_stick", "Le stick gauche joue aussi la croix"),
    ("controls.pads.button", "Bouton NES"),
    ("controls.pads.control", "Contrôle"),
    ("controls.pads.exception", "(exception)"),
    ("controls.pads.copy", "Copier depuis un autre type"),
    ("controls.pads.reset", "Rétablir les défauts Zaxnes"),
    ("controls.pads.clear_exceptions", "Retirer les exceptions de ce pad"),
    ("controls.pads.note", "Les autres contrôles d'un pad sont des raccourcis : voir la section Raccourcis."),
    ("controls.change", "Changer"),
    ("controls.capture.press", "Appuie sur un contrôle... ({0} s, Échap : annuler)"),
    ("controls.capture.cancel", "Annuler"),
    ("controls.nes.Up", "Haut"),
    ("controls.nes.Down", "Bas"),
    ("controls.nes.Left", "Gauche"),
    ("controls.nes.Right", "Droite"),
    ("controls.nes.A", "A"),
    ("controls.nes.B", "B"),
    ("controls.nes.Select", "Select"),
    ("controls.nes.Start", "Start"),
    ("controls.nes.AB", "A+B"),
    ("controls.remove", "Aucun"),
    ("controls.default", "Défaut"),
    ("controls.mouse.other", "Bouton {0}"),
    ("controls.tag.keyboard", "Clavier"),
    ("controls.tag.mouse", "Souris"),
    ("controls.tag.touch", "Doigt"),
    ("controls.tag.player_pad", "Pad J{0}"),
    ("controls.capture.title", "Appuie sur une touche"),
    ("controls.capture.nes", "Bouton NES {0}"),
    ("controls.capture.keyboard_of", "clavier du joueur {0}"),
    ("controls.capture.listens", "À l'écoute : {0}"),
    ("controls.capture.device.keyboard", "le clavier"),
    ("controls.capture.device.pads", "toutes les manettes"),
    ("controls.capture.device.raw", "les pistolets et souris (RawInput)"),
    ("controls.capture.device.mouse", "la souris"),
    ("controls.capture.combination", "Maintiens {0} et appuie sur un contrôle pour une combinaison ({0} + contrôle)."),
    ("controls.capture.hotkey_refused", "{0} est le bouton Hotkey : il ne peut pas être affecté ici."),
    ("controls.capture.received", "Reçu :"),
    ("controls.capture.used", "Déjà utilisé par : {0}."),
    ("controls.capture.keep", "Garder et déplacer"),
    ("controls.capture.retry", "Réessayer"),
    ("controls.accessories.later", "Autres accessoires (claviers, Turbo File, Battle Box...) : plus tard."),
    ("controls.zapper.intro", "Le Zapper du port 2 est celui de la plupart des jeux ; le second Zapper sert aux jeux qui en prennent deux. Chacun a ses réglages."),
    ("controls.zapper.main", "Zapper (port 2)"),
    ("controls.zapper.second", "Second Zapper (port 1)"),
    ("controls.zapper.mode", "Visée"),
    ("controls.zapper.mode.pointer", "Pointeur système"),
    ("controls.zapper.mode.raw", "Pistolet ou souris RawInput"),
    ("controls.zapper.mode.stick_absolute", "Joystick absolu"),
    ("controls.zapper.mode.stick_relative", "Joystick relatif"),
    ("controls.zapper.mode.pointer.help", "Le pointeur de la souris (ou le doigt) vise, à travers la fenêtre."),
    ("controls.zapper.mode.raw.help", "Un pistolet ou une souris à part, distinct du pointeur système."),
    ("controls.zapper.mode.stick_absolute.help", "La position du stick est la visée : le centre au repos, le bord de la zone stick à fond."),
    ("controls.zapper.mode.stick_relative.help", "Le stick déplace un viseur, qui reste en place quand le stick revient au repos."),
    ("controls.zapper.mode.wiiremote", "Wiimote (caméra IR)"),
    ("controls.zapper.mode.wiiremote.help", "La caméra de la Wiimote voit les émetteurs IR autour de l'écran : vise l'écran. B tire, A tire hors de l'écran."),
    ("controls.zapper.mode.touch", "Écran tactile"),
    ("controls.zapper.mode.touch.help", "Touche l'écran là où tu tires : le doigt vise et tire à cet endroit. La caméra ne suit alors plus les doigts."),
    ("controls.wiimote.hold", "Wiimote seule : croix"),
    ("controls.wiimote.hold.auto", "Automatique"),
    ("controls.wiimote.hold.sideways", "Tenue à l'horizontale (manette NES)"),
    ("controls.wiimote.hold.pointing", "Pointée vers l'écran"),
    ("controls.wiimote.hold.help", "Où est le haut sur la croix d'une Wiimote sans extension. Automatique : comme imprimée tant que sa caméra voit les émetteurs (une télécommande qui sert de Zapper), tournée d'un quart sinon. Les boutons gardent leur rôle."),
    ("controls.pairing.off", "Éteindre les Wiimotes à la fermeture de Zaxnes"),
    ("controls.pairing.system.title", "Wiimotes : appairage"),
    ("controls.pairing.system.linux", "Sous Linux, appaire la Wiimote dans les réglages Bluetooth du système (appuie sur son bouton SYNC, ou maintiens 1 et 2). Zaxnes la trouve ensuite tout seul, à condition que ton utilisateur ait le droit d'ouvrir son périphérique hidraw : voir la règle udev dans la documentation."),
    ("controls.pairing.system.none", "La Wiimote n'est pas gérée sur ce système."),
    ("controls.pairing.system.macos", "Pas sur macOS : la Wiimote n'est lue directement que sous Windows et Linux. Passe par un programme qui en fait une manette."),
    ("controls.pairing.title", "Wiimotes : Bluetooth de Windows"),
    ("controls.pairing.intro", "Zaxnes appaire lui-même les Wiimotes avec le Bluetooth de Windows : pas besoin des paramètres de Windows. Une télécommande appairée avec son bouton SYNC (sous le cache des piles) est gardée : elle revient toute seule d'une pression sur un bouton."),
    ("controls.pairing.noradio", "Windows n'a pas d'adaptateur Bluetooth en état de marche."),
    ("controls.pairing.search", "Chercher une Wiimote"),
    ("controls.pairing.search.help", "Appuyez ensuite sur le bouton SYNC de la télécommande."),
    ("controls.pairing.searching", "Recherche : appuyez sur le bouton SYNC de la télécommande (ou tenez 1 et 2)..."),
    ("controls.pairing.nothing", "Aucune Wiimote n'a répondu."),
    ("controls.pairing.kept", "{0} appairée : elle reviendra toute seule."),
    ("controls.pairing.passing", "{0} connectée sans appairage : il faudra une recherche à chaque fois (préférez SYNC à 1 et 2)."),
    ("controls.pairing.failed", "{0} n'a pas pu être connectée (erreur {1})."),
    ("controls.pairing.always", "Chercher en permanence"),
    ("controls.pairing.always.help", "Les télécommandes sont reliées dès qu'on appuie sur SYNC ou qu'on tient 1 et 2, sans le bouton ci-dessus. Une recherche qui ne s'arrête jamais peut gêner les autres appareils Bluetooth (audio)."),
    ("controls.pairing.known", "Télécommandes que Windows a retenues :"),
    ("controls.pairing.known.help", "Une télécommande qui ne revient plus (appairée avec une console depuis) : oubliez-la, puis cherchez à nouveau."),
    ("controls.passthrough.title", "Wiimotes : adaptateur Bluetooth dédié"),
    ("controls.passthrough.intro", "Un adaptateur Bluetooth donné à Zaxnes seul, comme le passthrough de Dolphin : les télécommandes appairées avec lui se reconnectent d'une pression sur un bouton, sans le Bluetooth de Windows. L'adaptateur n'est plus un adaptateur Bluetooth pour Windows tant qu'il a le pilote WinUSB : ne choisissez jamais celui que vos autres appareils utilisent."),
    ("controls.passthrough.adapter", "Adaptateur"),
    ("controls.passthrough.adapter.none", "Aucun"),
    ("controls.passthrough.adapter.absent", "{0} (non branché)"),
    ("controls.passthrough.refresh", "Chercher à nouveau"),
    ("controls.passthrough.driver.unknown", "pilote inconnu"),
    ("controls.passthrough.driver.ready", "Pilote WinUSB : prêt."),
    ("controls.passthrough.driver.restore", "Le rendre à Windows"),
    ("controls.passthrough.driver.needed", "Cet adaptateur a le pilote Bluetooth de Windows. Zaxnes peut lui mettre le pilote WinUSB de Windows (droits administrateur demandés) ; Windows ne s'en sert alors plus pour le Bluetooth tant que vous ne le lui rendez pas."),
    ("controls.passthrough.driver.libusbk", "Cet adaptateur a le pilote libusbK, comme le guide de Dolphin le règle : Dolphin peut s'en servir, Zaxnes pas encore. Zaxnes peut lui mettre à la place le pilote WinUSB de Windows (droits administrateur demandés) ; il n'est pas confirmé que Dolphin le prenne encore avec WinUSB."),
    ("controls.passthrough.driver", "Pilote"),
    ("controls.passthrough.driver.install", "Installer le pilote WinUSB"),
    ("controls.passthrough.driver.running", "En attente de Windows..."),
    ("controls.passthrough.enabled", "Utiliser cet adaptateur pour les Wiimotes"),
    ("controls.passthrough.retry", "Réessayer"),
    ("controls.passthrough.failed", "L'adaptateur ne répond plus : {0}"),
    ("controls.passthrough.up", "Adaptateur {0}, télécommandes connectées : {1}"),
    ("controls.passthrough.starting", "L'adaptateur démarre..."),
    ("controls.passthrough.sync", "SYNC"),
    ("controls.passthrough.sync.help", "puis appuyez sur le bouton rouge SYNC de la télécommande, sous le cache des piles."),
    ("controls.passthrough.paired", "Télécommandes appairées :"),
    ("controls.passthrough.connected", "connectée"),
    ("controls.passthrough.forget", "Oublier"),
    ("controls.passthrough.dolphin", "Dolphin.ini"),
    ("controls.passthrough.dolphin.find", "Utiliser celui trouvé"),
    ("controls.passthrough.dolphin.missing", "Ce fichier n'existe pas."),
    ("controls.passthrough.dolphin.help", "Facultatif : le fichier de configuration de Dolphin. Les appairages y sont alors lus et écrits, pour qu'une télécommande appairée dans un programme marche dans l'autre avec le même adaptateur. Fermez Dolphin pendant que Zaxnes utilise l'adaptateur."),
    ("controls.zapper.ir.layout", "Émetteurs IR"),
    ("controls.zapper.ir.square", "Carré (deux barres, dessus et dessous)"),
    ("controls.zapper.ir.square.help", "Quatre émetteurs aux coins d'un rectangle : deux barres, une au-dessus et une en dessous de l'écran (la disposition d'OpenFIRE)."),
    ("controls.zapper.ir.diamond", "Losange (milieu de chaque bord)"),
    ("controls.zapper.ir.diamond.help", "Quatre émetteurs au milieu des bords de l'écran."),
    ("controls.zapper.ir.bar", "Une barre de capteur"),
    ("controls.zapper.ir.bar.help", "Une barre Wii : la visée n'est exacte que là où elle a été calibrée."),
    ("controls.zapper.ir.guide", "Où placer les émetteurs"),
    ("controls.zapper.ir.guide.square", "Deux émetteurs au-dessus de l'écran et deux en dessous, sur les repères : à un tiers de chaque côté. Deux barres de capteur conviennent aussi, centrées dessus et dessous."),
    ("controls.zapper.ir.guide.diamond", "Un émetteur au milieu de chaque bord de l'écran, sur les repères."),
    ("controls.zapper.ir.guide.bar", "Une barre de capteur centrée au-dessus de l'écran (ou en dessous)."),
    ("controls.zapper.ir.guide.note", "Quelques centimètres d'écart ne gênent pas : la calibration les rattrape."),
    ("controls.zapper.ir.bar.hint", "Deux émetteurs ou moins sont vus : avec une simple barre de capteur, choisissez « Une barre de capteur » ci-dessus."),
    ("controls.zapper.ir.sensitivity", "Sensibilité de la caméra"),
    ("controls.zapper.ir.smoothing", "Stabiliser la visée"),
    ("controls.zapper.ir.level", "Niveau {0}"),
    ("controls.zapper.ir.seen", "Émetteurs vus : {0} sur 4"),
    ("controls.zapper.ir.none", "La Wiimote n'est pas là, ou sa caméra ne voit encore rien."),
    ("controls.zapper.ir.calibrate.note", "Vise chaque coin de l'écran et appuie sur la gâchette (B)."),
    ("controls.zapper.gunmote", "Importer depuis Gunmote..."),
    ("controls.zapper.gunmote.help", "Sa disposition des émetteurs et sa calibration (settings.json et CalibrationData.json dans le dossier de Gunmote)."),
    ("controls.zapper.gunmote.title", "Dossier de Gunmote"),
    ("controls.zapper.gunmote.nothing", "Rien à importer dans ce dossier."),
    ("controls.zapper.gunmote.done", "Importé : {0}."),
    ("controls.zapper.gunmote.done_calibrated", "Importé : {0}, avec sa calibration."),
    ("notice.aim.remote", "caméra de {0}"),
    ("controls.zapper.pad", "Manette"),
    ("controls.zapper.pad.player", "Le pad du joueur {0}"),
    ("controls.zapper.pad.player_now", "Le pad du joueur {0} ({1})"),
    ("controls.zapper.pad.missing", "Cette manette n'est pas branchée : la souris vise en attendant."),
    ("controls.zapper.axis", "Axe {0}"),
    ("controls.zapper.axis.named", "Axe {0} \u{b7} {1}"),
    ("controls.zapper.axis.left_x", "stick gauche X"),
    ("controls.zapper.axis.left_y", "stick gauche Y"),
    ("controls.zapper.axis.right_x", "stick droit X"),
    ("controls.zapper.axis.right_y", "stick droit Y"),
    ("controls.zapper.axis.left_trigger", "gâchette gauche (L2)"),
    ("controls.zapper.axis.right_trigger", "gâchette droite (R2)"),
    ("controls.zapper.axis.horizontal", "Axe horizontal"),
    ("controls.zapper.axis.vertical", "Axe vertical"),
    ("controls.zapper.axis.invert", "Inverser"),
    ("controls.zapper.detect", "Détecter : pousse vers la droite, puis vers le bas"),
    ("controls.zapper.detect.right", "Pousse le stick vers la droite..."),
    ("controls.zapper.detect.release", "Relâche le stick..."),
    ("controls.zapper.detect.down", "Pousse le stick vers le bas..."),
    ("controls.zapper.detect.done", "Les deux axes sont trouvés."),
    ("controls.zapper.dead_zone", "Zone morte"),
    ("controls.zapper.speed", "Vitesse du viseur"),
    ("controls.zapper.zone", "Zone de visée"),
    ("controls.zapper.zone.visible", "Image visible sans overscan"),
    ("controls.zapper.zone.picture", "Image entière 256x240"),
    ("controls.zapper.zone.window", "Toute la fenêtre"),
    ("controls.zapper.zone.visible.help", "La course complète couvre la partie affichée de l'image du jeu, quels que soient la caméra, le zoom ou l'écran large."),
    ("controls.zapper.zone.picture.help", "La course complète couvre toute l'image du jeu, bords coupés par l'overscan compris."),
    ("controls.zapper.zone.window.help", "La course complète couvre la fenêtre ; la visée passe alors par la caméra 3D, comme la souris."),
    ("controls.zapper.zone.gun", "La zone vaut pour une souris qui déplace un viseur. Un pistolet qui rapporte un point de l'écran vise toujours l'écran."),
    ("controls.zapper.crosshair", "Image du viseur"),
    ("controls.zapper.crosshair.default", "Croix intégrée"),
    ("controls.zapper.crosshair.player", "Couleur du joueur (player1.png, player2.png)"),
    ("controls.zapper.crosshair.title", "Choisir un viseur"),
    ("controls.zapper.crosshair.help", "Les fichiers PNG de {0} (512 pixels au plus, transparence gardée)."),
    ("controls.zapper.crosshair.none", "Aucune image dans le dossier : mettez-y des fichiers PNG, puis cherchez à nouveau."),
    ("controls.zapper.crosshair.refresh", "Chercher à nouveau"),
    ("controls.zapper.crosshair.close", "Fermer"),
    ("controls.zapper.reach", "Lumière vue autour de la visée (pixels)"),
    ("controls.zapper.reach.help", "La lentille d'un vrai Zapper voit une zone de l'écran, pas un point : le pistolet voit la lumière à ce nombre de pixels autour de sa visée. 0 est le pixel exact sous le viseur (le plus strict) ; 4 est la valeur par défaut."),
    ("controls.zapper.sight", "Afficher le viseur"),
    ("controls.zapper.sight.pointer", "Le pointeur système est le viseur. En plein écran avec le pointeur caché (Options, Affichage), ce viseur est dessiné à sa place ; sans lui, le pointeur s'affiche."),
    ("controls.zapper.raw.device", "Périphérique"),
    ("controls.zapper.raw.all", "Tous les pistolets et souris"),
    ("controls.zapper.raw.none", "Aucun périphérique RawInput trouvé (Windows seulement)."),
    ("controls.zapper.raw.kind.all", "Toutes les souris ensemble déplacent le viseur par pas : rien à calibrer. Choisir un appareil précis pour viser avec un pistolet."),
    ("controls.zapper.raw.kind.point", "Cet appareil donne un point de l'écran, comme un pistolet : le viseur va là où il pointe."),
    ("controls.zapper.raw.kind.steps", "Cet appareil se déplace par pas, comme une souris : il pousse le viseur, rien à calibrer. La zone de visée ci-dessous dit ce que couvre sa course."),
    ("controls.zapper.raw.kind.unknown", "Bouger l'appareil ou appuyer sur un de ses boutons : ce qu'il est (pistolet ou souris) s'affiche ici."),
    ("controls.zapper.calibrate.how", "La calibration ne sert qu'à un pistolet, une fois, si son viseur tombe à côté de là où il pointe : viser chaque coin de l'écran à tour de rôle et appuyer sur la détente. Sans elle, le point donné par le pistolet est pris tel quel."),
    ("controls.zapper.gun_area", "Ce que couvre le pistolet"),
    ("controls.zapper.gun_area.screen", "Tout l'écran"),
    ("controls.zapper.gun_area.centred-4-3", "Une zone 4/3 centrée"),
    ("controls.zapper.gun_area.help", "Comme réglé dans l'outil du pistolet (le mode 4:3 d'un GUN4IR, par exemple). Un pistolet réglé là vise juste tout de suite : la calibration ci-dessous est facultative."),
    ("controls.barcode", "Lecteur de codes-barres"),
    ("controls.keyboard", "Clavier et cassette"),
    ("controls.keyboard.intro", "Family BASIC et Playbox BASIC se tapent sur le clavier Famicom, et sauvent les programmes sur cassette (le Data Recorder) ; les cartouches des ordinateurs d'apprentissage Subor sur le clavier Subor, certaines avec sa souris. Excitebike, Wrecking Crew, Mach Rider et Lode Runner sauvent aussi sur cassette les niveaux créés dans leur éditeur."),
    ("controls.keyboard.typing", "Le clavier du PC tape sur le clavier du jeu (Arrêt défil.)"),
    ("controls.keyboard.typing.detail", "Pendant la frappe, le clavier ne joue aucun joueur et ne lance aucun raccourci. Les lettres suivent ce qu'imprime la touche ; GRPH = Alt gauche, KANA = Alt droit, STOP = Pause ou Fin, CLR HOME = Origine, DEL = Retour arrière, les symboles JIS à droite de P, L et 0."),
    ("controls.keyboard.typing.subor", "Le clavier Subor est un clavier de PC : chaque touche est la sienne (les lettres comme elles s'impriment, le pavé numérique, F1 à F12)."),
    ("controls.keyboard.typing.pc", "Ce clavier est disposé comme celui d'un PC : chaque touche tape la sienne (les lettres comme elles s'impriment, le pavé numérique, F1 à F12)."),
    ("controls.keyboard.um6578_mouse", "La souris PS/2 de la console est celle du PC, réglée dans l'onglet Souris comme la souris Super NES."),
    ("controls.keyboard.subor_mouse", "La souris Subor se règle dans l'onglet Souris, comme la souris Super NES."),
    ("controls.keyboard.no_keyboard", "Le jeu en cours n'a pas de clavier."),
    ("controls.keyboard.tape", "Data Recorder"),
    ("controls.keyboard.no_recorder", "Le jeu en cours ne sauve rien sur cassette."),
    ("controls.keyboard.stopped", "À l'arrêt."),
    ("controls.keyboard.recording", "Enregistrement : {0}"),
    ("controls.keyboard.playing", "Lecture : {0} / {1}"),
    ("controls.keyboard.record", "Enregistrer"),
    ("controls.keyboard.stop", "Arrêter"),
    ("controls.keyboard.play", "Lire une cassette (la plus récente en haut) :"),
    ("controls.keyboard.no_tapes", "Aucune cassette : enregistrez-en une, ou mettez un fichier de cassette (format de MesenCE) dans le dossier."),
    ("controls.keyboard.saved", "Cassette enregistrée : {0}"),
    ("controls.keyboard.folder", "Ouvrir le dossier des cassettes"),
    ("keyboard.typing_on", "Clavier Famicom : frappe (Arrêt défil. pour jouer)"),
    ("keyboard.typing_off", "Clavier Famicom : coupé, le clavier joue (Arrêt défil. pour taper)"),
    ("keyboard.no_recorder", "Le jeu en cours n'a pas de Data Recorder."),
    ("controls.barcode.intro", "Les jeux Datach de Bandai (Dragon Ball Z, SD Gundam Wars, Ultraman Club, Yu Yu Hakusho, J.League, Battle Rush, Crayon Shin-chan) et Barcode World lisent des cartes : le jeu prend les chiffres sous les barres. Yu Yu Hakusho et Barcode World acceptent le code-barres de n'importe quel produit."),
    ("controls.barcode.source", "Le code vient de"),
    ("controls.barcode.typed", "La saisie (fenêtre du lecteur : clavier, pavé, code aléatoire, cartes connues)"),
    ("controls.barcode.camera", "Une caméra"),
    ("controls.barcode.camera.unavailable", "Cette version de Zaxnes n'a pas la caméra."),
    ("controls.barcode.camera.refresh", "Actualiser"),
    ("controls.barcode.camera.error", "Pas de liste des caméras : {0}"),
    ("controls.barcode.camera.none", "Aucune caméra trouvée."),
    ("controls.barcode.camera.hint", "La fenêtre du lecteur (Ctrl+B) montre ce que voit la caméra ; une carte lue est passée au jeu. Tenez la carte à 15 ou 25 cm, bien éclairée."),
    ("controls.barcode.open", "Ouvrir le lecteur (Ctrl+B)"),
    ("controls.barcode.game", "Ce jeu lit des cartes."),
    ("controls.zapper.calibrate", "Calibrer (viser les 4 coins)"),
    ("controls.zapper.calibrate.choose", "Choisis d'abord un périphérique précis."),
    ("controls.zapper.calibrated", "calibré"),
    ("controls.zapper.not_calibrated", "non calibré"),
    ("controls.zapper.calibration.forget", "Oublier"),
    ("controls.zapper.gun_note", "Un pistolet absolu vise toujours l'écran : sa calibration dit où sont les quatre coins."),
    ("controls.zapper.calibration.aim", "Vise le coin {0} et tire ({1}/4)."),
    ("controls.zapper.calibration.pull", "Le pistolet rapporte une position : tire sur le coin."),
    ("controls.zapper.calibration.no_emitters", "La caméra ne suit encore aucun émetteur : vise le milieu de l'écran pour qu'elle voie les quatre une fois. Ensuite, un seul en vue suffit."),
    ("controls.zapper.calibration.ir_legend", "Points : ce que voit la caméra. Cercles : où sont les quatre émetteurs, hors du cadre blanc quand elle ne les voit pas."),
    ("controls.zapper.calibrate.targets", "Calibrer (viser les 4 cibles)"),
    ("controls.zapper.calibrate.margin", "Marge des cibles"),
    ("controls.zapper.calibrate.margin.help", "À quelle distance du bord de l'écran entier (pas de la fenêtre) se placent les quatre cibles de calibration. Une marge plus grande garde plus d'émetteurs en vue de la caméra ; 0 % vise les coins mêmes de l'écran. La visée couvre toujours tout l'écran."),
    ("controls.zapper.calibration.aim_target", "Vise la cible {0} et tire ({1}/4)."),
    ("controls.zapper.calibration.full_screen", "Les cibles sont placées dans l'écran entier et cette fenêtre ne les montre pas toutes : mets Zaxnes en plein écran (Alt+Entrée)."),
    ("controls.zapper.calibration.no_point", "Ce périphérique ne rapporte pas encore de point de l'écran (bouge-le ; une simple souris ne se calibre pas)."),
    ("controls.zapper.calibration.failed", "Ces quatre coins n'entourent rien : recommence. Échap : abandonner."),
    ("controls.zapper.calibration.leave", "Échap, ou View + Menu sur une manette : abandonner."),
    ("controls.zapper.corner.top_left", "haut gauche"),
    ("controls.zapper.corner.top_right", "haut droit"),
    ("controls.zapper.corner.bottom_right", "bas droit"),
    ("controls.zapper.corner.bottom_left", "bas gauche"),
    ("controls.zapper.actions", "Actions"),
    ("controls.zapper.action", "Action"),
    ("controls.zapper.triggers", "Déclenchée par (deux au plus)"),
    ("controls.zapper.hyper_shot", "Bandai Hyper Shot dans le jeu qui en demande un"),
    ("controls.zapper.hyper_shot.help", "Space Shadow se joue avec ce pistolet, qui a ses propres boutons en plus de la gâchette : ils se règlent dans le tableau ci-dessous. La manette et les touches du joueur 1 les pressent aussi. Décoché, le jeu reçoit un Zapper ordinaire."),
    ("controls.zapper.action.grenade", "Hyper Shot : grenade (B)"),
    ("controls.zapper.action.start", "Hyper Shot : Start"),
    ("controls.zapper.action.select", "Hyper Shot : Select"),
    ("controls.zapper.action.up", "Hyper Shot : haut"),
    ("controls.zapper.action.down", "Hyper Shot : bas"),
    ("controls.zapper.action.left", "Hyper Shot : gauche"),
    ("controls.zapper.action.right", "Hyper Shot : droite"),
    ("controls.zapper.paddle", "Raquette Arkanoid"),
    ("controls.zapper.mouse", "Souris SNES"),
    ("controls.zapper.mat", "Tapis"),
    ("controls.zapper.runner", "Hyper Shot Konami"),
    ("controls.paddle.source.triggers.help", "R2 du joueur 1 tourne la molette dans un sens et L2 dans l'autre, d'autant plus vite qu'elles sont enfoncées. Dans les jeux à paddle, les raccourcis sur L2 et R2 passent à Hotkey + gâchette (Guide + L2, Guide + R2)."),
    ("controls.paddle.source.axis", "Axe d'une manette ou d'un joystick"),
    ("controls.paddle.source.axis.help", "La position de l'axe est celle de la molette : un stick, ou un capteur rotatif vu comme un joystick à un axe."),
    ("controls.paddle.source.raw", "Souris (RawInput)"),
    ("controls.paddle.source.raw.help", "Le déplacement à droite ou à gauche de la souris choisie tourne la molette."),
    ("controls.paddle.device", "Périphérique"),
    ("controls.paddle.device.player_one", "Manette du joueur 1 ({0})"),
    ("controls.paddle.axis", "Axe"),
    ("controls.paddle.invert", "Inversé"),
    ("controls.paddle.knob_now", "Molette actuelle"),
    ("controls.paddle.raw_speed", "Vitesse"),
    ("controls.paddle.button", "Bouton du paddle"),
    ("controls.paddle.button.default", "Sans rien d'assigné : A de la manette du joueur 1 (et le bouton gauche de la souris choisie) l'appuient."),
    ("controls.paddle.source", "Molette"),
    ("controls.paddle.source.triggers", "Gâchettes de la manette (L2 / R2)"),
    ("controls.paddle.speed", "Vitesse"),
    ("controls.paddle.speed.help", "Combien de fois la molette parcourt toute sa course en une seconde, gâchette enfoncée à fond."),
    ("controls.shortcuts.badge.paddle", "{0} dans les jeux à paddle"),
    ("controls.tablet", "Tablette Oeka Kids"),
    ("controls.tablet.intro", "La tablette à dessin de Bandai (Oeka Kids : Anpanman to Oekaki Shiyou, Anpanman no Hiragana Daisuki) : le stylet suit le pointeur sur l'image, il touche la tablette sous les 48 premières lignes de l'image, son bouton est le bouton gauche de la souris (comme dans MesenCE)."),
    ("controls.tablet.game_uses", "Le jeu en cours est fait pour elle."),
    ("controls.tablet.plugged", "La brancher dans les jeux faits pour elle"),
    ("controls.zapper.boxes", "Autres manettes"),
    ("controls.boxes.intro", "Des manettes que certains jeux japonais branchent sur le port d'extension du Famicom, à côté des manettes. Un bouton sans rien d'assigné a la valeur par défaut affichée en gris."),
    ("controls.boxes.game_uses", "Le jeu en cours est fait pour celle-ci."),
    ("controls.box.party_tap", "Party Tap"),
    ("controls.box.party_tap.intro", "Les six boutons de quiz de Yonezawa, un par joueur (Gimmi a Break, Project Q, Casino Derby, The Gorilla Man)."),
    ("controls.box.boxing", "Exciting Boxing"),
    ("controls.box.boxing.intro", "Le punching-ball gonflable de Konami et ses huit capteurs (Exciting Boxing)."),
    ("controls.box.mahjong", "Jissen Mahjong"),
    ("controls.box.mahjong.intro", "La manette de mahjong de Capcom : les quatorze tuiles, les annonces, Select et Start (Ide Yousuke Meijin no Jissen Mahjong)."),
    ("controls.box.party_tap.0", "Bouton 1"),
    ("controls.box.party_tap.1", "Bouton 2"),
    ("controls.box.party_tap.2", "Bouton 3"),
    ("controls.box.party_tap.3", "Bouton 4"),
    ("controls.box.party_tap.4", "Bouton 5"),
    ("controls.box.party_tap.5", "Bouton 6"),
    ("controls.box.boxing.0", "Crochet gauche"),
    ("controls.box.boxing.1", "Pas à droite"),
    ("controls.box.boxing.2", "Pas à gauche"),
    ("controls.box.boxing.3", "Crochet droit"),
    ("controls.box.boxing.4", "Direct gauche"),
    ("controls.box.boxing.5", "Corps"),
    ("controls.box.boxing.6", "Direct droit"),
    ("controls.box.boxing.7", "Droit"),
    ("controls.box.mahjong.0", "Tuile A"),
    ("controls.box.mahjong.1", "Tuile B"),
    ("controls.box.mahjong.2", "Tuile C"),
    ("controls.box.mahjong.3", "Tuile D"),
    ("controls.box.mahjong.4", "Tuile E"),
    ("controls.box.mahjong.5", "Tuile F"),
    ("controls.box.mahjong.6", "Tuile G"),
    ("controls.box.mahjong.7", "Tuile H"),
    ("controls.box.mahjong.8", "Tuile I"),
    ("controls.box.mahjong.9", "Tuile J"),
    ("controls.box.mahjong.10", "Tuile K"),
    ("controls.box.mahjong.11", "Tuile L"),
    ("controls.box.mahjong.12", "Tuile M"),
    ("controls.box.mahjong.13", "Tuile N"),
    ("controls.box.mahjong.14", "Select"),
    ("controls.box.mahjong.15", "Start"),
    ("controls.box.mahjong.16", "Kan"),
    ("controls.box.mahjong.17", "Pon"),
    ("controls.box.mahjong.18", "Chii"),
    ("controls.box.mahjong.19", "Riichi"),
    ("controls.box.mahjong.20", "Ron"),
    ("controls.box.network", "Manette réseau"),
    ("controls.box.network.intro", "La manette du Famicom Network System (HVC-051) : son pavé, pour les cartouches réseau (JRA-PAT, Super Mario Club...). Sa croix et ses boutons sont ceux du joueur 1."),
    ("controls.box.network.0", "Touche 0"),
    ("controls.box.network.1", "Touche 1"),
    ("controls.box.network.2", "Touche 2"),
    ("controls.box.network.3", "Touche 3"),
    ("controls.box.network.4", "Touche 4"),
    ("controls.box.network.5", "Touche 5"),
    ("controls.box.network.6", "Touche 6"),
    ("controls.box.network.7", "Touche 7"),
    ("controls.box.network.8", "Touche 8"),
    ("controls.box.network.9", "Touche 9"),
    ("controls.box.network.10", "Touche *"),
    ("controls.box.network.11", "Touche #"),
    ("controls.box.network.12", "Touche ."),
    ("controls.box.network.13", "Touche C"),
    ("controls.box.network.14", "Fin de communication"),
    ("controls.pachinko", "Manette pachinko"),
    ("controls.pachinko.intro", "La manette pachinko de Coconuts (Pachinko Daisakusen, Pachio-kun 4 et 5) : une manette avec un levier qui lance les billes. Ses boutons sont ceux de la manette du joueur 1 ; son levier se règle ici."),
    ("controls.pachinko.game_uses", "Le jeu en cours est fait pour elle."),
    ("controls.pachinko.abl", "La manette d'ABL Pinball (un jeu TV sur famiclone VT03) se règle ici aussi : son lanceur est ce levier, ses flippers sont Gauche ou B et Droite ou A de la manette du joueur 1, son coup sur la table Haut ou Bas, avec Start et Select."),
    ("controls.pachinko.abl_game", "Le jeu en cours est ABL Pinball : le levier tire son lanceur."),
    ("controls.pachinko.plugged", "La brancher dans les jeux faits pour elle"),
    ("controls.pachinko.lever", "Levier"),
    ("controls.pachinko.lever.trigger", "Gâchette droite"),
    ("controls.pachinko.lever.trigger.help", "La gâchette droite du joueur 1, selon sa profondeur ; le bouton du paddle ci-dessus le tire à fond. Dans ces jeux, un raccourci sur la gâchette passe à Hotkey + gâchette."),
    ("controls.pachinko.lever.knob", "Molette du paddle"),
    ("controls.pachinko.lever.knob.help", "La position de la molette du paddle, réglée ci-dessus (capteur rotatif, souris, stick) : un bout est le levier au repos, l'autre tiré à fond."),
    ("controls.shortcuts.badge.pachinko", "{0} dans les jeux à pachinko"),
    ("controls.runner.intro", "Le Hyper Shot de Konami : un bouton Courir et un bouton Sauter pour chacun des deux joueurs, pour Hyper Olympic et Hyper Sports. Start, Select et la croix restent sur les manettes."),
    ("controls.runner.game_uses", "Le jeu en cours est fait pour lui."),
    ("controls.runner.game_ignores", "Le jeu en cours n'est pas fait pour lui."),
    ("controls.runner.plugged", "Le brancher dans les jeux faits pour lui"),
    ("controls.runner.run1", "Joueur 1 Courir"),
    ("controls.runner.jump1", "Joueur 1 Sauter"),
    ("controls.runner.run2", "Joueur 2 Courir"),
    ("controls.runner.jump2", "Joueur 2 Sauter"),
    ("controls.runner.default_b", "B du joueur {0} (sans rien d'assigné : ce B va alors au seul Hyper Shot)"),
    ("controls.runner.default_a", "A du joueur {0} (sans rien d'assigné : ce A va alors au seul Hyper Shot)"),
    ("controls.paddle.intro", "Le paddle Arkanoid (Vaus) : une molette et un bouton. Branché tout seul pour les jeux qui en prennent un (Arkanoid, Arkanoid II, Chase H.Q.)."),
    ("controls.mouse.intro", "La souris Super NES, pour les quelques jeux et homebrews qui en lisent une : le pointeur du système la déplace, ou une souris RawInput à elle. Ses deux boutons sont les boutons gauche et droit de cette souris."),
    ("controls.mouse.source", "Déplacée par"),
    ("controls.mouse.speed", "Vitesse"),
    ("controls.mat.intro", "Le Power Pad et le Family Trainer : douze boutons, chacun sur une touche ou un bouton de manette. Le côté du tapis vient de la base de jeux (côté B pour un jeu qu'elle ne connaît pas)."),
    ("controls.mat.button", "Bouton {0}"),
    ("controls.zapper.action.trigger", "Gâchette"),
    ("controls.zapper.action.offscreen", "Tir hors écran"),
    ("controls.zapper.no_trigger", "rien"),
    ("controls.zapper.add_trigger", "Ajouter"),
    ("controls.zapper.actions.reset", "Déclencheurs par défaut de ce mode"),
    ("controls.zapper.test", "Tester en plein écran"),
    ("controls.zapper.test.help", "L'image cadrée, le viseur, un point par tir. Échap ou View + Menu pour quitter."),
    ("controls.zapper.feedback", "Retours vers le pistolet (étape 2)"),
    ("controls.zapper.feedback.recoil", "Recul à chaque tir"),
    ("controls.zapper.feedback.hotr", "Sortie Hook Of The Reaper"),
    ("controls.test.on", "OUI"),
    ("controls.test.off", "non"),
    ("controls.test.outside", "hors de l'image"),
    ("controls.test.through_camera", "à travers la caméra"),
    ("controls.test.strip", "Gâchette : {0}    Hors écran : {1}    Stick : {2}    Pixel NES visé : {3}    Tirs : {4}"),
    ("controls.test.leave", "Échap, ou View + Menu sur une manette : quitter."),
    ("controls.shortcuts.hotkey", "Bouton Hotkey des manettes"),
    ("controls.shortcuts.rule.title", "La règle (sans réglage)"),
    ("controls.shortcuts.rule", "Dans un jeu dont l'accessoire prend le contrôle d'un raccourci manette, ce raccourci passe sur Hotkey + contrôle, dans ce jeu seulement. Tant qu'un raccourci est déplacé, le menu console s'ouvre sur un double appui de Guide : un appui simple ne sert que de Hotkey."),
    ("controls.shortcuts.menu.press", "En ce moment : Guide ouvre le menu console tout de suite."),
    ("controls.shortcuts.menu.release", "En ce moment : le menu console s'ouvre quand Guide, appuyé seul, est relâché (Guide + contrôle est une combinaison)."),
    ("controls.guide_again", "Appuie encore sur Guide pour ouvrir le menu"),
    ("controls.shortcuts.menu.double", "En ce moment : un raccourci est déplacé dans ce jeu, Guide seul affiche un avis, un second appui dans les deux secondes ouvre le menu console."),
    ("controls.shortcuts.column", "Colonne manette"),
    ("controls.shortcuts.search", "Chercher un raccourci, une touche, un bouton"),
    ("controls.shortcuts.reset_layout", "Disposition RetroArch par défaut"),
    ("controls.shortcuts.reset_layout.help", "Tous les raccourcis clavier reviennent aux touches RetroArch, et les raccourcis manette du type affiché à leurs défauts. Les boutons NES ne bougent pas."),
    ("controls.shortcuts.nothing_found", "Aucun raccourci ne répond à cette recherche."),
    ("controls.shortcuts.shortcut", "Raccourci"),
    ("controls.shortcuts.keyboard", "Clavier"),
    ("controls.shortcuts.pad", "Manette"),
    ("controls.shortcuts.held", "(maintenu)"),
    ("controls.shortcuts.fixed", "(fixe)"),
    ("controls.shortcuts.badge.game", "{0} dans ce jeu"),
    ("controls.shortcuts.badge.zapper", "{0} dans les jeux à Zapper"),
    ("controls.shortcuts.badge.microphone", "{0} dans les jeux à micro"),
    ("controls.handheld.on", "Oui"),
    ("controls.handheld.off", "Non"),
    ("controls.handheld.capture.press", "Appuie sur une touche... ({0} s)"),
    ("controls.handheld.hint.open", "Ouvrir"),
    ("controls.handheld.hint.order", "Monter / descendre"),
    ("controls.handheld.hint.copy", "Copier"),
    ("controls.handheld.window", "Fenêtre Contrôles du bureau..."),
    ("controls.handheld.window.help", "Ouvre la fenêtre Contrôles de la barre de menus : les touches du clavier, le test d'un périphérique, la recherche d'un raccourci."),
    ("controls.handheld.pad_type", "Type de manette"),
    ("controls.handheld.scope.help", "Tous les pads du type, ou un pad branché : ce qui est changé pour un pad est son exception."),
    ("controls.handheld.type_only", "Appartient au type : à régler pour tous les pads d'un type qui a un mappage."),
    ("controls.handheld.copy.help", "Gauche et Droite choisissent le type ; A copie ses huit boutons NES et son réglage du stick gauche."),
    ("controls.handheld.calibration.forget", "Oublier la calibration"),
    ("controls.handheld.detect", "Détecter les axes"),
    ("controls.handheld.detect.help", "A, puis pousse le stick vers la droite, puis vers le bas. La valeur est le stick tel qu'il est lu maintenant."),
    ("controls.handheld.add_trigger", "{0} : ajouter"),
    ("controls.handheld.other_accessories", "Autres accessoires"),
    ("controls.handheld.trigger.help", "Deux déclencheurs au plus par action : une commande du pad, une touche, un bouton de pistolet."),
    ("controls.handheld.test.help", "L'image cadrée, le viseur, un point par tir. Menu, ou View + Menu sur un pad, pour quitter."),
    ("controls.handheld.column.help", "Le type de manette, ou le pad branché, dont les raccourcis sont montrés et changés."),
    ("controls.handheld.keyboard", "Clavier : {0}."),
    ("controls.handheld.fixed.help", "Ce bouton est fixe."),
    ("controls.handheld.moved", "(déplacé)"),
    ("controls.handheld.driver", "Port {0} piloté par"),
    ("controls.handheld.driver.help", "A ouvre {0}, où cela se règle."),
    ("controls.handheld.why.help", "Ce que dit chacune des cinq sources pour chaque port, la plus forte d'abord."),
    ("controls.handheld.reset.nothing", "Rien n'a été choisi pour ce jeu : tout est automatique."),
    ("controls.raw.ps2", "Souris ou pavé tactile (PS/2)"),
    ("controls.raw.numbered", "Souris RawInput {0}"),
    ("controls.raw.unnamed", "Souris RawInput"),
    ("cmd.ui.show_assignments", "Visualiser les assignations…"),
    ("cmd.ui.show_console_assignments", "Visualiser côté console…"),
    ("assign.title", "Visualiser les assignations"),
    ("assign.for_game", "Calculées pour : {0}"),
    ("assign.global", "Assignations globales (aucun jeu lancé)"),
    ("assign.tab.keyboard", "Clavier"),
    ("assign.tab.mouse", "Souris"),
    ("assign.tab.player", "{0} · joueur {1}"),
    ("assign.show_layer", "Mettre en avant la couche {0}"),
    ("assign.free", "libre"),
    ("assign.legend", "Bleu : assigné · vif : pressé maintenant · cyan : changé par ce jeu · en couleur : avec le modificateur de la même couleur"),
    ("assign.layer_button", "Couche {0} (maintenir)"),
    ("assign.layer_button_any", "Couche {0} (maintenir, sur n'importe quelle manette)"),
    ("assign.snes_mouse.left", "Souris Super NES : bouton gauche"),
    ("assign.snes_mouse.right", "Souris Super NES : bouton droit"),
    ("assign.from.left_stick", "{0} > {1} > Stick gauche joue la croix"),
    ("assign.from.file", "le fichier de configuration (pas dans cette fenêtre)"),
    ("assign.file_only", "Réglé dans le fichier de configuration uniquement"),
    ("assign.other_controls", "Autres contrôles de cette manette"),
    ("assign.fixed.aim_missing", "Le Zapper vise avec le pointeur : l'appareil choisi est absent. Ce sont les gâchettes du mode pointeur, réglables en passant le Zapper en mode pointeur."),
    ("assign.fixed.builtin", "Intégré : le programme le fait de lui-même, aucun réglage ne le définit."),
    ("assign.from.fixed", "intégré"),
    ("assign.from.aim_missing", "mode pointeur, tant que l'appareil de visée est absent"),
    ("assign.select_start_menu", "Select + Start (appui bref) : menu du jeu"),
    ("assign.robot_camera", "Caméra sur R.O.B. et retour"),
    ("assign.wii_aim", "Sa caméra vise le Zapper"),
    ("assign.slow_motion", "Ralenti (maintenir)"),
    ("assign.camera_drag", "Glisser : tourner la caméra"),
    ("assign.camera_wheel", "Zoom de la caméra"),
    ("assign.mouse.wheel", "Molette"),
    ("assign.device_notes", "Tout l'appareil"),
    ("assign.by_default", "{0} (par défaut)"),
    ("assign.part.aim", "Visée"),
    ("assign.part.lever", "Levier"),
    ("assign.part.lever_full", "Levier tiré à fond"),
    ("assign.part.knob", "Molette"),
    ("assign.part.paddle_button", "Bouton"),
    ("assign.part.pen", "Stylet"),
    ("assign.part.pen_touch", "Stylet qui touche"),
    ("assign.console.legend", "Chaque périphérique de la console, avec les contrôles réels qui l'actionnent. Une ligne sous le pointeur dit où elle se règle ; un clic y mène."),
    ("assign.battery", "Batterie"),
    ("assign.side.devices", "Mes périphériques"),
    ("assign.side.devices.hint", "ce que fait chacune de mes touches"),
    ("assign.side.console", "Côté console"),
    ("assign.side.console.hint", "ce qui pilote chaque périphérique de la console"),
    ("assign.console.pad", "Manette NES {0}"),
    ("assign.console.pad_off", "{0} (port pris)"),
    ("assign.console.port_taken", "Le port de ce joueur tient un accessoire dans ce jeu : ces boutons n'atteignent pas le jeu."),
    ("assign.console.robot", "R.O.B."),
    ("assign.console.emulator", "Émulateur"),
    ("controls.devices.kept_type", "{0} (réglages : {1})"),
    ("assign.on_robot", "{0} (vue de R.O.B.)"),
    ("assign.on_picture", "{0} (tire l'image)"),
    ("assign.fixed.console", "Bouton fixe de la console, le même sur toutes les manettes : aucun réglage ne le définit."),
    ("assign.from.console", "bouton fixe de la console"),
    ("assign.fixed.select_start", "Réglé par l'option « Menu = Select + Start » (Options)."),
    ("assign.from.select_start", "Options > Menu = Select + Start"),
    ("assign.shake_microphone", "Secouée : souffle dans le micro"),
    ("assign.picture_drag", "Glisser : tirer l'image (2D de face)"),
    ("assign.nes_player", "Manette NES {0} : {1}"),
    ("assign.nes", "Manette NES : {0}"),
    ("assign.microphone", "Micro Famicom"),
    ("assign.keyboard.family", "Clavier Family BASIC"),
    ("assign.keyboard.subor", "Clavier Subor"),
    ("assign.keyboard.pec586", "Clavier PEC-586"),
    ("assign.keyboard.bit79", "Clavier Bit-79"),
    ("assign.keyboard.um6578", "Clavier PS/2 UM6578"),
    ("assign.keyboard.drpcjr", "Clavier PS/2 Doctor PC Jr."),
    ("assign.keyboard.yuxing", "Clavier d'ordinateur Yuxing"),
    ("controls.from_archive", "(de l'archive)"),
    ("controls.floppy.title", "Lecteur de disquettes"),
    ("controls.floppy.empty", "Pas de disquette dans le lecteur."),
    ("controls.floppy.eject", "Éjecter"),
    ("controls.floppy.insert", "Mettre dans le lecteur :"),
    ("controls.floppy.no_disks", "Aucune image de disquette (.ima, .img) dans le dossier floppies de cet ordinateur."),
    ("controls.floppy.folder", "Ouvrir le dossier floppies de cet ordinateur"),
    ("controls.floppy.no_drive", "Ce jeu n'a pas de lecteur de disquettes."),
    ("controls.floppy.not_a_disk", "Pas une image de disquette 3,5\" (160 Kio à 2,88 Mio)."),
    ("assign.keyboard.keys", "Touches"),
    ("assign.keyboard.switch", "frappe sur le clavier du jeu, ou jeu"),
    ("assign.keyboard.types", "tape sur le clavier du jeu (toutes les touches)"),
    ("assign.fixed.typing", "Dans un jeu à clavier, Arrêt défil. fait passer le clavier du PC de la frappe sur le clavier du jeu au jeu, et inversement (Contrôles > Accessoires > Clavier et cassette)."),
    ("assign.console.moguraa", "Pokkun Moguraa"),
    ("assign.barcode.datach", "Datach (lecteur de codes-barres)"),
    ("assign.barcode.battler", "Barcode Battler II"),
    ("assign.barcode.slot", "Lecteur de cartes"),
    ("assign.barcode.reads", "lit les cartes"),
    ("assign.barcode.camera", "Caméra : {0}"),
    ("assign.fixed.barcode_camera", "La caméra choisie dans Accessoires > Lecteur de codes-barres : elle lit les cartes tant que la fenêtre du lecteur (Ctrl+B) est ouverte."),
    ("assign.zapper_aim", "Zapper : visée"),
    ("assign.paddle_left", "Paddle : tourner à gauche"),
    ("assign.paddle_right", "Paddle : tourner à droite"),
    ("assign.pachinko", "Levier pachinko"),
    ("assign.motion.zapper", "Visée du Zapper"),
    ("assign.motion.paddle", "Molette du paddle Arkanoid"),
    ("assign.motion.snes_mouse", "Souris Super NES"),
    ("assign.motion.tablet", "Stylet Oeka Kids"),
    ("assign.slot.main", "Zapper"),
    ("assign.slot.second", "Second Zapper"),
    ("assign.slot.paddle", "Paddle"),
    ("assign.slot.mouse", "Souris Super NES"),
    ("assign.slot.mat", "Tapis"),
    ("assign.slot.konami_hyper_shot", "Hyper Shot (Konami)"),
    ("assign.slot.bandai", "Hyper Shot (Bandai)"),
    ("assign.slot.city_patrolman", "Pistolet de City Patrolman"),
    ("assign.part.reload", "Recharger (tir hors écran)"),
    ("assign.console.subor_mouse", "Souris Subor"),
    ("assign.console.ps2_mouse", "Souris PS/2 (UM6578)"),
    ("assign.motion.subor_mouse", "Souris Subor"),
    ("assign.motion.ps2_mouse", "Souris PS/2"),
    ("assign.subor_mouse.left", "Souris Subor : bouton gauche"),
    ("assign.subor_mouse.right", "Souris Subor : bouton droit"),
    ("assign.ps2_mouse.left", "Souris PS/2 : bouton gauche"),
    ("assign.ps2_mouse.right", "Souris PS/2 : bouton droit"),
    ("assign.console.tablet", "Tablette Oeka Kids"),
    ("assign.console.pachinko", "Manette pachinko"),
    ("assign.slot.button_boxes", "Boutons"),
    ("assign.mouse.left", "Bouton gauche"),
    ("assign.mouse.middle", "Bouton du milieu"),
    ("assign.mouse.right", "Bouton droit"),
    ("assign.mouse.motion", "Mouvement"),
    ("assign.all_keys", "Toutes les touches assignées"),
    ("assign.hover", "Survolez une touche, ou cliquez-la pour la garder, pour voir tout ce qu'elle fait."),
    ("assign.wii.d_pad", "Croix"),
    ("assign.wii.nunchuk_stick", "Stick du Nunchuk"),
    ("assign.tab.pointer", "Pointeur du système"),
    ("assign.dir.up", "Haut"),
    ("assign.dir.down", "Bas"),
    ("assign.dir.left", "Gauche"),
    ("assign.dir.right", "Droite"),
    ("assign.dir.click", "Clic"),
    ("assign.pad.left_stick", "Stick gauche"),
    ("assign.pad.right_stick", "Stick droit"),
    ("assign.pad.d_pad", "Croix directionnelle"),
    ("assign.mod.control", "Ctrl"),
    ("assign.mod.shift", "Maj"),
    ("assign.mod.alt", "Alt"),
    ("assign.mod.left", "{0} G"),
    ("assign.mod.right", "{0} D"),
    ("assign.legend.alone", "Seule"),
    ("controls.section.assignments", "Visualiser"),
    ("controls.summary.assignments", "Ce que fait chaque touche et chaque bouton de chaque périphérique en ce moment, couche par couche."),
    ("controls.scope.assignments", "à l'instant"),
    ("controls.section.console", "Visualiser (console)"),
    ("controls.summary.console", "Chaque périphérique de la console (manettes, Zapper, tapis...) avec les touches et boutons réels qui l'actionnent en ce moment."),
    ("controls.scope.console", "à l'instant"),
    ("controls.back_to_console", "Retour à Visualiser (console)"),
    ("assign.from.hotkey", "{0} > bouton Hotkey"),
    ("assign.from.keyboard", "{0} > Clavier, joueur {1}"),
    ("assign.from.pad", "{0} > {1}"),
    ("assign.from.pad_exception", "{0} > {1} > cette manette seulement"),
    ("assign.go", "Réglé dans {0}. Cliquez pour y aller."),
    ("assign.click_line", "(cliquez une ligne pour aller là où elle se règle)"),
    ("controls.back_to_assignments", "Retour à Visualiser"),
    ("assign.from.shortcut_pad", "{0} > cette manette seulement"),
    ("assign.paddle_button", "Paddle : bouton"),
    ("assign.console.abl_pinball", "Manette d'ABL Pinball"),
    ("assign.abl.left", "Flipper gauche"),
    ("assign.abl.right", "Flipper droit"),
    ("assign.abl.nudge", "Coup sur la table"),
    ("assign.abl.start", "Start"),
    ("assign.abl.select", "Select"),
    ("assign.abl.plunger", "Lanceur"),
    ("assign.abl.plunger_full", "Lanceur, à fond"),
    ("assign.pachinko_full", "Levier pachinko, à fond"),
    ("assign.tablet_touch", "Stylet Oeka Kids : appuyer"),
];
