//! The English table of AMD-035, the default language of a fresh user folder and the fallback of every
//! other language (AMD-035 §1, §3).

use crate::ui::keys;

pub(super) const ENGLISH: &[(&str, &str)] = &[
    // --------------------------------------------------------- menu bar
    (keys::MENU_FILE, "File"),
    (keys::MENU_EMULATION, "Emulation"),
    (keys::MENU_VIDEO, "Video"),
    (keys::MENU_AUDIO, "Audio"),
    (keys::MENU_TOOLS, "Tools"),
    (keys::MENU_RECENT_ROMS, "Recent ROMs"),
    (keys::MENU_LOAD_STATE, "Load a state"),
    (keys::MENU_SAVE_STATE, "Save the state"),
    (keys::MENU_DELETE_STATE, "Delete a state"),
    (keys::MENU_SPEED, "Speed"),
    (keys::MENU_REGION, "Region"),
    (keys::MENU_CONSOLE_MODEL, "Console model"),
    (keys::MENU_CAMERA_MODE, "Camera mode"),
    (keys::MENU_VOLUME, "Volume"),
    (keys::MENU_NOTHING_HERE, "(empty)"),
    (keys::MENU_REGION_AUTO, "Auto"),
    (keys::MENU_CAMERA_ORBITAL, "Orbit (TPV)"),
    (keys::MENU_CAMERA_FIRST_PERSON, "First person (FPV)"),
    (keys::SLOT_EMPTY, "empty"),
    (keys::SLOT_OTHER_PATCH, "made with the built-in patches set the other way"),
    (keys::SLOT_OTHER_HACK_VERSION, "made with another version of the built-in hack"),
    (keys::SLOT_ENGINE, "engine: {engine}"),
    (keys::SLOT_OTHER_ENGINE, "made with the {engine} engine: set this game's engine to {engine} to load it"),
    (keys::MENU_MOVIES, "Play a movie"),
    (keys::WINDOW_MOVIE_NOTE, "Note on this frame"),
    (keys::MOVIE_NOTE_WRITE, "Write"),
    (keys::WINDOW_ROMS_FOLDER, "ROM folder of the console mode"),
    (keys::BUTTON_BROWSE, "Browse..."),
    (keys::ROMS_FOLDER_HINT, "The games the console mode lists. Empty: {0}"),
    (keys::SLOT_QUICK, "Quick state"),
    (keys::SLOT_AUTO, "Auto save"),
    (keys::SLOT_PREFIX, "Slot"),
    // ----------------------------------------------------- window titles
    (keys::WINDOW_OPTIONS, "Options"),
    (keys::WINDOW_ABOUT, "About"),
    (keys::WINDOW_PROFILE_CHOOSER, "Choose the 3D profile"),
    (keys::WINDOW_OPEN_ROM, "Open a ROM"),
    (keys::WINDOW_OPEN_MOVIE, "Open a movie"),
    (keys::WINDOW_IMPORT_PROFILE, "Import a 3D profile"),
    (keys::WINDOW_IMPORT_COVER, "Import a cover"),
    (keys::WINDOW_IMPORT_THREE_DSEN, "Import from 3dSen"),
    // ----------------------------------------------------------- buttons
    (keys::BUTTON_CLOSE, "Close"),
    (keys::BUTTON_CANCEL, "Cancel"),
    (keys::BUTTON_OPEN, "Open"),
    (keys::BUTTON_LAUNCH, "Launch"),
    (keys::BUTTON_PARENT_FOLDER, "Parent folder"),
    (keys::BUTTON_RESET_DEFAULTS, "Defaults"),
    (keys::BUTTON_YES, "Yes"),
    (keys::BUTTON_NO, "No"),
    // AMD-056 REQ-UI-214: the buttons of the three import dialogues.
    (keys::BUTTON_OK, "OK"),
    (keys::BUTTON_REPLACE, "Replace"),
    // ------------------- the import dialogues of AMD-056 REQ-UI-214, word for word what the
    //                     amendment's table writes. There is nothing for a successful import:
    //                     it shows neither notification nor dialogue.
    (keys::DIALOG_IMPORT_REFUSED_TITLE, "Cannot import this file"),
    (keys::DIALOG_IMPORT_REFUSED_BODY, "{0}: {1}"),
    (keys::DIALOG_IMPORT_BUILT_IN_TITLE, "Already in Zaxnes"),
    (keys::DIALOG_IMPORT_BUILT_IN_BODY, "{0} is a built-in profile, so {1} was not imported."),
    (keys::DIALOG_IMPORT_REPLACE_TITLE, "Replace {0}?"),
    (keys::DIALOG_IMPORT_REPLACE_BODY, "The profile will be replaced with the one in {0}. The ROM, cover and save states will be kept."),
    // ------------------------ notifications of SPEC-10 REQ-UI-082 to REQ-UI-084
    (keys::NOTIFY_ROLL_BACK, "Roll Back"),
    (keys::NOTIFY_FAST_FORWARD, "Fast Forward"),
    (keys::NOTIFY_QUICK_SAVE, "Quick Save"),
    (keys::NOTIFY_QUICK_LOAD, "Quick Load"),
    (keys::NOTIFY_CORRUPTED_ZIP, "Corrupted zip file"),
    (keys::NOTIFY_STATE_OTHER_PATCH, "This save state was made with the built-in ROM patches set the other way."),
    (keys::NOTIFY_STATE_OTHER_HACK_VERSION, "This save state was made with another version of the built-in hack: it cannot be loaded."),
    (keys::CONFIRM_TURN_HACK_ON, "To play this save state, the built-in hack will be turned on: the game reloads, then the save state loads. Continue?"),
    (keys::CONFIRM_TURN_HACK_OFF, "To play this save state, the built-in hack will be turned off: the game reloads, then the save state loads. Continue?"),
    (keys::CONFIRM_OTHER_COMPONENTS, "This save state was made with other parts of the built-in hack (the widescreen, the aids) than those set now. Load it with the parts set now, or set them as the save state had them (the game reloads)?"),
    (keys::BUTTON_LOAD_AS_SET, "Parts set now"),
    (keys::BUTTON_LOAD_ALIGNED, "Parts of the save"),
    (keys::NOTIFY_UNCOMPRESSION_FAILED, "Uncompression is not successful"),
    (keys::NOTIFY_INVALID_ROM, "Invalid rom file."),
    (keys::NOTIFY_GAME_MISSING, "The game profile doesn't exist anymore."),
    (keys::NOTIFY_LOADING_TIMED_OUT, "Loading timed out."),
    (keys::NOTIFY_FOREIGN_CORE, "Save state used a different core."),
    (keys::NOTIFY_NOT_A3DN_FILE, "This file is not a 3dn file"),
    (keys::NOTIFY_UNSUPPORTED3DN_VERSION, "3dn format version {0}  is not supported"),
    (keys::NOTIFY_OBSOLETE_PROFILE_FORMAT, "{0} has an obsolete or wrong profile format. This profile is not compatible with the current version of Zaxnes."),
    // ------------- notifications of the persisted files (REQ-PERS-022, REQ-PERS-024)
    (keys::NOTIFY_SETTINGS_UNREADABLE, "Settings file was unreadable and has been reset."),
    (keys::NOTIFY_SETTINGS_NEWER_VERSION, "Settings were created by a newer version."),
    (keys::NOTIFY_GAME_LIST_UNREADABLE, "Game list was unreadable and has been reset."),
    (keys::NOTIFY_GAME_LIST_NEWER_VERSION, "Game list was created by a newer version."),
    (keys::NOTIFY_BINDINGS_UNREADABLE, "Input bindings were unreadable and have been reset."),
    (keys::NOTIFY_BINDINGS_NEWER_VERSION, "Input bindings were created by a newer version."),
    (keys::NOTIFY_THREE_DSEN_SUMMARY, "3dSen: {0} profile(s) imported, {1} already present, {2} failed."),
    // ------------------- confirmations of REQ-PERS-042 and REQ-PERS-054, with the
    (keys::CONFIRM_DELETE_GAME, "Do you want to delete the game and its save states ?"),
    (keys::CONFIRM_DELETE_SLOT, "Do you want to delete the slot {0} ?"),
    // ------------------------------------------------------------- hints
    (keys::HINT_IMPORT_THREE_DSEN, "Choose the installation folder of 3dSen (the one holding 3dSen.exe), or the .bundle profile file itself."),
    (keys::HINT_RES_SCALE_DIRECT, "(no effect in direct rendering: native resolution)"),
    (keys::HINT_RUN_AHEAD_FORCED, "(forced to 0: this game's scripts write the core)"),
    (keys::HINT_AT_NEXT_START, "(at the next start)"),
    (keys::HINT_AT_NEXT_LOAD, "(at the next load)"),
    (keys::HINT_PROFILE_SETTING, "(profile setting)"),
    // ---------------------------- RO-1: the groups of the options window
    (keys::GROUP_RESOLUTION, "Resolution"),
    (keys::GROUP_PERFORMANCE, "Performance"),
    (keys::GROUP_OVERSCAN, "Overscan"),
    (keys::GROUP_WIDESCREEN, "Widescreen"),
    (keys::GROUP_REGION, "Video region"),
    (keys::GROUP_ADVANCED, "Advanced"),
    // ---------------------- RO-3: the pages and the group titles of the console option tree
    (keys::PAGE_ENHANCED_EFFECTS, "Enhanced effects"),
    (keys::PAGE_GEOMETRY, "Geometry (curvature)"),
    (keys::GROUP_REFLECTIONS, "Reflections"),
    (keys::GROUP_AMBIENT_OCCLUSION, "Ambient occlusion"),
    // -------------- RO-1 point 6: the two compact rows of the overscan margins, and the caption
    //                of each of the four values a compact row holds side by side.
    (keys::COMPACT_OVERSCAN_NTSC, "Overscan NTSC"),
    (keys::COMPACT_OVERSCAN_PAL, "Overscan PAL"),
    (keys::CAPTION_TOP, "top"),
    (keys::CAPTION_BOTTOM, "bottom"),
    (keys::CAPTION_LEFT, "left"),
    (keys::CAPTION_RIGHT, "right"),
    // ------------- RO-1 point 1: why a row is greyed out. Each one names the setting that has
    //               to change for the row to act again; the value itself is kept either way.
    (
        keys::HINT_RES_SCALE_AUTOMATIC,
        "(no effect: the automatic resolution chooses it)",
    ),
    (keys::HINT_NEEDS_SHADOWS, "(no effect: the shadows are off)"),
    (
        keys::HINT_NEEDS_LUA_OPTIMIZED,
        "(no effect: Optimized Lua is off)",
    ),
    (
        keys::HINT_BG_COLOR_UNUSED,
        "(no effect: this background is drawn from the game's own colours)",
    ),
    (keys::HINT_NEEDS_ARC, "(no effect: Arc Horizontal is 0)"),
    (
        keys::HINT_NEEDS_CURVATURE,
        "(no effect: no curvature is set)",
    ),
    (
        keys::HINT_REGION_AUTOMATIC,
        "(set by the detection at the next ROM load)",
    ),
    (
        keys::HINT_SINGLE_CORE,
        "(this version has one core: the value is always 0)",
    ),
    (
        keys::HINT_FCEUX_NO_WIDESCREEN,
        "(this engine has no widescreen: choose the Zaxnes engine for this game)",
    ),
    (
        keys::HINT_FCEUX_NO_HACKS,
        "(this engine applies no hack pack: choose the Zaxnes engine for this game)",
    ),
    (
        keys::HINT_FCEUX_NO_SPRITE_LIMIT,
        "(this engine keeps the 8 sprites a line: choose the Zaxnes engine for this game)",
    ),
    (
        keys::HINT_FCEUX_NO_RUN_AHEAD,
        "(run-ahead is not implemented on this engine)",
    ),
    (keys::STATUS_ENGINE_FCEUX, "FCEUX engine"),
    (keys::STATUS_ENGINE_NESHAWK, "NesHawk engine"),
    (
        keys::HINT_FCEUX_VALIDATED,
        "(this ROM is validated for 3D on the FCEUX engine)",
    ),
    (
        keys::HINT_FCEUX_NOT_VALIDATED,
        "(this ROM is not validated for 3D on the FCEUX engine: the 3D may differ from Zaxnes's)",
    ),
    (
        keys::HINT_CLASSIC_AUDIO,
        "(no effect: the classic audio output has its own fixed buffer)",
    ),
    (
        keys::HINT_NEEDS_ACHIEVEMENTS,
        "(no effect: RetroAchievements is off)",
    ),
    (
        keys::HINT_STYLE_CLASSIC,
        "Style = Classic: these effects are off.",
    ),
    (
        keys::HINT_MENU_BUTTON_UNUSED,
        "(kept for 3dSen: Zaxnes does not act on it)",
    ),
    // ---------------------------------------------------- fields, columns
    (keys::FIELD_SEARCH, "Search"),
    // ---------------------------------------------------- welcome screen
    (keys::WELCOME_HINT, "File ▸ Open a ROM"),
    (keys::WELCOME_RECENT, "Recent ROMs"),
    (keys::WELCOME_NO_RECENT, "No ROM has been opened yet."),
    // -------------------------------------------------------- about block
    (keys::ABOUT_LICENCE, "GPL v3"),
    (keys::ABOUT_CREDIT_INSPIRED, "Independent project inspired by 3dSen (Geod Studio);"),
    (keys::ABOUT_CREDIT_ADAPTED, "contains code adapted from 3DNes_Engine (Geod Studio, GPL v3)."),
    (keys::ABOUT_CREDIT_DISCLAIMER, "Not affiliated with Geod Studio or Nintendo."),
    (keys::ABOUT_VERSION_PREFIX, "Version"),
    // -------------------------------------------------- options window tabs
    (keys::TAB_DISPLAY, "Display"),
    (keys::TAB_NES_PICTURE, "NES picture"),
    (keys::TAB_RENDER_3D, "3D rendering"),
    (keys::TAB_CAMERA, "Camera"),
    (keys::TAB_LIGHT, "Light and shadows"),
    (keys::TAB_AUDIO, "Audio"),
    (keys::TAB_EMULATION, "Emulation"),
    (keys::TAB_INTERFACE, "Interface"),
    // ---------------------------------------- key configuration sections
    // ------------------------------------------------------ file browser
    (keys::BROWSER_COMPUTER, "This computer"),
    (keys::BROWSER_FILTER_NES_ROMS, "NES ROMs (*.nes, *.unf, *.studybox, *.fds, *.zip, *.7z)"),
    (keys::BROWSER_FILTER_NES_FILES, ".nes, .unf, .studybox and .fds files"),
    (keys::BROWSER_FILTER_MOVIES, "Movies (.fm2, .fcm, .bk2, .mv)"),
    (keys::MOVIE_BAR_PLAY, "Play"),
    (keys::MOVIE_BAR_PAUSE, "Pause"),
    (keys::MOVIE_BAR_SEEKING, "going to"),
    (keys::PENS_HAND, "Hand: the pointer turns the camera"),
    (keys::PENS_UNDO, "Undo"),
    (keys::PENS_CLEAR, "Clear"),
    (keys::PENS_RED, "Red pen"),
    (keys::PENS_BLUE, "Blue pen"),
    (keys::PENS_BLACK, "Black pen"),
    (keys::PENS_WHITE, "White pen"),
    (keys::PENS_VIEW_2D, "2D: the NES picture"),
    (keys::PENS_VIEW_ZAXNES, "3D as Zaxnes draws it"),
    (keys::PENS_VIEW_3DSEN, "3D as 3dSen draws it (the Zaxnes blocks of the scripts left out)"),
    (keys::PENS_VIEW_HANDHELD, "3D as Zaxnes draws it on a handheld"),
    (keys::BROWSER_FILTER_ZIP, ".zip and .7z archives"),
    (keys::BROWSER_FILTER_PROFILES, "3D profiles (*.3dn, *.3dh)"),
    (keys::BROWSER_FILTER_BUNDLE, "3dSen profile bundle (*.bundle)"),
    (keys::BROWSER_FILTER_PNG, "PNG images (*.png)"),
    (keys::BROWSER_FILTER_ALL, "All files"),
    // ---------------------------------------------------- profile chooser
    (keys::PROFILE_TWO_DIMENSIONAL, "2D Mode"),
    (keys::PROFILE_SOURCE_TWO_DIMENSIONAL, "no 3D conversion"),
    (keys::PROFILE_SOURCE_DEFAULT_THREE_D, "default 3D, starts in 2D"),
    (keys::PROFILE_NONE, "No profile"),
    (keys::PROFILE_SOURCE_BUILT_IN, "built-in profile"),
    (keys::PROFILE_SOURCE_PROGRAM_FOLDER, "profile from the program folder"),
    (keys::PROFILE_SOURCE_USER, "user profile"),
    // ---------------------------------------------------------- shortcuts
    (keys::SHORTCUT_ALT_ENTER, "Alt+Enter"),
    (keys::SHORTCUT_SHIFT_PREFIX, "Shift"),
    (keys::SHORTCUT_QUICK_SAVE, "QuickSave shortcut"),
    (keys::SHORTCUT_QUICK_LOAD, "QuickLoad shortcut"),
    // The default keys of the FastForward and RollBack actions (owner review before 0.5.0: the
    // action names were shown instead), as the --help text gives them.
    (keys::SHORTCUT_FAST_FORWARD, "."),
    (keys::SHORTCUT_ROLLBACK, ","),
    (keys::SHORTCUT_SAVE_SLOTS, "Shift+F1…F10"),
    (keys::SHORTCUT_LOAD_SLOTS, "Ctrl+F1…F10"),
    (keys::SHORTCUT_LONG_PRESS_MENU, "hold Esc"),
    // ------------------------------------------- commands of REQ-UI-205
    ("cmd.file.open_rom", "Open a ROM…"),
    ("cmd.file.open_recent_rom", "Recent ROMs"),
    ("cmd.file.choose_profile", "Choose the 3D profile…"),
    ("cmd.file.import_profile", "Import a profile…"),
    ("cmd.file.import_3dsen", "From a 3dSen folder…"),
    ("cmd.file.import_3dsen_steam", "From 3dSen installed by Steam"),
    ("cmd.file.import_3dsen_bundle", "From the profiles file (.bundle)…"),
    ("cmd.file.import_3dsen_archive", "From an archive (.zip, .7z)…"),
    ("menu.import_3dsen", "Import from 3dSen"),
    ("import_3dsen.steam_missing", "3dSen was not found in Steam's libraries."),
    ("import_3dsen.bundle_title", "3dSen's profiles file"),
    ("import_3dsen.archive_title", "Archive holding 3dSen or its profiles"),
    ("cmd.file.launch_game", "Launch the game"),
    ("cmd.file.delete_game", "Delete the game…"),
    ("cmd.file.create_game_art", "Create the cover"),
    ("cmd.file.import_cover", "Import a cover…"),
    // AMD-053 §4: the four commands of REQ-UI-210, REQ-UI-211 and REQ-LOOP-076.
    ("cmd.resume.last", "Resume"),
    ("cmd.favorite.toggle", "Favorite"),
    ("cmd.library.filter_favorites", "Favorites only"),
    ("cmd.library.search", "Search"),
    ("cmd.app.quit", "Quit"),
    ("cmd.state.save_slot", "Save the state"),
    ("cmd.state.load_slot", "Load a state"),
    ("cmd.state.quick_save", "Quick state: save"),
    ("cmd.state.quick_load", "Quick state: load"),
    ("cmd.state.delete_slot", "Delete the state"),
    ("cmd.state.save_current_slot", "Save to the current slot"),
    ("cmd.state.load_current_slot", "Load the current slot"),
    ("cmd.state.previous_slot", "Previous slot"),
    ("cmd.state.next_slot", "Next slot"),
    ("cmd.video.next_shader", "Next shader"),
    ("cmd.video.previous_shader", "Previous shader"),
    ("cmd.video.screenshot", "Screenshot"),
    ("cmd.cheats.previous", "Previous cheat"),
    ("cmd.cheats.next", "Next cheat"),
    ("cmd.cheats.toggle", "Cheat on / off"),
    ("cmd.emulation.pause_resume", "Pause / Resume"),
    ("cmd.emulation.pause", "Pause"),
    ("cmd.emulation.resume", "Resume"),
    // AMD-044 §3: the two resets now sit side by side, so the hard one is named as such.
    ("cmd.emulation.reset", "Hard Reset"),
    ("cmd.emulation.soft_reset", "Soft Reset"),
    ("cmd.emulation.insert_coin_1", "Insert Coin (Slot 1)"),
    ("cmd.emulation.insert_coin_2", "Insert Coin (Slot 2)"),
    ("cmd.emulation.vs_service", "Service Button (VS. System)"),
    ("cmd.emulation.switch_disk_side", "Switch Disk Side (Disk System)"),
    ("cmd.emulation.insert_next_disk", "Insert Next Disk (Disk System)"),
    ("cmd.emulation.eject_disk", "Eject Disk (Disk System)"),
    ("cmd.emulation.stop", "Stop"),
    ("cmd.emulation.fast_forward", "Fast forward"),
    ("cmd.emulation.rollback", "Rollback"),
    ("cmd.emulation.frame_back", "Previous frame"),
    ("cmd.emulation.frame_advance", "Next frame"),
    ("cmd.emulation.set_speed", "Speed"),
    ("cmd.emulation.speed_up", "Faster"),
    ("cmd.emulation.speed_down", "Slower"),
    ("cmd.emulation.set_region", "Region"),
    ("cmd.emulation.auto_region", "Region: Auto"),
    ("cmd.emulation.set_console_model", "Console model"),
    ("cmd.emulation.set_port_type", "Port type"),
    ("cmd.video.toggle_2d", "3D mode / 2D mode"),
    ("cmd.video.reset_view", "Reset the view"),
    ("cmd.video.set_camera_mode", "Camera mode"),
    ("cmd.video.toggle_local_camera", "Top-down view"),
    ("cmd.video.set_skybox", "Skybox"),
    ("cmd.video.toggle_shadows", "Shadows"),
    ("cmd.video.robot_camera", "Camera controls on R.O.B.'s view"),
    ("cmd.video.toggle_reflections", "Reflections"),
    ("cmd.video.toggle_hack_option", "Hack option"),
    ("cmd.video.toggle_fullscreen", "Full screen"),
    ("cmd.video.toggle_fps", "Show the FPS"),
    ("cmd.audio.set_volume", "Volume"),
    ("cmd.audio.volume_up", "Volume +"),
    ("cmd.audio.volume_down", "Volume −"),
    ("cmd.audio.toggle_mute", "Mute"),
    ("cmd.audio.toggle_menu_music", "Menu music"),
    ("cmd.tools.options", "Options…"),
    ("cmd.tools.key_config", "Key configuration…"),
    ("cmd.tools.data_folder", "Data folder"),
    ("cmd.tools.about", "About"),
    ("cmd.tools.record_movie", "Record a movie"),
    ("cmd.tools.play_movie", "Play a movie"),
    ("cmd.tools.stop_movie", "Stop the movie"),
    ("cmd.tools.seek_movie", "Go to a frame of the movie"),
    ("cmd.tools.reload_script", "Reload the profile's scripts"),
    ("cmd.tools.open_movie", "Open a movie file..."),
    ("cmd.tools.annotate_movie", "Note on this frame…"),
    ("cmd.tools.editor_mode", "Editor mode"),
    ("cmd.tools.new_lua_profile", "New Lua profile for this game"),
    ("cmd.tools.copy_agent_prompt", "Copy the prompt for the AI agent"),
    ("cmd.ui.cancel_modal", "Close the modal window"),
    ("cmd.ui.toggle_debug_overlay", "Statistics panel"),
    ("cmd.ui.close_windows", "Close the windows"),
    ("cmd.ui.toggle_console", "Console mode"),
    ("cmd.ui.save_states", "Save a state…"),
    ("cmd.ui.load_states", "Load a state…"),
    // RO-2 part 1: the entry names the feature, the menu it is in no longer does.
    ("cmd.ui.achievements_account", "RetroAchievements account and options…"),
    // ------------------------------------------- labels of SPEC-09 settings
    ("setting.video.frame_rate", "Render rate"),
    // AMD-052 §3 point 10: right after "Render Rate", in the Video group.
    ("setting.video.max_queued_frames", "Max Queued Frames"),
    ("setting.video.skip_frame", "Accelerated rendering (frame skip)"),
    ("setting.video.vsync", "Vertical synchronisation"),
    ("setting.video.render_method", "Render method"),
    ("setting.video.res_scale", "Resolution scale"),
    ("setting.video.anti_alias", "Anti-aliasing"),
    ("setting.render.mesh_algo", "Mesh algorithm"),
    ("setting.render.shadow", "Shadows"),
    // AMD-049 REQ-SCN-075, a setting of Zaxnes's own: the backdrop a profile's script puts behind
    // the scene is lit with the almost-matt model of the original unless this is turned off.
    ("setting.render.backdrop_lighting", "Backdrop lighting"),
    (
        "help.render.backdrop_lighting",
        "Lights the backdrop behind the scene with a faint sheen, as 3dSen does. Turn it off for \
         plain diffuse lighting, which costs a little less on a small machine. Only some profiles \
         show a backdrop at all.",
    ),
    ("setting.camera.fov", "Field of view (degrees)"),
    ("setting.camera.frame_picture", "3D framed like the 2D picture"),
    ("setting.light.intensity", "Light intensity"),
    ("setting.scene.skybox", "Background (skybox)"),
    ("setting.scene.custom_bg_color", "Background colour"),
    // The "Style" group of AMD-055 §3 point 6: the thirteen labels and the thirteen help
    // sentences of its §4 table, in the amendment's own words. The group comes right after the
    // Skybox row, which is where SPEC-10 REQ-UI-061 as amended puts it.
    ("group.style", "Style"),
    ("setting.render.visual_style", "Style"),
    (
        "help.render.visual_style",
        "Classic keeps the original look. Enhanced adds optional effects.",
    ),
    ("setting.render.style.ao", "Ambient Occlusion"),
    (
        "help.render.style.ao",
        "Soft shade in corners and hollows.",
    ),
    ("option.MSVO", "MSVO"),
    ("option.Depth", "Depth"),
    ("setting.render.style.ao_strength", "Strength"),
    (
        "help.render.style.ao_strength",
        "How dark the shading gets.",
    ),
    ("setting.render.style.ao_radius", "Radius"),
    ("help.render.style.ao_radius", "How far the shading reaches."),
    ("setting.render.style.ao_thickness", "Thickness"),
    (
        "help.render.style.ao_thickness",
        "No effect with Depth occlusion.",
    ),
    (
        "hint.style.thickness_no_effect",
        "no effect with Depth occlusion",
    ),
    ("setting.render.style.ao_quality", "AO Quality"),
    (
        "help.render.style.ao_quality",
        "More samples, smoother shading.",
    ),
    ("option.Low", "Low"),
    ("option.Medium", "Medium"),
    ("option.High", "High"),
    ("option.Ultra", "Ultra"),
    ("setting.render.style.pixel_shadow", "Pixel Shadows"),
    (
        "help.render.style.pixel_shadow",
        "Shadows that follow the game's pixel grid.",
    ),
    ("setting.render.style.voxel_grid", "Voxel Grid"),
    (
        "help.render.style.voxel_grid",
        "Grooves every 2, 4 or 8 voxels, like toy bricks.",
    ),
    ("option.Every 2 voxels", "Every 2 voxels"),
    ("option.Every 4 voxels", "Every 4 voxels"),
    ("option.Every 8 voxels", "Every 8 voxels"),
    ("setting.render.style.reflections", "Reflections"),
    (
        "help.render.style.reflections",
        "The floor reflects the scene like a polished surface.",
    ),
    ("setting.render.style.ssr_shine", "Floor Shine"),
    (
        "help.render.style.ssr_shine",
        "How strong the reflection is.",
    ),
    ("setting.render.style.ssr_clarity", "Clarity"),
    (
        "help.render.style.ssr_clarity",
        "Higher values keep the reflection sharp.",
    ),
    ("setting.render.style.ssr_length", "Length"),
    (
        "help.render.style.ssr_length",
        "How far the reflection reaches.",
    ),
    ("setting.render.style.ssr_quality", "Reflection Quality"),
    (
        "help.render.style.ssr_quality",
        "More steps, fewer gaps in the reflection.",
    ),
    // The "Geometry" group of AMD-043 §6 and AMD-046 §3: the labels and the help sentences, as
    // the two amendments write them.
    ("group.geometry", "Geometry"),
    ("setting.scene.bend_lr", "Bend Left-Right"),
    (
        "help.scene.bend_lr",
        "Bends the scene horizontally. Positive values bulge it outwards like a CRT screen; \
         negative values curve it around the player.",
    ),
    ("setting.scene.bend_tb", "Bend Top-Bottom"),
    (
        "help.scene.bend_tb",
        "Bends the scene vertically. Positive values bulge it outwards; negative values curve \
         it around the player.",
    ),
    ("setting.scene.arc_h", "Arc Horizontal"),
    (
        "help.scene.arc_h",
        "Rolls the level onto an arc, as if it stood on a tiny planet. Works best with \
         side-scrollers.",
    ),
    ("setting.scene.arc_center", "Arc Center"),
    (
        "help.scene.arc_center",
        // AMD-043 §6's own sentence, with the quarters RO-5 part 2 adds appended to it rather
        // than replacing it.
        "Where the arc bends around: the centre of the screen, or its bottom edge, or one of the \
         quarters between the two.",
    ),
    ("option.Screen Center", "Screen Center"),
    ("option.Screen Edge", "Screen Edge"),
    // RO-5 part 2: the three quarters between those two heights. The label the domain and the
    // libretro option carry is "25%"; what the user reads has a space, as a percentage should.
    ("option.25%", "25 %"),
    ("option.50%", "50 %"),
    ("option.75%", "75 %"),
    // AMD-046 §3, a setting of Zaxnes's own: the flat picture of the 2D mode follows the
    // curvature of AMD-043 unless this is turned off.
    ("setting.scene.bend_2d_mode", "Bend 2D Mode"),
    (
        "help.scene.bend_2d_mode",
        "Also applies the bend settings to the flat picture of 2D mode. Turn it off to keep the \
         picture flat.",
    ),
    ("setting.emu.game_speed", "Game speed"),
    ("setting.emu.auto_tv_mode", "Region detected automatically"),
    ("setting.emu.tv_mode", "Video region"),
    ("setting.emu.core", "Emulation core"),
    ("setting.emu.engine", "Emulation engine (this game)"),
    ("setting.emu.cartridge_db", "Cartridge database"),
    ("setting.emu.oam_corruption", "OAM corruption"),
    ("setting.emu.ppu_bus_conflicts", "PPU bus conflicts"),
    ("setting.emu.oamaddr_bug", "OAMADDR defect (2C02G)"),
    ("setting.emu.oam_decay", "OAM decay"),
    ("setting.emu.rainbow_network", "Rainbow board network"),
    ("setting.emu.vs_dip_1", "VS. System DIP switch 1"),
    ("setting.emu.vs_dip_2", "VS. System DIP switch 2"),
    ("setting.emu.vs_dip_3", "VS. System DIP switch 3"),
    ("setting.emu.vs_dip_4", "VS. System DIP switch 4"),
    ("setting.emu.vs_dip_5", "VS. System DIP switch 5"),
    ("setting.emu.vs_dip_6", "VS. System DIP switch 6"),
    ("setting.emu.vs_dip_7", "VS. System DIP switch 7"),
    ("setting.emu.vs_dip_8", "VS. System DIP switch 8"),
    ("setting.emu.power_on_top", "Power on at the top of the picture"),
    ("setting.emu.ppu_2006_delay", "$2006 load delay"),
    ("setting.emu.ppu_2006_glitch", "$2006 scroll glitch"),
    ("setting.emu.ppu_2000_glitch", "$2000/$2005 open-bus glitch"),
    ("setting.emu.palette_corruption", "Palette corruption"),
    ("setting.emu.ppu_reset_line", "PPU reset line"),
    ("setting.emu.cpu_ppu_alignment", "CPU/PPU alignment"),
    ("setting.emu.cpu_apu_parity", "CPU/APU parity"),
    ("option.Zaxnes", "Zaxnes"),
    ("option.RetroArch", "RetroArch"),
    ("option.2A03 netlist", "2A03 netlist"),
    ("setting.emu.fidelity_plus", "Fidelity+"),
    ("options.new.advanced", "Advanced mode"),
    ("options.new.simple_line", "Simple mode: the essentials"),
    ("options.new.advanced_line", "Advanced mode: every setting"),
    ("options.new.tab.essentials", "Essentials"),
    ("options.new.tab.controllers", "Controllers"),
    ("options.new.controllers_line", "The keys, the pads of each player, the accessories and the shortcuts are all set in one window: Controls."),
    ("options.new.preset_title", "Performance or fidelity:"),
    ("options.new.modified", "(modified)"),
    ("options.new.faster", "Faster (handhelds)"),
    ("options.new.truer", "More faithful (desktop)"),
    ("options.new.preset_options", "Options of this preset"),
    ("options.new.essentials", "Essentials"),
    ("options.new.next_game", "at the next game"),
    ("options.new.shaders_open", "RetroArch shaders..."),
    ("options.new.page_advanced", "Advanced options of this page"),
    ("options.new.advanced_row", "An option of the advanced mode"),
    ("options.new.tab.picture_2d", "2D picture"),
    ("options.new.tab.signal", "Signal & colours"),
    ("options.group.relief", "Side by side (relief)"),
    ("options.new.next_start", "at the next start"),
    ("options.new.tab.widescreen", "Widescreen & Hacks"),
    ("options.new.game_hacks_line", "The game in play has its own settings:"),
    ("options.new.game_widescreen", "This game's widescreen..."),
    ("options.new.game_hacks", "This game's hacks..."),
    ("options.new.no_game", "Start a game to set its own."),
    ("setting.video.signal_kind", "Signal kind"),
    ("setting.video.tv_model", "Television"),
    ("setting.video.decoder_sharpness", "Decoder sharpness"),
    ("setting.video.comb_filter", "Comb filter (3 lines)"),
    ("setting.video.frozen_dot_crawl", "Frozen dot crawl"),
    ("setting.video.rf_noise", "RF: snow"),
    ("setting.video.rf_ghost", "RF: ghost"),
    ("setting.video.tv_hue", "Tint (degrees)"),
    ("setting.video.tv_saturation", "Colour (%)"),
    ("setting.video.tv_contrast", "Contrast (%)"),
    ("setting.video.tv_brightness", "Brightness"),
    ("detail.video.signal_kind", "What the television receives when the signal is on. Composite: the yellow cable, luma and colour on one wire, hence the fringes and the dot crawl. S-Video: luma and colour apart, as a modded console on an S-Video input; no fringes, the signal's colours. RF: the aerial input, blurrier, with snow and a faint ghost. Default: composite."),
    ("detail.video.tv_model", "The television the picture is shown on, the flat picture (palette or signal) and the 3D view alike. Modern screen: the colours as they are. A tube applies its measured gamma curve and its own phosphors, converted for an sRGB screen, as BeesNES does: NTSC tube (a 1989 RCA ColorTrak), Japanese tube (Toshiba CF2005), PAL tube (Sony Trinitron). White keeps the tube's tint, a little blue on the US and Japanese sets. Costs nothing. Default: modern screen."),
    ("detail.video.decoder_sharpness", "How wide the signal decoder's filters are. Soft: softer edges, fewer fringes. Normal: the reference decoder (luma over one subcarrier cycle, colour over two). Sharp: sharper edges, a faint colour pattern left in flat areas. Default: normal."),
    ("detail.video.comb_filter", "The comb filter of 1990s televisions, on NTSC: the console's subcarrier moves a third of a cycle a line, so the colour of three lines cancels where the picture does not change vertically, which takes most fringes away without blurring. No effect on S-Video (already apart) nor on PAL (the set's delay line does that job). Default: on."),
    ("detail.video.frozen_dot_crawl", "Keeps the signal's phase the same from frame to frame: the fringes stay faithful but no longer shimmer. Useful for a screenshot, or if the shimmer bothers you. Default: off."),
    ("detail.video.rf_noise", "The RF signal's snow, 0 to 100: the grain an aerial input adds to the picture, moving from frame to frame. Only with the RF signal. Default: 30."),
    ("detail.video.rf_ghost", "The RF signal's ghost, 0 to 100: a faint echo of the picture two and a half pixels to the right, as a reflected aerial signal gives. Only with the RF signal. Default: 15."),
    ("detail.video.tv_hue", "The television's tint knob, -30 to 30 degrees, on the signal and on the palette. Default: 0."),
    ("detail.video.tv_saturation", "The television's colour knob, 0 (black and white) to 200 %, on the signal and on the palette alike. Default: 100 %."),
    ("detail.video.tv_contrast", "The television's contrast (picture) knob, 50 to 150 %, on the signal and on the palette alike. Default: 100 %."),
    ("detail.video.tv_brightness", "The television's brightness knob, -50 to 50 (hundredths of the black-to-white span). Default: 0."),
    ("option.Composite", "Composite"),
    ("option.S-Video", "S-Video"),
    ("option.RF", "RF (aerial)"),
    ("option.Modern screen", "Modern screen"),
    ("option.NTSC tube (RCA ColorTrak)", "NTSC tube (RCA ColorTrak)"),
    ("option.Japanese tube (Toshiba)", "Japanese tube (Toshiba)"),
    ("option.PAL tube (Trinitron)", "PAL tube (Trinitron)"),
    ("option.Soft", "Soft"),
    ("option.Normal", "Normal"),
    ("option.Sharp", "Sharp"),
    ("options.new.signal", "Video signal"),
    ("options.new.signal.help", "Off: the palette's colours. Otherwise the flat picture is decoded from the console's signal as a television does (Fidelity+, a little CPU time a frame)."),
    ("options.new.signal.off", "Off (palette)"),
    ("options.new.signal.decoder", "Decoder"),
    ("options.new.signal.knobs", "Television knobs"),
    ("options.new.signal.neutral", "Neutral"),
    ("options.new.signal.palette_note", "With the signal on, the flat picture takes the signal's colours; the palette stays the 3D view's."),
    ("hint.needs_signal", "(no effect: the video signal is off)"),
    ("hint.comb_svideo", "(no effect on S-Video: luma and colour are already apart)"),
    ("hint.needs_rf", "(no effect: RF signal only)"),
    ("shaders.look.guest", "CRT Guest"),
    ("shaders.look.guest.help", "The reference tube: sharp, bright, very adjustable."),
    ("shaders.look.mega_bezel", "Mega Bezel (TV)"),
    ("shaders.look.mega_bezel.help", "A TV round the picture, or its screen alone."),
    ("shaders.look.crt_light", "Light CRT"),
    ("shaders.look.crt_light.help", "Light tubes, for a small graphics card or a handheld."),
    ("shaders.look.crt_classic", "Classic CRT"),
    ("shaders.look.crt_classic.help", "The classic tubes: Lottes, Hyllian, Geom, Mattias."),
    ("shaders.look.royale", "CRT Royale"),
    ("shaders.look.royale.help", "The most detailed tube, and the heaviest."),
    ("shaders.look.composite", "Composite signal"),
    ("shaders.look.composite.help", "The bleeding colours of the console's output, without a tube."),
    ("shaders.look.lcd", "LCD"),
    ("shaders.look.lcd.help", "A handheld's screen."),
    ("shaders.look.smoothing", "Smoothing"),
    ("shaders.look.smoothing.help", "Smoothed pixels, without a tube (in front of a tube, it is the pre-filter)."),
    ("shaders.look.custom", "Custom"),
    ("shaders.look.choose", "Choose a style..."),
    ("shaders.look.title", "Style"),
    ("shaders.look.all_presets", "Every preset of the pack"),
    ("shaders.look.options", "Style options"),
    ("shaders.option.signal", "Signal"),
    ("shaders.option.frame", "TV frame"),
    ("shaders.option.quality", "Quality"),
    ("shaders.option.model", "Model"),
    ("shaders.option.method", "Method"),
    ("shaders.option.curvature", "Curvature"),
    ("shaders.option.scanlines", "Scanlines"),
    ("shaders.option.mask", "Mask"),
    ("shaders.option.brightness", "Brightness"),
    ("shaders.option.reflections", "Reflections"),
    ("shaders.option.artifacts", "Colour artifacts"),
    ("shaders.option.sharpness", "Sharpness"),
    ("shaders.option.black_level", "Raised blacks"),
    ("shaders.option.subpixels", "Subpixel order"),
    ("shaders.choice.yes", "Yes"),
    ("shaders.choice.no", "No"),
    ("shaders.choice.light", "Light"),
    ("shaders.choice.standard", "Standard"),
    ("shaders.choice.advanced", "Advanced"),
    ("shaders.choice.rgb", "RGB"),
    ("shaders.choice.svideo", "S-Video"),
    ("shaders.choice.composite", "Composite"),
    ("shaders.choice.rf", "RF (aerial)"),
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
    ("shaders.choice.sharp", "Sharp"),
    ("shaders.choice.xbrz", "xBRZ"),
    ("shaders.choice.scalefx", "ScaleFX"),
    ("shaders.step.none", "None"),
    ("shaders.step.light", "Light"),
    ("shaders.step.normal", "Normal"),
    ("shaders.step.strong", "Strong"),
    ("shaders.step.darker", "Darker"),
    ("shaders.step.brighter", "Brighter"),
    ("shaders.step.fine", "Fine"),
    ("shaders.step.trinitron", "Trinitron"),
    ("shaders.step.slot", "Slot"),
    ("shaders.step.soft", "Soft"),
    ("shaders.step.sharp", "Sharp"),
    ("shaders.step.rgb", "RGB"),
    ("shaders.step.bgr", "BGR"),
    ("shaders.step.custom", "Custom"),
    ("options.new.mode", "Options mode"),
    ("options.new.mode.simple", "Simple"),
    ("options.new.mode.advanced", "Advanced"),
    ("options.new.widescreen_default", "Widescreen on by default"),
    ("options.new.widescreen_ratio", "Ratio"),
    ("options.new.hack.no_slowdown", "No slowdown"),
    ("options.new.hack.invincible", "Invincible"),
    ("options.new.hack.level_select", "Level select"),
    ("options.new.hack.margin_enemies", "Enemies in the margins"),
    ("options.new.hack.margin_freeze", "Enemies asleep in the margins"),
    ("options.new.hack.margin_freeze_tint", "Asleep enemies in grey"),
    ("options.new.widescreen_line", "Defaults of the games with a widescreen patch; the choices made for a game in its own window come first."),
    ("options.preset.fastest.name", "Fastest"),
    ("options.preset.fastest.summary", "For handhelds and modest machines. The same console with far less work: the pictures and sounds do not change."),
    ("options.preset.fastest.acts", "Fast core (2.5 to 3.5 times less work on the common boards)\nOptimised and experimental Lua\nNo run-ahead\nScripts beside the drawing (Auto)\nAutomatic resolution, no shadows\nCatch-up: only the last late frame is turned into 3D\n3D paused while the 2D is shown\nClassic style"),
    ("options.preset.fast.name", "Fast"),
    ("options.preset.fast.summary", "The fast core, the rest as usual."),
    ("options.preset.fast.acts", "Fast core\nAutomatic resolution\nCatch-up: only the last late frame is turned into 3D\n3D paused while the 2D is shown\nClassic style"),
    ("options.preset.balanced.name", "Balanced"),
    ("options.preset.balanced.summary", "The default settings: the standard core, the controller read in real time."),
    ("options.preset.balanced.acts", "Standard core\nController read in real time\nCatch-up: only the last late frame is turned into 3D\nEnhanced style, no reflections or occlusion"),
    ("options.preset.faithful.name", "Faithful"),
    ("options.preset.faithful.summary", "Every frame goes to 3D; the console's exact rate is offered."),
    ("options.preset.faithful.acts", "Controller read in real time\nCommon hardware defects reproduced\nEvery frame turned into 3D, catch-up included\nEnhanced style: occlusion, pixel shadows (reflections offered)"),
    ("options.preset.most_faithful.name", "Most faithful"),
    ("options.preset.most_faithful.summary", "The most faithful emulation, no compromise. For a desktop machine."),
    ("options.preset.most_faithful.acts", "Fidelity+ (CPU and PPU on the clock edges)\nThe console's exact rate\nOAMADDR write corruption (a few rare games need it)\nEvery frame turned into 3D, catch-up included\nEnhanced style: high-quality occlusion, pixel shadows (reflections offered)"),
    ("setting.emu.fast_core", "Fast core"),
    ("setting.emu.exact_rate", "Console frame rate"),
    ("setting.emu.realtime_input", "Real-time pad"),
    ("setting.emu.late_present", "Late present"),
    ("option.Alignment 0", "Alignment 0"),
    ("option.Alignment 1", "Alignment 1"),
    ("option.Alignment 2", "Alignment 2"),
    ("option.Alignment 3", "Alignment 3"),
    ("option.Blargg's console", "Blargg's console"),
    ("option.2C02G", "2C02G"),
    ("option.2C02 before G", "2C02 before G"),
    ("setting.emu.mmc3_revision", "MMC3 revision"),
    ("option.The cartridge's", "The cartridge's"),
    ("option.MMC3A / MMC6", "MMC3A / MMC6"),
    ("option.MMC3B / MMC3C", "MMC3B / MMC3C"),
    ("setting.emu.cpu_revision", "CPU revision"),
    ("option.RP2A03G and later", "RP2A03G and later"),
    ("option.Letterless RP2A03", "Letterless RP2A03"),
    ("setting.emu.power_on_ram", "Work RAM at power-on"),
    ("setting.emu.power_on_ppu_ram", "Video memory at power-on"),
    ("setting.emu.ppu_revision", "Video chip revision"),
    ("setting.emu.oamaddr_write_corruption", "OAMADDR write corruption"),
    ("option.Zeros", "Zeros"),
    ("option.FCEUX pattern", "FCEUX pattern"),
    ("option.All $FF", "All $FF"),
    ("option.Random", "Random"),
    ("setting.emu.catch_up", "Catch-up when late (frames)"),
    // AMD-041 §3: the title and the four values of the Run-ahead list.
    ("setting.emu.run_ahead", "Run-ahead"),
    ("option.Run-ahead off", "Off"),
    ("option.1 frame (Recommended)", "1 frame (Recommended)"),
    ("option.2 frames", "2 frames"),
    ("option.3 frames", "3 frames"),
    ("option.10 frames", "10 frames"),
    ("option.9 frames", "9 frames"),
    ("option.8 frames", "8 frames"),
    ("option.7 frames", "7 frames"),
    ("option.6 frames", "6 frames"),
    ("option.5 frames", "5 frames"),
    ("option.4 frames", "4 frames"),
    ("setting.emu.lua_smooth_gc", "Smooth Lua memory collection"),
    ("setting.emu.lua_optimized", "Optimized Lua (unsafe)"),
    (
        "setting.emu.lua_experimental",
        "Experimental Lua optimization (needs Optimized Lua)",
    ),
    ("setting.emu.pipeline", "Scripts in parallel with the drawing"),
    ("setting.emu.pause_3d_in_2d", "Pause the 3D in 2D"),
    ("setting.emu.catch_up_last_3d", "Catch-up: 3D of the shown frame only"),
    ("setting.video.half_rate_3d", "3D at 30 fps (game at full speed)"),
    ("setting.video.sbs_3d", "Side by side 3D"),
    ("setting.video.sbs_famicom_3d", "Side by side Famicom 3D System"),
    ("setting.video.sbs_3d_strength", "Side by side 3D strength"),
    ("hint.needs_sbs_3d", "(no effect: the side by side 3D is off)"),
    ("hint.needs_integer_scaling", "(no effect: the scaling is not an integer one)"),
    ("setting.video.dynamic_resolution", "Automatic resolution"),
    ("setting.video.shader_resolution", "Shader resolution"),
    (
        "detail.video.shader_resolution",
        "The share of the screen the slang shaders draw at, stretched over it afterwards: 50 % \
         costs the GPU about a quarter as much (Mega Bezel in time on a phone), for a softer CRT \
         mask and scanlines. Default: 100 %.",
    ),
    ("setting.video.backend", "Graphics API (at the next start)"),
    ("setting.video.widescreen", "Widescreen (ROMs made for it)"),
    ("setting.video.widescreen_extra", "Widescreen extra width"),
    (
        "setting.video.widescreen_strict_edges",
        "Widescreen: wait for whole objects at the drawn edges",
    ),
    ("setting.video.remove_sprite_limit", "Remove the limit of 8 sprites per line"),
    (
        "setting.emu.smooth_scroll_ahead",
        "Smooth scrolling (interpolated from run-ahead)",
    ),
    ("setting.emu.smooth_scroll_3d", "Smooth scrolling in 3D too"),
    (
        "setting.emu.smooth_scroll_view",
        "Show the smooth scrolling's band (red, still sprites green)",
    ),
    ("setting.video.overscan_ntsc_top", "Overscan NTSC: top"),
    ("setting.video.overscan_ntsc_bottom", "Overscan NTSC: bottom"),
    ("setting.video.overscan_ntsc_left", "Overscan NTSC: left"),
    ("setting.video.overscan_ntsc_right", "Overscan NTSC: right"),
    ("setting.video.overscan_pal_top", "Overscan PAL: top"),
    ("setting.video.overscan_pal_bottom", "Overscan PAL: bottom"),
    ("setting.video.overscan_pal_left", "Overscan PAL: left"),
    ("setting.video.overscan_pal_right", "Overscan PAL: right"),
    ("setting.video.overscan_top", "Overscan: top"),
    ("setting.video.overscan_bottom", "Overscan: bottom"),
    ("setting.video.overscan_left", "Overscan: left"),
    ("setting.video.overscan_right", "Overscan: right"),
    ("setting.video.overscan_mode", "Overscan: fit (edges hidden) or resize (enlarged)"),
    ("setting.video.nes_palette", "NES colour palette"),
    ("setting.video.composite_signal", "Composite signal"),
    ("setting.video.emphasis_3d", "Colour emphasis in 3D"),
    ("setting.video.hd_pack_2d", "HD pack in 2D"),
    ("setting.video.hd_pack_3d", "HD pack in 3D"),
    ("setting.video.bezel", "Bezel in 2D"),
    ("bezels.download_all", "Download all the bezels"),
    ("bezels.download_stop", "Stop downloading the bezels"),
    ("bezels.download_started", "Bezels: downloading those not there yet"),
    ("bezels.downloading", "Bezels: {0} of {1}"),
    ("bezels.downloaded", "Bezels: all {0} there"),
    ("bezels.download_failed", "Bezels: {0} of {1} could not be downloaded"),
    ("bezels.download_stopped", "Bezels: download stopped"),
    ("bezels.confirm_title", "Download all the bezels"),
    (
        "bezels.confirm_message",
        "This downloads every NES and Famicom bezel of The Bezel Project: {0} images, about {1} MB, \
         not only those of the games you have. It can take a long while, depending on your \
         connection. Those already downloaded are skipped, and it can be stopped at any time.",
    ),
    ("bezels.confirm_download", "Download"),
    ("bezels.window_title", "Downloading the bezels"),
    ("bezels.window_progress", "{0} of {1}"),
    ("bezels.window_failed", "{0} could not be downloaded (tried again next time)."),
    ("bezels.window_stopping", "Stopping after the bezels being downloaded..."),
    (
        "bezels.window_resume",
        "Downloading again picks up where it stopped: the bezels already there are skipped.",
    ),
    ("setting.video.bezel_rim", "Bezel rim"),
    ("setting.video.bezel_3d", "Bezel in 3D"),
    ("setting.video.rob", "R.O.B.: with the games made for it"),
    ("controls.rob", "R.O.B."),
    ("controls.microphone", "Famicom microphone"),
    ("controls.microphone.intro", "The Famicom's second controller has a microphone, which some Japanese games listen to: blow on Zelda's Pols Voice, haggle in Kid Icarus, sing in Takeshi no Chousenjou. It also drives the microphone of Bandai's Karaoke Studio cartridge."),
    ("controls.microphone.game_uses", "The game in play listens to the microphone."),
    ("controls.microphone.game_ignores", "The game in play is not known to listen to the microphone."),
    ("controls.microphone.held", "Hold the key or the pad control below to speak into it. In the games that listen to the microphone, its pad control is the microphone's, as a Zapper's trigger is: a shortcut on the same control moves to Hotkey + control in those games. The in-game menu also has \"Blow into the microphone\" for them."),
    ("controls.microphone.moves", "Moved to Hotkey + control in microphone games: {0}"),
    ("controls.microphone.shake", "A shake of the pad blows"),
    ("controls.microphone.shake_strength", "How hard"),
    ("controls.microphone.shake_now", "Strongest shake now: {0} g"),
    ("controls.microphone.no_sensor", "No pad with an accelerometer (DualShock 4, DualSense, Switch pads, Wii Remote) is connected."),
    ("controls.microphone.voice", "The computer's microphone hears for it"),
    ("controls.microphone.voice_level", "How loud"),
    ("controls.microphone.voice_error", "The microphone could not be opened: {0}"),
    ("controls.rob.none", "Not there"),
    ("controls.rob.gyro", "Gyro set (Gyromite)"),
    ("controls.rob.blocks", "Block set (Stack-Up)"),
    ("controls.rob.intro", "R.O.B. is plugged into nothing: it stands in front of the screen, reads the game's flashes and presses the second controller's A and B with its trays. Zaxnes draws it on the right of the game."),
    ("controls.rob.enabled", "Put R.O.B. in front of the games made for it (Gyromite, Stack-Up)"),
    ("controls.rob.now", "This game: {0}."),
    ("controls.rob.per_game", "Chosen per game in \"This game\"."),
    ("controls.rob.room", "Its room"),
    ("controls.rob.help", "Over the robot: drag to turn around it, wheel to come closer; the glove picks up a fallen gyro or block and puts it back."),
    ("setting.video.rob_invert_turn", "R.O.B.: invert left/right of its arm"),
    ("handheld.menu.robot_camera", "Camera controls"),
    ("handheld.menu.robot_camera.game", "< Game >"),
    ("handheld.menu.robot_camera.robot", "< R.O.B. >"),
    ("handheld.menu.microphone", "Blow into the microphone"),
    ("setting.video.rob_speed", "R.O.B.: speed of its motors (1 = the real robot)"),
    ("cmd.emulation.rob_put_back", "R.O.B.: put a fallen gyro back"),
    ("controls.rob.put_back.help", "Also a shortcut (G by default), to bind in the shortcuts."),
    ("controls.rob.speed", "Speed of its motors"),
    ("controls.rob.speed.real", "x1.0: the speed of the real R.O.B."),
    ("controls.rob.speed.warning", "WARNING: this is NOT the real R.O.B.'s speed. Its movements and the spinner's run-up are faster than any real robot's; the games were timed for x1.0."),
    ("setting.video.rob_room", "R.O.B.: room"),
    ("setting.video.rob_tv", "R.O.B.: television"),
    ("setting.video.rob_tv_screen", "R.O.B.: game on the television"),
    ("setting.video.rob_room_light", "R.O.B.: room light"),
    ("setting.video.rob_tv_light", "R.O.B.: television light"),
    ("setting.video.rob_flash_light", "R.O.B.: flashes light the room"),
    ("setting.video.rob_stem_marker", "R.O.B.: dot under the held gyro"),
    ("option.Around the picture", "Around the picture"),
    ("option.Over the picture", "Over the picture"),
    ("option.Hidden", "Hidden"),
    ("setting.video.pixel_aspect", "Pixel aspect"),
    ("menu.video.picture_2d", "2D picture"),
    ("menu.video.bezels", "Bezels"),
    ("menu.video.rob", "Virtual R.O.B."),
    ("menu.video.scene_3d", "3D scene"),
    ("menu.video.relief", "Side by side (relief)"),
    ("menu.video.render_2d", "Rendering of the 2D picture"),
    ("menu.video.render_builtin", "Built in"),
    ("menu.video.render_shader", "RetroArch shader (slang)"),
    ("menu.video.replaced_by_shader", "(replaced by the shader)"),
    ("menu.video.shader_needs_wgpu", "(shaders need Vulkan or DirectX 12)"),
    ("menu.video.choose_shader", "Choose a shader..."),
    ("menu.video.for_both", "Both"),
    (
        "menu.video.bezel_with_shader",
        "  with a shader: the Mega Bezel's background",
    ),
    ("overscan.preset", "Preset"),
    ("overscan.preset.global", "Global (its region's)"),
    ("overscan.preset.none", "None (240 lines)"),
    ("overscan.preset.television", "NTSC television (224 lines)"),
    ("overscan.preset.safe", "Careful television (8 on each side)"),
    ("overscan.preset.custom", "Custom"),
    ("option.Auto (console)", "Auto (console)"),
    ("option.8:7 (NTSC)", "8:7 (NTSC)"),
    ("option.Square pixels", "Square pixels"),
    ("option.4:3", "4:3"),
    ("option.Stretch to the window", "Stretch to the window"),
    ("setting.video.scaling", "Scaling of the 2D picture"),
    ("option.Sharp rows, soft columns", "Sharp rows, soft columns"),
    ("option.Robidoux Soft", "Robidoux Soft"),
    ("option.Integer (rows)", "Integer (rows)"),
    ("option.Integer (rows and columns)", "Integer (rows and columns)"),
    ("option.Nearest", "Nearest"),
    ("option.Bilinear", "Bilinear"),
    (
        "setting.video.scaling_fill_height",
        "Integer scaling: cut rows to fill the height",
    ),
    ("setting.video.scanlines", "Scanlines"),
    ("setting.emu.builtin_patches", "Built-in ROM patches (at the next ROM load)"),
    ("setting.audio.volume", "Master volume"),
    ("setting.audio.bg_music", "Menu music"),
    ("setting.audio.mute", "Mute"),
    ("setting.audio.latency_ms", "Output latency (ms)"),
    (
        "setting.audio.classic_output",
        "Classic audio output (v0.4.2)",
    ),
    ("setting.audio.console_profile", "Console audio profile"),
    (
        "detail.audio.console_profile",
        "Makes the sound go through the filters of one real console, measured by the BeesNES emulator: each NES or Famicom model, and each video output, softens the treble and the bass differently and balances the five channels a little differently. The oldest NES (N0260073) also has no short noise mode. None keeps Zaxnes's usual sound. Takes effect at once. Default: none.",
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
    (
        "help.audio.classic_output",
        "Use if the new audio output misbehaves on this device; it has the old, shorter buffer \
         and can crackle.",
    ),
    ("option.System pointer", "System pointer"),
    ("option.RawInput device", "RawInput device (light gun)"),
    ("option.Stick (absolute)", "Stick: its position is the aim"),
    ("option.Stick (relative)", "Stick: moves a sight"),
    ("option.Left stick X", "Left stick X"),
    ("option.Left stick Y", "Left stick Y"),
    ("option.Right stick X", "Right stick X"),
    ("option.Right stick Y", "Right stick Y"),
    // Lot CONTROLLER P3: the notices of a game's devices and of a pad plugged in.
    (
        "notice.ports.zapper",
        "{0} \u{b7} Zapper plugged into port {1} \u{b7} aim: {2}",
    ),
    (
        "notice.ports.zappers",
        "{0} \u{b7} Zappers plugged into ports 1 and 2 \u{b7} aim: {1}",
    ),
    (
        "notice.ports.gun_missing",
        "This game expects a light gun: the mouse aims",
    ),
    ("notice.aim.raw_any", "RawInput gun or mouse"),
    ("notice.aim.raw", "gun {0}"),
    ("notice.aim.stick", "stick of {0}"),
    ("notice.pad.unplugged", "The pad of player {0} is gone: game paused. Resume when it is back."),
    ("notice.pad.plugged", "Controller {0} plugged in \u{b7} plays P{1}"),
    ("setting.input.emulated_menu_button", "Menu = Select + Start"),
    ("setting.input.touch_pad", "Touch pad"),
    ("setting.input.touch_scale", "Touch pad size"),
    ("setting.input.touch_haptic_dpad", "Vibration of the cross"),
    ("setting.input.touch_haptic_buttons", "Vibration of the buttons"),
    ("setting.input.touch_extra", "Rewind and fast forward"),
    ("setting.ui.orientation", "Orientation"),
    ("setting.ui.fullscreen", "Full screen"),
    ("setting.ui.hide_cursor_fullscreen", "Hide the pointer in full screen"),
    ("setting.ui.hide_cursor_show_on_move", "Except while it moves"),
    ("setting.ui.show_fps", "Show the FPS"),
    ("setting.ui.profiler", "Performance measures (log)"),
    ("setting.ui.editor_mode", "Editor mode (MCP server, pens, editor folder)"),
    ("setting.ui.roms_folder", "ROM folder"),
    ("setting.ui.sort_option", "Library sort order"),
    ("setting.ui.key_layout", "Keyboard layout"),
    ("setting.ui.escape_quits", "Esc twice to quit"),
    ("setting.ui.language", "Language"),
    // ----------------------------------- labels of the enumerated values
    ("option.Off", "Off"),
    ("option.Half SBS", "Half SBS (3D TV)"),
    ("option.Full SBS", "Full SBS (glasses, headset)"),
    ("option.Auto", "Auto"),
    ("option.Light", "Light"),
    ("option.Strong", "Strong"),
    ("option.Landscape", "Landscape"),
    ("option.Portrait", "Portrait"),
    ("option.Always", "Always"),
    ("option.Disabled", "Disabled"),
    ("option.Smart", "Smart"),
    ("option.Every refresh", "Every refresh"),
    ("option.Every other refresh", "Every other refresh"),
    ("option.Global", "Global"),
    ("option.Fit", "Fit"),
    ("option.Resize", "Resize"),
    ("option.Default", "Default"),
    ("option.Color", "Colour"),
    ("option.Gradient", "Gradient"),
    ("option.Fantasy", "Fantasy"),
    ("option.None", "None"),
    // RO-5 part 1 (owner request): the two levels of `video.anti_alias` are named FFAA and SMAA by
    // REQ-PERS-017, but AMD-032 §2 renders them as multisampling — 4 samples and 8. The interface
    // says what the user gets; the **domain** labels stay FFAA and SMAA, being what the settings
    // file and the libretro option values hold. Q-107 §7.
    ("option.FFAA", "MSAA 4×"),
    ("option.SMAA", "MSAA 8×"),
    // AMD-060 §2: the fourth level, "sous un libellé propre […] sans toucher aux trois libellés
    // existants". It is the only one of the four that really is SMAA, so the label says which SMAA
    // it is rather than how many samples it takes — there is one.
    ("option.SMAA_DEPTH", "SMAA (depth)"),
    ("option.Native", "Native"),
    ("option.enabled", "enabled"),
    ("option.disabled", "disabled"),
    ("option.A-Z", "A-Z"),
    ("option.Recent", "Recent"),
    ("option.en", "English"),
    ("option.fr", "Français"),
    // ================================================================= RO-1 point 3
    // The detailed tooltip of every row of the desktop options window: what the setting does, what
    // its values mean where they are not obvious, its default (and the handheld one where it
    // differs), what it costs, and what it depends on. `ui::options::tooltip_of` puts the short
    // `help.*` sentence of the amendment first, where there is one, and this paragraph after it.
    //
    // Written from `zax-settings/src/table.rs`, `ui/handheld/defaults.rs`,
    // `docs/PERFORMANCE-HISTORY.md` and the code path that reads each setting — never guessed.
    // Desktop only: the console pages and Android have no hover.

    // ------------------------------------------------------------- Display tab
    (
        "detail.ui.hide_cursor_show_on_move",
        "With the pointer hidden in full screen: it shows while the mouse moves and hides again when it stops. Not in a game whose Zapper aims with a RawInput device (a light gun moves the pointer all the time). Default: on.",
    ),
    (
        "detail.ui.hide_cursor_fullscreen",
        "In full screen, the mouse pointer stays hidden while a game runs, even when it moves (a light gun moves it all the time). It shows again over the menu bar, in a window, with the game paused, or when a Zapper of the game aims with the system pointer (its sight, when shown, is drawn in its place). Default: on.",
    ),
    (
        "detail.ui.fullscreen",
        "Draws the window over the whole screen, without borders. Alt+Enter does the same thing at \
         any time, and so does Video ▸ Full screen. Default: off.",
    ),
    (
        "detail.video.vsync",
        "Ties the picture to the screen's refresh. Off hands each frame over as soon as it is \
         drawn: the lowest delay, and the picture can tear. Every refresh follows the screen, which \
         removes the tearing and caps the render rate at the screen's own (60 frames per second on \
         a 60 Hz panel). Every other refresh halves that again, for a screen whose refresh is far \
         above what the machine can draw. Default: Off on the desktop, Every refresh on a handheld.",
    ),
    (
        "detail.video.frame_rate",
        "How many times a second the 3D scene is redrawn. It is not the speed of the game: the \
         emulation keeps the console's own rate (about 60 frames per second for an NTSC game, 50 \
         for a PAL one) whatever is chosen here. A higher rate makes the camera and the scrolling \
         smoother and costs GPU time in proportion. Vertical synchronisation set to a refresh caps \
         it at the screen's rate. Default: 90.",
    ),
    (
        "detail.video.render_method",
        "Direct draws the 3D scene straight into the window, always at the window's own resolution. \
         Render Tex draws it into a texture first and then puts the texture on the screen, which is \
         what the resolution scale and the automatic resolution need; it costs one full-screen copy \
         per frame. Default: Direct, on both platforms.",
    ),
    (
        "detail.video.res_scale",
        "Draws the 3D scene smaller than the window and stretches it back: a cheap way to buy frame \
         rate with sharpness. 1/2 is a quarter of the pixels, 1/4 a sixteenth. Needs the Render Tex \
         method — under Direct the scene is always drawn at the window's resolution — and the \
         automatic resolution takes the choice over while it is on. Default: Native.",
    ),
    (
        "detail.video.dynamic_resolution",
        "Lets the scale of the scene follow the time the GPU is taking, between native and 1/2, \
         instead of the fixed resolution scale above: the picture softens where a scene is heavy \
         and sharpens again where it is not. Needs the Render Tex method, the OpenGL back end, and \
         a known frame budget — that is, vertical synchronisation or a frame cap. Default: off, on \
         both platforms.",
    ),
    (
        "detail.video.sbs_3d",
        "Shows the 3D scene once for each eye, side by side, for a 3D television, video glasses or          a headset. Half SBS squeezes each eye into half the width (a 3D television in its SBS mode          stretches each half back); Full SBS keeps each eye at full resolution, half the window          each. The two eyes are two cameras a little apart that meet at the game's screen: what a          profile puts in front comes out, what it puts behind goes in. The 2D picture of a game is          then shown in both halves. Costs about twice the drawing of the scene. Default: off.",
    ),
    (
        "detail.video.sbs_3d_strength",
        "How far apart the two eyes of the side by side 3D are: more relief, but harder on the \
         eyes beyond 1.5. 1 is about 2 degrees each side of the camera. Default: 1.",
    ),
    (
        "detail.video.sbs_famicom_3d",
        "For the Famicom 3D System games (JJ, Cosmic Epsilon, Attack Animal Gakuen…) played in 2D          with their 3D mode on: each eye's own picture, as the game drew it for its shutter          glasses, side by side (Half SBS or Full SBS as for the 3D). Off, the left eye's picture          alone is shown. Default: Half SBS (it only acts once the game's own 3D mode is on).",
    ),
    (
        "detail.video.bezel",
        "Draws the game's bezel of The Bezel Project around the 2D picture, when the game has \
         one and is not in widescreen. The picture keeps its place and its size: the bezel is \
         the view's height and its screen is fitted to the picture's width, its rim over the \
         picture's top and bottom rows when the picture fills the height. When the camera \
         moves, the bezel moves, turns and zooms with the picture. A bezel not in the bezels \
         folder of the user data is downloaded the first time it is shown. With a Mega Bezel \
         shader preset, which draws its own television, the bezel's sides fill the room left \
         and right of it instead (the preset is compiled again when the game changes). Can be \
         set for one game. Default: off.",
    ),
    (
        "detail.video.pixel_aspect",
        "The shape of a console pixel, in 2D and in 3D. Auto (console): the shape the console's \
         signal gave it on a television, from the game's region: 8:7 (a pixel 14 % wider than \
         high) for NTSC, about 1.386 for PAL and Dendy. 8:7 (NTSC): 8:7 whatever the region. \
         Square pixels: the picture as the console draws it in memory, as 3dSen shows it, which \
         is how some games were drawn. 4:3: the visible picture (what the overscan leaves, \
         without the widescreen margins) made 4:3. Stretch to the window: the picture fills the \
         view. A widescreen game fills the same width with fewer columns when its pixels are \
         wider. Can be set for one game. Default: square pixels.",
    ),
    (
        "detail.video.scaling",
        "How the 2D picture seen head on is scaled to the screen. Sharp rows, soft columns: it fills the height \
         with sharp lines and soft columns, near a television: the rows enlarged nearest up to 3 \
         times then blended, the columns blended. Robidoux Soft: it fills the height, each \
         screen pixel weighed from the 4 x 4 console pixels around by a soft cubic, the \
         smoothest look, dithering turned into even colours. Sharp: it fills the height, \
         and only the screen pixels that straddle two console pixels blend them, so it stays \
         sharp without black bands (sharp-bilinear). Integer (rows): each console row is the \
         same whole number of screen rows, the largest that fits; the width follows the pixel \
         aspect, so some columns are a screen pixel wider than others. Integer (rows and \
         columns): whole numbers across too, every pixel the same, the pixel aspect rounded to \
         the nearest ratio of two whole numbers (5:4 for 8:7 on a 1080p screen). Nearest: it \
         fills the height, unblended. Bilinear: it fills the height, blended. The 3D scene is \
         not concerned. Can be set for one game. Default: sharp.",
    ),
    (
        "detail.video.scanlines",
        "Scanlines over the 2D picture seen head on, drawn with it (no slang preset needed, so \
         on OpenGL and on Android too, with every scaling, pixel aspect and bezel), as the NES \
         Mini shader draws them: the lower half of each console row darkened and the upper one \
         a little brighter, both less on a bright colour. Best with 3 screen rows or more per \
         console row, an integer scaling at best. Not in 3D. Can be set for one game. Default: \
         off.",
    ),
    (
        "detail.video.scaling_fill_height",
        "With an integer scaling, cuts a few more rows at the top and at the bottom (at most 12 \
         each) when the next whole multiple then fills the height better: 216 rows at 5 times \
         on a 1080p screen instead of 224 at 4 times. The overscan's own values stay as they \
         are. Can be set for one game. Default: off.",
    ),
    (
        "detail.video.bezel_3d",
        "Draws the game's bezel around the 3D scene, as the bezel in 2D does around the picture: \
         the view's height, its screen fitted to the width of the game's plane as the camera \
         at rest shows it. It stays fixed on the screen whatever the camera does. With a Mega \
         Bezel shader preset, its sides fill the room left and right of the preset's \
         television. Can be set for one game. Default: off.",
    ),
    (
        "detail.video.rob",
        "Puts the virtual R.O.B. in front of the games made for it (Gyromite, Stack-Up), on the right of the game. A game can have its own choice in Controls, This game.",
    ),
    (
        "detail.video.rob_room",
        "The floor and the walls of the room the virtual R.O.B. stands in. Off: a plain dark floor, which costs a little less to draw.",
    ),
    (
        "detail.video.rob_tv",
        "The low cabinet and the television the virtual R.O.B. looks at, in front of it in its room.",
    ),
    (
        "detail.video.rob_tv_screen",
        "Shows the game on the television of the robot's room. It is only computed when that screen is in view.",
    ),
    (
        "detail.video.rob_room_light",
        "How strong the light of the robot's room is: 1 is the usual strength, 0 leaves the television's glow alone.",
    ),
    (
        "detail.video.rob_tv_light",
        "How strong the glow of the television is in the robot's room: 1 is the usual strength, 0 none at all.",
    ),
    (
        "detail.video.rob_flash_light",
        "The flashes the game sends to the robot light its room with the screen's colour. Off: the room keeps a steady light.",
    ),
    (
        "detail.video.rob_stem_marker",
        "A blinking dot under the stem of a gyro the robot holds, to see where it will be put down.",
    ),
    (
        "detail.video.rob_invert_turn",
        "The arm turns the other way for the same command: left goes right and right goes left. The spinner, the trays and the holders move to the other side with it, so the game still finds them. The view does not change.",
    ),
    (
        "detail.video.rob_speed",
        "How fast the robot's motors run. 1 is the real R.O.B. Above 1 its movements and the spinner's run-up are that many times faster: this is NOT the real robot's speed, and the games were timed for 1. A spinning gyro slows down as ever.",
    ),
    (
        "detail.video.bezel_rim",
        "Where the rim of the bezel, the edge of its screen, goes. Around the picture: the \
         bezel's screen is fitted to the picture up to where the rim turns opaque, its fading \
         edge over the picture, so that no gap shows between them. Over the picture: the picture fills the \
         bezel's 4:3 screen and the rim passes over its edges, as on a television and in \
         RetroArch. Hidden: the rim is taken off and the picture fills the 4:3 screen. Can be \
         set for one game. Default: around the picture.",
    ),
    (
        "detail.video.hd_pack_2d",
        "Draws the 2D picture with the game's Mesen HD pack (a hires.txt and its pictures), when \
         one is found: in the game's archive (a folder of it holding a hires.txt, chosen for the \
         game as its other extra files: its own name first, then its region tags, then an \
         untagged one), else in HdPacks beside the ROM, then in HdPacks of the user data. Can be \
         set for one game. Default: off.",
    ),
    (
        "detail.video.anti_alias",
        "Smooths the staircase on the slanted edges of the 3D shapes. The first two levels are \
         multisampling — 4 and 8 samples per pixel — so the pixel art of the textures stays \
         sharp. 3dSen calls them FFAA and SMAA, which is also what the settings file and the \
         libretro option hold; Zaxnes draws them as what they are, MSAA 4× and MSAA 8×. SMAA \
         (depth) is a filter instead of extra samples: it draws the scene once and finds the edges \
         in the depth of the picture, so it smooths the shapes without ever touching a texture, and \
         it costs about a third of MSAA 4×'s memory. It leaves the status bar's own outline alone. \
         The cost of all three grows with the resolution. Default: MSAA 4× on the desktop, None on \
         a handheld.",
    ),
    (
        "detail.video.skip_frame",
        "When the emulation has produced no new frame since the last time the scene was drawn, the \
         previous picture is kept instead of drawing the same scene again. Nothing on screen \
         changes — the camera is the one exception, so turn it off if a slow camera move has to be \
         smoother than the game's own rate. Default: on, on both platforms.",
    ),
    (
        "detail.emu.catch_up",
        "How many emulated frames one displayed frame may run when the game has fallen behind, so \
         that it catches up rather than running slow. None lets a displayed frame run only the \
         frames the two rates call for, so a machine that cannot keep up slows the game down \
         instead. The higher the limit, the more a late frame can cost at once. Default: 2 on the \
         desktop, 5 on a handheld.",
    ),
    (
        "detail.emu.catch_up_last_3d",
        "When one displayed frame runs several emulated ones, only the last of them is turned into \
         3D: the others are still emulated in full — the game and its sound are exact — but they \
         are not converted and their script frame hooks do not run. It saves the conversion and the \
         Lua of every frame skipped that way; a profile whose script animates something on every \
         frame can jerk. A profile whose scripts write to the console is left alone: every frame of \
         it is converted. Default: off on the desktop, on a handheld.",
    ),
    (
        "detail.emu.pause_3d_in_2d",
        "While the flat 2D picture is on screen, none of the 3D scene is, so neither the conversion \
         nor the script frame hooks are run; the frame shown when the 3D comes back is converted \
         first. A profile whose scripts write to the console is left alone. Default: off on the \
         desktop, on a handheld.",
    ),
    (
        "detail.emu.lua_smooth_gc",
        "Tunes the garbage collector of the profile scripts so that it does a little work on every \
         frame instead of stopping for one long collection now and then — collections of 100 to \
         300 ms were measured without it. The only difference a script can see is the figure \
         collectgarbage(\"count\") reports. Default: on, on both platforms.",
    ),
    (
        "detail.emu.lua_optimized",
        "Runs the script bindings through optimised paths that use unsafe code: the host's values \
         are reached through C metamethods instead of the safe wrappers, for the same results and \
         less time per access. Off, only the safe paths run. The pipelined frames and the \
         experimental optimisation below both need it. Takes effect at the next game load. \
         Default: off on the desktop, on a handheld.",
    ),
    (
        "detail.emu.pipeline",
        "Runs the scripts and the 3D conversion of a frame on a thread of their own while the frame \
         before it is being drawn, which shows the picture one displayed frame later. Off never \
         does it; Auto does it only while the frames are late; Always does it whenever the game \
         allows it. Needs Optimized Lua — a pipelined frame hands the script runtime to another \
         thread — and is simply off without it. Default: Off on the desktop, Auto on a handheld.",
    ),
    (
        "detail.emu.lua_experimental",
        "On top of Optimized Lua: an UpdateS hook whose source only ever reads fields of shape is \
         given a light shape and no shape2D. Which hooks those are is read from the script when the \
         profile loads, and that reading is a heuristic — a profile it judges wrongly can \
         misbehave, which is what makes this experimental. Takes effect at the next game load. \
         Needs Optimized Lua. Default: off on the desktop, on a handheld.",
    ),
    (
        "detail.video.backend",
        "Which graphics API the window draws with, read once when Zaxnes starts. OpenGL 3.3 is the \
         default and the only choice on a handheld. Vulkan lets post-processing tools such as \
         ReShade read the depth of the 3D scene; DirectX 12 is Windows only and does not work with \
         ReShade yet. Neither Vulkan nor DirectX 12 draws the effects of the Enhanced style, and \
         neither applies the automatic resolution. Default: OpenGL.",
    ),
    (
        "detail.video.max_queued_frames",
        "How many drawn frames the graphics driver may still be working on before Zaxnes waits for \
         the oldest to finish. 2 lets the processor run a frame ahead of the graphics card, which \
         is the smoothest; 1 waits for each frame, which costs frames per second and shortens the \
         delay between a button press and the picture. It applies to the OpenGL back end — Vulkan \
         and DirectX 12 keep a queue of their own — and on a handheld nothing is waited for at 2. \
         Default: 2.",
    ),

    // --------------------------------------------------------- NES picture tab
    (
        "detail.video.emphasis_3d",
        "Some games tint or darken the whole screen through the console's colour emphasis (a pause, a fade, a flash, an underwater level): the console weakens its video signal on two of the three colours. The flat picture always shows it; this shows it in the 3D view too, the whole scene taking the tint the game asks for. A game that changes the emphasis in the middle of the screen gets its most common tint for the whole scene. Default: off.",
    ),
    (
        "detail.video.composite_signal",
        "Fidelity+: the flat picture made the way a television made it from the console's composite signal, generated pixel by pixel as the video chip generates it, then decoded: the colours bleed a little at the edges of objects and the fringes crawl from frame to frame, as on a set plugged in with the yellow cable. The colours of large areas are the console's own signal, not the palette's. Costs some processor time per frame. The 3D view is not affected. Default: off.",
    ),
    (
        "detail.video.nes_palette",
        "Which table of RGB colours the console's 64 colours are shown in, in the flat picture and \
         in the 3D view alike. The console puts out a composite signal, which every emulator \
         decodes into a table of its own; the first entry is 3dSen's own table, the others are \
         those of the main emulators and of a few measured televisions. Nothing but the colours \
         changes. Default: Mesen.",
    ),
    (
        "detail.video.remove_sprite_limit",
        "The console could only draw eight sprites on one scan line, which is why some games \
         flicker: they show their sprites every other frame to share the line. Disabled keeps the \
         limit and the flicker, Always draws them all, and Smart keeps the limit on a line where a \
         game deliberately stacks eight sprites in order to hide the ones behind them — what Mesen \
         does. It changes the flat 2D picture only: the 3D view has every sprite whatever is chosen \
         here. Default: Smart.",
    ),
    (
        "detail.video.overscan_mode",
        "What becomes of the space the overscan margins free. Fit leaves the picture the size it \
         was and simply does not draw the cut edges, so the scene's background shows through there. \
         Resize enlarges what is left until it fills the view again, in 2D. In 3D, the tiles of \
         the cut edges are not drawn and the view does not change. Default: Resize.",
    ),
    (
        "detail.video.overscan_ntsc_top",
        "How many pixel rows are cut from the top of the picture of an NTSC game. A television hid \
         the outermost rows, and many games leave scrolling rubbish there. 0 to 32 pixels; 8 is the \
         usual value for the top and the bottom. What happens to the freed space is the Overscan \
         mode row above. A game can set its own four margins in its options, which then win over \
         these. Default: 8, as most emulators.",
    ),
    (
        "detail.video.overscan_ntsc_bottom",
        "How many pixel rows are cut from the bottom of the picture of an NTSC game. A television \
         hid the outermost rows, and many games leave scrolling rubbish there. 0 to 32 pixels; 8 is \
         the usual value for the top and the bottom. A game can set its own four margins in its \
         options, which then win over these. Default: 8, as most emulators.",
    ),
    (
        "detail.video.overscan_ntsc_left",
        "How many pixel columns are cut from the left of the picture of an NTSC game. 0 to 32 \
         pixels; the sides usually need less than the top and the bottom. A widescreen margin is \
         never cut: the extra picture goes on past this edge. A game can set its own four margins \
         in its options, which then win over these. Default: 0 — the whole picture.",
    ),
    (
        "detail.video.overscan_ntsc_right",
        "How many pixel columns are cut from the right of the picture of an NTSC game. 0 to 32 \
         pixels; the sides usually need less than the top and the bottom. A widescreen margin is \
         never cut: the extra picture goes on past this edge. A game can set its own four margins \
         in its options, which then win over these. Default: 0 — the whole picture.",
    ),
    (
        "detail.video.overscan_pal_top",
        "How many pixel rows are cut from the top of the picture of a PAL game. A PAL television \
         showed more of the picture than an NTSC one, so these four margins are kept apart from the \
         NTSC ones; which pair is used follows the video region on the Emulation tab. 0 to 32 \
         pixels. Default: 0 — the whole picture.",
    ),
    (
        "detail.video.overscan_pal_bottom",
        "How many pixel rows are cut from the bottom of the picture of a PAL game. A PAL television \
         showed more of the picture than an NTSC one, so these four margins are kept apart from the \
         NTSC ones; which pair is used follows the video region on the Emulation tab. 0 to 32 \
         pixels. Default: 0 — the whole picture.",
    ),
    (
        "detail.video.overscan_pal_left",
        "How many pixel columns are cut from the left of the picture of a PAL game. Which pair of \
         margins is used follows the video region on the Emulation tab. A widescreen margin is \
         never cut: the extra picture goes on past this edge. 0 to 32 pixels. Default: 0 — the \
         whole picture.",
    ),
    (
        "detail.video.overscan_pal_right",
        "How many pixel columns are cut from the right of the picture of a PAL game. Which pair of \
         margins is used follows the video region on the Emulation tab. A widescreen margin is \
         never cut: the extra picture goes on past this edge. 0 to 32 pixels. Default: 0 — the \
         whole picture.",
    ),
    (
        "detail.video.widescreen_strict_edges",
        "Only for a ROM patched for the widescreen extension. Where the game has stopped drawing a \
         band of the wider picture, the shapes cut there are left unfinished — drawn with the \
         temporary pattern — until the whole band is back, so that nothing pops into sight \
         half-built. It is off by default because a one-tile object standing in such a band would \
         stay temporary for as long as it is there. It does nothing while the game produces no \
         widescreen margin; the widescreen itself is set for each game, in that game's own options. \
         Default: off.",
    ),

    // -------------------------------------------------------- 3D rendering tab
    (
        "detail.scene.skybox",
        "What is behind the 3D scene. Default takes the game's own background colour, falling back \
         on the colour below for a profile that turns that off. Color fills the background with the \
         colour below. Gradient and Fantasy are drawn from the game's own background colour and \
         palette, so the colour below does not reach them. Default: Default.",
    ),
    (
        "detail.scene.custom_bg_color",
        "The colour behind the scene when the background above is set to Color, and under the \
         Default background for a profile that turns the game's own colour off. The gradient and \
         fantasy skies are drawn from the game's colours and ignore it. Default: black.",
    ),
    (
        "detail.render.visual_style",
        "Enhanced is what the groups below need: the voxel grid and the reflections here, the pixel \
         shadows and the ambient occlusion on the Light and shadows tab. At Classic not one of them \
         is compiled, no extra pass runs and no extra buffer is allocated, so the whole family \
         costs exactly nothing. The Vulkan and DirectX 12 back ends do not draw the Enhanced \
         effects at all. Default: Classic, on both platforms.",
    ),
    (
        "detail.render.style.voxel_grid",
        "Carves a groove into the faces of the scene every 2, 4 or 8 voxels, so that a shape reads \
         as a stack of blocks instead of one solid. The smaller the spacing, the more grooves. A \
         per-pixel cost over the whole picture. Needs the Enhanced style. Default: Off.",
    ),
    (
        "detail.render.style.reflections",
        "Reflects the scene on the floor by marching through the depth buffer. It is the most \
         expensive effect of the Enhanced style, and the four rows under it decide how expensive. \
         Needs the Enhanced style. Default: off.",
    ),
    (
        "detail.render.style.ssr_shine",
        "1 to 5: how much of the scene the floor gives back, from barely damp to a mirror. It \
         changes the look, not the cost. Needs Reflections. Default: 3.",
    ),
    (
        "detail.render.style.ssr_clarity",
        "1 to 5: the higher the value, the longer a reflection stays sharp as it moves away from \
         the object it belongs to; a low value blurs it into the floor. Needs Reflections. \
         Default: 3.",
    ),
    (
        "detail.render.style.ssr_length",
        "1 to 5: how far across the floor a reflection reaches. A longer reflection is more \
         marching steps, so this one does cost. Needs Reflections. Default: 3.",
    ),
    (
        "detail.render.style.ssr_quality",
        "How many steps the march takes and how many times it refines what it finds, which is what \
         decides how few gaps the reflection has: Low is 12 steps and 2 refinements, High 48 and 5, \
         Ultra more again. This is the row to lower first on a small machine. Needs Reflections. \
         Default: High on the desktop, Low on a handheld.",
    ),
    (
        "detail.scene.bend_lr",
        "Degrees; 0 is a flat scene. The steps are 5 degrees between −30 and 30, where a slight \
         bend is worth tuning, and 30 degrees beyond, out to ±180. The whole level is bent, and \
         the camera and the Zapper aim follow it. It costs a little per vertex while any of the \
         three angles is not 0, and nothing at all while all three are 0. A script reaches it as \
         spl.bend_zx, and a script's write lands on the same steps the menu offers. Default: 0.",
    ),
    (
        "detail.scene.bend_tb",
        "Degrees; 0 is a flat scene. The steps are 5 degrees between −30 and 30 and 30 degrees \
         beyond, out to ±180. It costs a little per vertex while any of the three angles is not 0, \
         and nothing at all while all three are 0. A script reaches it as spl.bend_zy, and a \
         script's write lands on the same steps the menu offers. Default: 0.",
    ),
    (
        "detail.scene.arc_h",
        "Degrees; 0 is a flat scene. The steps are 5 degrees between −30 and 30 and 30 degrees \
         beyond, out to ±180. The Arc Center row below chooses what the level bends around. A \
         script reaches it as spl.arc_yx, and a script's write lands on the same steps the menu \
         offers. Default: 0.",
    ),
    (
        "detail.scene.arc_center",
        "The height the arc bends around: the middle of the screen, its bottom edge — eight units \
         below the picture — or one of the three quarters between the two, which put the pivot \
         that fraction of the way down. It does nothing while Arc Horizontal is 0. A script \
         reaches it as spl.arc_center, where 0 and 1 are the two ends, exactly as in 3dSen, and a \
         value in between lands on the nearest quarter. Default: Screen Center.",
    ),
    (
        "detail.scene.bend_2d_mode",
        "A setting of Zaxnes's own: 3dSen always bends the flat rectangle of the 2D mode with the \
         scene, and this is how to keep that rectangle flat while the 3D scene stays curved. It \
         does nothing in 3D mode, and nothing while all three angles are 0. No script reaches it — \
         the original program has no such setting. Default: on, on both platforms.",
    ),
    (
        "detail.render.mesh_algo",
        "How the voxels of a tile are turned into a mesh. GREEDY merges neighbouring faces into \
         the largest rectangles it can without looking at their colour, which gives the fewest \
         triangles; GREEDY_MULTICOLOR merges only faces of the same colour; MARCHING builds a \
         smoothed surface with marching cubes, which rounds the shapes off and costs the most. A \
         profile's shape can ask for an algorithm of its own, which then wins over this. \
         Default: GREEDY.",
    ),

    // --------------------------------------------------- Light and shadows tab
    (
        "detail.light.intensity",
        "How bright the one directional light of the scene is. The slider covers 0.5 to 1.5, 1 \
         being the light as the profile set it; a script or an imported profile may ask for more, \
         and a value of 2 set here survives a profile load. The direction and the colour of the \
         light belong to the profile and have no row. Default: 1.",
    ),
    (
        "detail.render.shadow",
        "Casts the shadow of the scene's shapes from the light, through one shadow map. Off, the \
         shadow pass is not run at all and nothing receives a shadow, which also leaves the pixel \
         shadows below with nothing to change. Which layers cast and which receive belongs to the \
         profile. Default: on on the desktop, off on a handheld, where the pass is worth the frame \
         it costs.",
    ),
    (
        "detail.render.backdrop_lighting",
        "Only some profiles put a backdrop behind the scene at all — it is turned on by a script, \
         and off by default — so on most games this switch shows nothing. Where there is one, the \
         sheen lifts a black surface to about sRGB 26 and gives it the light's tint. It is a \
         per-fragment cost on a surface that can fill the picture: free within the noise on a \
         desktop GPU at 640 × 480 and 1280 × 720, which is why the handheld default is the cheaper \
         one. Default: on on the desktop, off on a handheld.",
    ),
    (
        "detail.render.style.pixel_shadow",
        "Snaps the shadow edge to the game's own pixel grid instead of letting it fall where the \
         geometry says, so a shadow looks drawn rather than computed. It does not add a shadow: it \
         changes how the shadows the switch above casts are drawn, and has nothing to do while \
         those are off. Needs the Enhanced style. Default: off.",
    ),
    (
        "detail.render.style.ao",
        "Darkens the corners and the hollows the light does not really reach, which is a different \
         effect from the shadows above — it needs no light direction and no shadow map. Off costs \
         nothing. MSVO is the original's own method and Depth a cheaper one that works from the \
         depth buffer; this version renders both as Depth, which is why Thickness below is greyed. \
         Needs the Enhanced style. Default: Off.",
    ),
    (
        "detail.render.style.ao_strength",
        "1 to 5: how dark the darkest corner gets. It changes the look, not the cost. Needs ambient \
         occlusion. Default: 3.",
    ),
    (
        "detail.render.style.ao_radius",
        "1 to 5: how far from a corner the shading still reaches. A larger radius spreads the same \
         samples wider, so the shading gets coarser rather than more expensive. Needs ambient \
         occlusion. Default: 3.",
    ),
    (
        "detail.render.style.ao_thickness",
        "1 to 5: how thick a surface is assumed to be when deciding whether it occludes what is \
         behind it. Only the MSVO method uses it, and this version renders MSVO as Depth, so the \
         row is greyed; the value is kept and persisted all the same. Default: 3.",
    ),
    (
        "detail.render.style.ao_quality",
        "How many samples each pixel takes and at what resolution, which is what the occlusion \
         actually costs: Low is 6 samples at half resolution, Medium 10. This is the row to lower \
         first on a small machine. Needs ambient occlusion. Default: Medium on the desktop, Low on \
         a handheld.",
    ),

    // -------------------------------------------------------------- Camera tab
    (
        "detail.camera.fov",
        "The field of view of the 3D camera, in degrees: a small angle flattens the scene and a \
         large one exaggerates its depth. The slider covers 45 to 95 in steps of 5; a script may \
         ask for anything from 10 to 150. Changing it plays no validation sound, the value moving \
         continuously under the mouse. Default: 70.",
    ),
    (
        "detail.camera.frame_picture",
        "The 3D view, at the start of a game and when it is reset, frames the picture as the 2D \
         view does: going from 2D to 3D no longer draws the camera back. Off: the framing of \
         3dSen, the picture over about nine tenths of the height. Default: on.",
    ),

    // --------------------------------------------------------------- Audio tab
    (
        "detail.audio.volume",
        "The gain applied to everything Zaxnes plays, from 0.00 to 1.00. Mute, in the Audio menu, \
         silences the sound without touching this value, so turning mute off brings the same volume \
         back. Changing it plays no validation sound. Default: 1.00.",
    ),
    (
        "detail.audio.latency_ms",
        "How much sound is kept buffered ahead of the device, from 20 to 200 milliseconds. A larger \
         value survives a longer hitch of the main thread without a crackle and delays the sound of \
         a button press by the same amount; a smaller one is more immediate and less forgiving. \
         Above what the core's sample ring can hold — about 138 ms at 48 kHz — it is clamped and \
         the log says so. Changing it empties the buffer and fills it again, which is a short dip. \
         It applies to the default output only — the classic one below has its own fixed buffer, \
         and the row is greyed while that is on. Default: 60 ms.",
    ),
    (
        "detail.audio.classic_output",
        "Puts back the audio output Zaxnes had in version 0.4.2: an output buffer of four blocks \
         of 512 frames, about 43 ms, topped up from the main thread once per drawn frame. Use it \
         if the new output misbehaves on this device. It is the shorter buffer of the two and it \
         sends out a block of silence whenever the emulation is late with its samples, so it can \
         crackle — which is what the new output was written to stop. The output latency setting \
         and the latency, rate and under-run counters of the performance overlay belong to the \
         new output and do nothing here. The choice takes effect when the sound device is \
         reopened, which ticking this box does at once. Default: off.",
    ),

    // ----------------------------------------------------------- Emulation tab
    (
        "detail.emu.game_speed",
        "Runs the game faster or slower, 0 being its normal speed. The scale is not symmetric: the \
         factor is 1 + s/4 above 0 and 1 / (1 − s/4) below, so +8 is three times as fast and −8 a \
         third as fast. The sound follows. There is no separate slow-motion mode — the negative \
         half is it — and the Fast forward shortcut always uses its own +2 (one and a half times), \
         whatever is set here. The value goes back to 0 when a game ends. Changing it plays no \
         validation sound. Default: 0.",
    ),
    (
        "detail.emu.run_ahead",
        "Hides the console's own input delay by emulating one, two or three frames beyond the one \
         on screen and showing the last of them, so a button press takes effect sooner. Each frame \
         asked for costs a whole extra emulated frame plus a state saved and loaded, every \
         displayed frame — which is why a handheld has it off. A game whose profile scripts write \
         to the console is held at 0 while it runs, and the row says so beside it. Default: 1 frame \
         on the desktop, off on a handheld.",
    ),
    (
        "detail.emu.smooth_scroll_ahead",
        "Experimental. On a display faster than the console, draws the scrolling part of the \
         picture between two emulated frames: the picture is shown shifted back to the scroll \
         the run-ahead's real frame drew, and slides to its own over the frame, which spends one \
         of the run-ahead's frames of latency on smoother motion. Status bars and the sprites \
         that move with the camera stay where they are. Nothing happens without run-ahead or at \
         60 frames a second or less. A game whose hack pack reports its own camera uses that \
         instead. The 3D scene follows only with the setting below. While it slides the picture, \
         the overscan's left and right sides are cut at a fixed place on the screen rather than \
         with the picture, and the strip the slide uncovers on the side the camera leaves is \
         filled from the frame before; a slight left and right overscan (a few pixels) may be \
         needed for a clean edge. Default: on, whatever the preset.",
    ),
    (
        "detail.emu.smooth_scroll_3d",
        "Experimental. The smooth scrolling, from the run-ahead or from a hack pack that reports \
         its camera, slides the playfield of the 3D scene too, not only of the 2D picture. The \
         3D is then drawn at the display's rate (120 or 144 times a second rather than 60), which \
         costs on modest machines. Nothing happens at 60 frames a second or less. Default: off, \
         whatever the preset.",
    ),
    (
        "detail.emu.smooth_scroll_view",
        "A debugging view of the setting above: the band of lines the smooth scrolling slides is \
         tinted red and the sprites it holds still are tinted green, so what it moves and what it \
         leaves alone can be seen at a glance. Nothing is tinted while the smooth scrolling does \
         nothing. Default: off.",
    ),
    (
        "detail.emu.auto_tv_mode",
        "Reads the region out of the ROM header when a game is loaded and writes it into the row \
         below, so that a European dump runs at 50 Hz on its own. It is Zaxnes's own default — \
         3dSen has it off — and turning it off is what makes the row below yours to choose. Takes \
         effect at the next ROM load. Default: on.",
    ),
    (
        "detail.emu.tv_mode",
        "Which console the game is emulated as. NTSC runs at about 60 frames per second and PAL at \
         50, with the different timing and sound that go with them; MULTI is run as NTSC; Dendy is \
         the Soviet-era clone, which runs at 50 with a timing of its own. It also chooses which of \
         the two sets of overscan margins applies. It is a profile setting, so loading a profile \
         overwrites it, and so does the automatic detection above while that is on.",
    ),
    (
        "detail.input.emulated_menu_button",
        "A 3dSen setting Zaxnes keeps so that a settings file and a script written for 3dSen read \
         back exactly what they wrote. Nothing in Zaxnes acts on it: the console interface reaches \
         its own menu by holding Select and Start, which is not this setting. Default: off.",
    ),
    (
        "detail.emu.core",
        "Which emulation core runs the game, in a version that has more than one. This one has a \
         single core, so the value is taken modulo 1: anything written here reads back as 0 and \
         nothing uses it. The row is kept because the key is part of the settings file and of the \
         script surface (Setting.Core). Default: 0.",
    ),
    (
        "detail.emu.cartridge_db",
        "Completes what an old iNES header cannot say about a cartridge, from a database of about 10 000 dumps: the chip revision (an MMC3A or an MMC1A, say), the submapper, the real save RAM, the battery, the region. It never changes the mapper number and never touches a NES 2.0 header. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.oam_corruption",
        "A defect of the real console: switching the picture off in the middle of a line damages one row of the sprite memory when the picture comes back, so a few sprites can go missing for a frame. Games written for the console avoid it or live with it. The model follows measurements made on a console (AccuracyCoin); with the power-on at the top of the picture it passes every test program known. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.ppu_bus_conflicts",
        "A defect of the real console: a game that reads video memory while the picture is being drawn collides with what the video chip is reading at that instant, and the value it gets, or a background tile, comes from the wrong place. Most games avoid it; Super Mario Bros. 3 shows it on the line above the floor of its title screen, as the console does. Test programs check it. The delay of a new video address has its own setting. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.oamaddr_bug",
        "A defect of the NES and Famicom video chip (2C02G and later): if a game leaves the sprite memory address at 8 or more when the picture starts, eight bytes of sprite memory are copied over the first eight, so a couple of sprites can take the place of others for a frame. Games written for the console reset that address and never show it. A PAL console does not have this defect, so it never applies there. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.vs_dip_1",
        "Switch 1 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_2",
        "Switch 2 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_3",
        "Switch 3 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_4",
        "Switch 4 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_5",
        "Switch 5 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_6",
        "Switch 6 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_7",
        "Switch 7 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.vs_dip_8",
        "Switch 8 of the eight DIP switches of a VS. System arcade cabinet. Each game gives them its own meaning: difficulty, lives, coins per credit, sometimes the language or a test mode; the game's manual or the operator's card lists them. Only for VS. System games. Takes effect at the next load, as on a cabinet, which reads them when it is switched on. Default: off.",
    ),
    (
        "detail.emu.rainbow_network",
        "Lets games on the Rainbow board (mapper 682, Broke Studio) use your network through the board's Wi-Fi chip: connecting to their game server and downloading files. Off, the chip still works (files, random numbers) but reports no Wi-Fi, and nothing leaves the emulator. Savestates, rewind and replays cannot restore a connection. Takes effect at the next load. Default: off.",
    ),
    (
        "detail.emu.oam_decay",
        "The console keeps its sprites in a memory that fades unless the picture is being drawn: if a game leaves the screen blank for long enough (about 8 frames here, it varies from one console to another) and then shows sprites without sending them again, they come back scrambled. Games written for the console send their sprites every frame and never show it. Run-ahead and rewind restart the delay at every frame, so with them on it never happens. Takes effect at the next load. Default: off.",
    ),
    (
        "detail.emu.power_on_top",
        "Where the video chip is in its picture when the console is switched on. The real console starts at the top of the picture; Zaxnes has always started at the end of it, which shortens the wait of a game for its first frame by a fraction of a frame. On, games start as on the console, a fraction of a frame later than older versions of Zaxnes, so recordings and saved states made right after switching on with an older version can drift. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.ppu_2006_delay",
        "When a game writes a new video address during the picture, the console only takes it three dots later, in the middle of a fetch, which can briefly read a tile from a mixed address. Measured on the console's transistor-level design. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.ppu_2006_glitch",
        "A defect of the video chip: if that new address arrives on the very dot the chip moves to the next tile, the two collide and the scroll position becomes a mix of both, until the game sets it again. Games written for the console avoid it. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.cpu_ppu_alignment",
        "When it is switched on, the console's processor and video chip settle into one of four ways their clocks line up (numbered 0 to 3, as the AccuracyCoin test cartridge numbers them), a different one from one power-on to the next. A few defects depend on it: when a read of video memory made during the picture lands, the open-bus glitch of the $2000 and $2005 writes (alignment 3), the edge pixel of a picture switched off mid-line, and the sprite-memory damage, which a console in alignment 1 or 2 does not show when the picture is switched back on mid-screen. Games written for the console work in all four. Alignment 3 is the one Zaxnes has always followed; Random draws one at each load, as a console does at each power-on. Takes effect at the next load. Default: Alignment 3.",
    ),
    (
        "detail.emu.cpu_apu_parity",
        "At power-on the console's processor and its sound unit start their two-cycle rhythm on one cycle or the other, and the sample channel's timer starts somewhere in its count. It decides whether a sprite transfer takes 513 or 514 cycles and where the sample channel's fetch pauses a read. Zaxnes is the start it has always used; 2A03 netlist the one the transistor-level model of the chip starts with (with it the processor matches that model cycle for cycle); Random draws one at each load, as a console does at each power-on. Games written for the console work with any. Takes effect at the next load. Default: Zaxnes.",
    ),
    (
        "detail.emu.ppu_2000_glitch",
        "A defect of the video chip: a write to its control register that starts on one precise dot of a line can make the next line drawn from the left screen half, and a write to its scroll register that lands on the copy of the scroll can scroll a line or a frame by what was last on the data bus instead. It happens only on some consoles, depending on how the chips lined up when switched on. Games written for the console avoid it. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.exact_rate",
        "Runs the games at the console's own frame rate, 60.0988 images a second on an NTSC console and 50.0070 on a PAL one, instead of a round 60 or 50, and the sound with it, at its true pitch. On a 60 Hz screen an image is shown twice about every ten seconds; a variable refresh rate screen shows every one. Takes effect at once. Default: off.",
    ),
    (
        "detail.emu.late_present",
        "With the real-time pad, the time left before the screen's refresh is spent running the console first, and the picture is drawn just before the refresh, from the console as it stands then. Without it the picture is drawn first and shown at the next refresh, nearly one refresh older than the console. A press shows on screen up to one refresh sooner (about 10 ms at 60 Hz). Needs a computer that draws a frame well within a refresh; if the drawing is late a refresh is missed. Only with the real-time pad on and a refresh to wait for. Takes effect at once. Default: off.",
    ),
    (
        "detail.emu.realtime_input",
        "Reads the pad about every millisecond and runs the console in slices of real time between two screen refreshes, instead of reading the pad once a refresh and running a whole image at once: the game sees a button about 9 ms sooner on average (up to 16 ms), and reads it at the moment it asks for it, as on the console. Not used with run-ahead or while a movie is recorded or played: those keep whole images. Takes effect at once. Default: on."
    ),
    (
        "detail.emu.fast_core",
        "Runs the console several times faster on the common commercial boards (NROM, MMC1, UxROM, CNROM, AxROM, MMC3): the video chip draws a line eight dots at a time, the processor's cycles are counted and handed to the chips at once, the game's waiting loops are counted instead of run. The same console, the same pictures and sounds; other boards run as without it. Made for handhelds. Fidelity+ takes over when both are on. Takes effect at once. Default: off.",
    ),
    (
        "detail.emu.fidelity_plus",
        "Runs the console through the Fidelity+ machine: the effects of the game's accesses to the video chip land on the clock edges measured on the transistor-level model of the chips, instead of on the delays of the standard core. Closest to the console, slower. Under construction: NTSC consoles only so far (PAL and Dendy run as without it). Takes effect at once. Default: off.",
    ),
    (
        "detail.emu.ppu_reset_line",
        "On the front-loading NES the reset line also reaches the video chip: for about half a frame after the console is switched on or the Reset button is pressed, the chip ignores the game's writes to its control, mask, scroll and address registers, and the Reset button sends the picture back to its first line. Off: the top-loading NES and the Famicom, whose video chip does not see the button. Games written for the console wait for it, but some homebrew does not and stays on a blank screen with it. Takes effect at the next load. Default: off.",
    ),
    (
        "detail.emu.palette_corruption",
        "A defect of the video chip: switching the picture off in the middle of a line, or moving the video address out of the colour palette, can change some palette colours. Only modelled for consoles in alignment 2, the one where it was observed reliably, from the measurements of the AccuracyCoin author; the exact colours are an approximation. Games written for the console avoid it. Takes effect at the next load. Default: on.",
    ),
    (
        "detail.emu.cpu_revision",
        "Which revision of the console's processor, which also makes its sound. The RP2A03G and later, the default, are in nearly every console; the letterless RP2A03 of the first Famicoms has a simpler noise channel: no metallic short mode, and a different lowest pitch. Only the noise sounds of some games change. Takes effect at the next load. Default: RP2A03G and later.",
    ),
    (
        "detail.emu.mmc3_revision",
        "Which revision of the MMC3 chip a cartridge that uses it holds. The two count the lines of the picture slightly differently when a game sets the count to zero: the MMC3A and the MMC6 interrupt once, the MMC3B and MMC3C at every line. The cartridge's, the default, takes what the ROM's header and the cartridge database say, which is the MMC3B / MMC3C for nearly every game. Choose a revision only for a test program written for it. Takes effect at the next load. Default: the cartridge's.",
    ),
    (
        "detail.emu.ppu_revision",
        "Which revision of the video chip the console has. The 2C02G, the default and the most common in later consoles, lets a game read the colour palette back; the revisions before it cannot, and a read there returns what the chip read before, as for the rest of its memory. Games written for the console do not read the palette. Takes effect at the next load. Default: 2C02G.",
    ),
    (
        "detail.emu.oamaddr_write_corruption",
        "A defect reported for the 2C02G video chip: setting the sprite memory address copies one row of eight sprite bytes over the row it points to. Several test cartridges checked on consoles pass without it, so it is off; turn it on to imitate a console that shows it. Takes effect at the next load. Default: off.",
    ),
    (
        "detail.emu.power_on_ppu_ram",
        "What the video chip's own memories (colour palette, sprite table and background memory) hold when the console is switched on. Like the work RAM they start with whatever their cells settled to, which differs from one console to the next. Zeros, the default, is what this emulator always did; Blargg's console is the palette a well-known test ROM expects (measured on one console); Random changes at every power-on. Only the first pictures before a game sets its colours can show it. Takes effect at the next load. Default: Zeros.",
    ),
    (
        "detail.emu.power_on_ram",
        "What the console's 2 KiB of work RAM hold when it is switched on. A real NES starts with whatever its memory settled to; most games clear it first, a few read it before. The FCEUX pattern (00 00 00 00 FF FF FF FF), the default, is what FCEUX and BizHawk use and what a few games need; Zeros is what Mesen uses; Random changes at every power-on. Takes effect at the next load. Default: FCEUX pattern.",
    ),
    (
        "detail.emu.engine",
        "Which emulator plays this game: Zaxnes's own core, FCEUX, or NesHawk. It is a choice per \
         game, not a preference, because the reason to reach for another engine is always a \
         particular game. FCEUX is for coverage — a game Zaxnes runs badly, or on a board it \
         does not have. NesHawk is the Rust port of BizHawk's own core, and it is what makes a \
         BizHawk movie replay exactly: a .bk2 recorded on NesHawk plays back on it frame for \
         frame, which no other engine can promise. It takes effect at the next load, since \
         changing engines means starting the machine again. Neither FCEUX nor NesHawk has \
         widescreen, hack packs, a sprite-limit control or run-ahead: those are part of Zaxnes's \
         own machine, and their rows say so while another engine is chosen. A save state made on \
         one engine cannot be loaded on another. Default: Zaxnes.",
    ),

    // ----------------------------------------------------------- Interface tab
    (
        "detail.ui.language",
        "The language of the whole interface — the menus, the windows, the notifications and this \
         tooltip. The change applies at once, with no restart, and is kept for the next launch. A \
         text a translation is missing falls back to English. The console log and the command line \
         stay in English whatever is chosen. Default: the language of the system on a fresh user \
         folder, English where that is not French.",
    ),
    (
        "detail.ui.roms_folder",
        "Which folder the console mode lists games from. Empty means the roms folder beside your \
         Zaxnes data, which is what the field shows in grey, and the --roms option on the command \
         line wins over both. It is written when you press Enter or leave the field; the button \
         beside it opens a folder picker. Nothing else in Zaxnes reads it.",
    ),
    (
        "detail.ui.sort_option",
        "The order the library lists games in: A-Z by title, Recent first by the last time each \
         was played, or Favorites first — the games marked as favourites at the top, each group \
         then by title. Default: A-Z.",
    ),
    (
        "detail.ui.escape_quits",
        "With the RetroArch layout, Esc in game warns, and a second Esc within two seconds quits          the program. Off, Esc does nothing in game; Ctrl+Q always quits. Default: on.",
    ),
    (
        "detail.ui.show_fps",
        "Shows a frame counter in a corner of the picture: the displayed frames per second, which \
         is the render rate and not the speed of the game. Costs nothing worth measuring. \
         Default: off.",
    ),
    (
        "detail.ui.profiler",
        "Measures what each stage of a frame costs — the core, the conversion, the scripts, the \
         draw list, the drawing — and writes the figures beside the frame counter and into \
         logs/zaxnes.log every two seconds. It is a diagnostic, not a setting to play with: the \
         measuring itself takes a little time and the log grows while it is on. Default: off.",
    ),
    (
        "detail.ui.editor_mode",
        "Turns on what is needed to write a 3D profile with an AI agent: the editor folder of \
         your user data is laid out with its documents and templates, an MCP server listens on \
         the loopback so the agent can look at the running game, and the pens let you point at a \
         pattern on screen. It changes nothing about how a game plays or looks; it is for making \
         profiles, not for playing. See docs/EDITOR.md. Default: off.",
    ),

    // ---------------------------------------------------- RetroAchievements tab
    (
        "detail.achievements.enabled",
        "Turns RetroAchievements on: the ROM of each game you start is identified against the \
         server, its achievements are fetched, and unlocks are sent as you earn them. Zaxnes plays \
         in softcore only, so save states, rollback and fast forward all stay allowed and the \
         unlocks count as softcore. Nothing happens until you sign in, above. The four rows below \
         do nothing while this is off. Default: off.",
    ),
    (
        "detail.achievements.sound",
        "Plays a short sound when an achievement unlocks, over the pop-up that announces it. Needs \
         RetroAchievements. Default: on.",
    ),
    (
        "detail.achievements.challenges",
        "Shows a small icon in a corner of the picture for each challenge the game has started — a \
         timed or conditional achievement you are in the middle of. Needs RetroAchievements. \
         Default: off.",
    ),
    (
        "detail.achievements.unofficial",
        "Also loads the achievements the site keeps as unofficial: ones under test, or retired. \
         They can fire wrongly, which is why they are not part of a normal session. Read when a \
         game loads, so it takes a reload to change. Needs RetroAchievements. Default: off.",
    ),
    (
        "detail.achievements.encore",
        "Arms the achievements you have already unlocked again, so that they fire a second time as \
         you replay a game. The server is told as usual; nothing is lost. Read when a game loads, \
         so it takes a reload to change. Needs RetroAchievements. Default: off.",
    ),

    // ------------------------------------------- handheld interface (Rust-only)
    (keys::HANDHELD_GAMES_TITLE, "Games"),
    (keys::HANDHELD_ROMS_EMPTY, "No ROM found. Copy .nes files to {0}"),
    (keys::HANDHELD_TAG_2D, "2D"),
    (keys::HANDHELD_BACK_TO_LIBRARY, "< Back to library"),
    (keys::HANDHELD_PROFILE_FOR, "Profile for {0}"),
    (keys::HANDHELD_HINT_PLAY, "Play"),
    (keys::HANDHELD_HINT_PROFILE, "3D Profile"),
    (keys::HANDHELD_HINT_OPTIONS, "Options"),
    (keys::HANDHELD_HINT_BACK, "Back"),
    (keys::HANDHELD_HINT_JUMP, "A-Z"),
    (keys::HANDHELD_HINT_CHOOSE, "Choose"),
    (keys::HANDHELD_HINT_CHANGE, "Change"),
    (keys::HANDHELD_HINT_REBIND, "Rebind"),
    (keys::HANDHELD_HINT_CANCEL, "Cancel"),
    (keys::HANDHELD_EXIT_HOLD, "Keep Select + Start held to quit"),
    (keys::HANDHELD_MENU_TITLE, "Menu"),
    (keys::HANDHELD_MENU_RESUME, "Resume"),
    (keys::HANDHELD_STATES_SAVE_TITLE, "SAVE — choose a slot"),
    (keys::HANDHELD_STATES_LOAD_TITLE, "LOAD — choose a slot"),
    (keys::HANDHELD_STATES_NO_PICTURE, "No picture"),
    (keys::HANDHELD_HINT_SAVE_HERE, "Save here"),
    (keys::HANDHELD_HINT_LOAD, "Load"),
    (keys::HANDHELD_HINT_PAGE, "Page"),
    (keys::HANDHELD_GAME_OPTIONS_TITLE, "Game options — {0}"),
    (keys::HANDHELD_GAME_OPTIONS_RESET, "Put everything back to global"),
    (keys::HANDHELD_USE_GLOBAL, "Use Global : {0}"),
    (keys::HANDHELD_GLOBAL_VALUE, "Global: {0}"),
    (keys::HANDHELD_OWN_COUNT, "{0} own"),
    (keys::HANDHELD_RUN_AHEAD_FORCED, "(forced to 0: scripts)"),
    (keys::HANDHELD_ZAXNES_ONLY, "(Zaxnes engine only)"),
    (keys::HANDHELD_HINT_GAME_OPTIONS, "Game options"),
    (keys::HANDHELD_HINT_FAVORITE, "Favorite"),
    (keys::HANDHELD_HINT_RESET_ALL, "Reset all"),
    (keys::HACKS_TITLE, "Hacks — {0}"),
    (keys::HACKS_NONE, "No hack is made for this game."),
    (keys::HACKS_PATCH_LIVE_NOTE, "The ROM patch follows the widescreen: turned on or off during a game, it switches at once and the game goes on where it was."),
    (keys::HACKS_PATCH_NOTE, "The ROM patch follows the widescreen when the game starts: turned on or off during a game, it takes effect at the next start."),
    (keys::HACK_WIDESCREEN, "Widescreen"),
    (keys::HACK_RATIO, "Ratio"),
    (keys::HACK_MARGIN, "Extra margin"),
    (keys::HACK_ADVANCED, "Advanced mode (enemies in the margins)"),
    (keys::HACK_ON, "on"),
    (keys::HACK_FORCE, "Force it"),
    (keys::HACKS_FORCED_NOTE, "The widescreen hack of {0}, made for the ROM \u{201c}{1}\u{201d} (CRC {2}), is forced on this one: {3} (CRC {4}). It takes effect when the game starts; if the game does not run with it, take the forcing back."),
    (keys::HACKS_FORCE_QUESTION, "Force it all the same? A ROM hack close to the original stands a good chance of running with it; otherwise the game may crash."),
    (keys::HACKS_FORCE_BUTTON, "Force"),
    (keys::HACKS_PACK_SIGNATURES, "Nor does it have the code the hack changes where it changes it: the hack cannot apply to it."),
    (keys::HACK_COMPAT, "Hack compatibility"),
    (keys::HACK_COMPAT_ORIGINAL, "Original ROM"),
    (keys::HACK_COMPAT_FULL, "Compatible"),
    (keys::HACK_COMPAT_PARTIAL, "Partial"),
    (keys::HACK_COMPAT_NONE, "Incompatible"),
    (keys::HACKS_COMPAT_ORIGINAL, "Original ROM: the hack is made for this one (CRC {0}). It applies whole."),
    (keys::HACKS_COMPAT_FULL, "Compatible - {0}/{1}"),
    (keys::HACKS_COMPAT_FULL_BODY, "Not the original ROM (CRC {0}), but all the code the hack changes is there."),
    (keys::HACKS_COMPAT_PARTIAL, "Partial - {0}/{1}"),
    (keys::HACKS_COMPAT_PARTIAL_BODY, "Some parts don't apply; the game keeps its own there."),
    (keys::HACKS_COMPAT_NONE, "The hack can't apply to this ROM."),
    (keys::HACKS_COMPAT_MAPPER, "Mapper {0}: the hack is made for {1}."),
    (keys::HACKS_COMPAT_REGION, "{0} ROM: this pack is made for a {1} ROM."),
    (keys::HACKS_COMPAT_PART_DIFFERS, "x {0} {1}: the game's code differs at {2}"),
    (keys::HACKS_COMPAT_PART_NEEDS, "x {0}: needs a part that doesn't apply"),
    (keys::HACKS_COMPAT_EXPECTED, "Expected ROM: {0}, CRC {1}"),
    (keys::HACKS_FORCE_SIZE, "Its size is not the one the hack is made for: it cannot be forced either."),
    (keys::HACKS_OTHER_ROM, "The widescreen hack of {0} is made for the ROM \u{201c}{1}\u{201d} (CRC {2}). This ROM does not match it: {3} (CRC {4}). The widescreen cannot be turned on for it."),
    (keys::HACK_OFF, "off"),
    (keys::MENU_HACKS, "Hacks..."),
    (keys::MENU_WIDESCREEN_SETTINGS, "Widescreen settings..."),
    (keys::MENU_AIDS, "Hacks"),
    (keys::MENU_CHEATS, "Cheats..."),
    (keys::MENU_RAM_SEARCH, "RAM search..."),
    (keys::HANDHELD_MENU_CHEATS, "Cheats"),
    (keys::CHEATS_TITLE, "Cheats: {0}"),
    (keys::CHEATS_ALL_ON, "Cheats on"),
    (keys::CHEATS_EMPTY, "No cheat for this game yet: add one below, take some from the cheat database, or find an address with the RAM search."),
    (keys::CHEATS_GENIE_REFUSED, "This engine ignores the Game Genie codes; the RAM codes work."),
    (keys::CHEATS_DELETE, "Delete"),
    (keys::CHEATS_ADD_HEADER, "Add a cheat"),
    (keys::CHEATS_DESCRIPTION, "Description"),
    (keys::CHEATS_CODES, "Codes"),
    (keys::CHEATS_CODES_HINT, "Game Genie (6 or 8 letters), Pro Action Replay (8 digits) or AAAA:VV and AAAA?CC:VV; several joined by +."),
    (keys::CHEATS_ADD, "Add"),
    (keys::CHEATS_DATABASE_HEADER, "Cheat database"),
    (keys::CHEATS_DATABASE_PATH, "Database"),
    (keys::CHEATS_DATABASE_USE, "Use"),
    (keys::CHEATS_DATABASE_BROWSE, "Browse..."),
    (keys::CHEATS_DATABASE_LOOK_UP, "Look up this game"),
    (keys::CHEATS_BUILTIN_DATABASE, "The built-in database (BeesNES, 1958 games). Choose a folder or a zip of sheets, one per ROM named after it (Mesen .json or libretro .cht), to use another."),
    (keys::CHEATS_NO_SHEET, "The database has no sheet for this game."),
    (keys::CHEATS_SHEET, "Sheet: {0}"),
    (keys::CHEATS_MATCH_EXACT, "Made for this ROM."),
    (keys::CHEATS_MATCH_FILE_NAME, "Found by the file name of the ROM."),
    (keys::CHEATS_MATCH_SAME_REGION, "Made for another version of the game: the codes may not work."),
    (keys::CHEATS_MATCH_OTHER_REGION, "Made for another region of the game: the codes may well not work."),
    (keys::CHEATS_ADD_ALL, "Add all (off)"),
    (keys::CHEATS_SKIPPED, "{0} codes of the sheet do not read."),
    (keys::CHEATS_DATABASE_ERROR, "The cheat database does not read: {0}"),
    (keys::CHEATS_NONE_NOTICE, "No cheat for this game"),
    (keys::CHEATS_SELECTED_NOTICE, "Cheat {0}/{1}: {2} ({3})"),
    (keys::CHEATS_STATE_ON, "on"),
    (keys::CHEATS_STATE_OFF, "off"),
    (keys::CHEATS_KEYS_NOTE, "RetroArch keys: T and Y choose a cheat, U turns it on or off."),
    (keys::CHEATS_ACHIEVEMENTS_NOTE, "Cheats are on while RetroAchievements run: what you unlock now, you unlock with their help."),
    (keys::SEARCH_TITLE, "RAM search"),
    (keys::SEARCH_SIZE, "Size"),
    (keys::SEARCH_SIZE_BYTE, "1 byte"),
    (keys::SEARCH_SIZE_WORD, "2 bytes"),
    (keys::SEARCH_SIZE_BCD, "BCD (2 digits a byte)"),
    (keys::SEARCH_SIGNED, "Signed"),
    (keys::SEARCH_START, "New search"),
    (keys::SEARCH_COUNT, "{0} addresses"),
    (keys::SEARCH_NOT_STARTED, "Start a search, play, then keep the addresses whose value changed as you expected: a life lost, a coin taken."),
    (keys::SEARCH_TO_PREVIOUS, "previous value"),
    (keys::SEARCH_TO_DELTA, "previous value plus"),
    (keys::SEARCH_TO_VALUE, "the value"),
    (keys::SEARCH_FILTER, "Filter"),
    (keys::SEARCH_UNDO, "Undo"),
    (keys::SEARCH_CHANGED, "Changed"),
    (keys::SEARCH_UNCHANGED, "Unchanged"),
    (keys::SEARCH_INCREASED, "Increased"),
    (keys::SEARCH_DECREASED, "Decreased"),
    (keys::SEARCH_ADDRESS, "Address"),
    (keys::SEARCH_PREVIOUS, "Previous"),
    (keys::SEARCH_CURRENT, "Now"),
    (keys::SEARCH_SHOWN, "The first {0} are listed."),
    (keys::SEARCH_VALUE, "Value"),
    (keys::SEARCH_ADD_CHEAT, "Add as a cheat"),
    (keys::SEARCH_ADDED, "Cheat added: {0}"),
    (keys::SEARCH_BAD_VALUE, "This value does not fit that size."),
    (keys::SEARCH_NO_GAME, "No game is running."),
    (keys::HANDHELD_HOLD_FOR_SETTINGS, "hold A: settings"),
    (keys::HANDHELD_HINT_HACKS, "WideScreen & Hacks"),
    (keys::SHORTCUT_HOME, "Home"),
    (keys::SHORTCUT_KEYPAD_5, "Keypad 5"),
    (keys::HANDHELD_ARCHIVE_GAMES, "{0} games"),
    (keys::HANDHELD_FILTER_HINT, "Filter (Ctrl+F)"),
    (keys::SHADER_NONE, "none"),
    (keys::SHADER_CHOSEN, "Shader: {0}"),
    (keys::SCREENSHOT_SAVED, "Screenshot: {0}"),
    (keys::SCREENSHOT_FAILED, "The screenshot could not be written"),
    (keys::SHORTCUT_KEYPAD_ADD, "Keypad +"),
    (keys::SHORTCUT_KEYPAD_SUBTRACT, "Keypad -"),
    (keys::SHORTCUT_ESCAPE, "Esc"),
    (keys::STATE_SLOT_CHOSEN, "Slot {0}"),
    (keys::STATE_SLOT_CHOSEN_EMPTY, "Slot {0} (empty)"),
    (keys::STATE_SAVED_TO_SLOT, "Saved to slot {0}"),
    (keys::STATE_SLOT_LOADED, "Slot {0} loaded"),
    (keys::STATE_SLOT_EMPTY, "Slot {0} is empty"),
    (keys::ESCAPE_AGAIN_TO_QUIT, "Press Esc again to quit"),
    (keys::HANDHELD_MENU_SAVE_STATE, "Save state"),
    (keys::HANDHELD_MENU_LOAD_STATE, "Load state"),
    (keys::HANDHELD_MENU_GAME_SPEED, "Game speed"),
    (keys::HANDHELD_MENU_QUIT_TO_LIST, "Quit to ROM list"),
    (keys::HANDHELD_MENU_EXIT, "Exit"),
    ("handheld.hold_to_restart", "hold A: restart"),
    (keys::HANDHELD_MENU_WEB_OPEN_ROM, "Web: open a ROM"),
    (keys::HANDHELD_MENU_WEB_IMPORT_PROFILE, "Web: import a 3D profile"),
    (keys::HANDHELD_MENU_WEB_MANAGE_CACHE, "Web: manage storage"),
    (keys::HANDHELD_OPTION_RENDER_SCALE, "Render scale"),
    (keys::HANDHELD_OPTION_FRAME_CAP, "Frame cap"),
    (keys::HANDHELD_OPTION_CAMERA, "Camera preset"),
    (keys::HANDHELD_OPTION_CONTROLS, "Controls"),
    (keys::HANDHELD_OPTION_REGION, "Region"),
    (keys::HANDHELD_OPTION_OVERSCAN, "Overscan"),
    (keys::HANDHELD_OPTION_CATCH_UP, "Catch-up"),
    (keys::HANDHELD_OPTION_PIPELINE, "Parallel scripts"),
    (keys::HANDHELD_OPTION_OPTIMIZATIONS, "Optimizations"),
    (keys::HANDHELD_REGION_AUTO, "Auto (ROM)"),
    (keys::HANDHELD_OPTION_ADVANCED, "Advanced options"),
    (keys::HANDHELD_OPTION_TOUCH_PAD, "Touch pad"),
    (keys::HANDHELD_OPTION_TOUCH_SCREEN, "Touch screen"),
    (keys::HANDHELD_TOUCH_PAD_ON, "Yes"),
    (keys::HANDHELD_TOUCH_PAD_OFF, "No"),
    (keys::HANDHELD_CAMERA_RESET, "Default view"),
    (keys::HANDHELD_CAMERA_KEPT, "Camera kept"),
    (keys::HANDHELD_CAMERA_RESTORED, "Camera restored"),
    // ----------------------------------- RetroAchievements (Rust-only)
    (keys::TAB_ACHIEVEMENTS, "RetroAchievements"),
    (keys::ACH_LIST, "Achievements of the game"),
    (keys::ACH_LIST_EMPTY, "No achievements: no game is running, or RetroAchievements doesn't know it."),
    (keys::ACH_GRID_STUDYING, "Asking RetroAchievements about this game..."),
    (keys::ACH_GRID_SIGNED_OUT, "Sign in to RetroAchievements (Options > RetroAchievements) to see the achievements."),
    (keys::ACH_GRID_NONE, "No achievements: RetroAchievements doesn't know this game, or it could not be reached."),
    (keys::ACH_ACCOUNT, "Account and options..."),
    (keys::ACH_SIGNED_OUT, "Not signed in."),
    (keys::ACH_SIGNING_IN, "Signing in..."),
    (keys::ACH_SIGNED_IN, "Signed in as {0} ({1} softcore points)."),
    (keys::ACH_USERNAME, "User name"),
    (keys::ACH_PASSWORD, "Password"),
    (keys::ACH_SIGN_IN, "Sign in"),
    (keys::ACH_SIGN_OUT, "Sign out"),
    (keys::ACH_PASSWORD_HINT, "The password goes once to retroachievements.org and is never saved: a token keeps you signed in."),
    (keys::ACH_SOFTCORE_HINT, "Softcore mode: save states, rollback and fast forward stay allowed; the unlocks count as softcore."),
    (keys::ACH_TURN_ON_HINT, "Enable RetroAchievements to sign in."),
    (keys::ACH_UNLOCKED, "Achievement unlocked"),
    (keys::ACH_UNLOCKED_TEXT, "{0} ({1} pts)"),
    (keys::ACH_COMPLETED, "Game completed!"),
    (keys::ACH_COMPLETED_TEXT, "Every achievement of {0} is unlocked."),
    (keys::ACH_GAME_SUMMARY, "{0} of {1} achievements unlocked ({2}/{3} points, softcore)"),
    (keys::ACH_PERCENT, "{0}%"),
    (keys::ACH_GAME_NO_ACHIEVEMENTS, "This game has no achievements yet."),
    (keys::ACH_GAME_UNKNOWN, "RetroAchievements doesn't know this ROM."),
    (keys::ACH_GAME_FAILED, "RetroAchievements: the game's achievements did not load ({0})."),
    (keys::ACH_WELCOME, "RetroAchievements: signed in as {0} ({1} softcore points)."),
    (keys::ACH_SIGN_IN_FAILED, "RetroAchievements: sign-in failed ({0})."),
    (keys::ACH_SERVER_ERROR, "RetroAchievements: {0}"),
    (keys::ACH_DISCONNECTED, "RetroAchievements: the server can't be reached, the unlocks will be sent later."),
    (keys::ACH_RECONNECTED, "RetroAchievements: the waiting unlocks are sent."),
    (keys::ACH_CHALLENGE, "Challenge"),
    (keys::ACH_POINTS, "{0} pts"),
    (keys::ACH_RARITY, "{0} % of players"),
    (keys::ACH_BUCKET_LOCKED, "Locked"),
    (keys::ACH_BUCKET_UNLOCKED, "Unlocked"),
    (keys::ACH_BUCKET_RECENT, "Unlocked this session"),
    (keys::ACH_BUCKET_CHALLENGE, "Challenges under way"),
    (keys::ACH_BUCKET_ALMOST, "Almost there"),
    (keys::ACH_BUCKET_UNOFFICIAL, "Unofficial"),
    (keys::ACH_BUCKET_UNSUPPORTED, "Not supported"),
    (keys::ACH_BUCKET_UNSYNCED, "Waiting for the server"),
    (keys::ACH_KEY_TYPE, "Type"),
    (keys::ACH_KEY_DELETE, "Delete"),
    (keys::ACH_KEY_SHIFT, "Shift"),
    (keys::ACH_KEY_SPACE, "Space"),
    (keys::ACH_KEY_DONE, "OK"),
    ("setting.achievements.enabled", "Enable RetroAchievements"),
    ("setting.achievements.encore", "Encore mode (unlocked achievements fire again)"),
    ("setting.achievements.unofficial", "Test the unofficial achievements"),
    ("setting.achievements.sound", "Unlock sound"),
    ("setting.achievements.challenges", "Show the challenges under way"),
    // --------------------------------------------------------- shaders window
    ("cmd.ui.show_shaders", "RetroArch shaders…"),
    ("cmd.ui.show_shortcuts", "Keyboard shortcuts…"),
    ("cmd.ui.escape_quit", "Esc twice to quit"),
    ("shaders.title", "Shaders"),
    ("shaders.not_built", "This build of Zaxnes has no slang shaders."),
    ("shaders.pack_missing", "This build of Zaxnes was made without its shader pack."),
    ("shaders.needs_wgpu", "The shaders need the Vulkan or DirectX 12 renderer (Graphics API option)."),
    ("shaders.use_vulkan", "Use Vulkan (after a restart)"),
    ("shaders.restart", "Restart Zaxnes to use the new renderer."),
    ("shaders.slot.2d", "2D"),
    ("shaders.slot.2d_ws", "2D widescreen"),
    ("shaders.slot.3d", "3D"),
    ("shaders.slot.3d_ws", "3D widescreen"),
    ("shaders.slot.on_screen", "{0} (on screen)"),
    ("shaders.mode", "Shader"),
    ("shaders.mode.off", "None"),
    ("shaders.mode.preset", "Preset"),
    ("shaders.mode.follow", "Same as {0}"),
    ("shaders.lines", "Picture lines"),
    ("shaders.lines.window", "The window's"),
    ("shaders.lines.console", "240 (the console's pixels)"),
    ("shaders.lines.help", "The lines of the picture the preset reads: 240 give it the console's own pixels, which CRT and pixel-art presets are written for; the window's keep the detail of the 3D scene."),
    ("shaders.frame", "Framing"),
    ("shaders.frame.auto", "Auto"),
    ("shaders.frame.window", "Whole window"),
    ("shaders.frame.picture", "Game picture"),
    ("shaders.frame.help", "What of the 3D scene the preset reads: the whole window, or the scene framed on the game's picture (the NES picture's shape, about 4:3), so that a TV holds the game alone at full size. Auto frames on the picture for the presets that draw a TV or a bezel."),
    ("shaders.follows", "This mode uses the shader of the {0} tab."),
    ("shaders.none", "No shader in this mode."),
    ("shaders.copy", "Copy from"),
    ("shaders.copy.none", "—"),
    ("shaders.copy.help", "Takes the preset, its parameters and its area from another tab; the picture lines stay this tab's."),
    ("shaders.quick", "Recommended:"),
    ("shaders.preset", "Preset"),
    ("shaders.preset.choose", "Choose a preset"),
    ("shaders.menu.recommended", "Recommended for this mode"),
    ("shaders.menu.all", "Every preset of the pack"),
    ("shaders.menu.empty", "The shader pack has not been written to the user folder."),
    ("shaders.family.crt", "CRT TV"),
    ("shaders.family.composite", "Composite signal (NTSC)"),
    ("shaders.family.bezel", "TV with bezel (Mega Bezel)"),
    ("shaders.family.lcd", "Handheld LCD"),
    ("shaders.family.smoothing", "Smoothing / sharp pixels"),
    ("shaders.family.combination", "Combinations"),
    ("shaders.prefilter", "Pre-filter"),
    ("shaders.prefilter.help", "Enlarges or smooths the picture before the preset, as RetroArch's Append does: the passes of both, one after the other."),
    ("shaders.prefilter.none", "None"),
    ("shaders.prefilter.xbrz2", "xBRZ ×2"),
    ("shaders.prefilter.xbrz4", "xBRZ ×4"),
    ("shaders.prefilter.scalefx", "ScaleFX ×3"),
    ("shaders.prefilter.nnedi3_2", "nnedi3 ×2"),
    ("shaders.prefilter.nnedi3_4", "nnedi3 ×4"),
    ("shaders.backend", "Graphics API (at the next start)"),
    ("shaders.backend.gl", "OpenGL: no shaders"),
    ("shaders.backend.vulkan", "Vulkan: shaders"),
    ("shaders.backend.not_built", "OpenGL (this build has no Vulkan)"),
    ("shaders.cost.light", "light"),
    ("shaders.cost.medium", "medium"),
    ("shaders.cost.heavy", "heavy"),
    ("shaders.preset.guest", "CRT Guest Advanced"),
    ("shaders.preset.guest.help", "The most complete CRT tube: scanlines, mask, glow, curvature."),
    ("shaders.preset.easymode", "CRT Easymode"),
    ("shaders.preset.easymode.help", "A simple, light CRT."),
    ("shaders.preset.zfast", "zfast CRT"),
    ("shaders.preset.zfast.help", "The lightest CRT, for weak cards."),
    ("shaders.preset.crt_pi", "CRT Pi"),
    ("shaders.preset.crt_pi.help", "A light CRT written for the Raspberry Pi."),
    ("shaders.preset.nes_mini", "CRT NES Mini"),
    ("shaders.preset.nes_mini.help", "The scanlines of the NES Classic Mini."),
    ("shaders.preset.lottes", "CRT Lottes"),
    ("shaders.preset.lottes.help", "Timothy Lottes's CRT: sharp scanlines and a shadow mask."),
    ("shaders.preset.hyllian", "CRT Hyllian"),
    ("shaders.preset.hyllian.help", "A sharp CRT with bright colours."),
    ("shaders.preset.geom", "CRT Geom"),
    ("shaders.preset.geom.help", "A curved CRT screen."),
    ("shaders.preset.royale", "CRT Royale"),
    ("shaders.preset.royale.help", "A very faithful phosphor mask, for strong cards."),
    ("shaders.preset.guest_ntsc", "CRT Guest NTSC"),
    ("shaders.preset.guest_ntsc.help", "The Guest tube fed by a composite signal, as the NES was plugged in."),
    ("shaders.preset.ntsc_nes", "NES composite"),
    ("shaders.preset.ntsc_nes.help", "The colour bleed of a 256-pixel composite signal, with scanlines."),
    ("shaders.preset.blargg", "Blargg NTSC"),
    ("shaders.preset.blargg.help", "Blargg's NTSC filter, the one of many NES emulators."),
    ("shaders.preset.mega_bezel", "Mega Bezel"),
    ("shaders.preset.mega_bezel.help", "A TV with its bezel, its reflection and its room, at the picture's aspect."),
    ("shaders.preset.mega_bezel_light", "Mega Bezel (light)"),
    ("shaders.preset.mega_bezel_light.help", "The Mega Bezel TV without the reflection, for smaller cards."),
    ("shaders.preset.mega_bezel_reflect", "Mega Bezel (advanced)"),
    ("shaders.preset.mega_bezel_reflect.help", "The Mega Bezel TV with every effect, for strong cards."),
    ("shaders.preset.mega_bezel_screen", "Mega Bezel screen"),
    ("shaders.preset.mega_bezel_screen.help", "The Mega Bezel tube alone over the whole picture, of any width: no 4:3 frame around a widescreen game."),
    ("shaders.preset.mega_bezel_screen_ntsc", "Mega Bezel screen NTSC"),
    ("shaders.preset.mega_bezel_screen_ntsc.help", "The Mega Bezel tube alone, fed by a composite signal."),
    ("shaders.preset.mega_bezel_screen_light", "Mega Bezel screen (light)"),
    ("shaders.preset.mega_bezel_screen_light.help", "The light Mega Bezel tube alone over the whole picture."),
    ("shaders.preset.lcd", "LCD grid"),
    ("shaders.preset.lcd.help", "The pixel grid of a handheld's LCD."),
    ("shaders.preset.sharp", "Sharp pixels"),
    ("shaders.preset.sharp.help", "Square pixels without shimmering at any size."),
    ("shaders.preset.xbrz", "xBRZ"),
    ("shaders.preset.xbrz.help", "Pixel art smoothed into curves."),
    ("shaders.preset.scalefx", "ScaleFX"),
    ("shaders.preset.scalefx.help", "Pixel art smoothed, edges kept sharp."),
    ("shaders.preset.scalefx_guest_hd", "ScaleFX + CRT Guest HD"),
    ("shaders.preset.scalefx_guest_hd.help", "Pixel art smoothed by ScaleFX, then the Guest tube made for a smoothed picture."),
    ("shaders.preset.nnedi3_hyllian", "nnedi3 + CRT Hyllian"),
    ("shaders.preset.nnedi3_hyllian.help", "The picture enlarged four times by nnedi3, then the sharp Hyllian tube."),
    ("shaders.preset.nnedi3_easymode", "nnedi3 + CRT Easymode"),
    ("shaders.preset.nnedi3_easymode.help", "The picture enlarged four times by nnedi3, then the simple Easymode tube."),
    ("shaders.preset.nnedi3_mattias", "nnedi3 + CRT Mattias + scanlines (4K TV)"),
    ("shaders.preset.nnedi3_mattias.help", "The picture enlarged four times by nnedi3, the soft Mattias tube and scanlines over it: for a 4K screen."),
    ("shaders.preset.fakelottes", "Fake Lottes"),
    ("shaders.preset.fakelottes.help", "A light take on the Lottes CRT."),
    ("shaders.preset.mattias", "CRT Mattias"),
    ("shaders.preset.mattias.help", "A soft CRT with a gentle glow."),
    ("shaders.preset.zfast_composite", "zfast CRT composite"),
    ("shaders.preset.zfast_composite.help", "The light zfast CRT with the blur of a composite signal."),
    ("shaders.preset.fakelottes_ntsc", "Fake Lottes NTSC"),
    ("shaders.preset.fakelottes_ntsc.help", "The light Lottes CRT fed by a composite signal."),
    ("shaders.preset.royale_nes_rf", "CRT Royale NES (RF)"),
    ("shaders.preset.royale_nes_rf.help", "The Royale tube fed by the NES's RF output, slot mask: the most faithful, for strong cards."),
    ("shaders.preset.mega_bezel_screen_smooth", "Mega Bezel screen (ScaleFX)"),
    ("shaders.preset.mega_bezel_screen_smooth.help", "The Mega Bezel tube alone, the pixel art first smoothed by ScaleFX."),
    ("shaders.area", "Area"),
    ("shaders.area.auto", "Auto"),
    ("shaders.area.picture", "Picture"),
    ("shaders.area.window", "Whole window"),
    ("shaders.area.help", "Where the preset draws: the picture's rectangle, or the whole window for the presets that draw a TV or a bezel around it (Auto picks the whole window for the Mega Bezel TVs, koko-aio and uborder)."),
    ("shaders.state.compiling", "Compiling…"),
    ("shaders.state.active", "In use"),
    ("shaders.state.refused", "This preset could not be used:"),
    ("shaders.parameters", "Parameters ({0} changed)"),
    ("shaders.parameters.reading", "Reading the parameters…"),
    ("shaders.parameters.none", "This preset has no parameter."),
    ("shaders.parameters.default", "Starting value:"),
    ("shaders.filter", "Filter"),
    ("shaders.reset_all", "Reset all"),
    ("shaders.reset", "Reset"),
    // Lot CONTROLLER P4: the shortcuts page (groups, Hotkey button, names).
    ("shortcuts.group.game", "Game"),
    ("shortcuts.group.speed", "Speed and time"),
    ("shortcuts.group.camera", "3D camera"),
    ("shortcuts.group.states", "States"),
    ("shortcuts.group.window", "Window and app"),
    ("shortcuts.group.vs", "VS. cabinet"),
    ("shortcuts.hotkey.guide", "Guide"),
    ("shortcuts.hotkey.view", "View"),
    ("shortcuts.hotkey.l3", "L3"),
    ("shortcuts.hotkey.none", "(no Hotkey button)"),
    ("shortcuts.name.Menu", "Menu (long press: default view)"),
    ("shortcuts.name.SoftReset", "Soft reset (the console's RESET button)"),
    ("shortcuts.name.FastForward", "Fast forward"),
    ("shortcuts.name.RollBack", "Rewind"),
    ("shortcuts.name.RotLeft", "Camera: turn left"),
    ("shortcuts.name.RotRight", "Camera: turn right"),
    ("shortcuts.name.RotUp", "Camera: tilt up"),
    ("shortcuts.name.RotDown", "Camera: tilt down"),
    ("shortcuts.name.ZoomIn", "Camera: zoom in"),
    ("shortcuts.name.ZoomOut", "Camera: zoom out"),
    ("shortcuts.name.QuickSave", "Quick save"),
    ("shortcuts.name.QuickLoad", "Quick load"),
    ("shortcuts.name.Coin1", "Insert a coin (slot 1)"),
    ("shortcuts.name.Coin2", "Insert a coin (slot 2)"),
    ("shortcuts.name.Service", "Service button"),
    ("shortcuts.name.Microphone", "Famicom microphone (held)"),
    ("shortcuts.name.console.head_on", "2D picture seen head on"),
    ("shortcuts.name.console.camera_memory", "Camera memory (hold: keep, short press: put back)"),
    // Lot CONTROLLER, P5: the Controls window.
    ("cmd.ui.show_barcode", "Barcode reader…"),
    ("barcode.title", "Barcode reader"),
    ("barcode.no_reader", "This game has no barcode reader."),
    ("barcode.hint", "8 or 13 digits"),
    ("barcode.incomplete", "8 or 13 digits (7 or 12: the check digit is added)"),
    ("barcode.check_added", "{0}: check digit added"),
    ("barcode.check_ok", "{0}: valid code"),
    ("barcode.check_own", "{0}: its own check digit (sent as typed)"),
    ("barcode.key.back", "Del"),
    ("barcode.key.clear", "Clear"),
    ("barcode.random", "Random EAN-13 code"),
    ("barcode.swipe", "Swipe (Enter)"),
    ("barcode.swiped", "Swiped: {0}"),
    ("barcode.refused", "Not taken: {0}"),
    ("barcode.camera.none", "Camera mode, but no camera found (Controls, Accessories)."),
    ("barcode.camera.opening", "Opening {0}..."),
    ("barcode.camera.live", "Camera: {0} ({1} x {2})"),
    ("barcode.camera.failed", "{0}: {1}"),
    ("barcode.camera.hint", "Show a card's bars in the red frame; the keyboard still works."),
    ("barcode.known.show", "Known cards >>"),
    ("barcode.known.hide", "Known cards <<"),
    ("barcode.known.title", "Known cards"),
    ("barcode.known.none", "No list of cards was published for this game: type the code printed under the bars, or any product barcode for the games that read everyday ones."),
    ("barcode.known.filter", "Filter"),
    ("cmd.ui.show_controls", "Controls…"),
    ("controls.title", "Controls"),
    ("controls.open", "Controls..."),
    ("controls.section.overview", "Overview"),
    ("controls.section.game", "This game"),
    ("controls.section.players", "Players and controllers"),
    ("controls.section.pads", "Controller buttons"),
    ("controls.section.accessories", "Accessories"),
    ("controls.section.shortcuts", "Shortcuts"),
    ("controls.summary.overview", "The five sections and the three rules."),
    ("controls.summary.game", "What each port of the console holds for the game in play: a controller, a Zapper or nothing, and where that choice comes from."),
    ("controls.summary.players", "Which pad plays player 1 and player 2, the priority of the pad types, and the devices found."),
    ("controls.summary.pads", "The eight NES buttons on each type of pad and on the keyboard."),
    ("controls.summary.accessories", "The Zapper: what aims it, its zone, its trigger."),
    ("controls.summary.shortcuts", "The shortcuts of the keyboard and of the pads, and the pad's Hotkey button."),
    ("controls.scope.game", "kept for each game"),
    ("controls.scope.players", "for every game"),
    ("controls.scope.pads", "per pad type, with exceptions per pad"),
    ("controls.scope.accessories", "per type of accessory"),
    ("controls.scope.shortcuts", "for every game"),
    ("controls.overview.intro", "Everything that is a control is set here. Each section says what its settings apply to."),
    ("controls.rules", "The three rules"),
    ("controls.rule.pads", "Pads are set per type: a new pad plays with the buttons of its type, and an Auto player takes the first connected pad of the highest type of the priority list."),
    ("controls.rule.accessories", "Accessories are set action by action: each action (aim, trigger, shot off the screen) names its device and its control."),
    ("controls.rule.shortcuts", "A pad shortcut whose control an accessory of the game takes becomes Hotkey + control in that game only, and the console menu then opens on a double press of Guide."),
    ("controls.game.none", "No game is running. Start a game to choose what its ports hold: the choice is kept for that game."),
    ("controls.game.console", "Console"),
    ("controls.game.source", "Source: {0}"),
    ("controls.game.driven_by", "Driven by: {0}"),
    ("controls.game.all_auto", "Everything is automatic for this game: Zaxnes plugs what the game database, the cabinet or the profile ask for."),
    ("controls.game.manual", "This game has choices of yours (the lines without the AUTO badge)."),
    ("controls.port.auto", "Auto"),
    ("controls.game.four_players.general", "As the general setting ({0})"),
    ("controls.game.four_players.off", "Off for this game"),
    ("controls.game.four_players.on", "Forced for this game"),
    ("controls.game.reset", "Back to automatic for this game"),
    ("controls.console.auto", "Auto ({0})"),
    ("controls.console.nes", "NES"),
    ("controls.console.famicom", "Famicom"),
    ("controls.console.vs", "VS. System"),
    ("controls.port", "Port {0}"),
    ("controls.auto_badge", "AUTO"),
    ("controls.device.controller", "Controller"),
    ("controls.device.zapper", "Zapper"),
    ("controls.device.nothing", "Nothing"),
    ("controls.source.player", "your choice for this game"),
    ("controls.source.vs", "wiring of the VS. cabinet"),
    ("controls.source.database", "game database"),
    ("controls.source.profile", "3dSen profile"),
    ("controls.source.default", "console default"),
    ("controls.driver.player", "Player {0}: {1}"),
    ("controls.driver.keyboard", "keyboard"),
    ("controls.driver.nobody", "nobody"),
    ("controls.driver.nothing", "nothing is plugged"),
    ("controls.driver.pointer", "the mouse (system pointer)"),
    ("controls.driver.missing", "its device is not there: the mouse aims meanwhile"),
    ("controls.four_players", "Adapter for 4 players"),
    ("controls.four_players.auto", "Auto (the games that take one)"),
    ("controls.four_players.off", "Off"),
    ("controls.four_players.on", "Forced (every game)"),
    ("controls.four_players.help", "Auto: plugged for the games the game database knows as four-player ones, the Four Score for a NES game, the Famicom's adapter for a Japanese one. Forced: plugged for every game, the adapter of the game's console. Never beside a Zapper. Players 3 and 4 only have their pads while an adapter is plugged."),
    ("controls.four_players.now.none", "This game: no adapter for 4 players"),
    ("controls.four_players.now.four_score", "This game: Four Score plugged (players 3 and 4)"),
    ("controls.four_players.now.famicom", "This game: Famicom adapter plugged (players 3 and 4)"),
    ("controls.device.paddle", "Arkanoid paddle"),
    ("controls.device.mouse", "Super NES mouse"),
    ("controls.device.mat", "Mat (Power Pad, Family Trainer)"),
    ("controls.driver.accessory", "set in Accessories"),
    ("controls.four_score", "Four Score (players 3 and 4)"),
    ("controls.four_score.zapper", "Not available while a Zapper is plugged."),
    ("controls.four_score.later", "Set in Players and devices."),
    ("controls.why", "Why this choice"),
    ("controls.why.source", "Source, strongest first"),
    ("controls.why.retained", "retained"),
    ("controls.why.nothing", "says nothing"),
    ("controls.note.vs_zapper", "The VS. Zapper is not emulated yet: the cabinet keeps two controllers."),
    ("controls.player", "Player {0}"),
    ("controls.player.auto", "Auto: {0}"),
    ("controls.player.auto_none", "Auto (no pad yet)"),
    ("controls.player.auto_plain", "Auto"),
    ("controls.player.nobody", "Nobody"),
    ("controls.player.unplugged", "{0} (unplugged)"),
    ("controls.players.keyboard", "The keyboard also plays player 1"),
    ("controls.players.pause", "Pause when a player's pad is unplugged"),
    ("controls.lights", "Light the pads in the player's colour"),
    ("controls.lights.help", "DualShock 4 and DualSense pads take their player's colour, and the colour of none when they play nobody. Off, the program leaves the lights alone (for DS4Windows or Steam)."),
    ("controls.lights.player", "Player {0} light"),
    ("controls.lights.free", "Pad without a player"),
    ("controls.lights.red", "Red"),
    ("controls.lights.blue", "Blue"),
    ("controls.lights.green", "Green"),
    ("controls.lights.pink", "Pink"),
    ("controls.lights.yellow", "Yellow"),
    ("controls.lights.orange", "Orange"),
    ("controls.lights.purple", "Purple"),
    ("controls.lights.cyan", "Cyan"),
    ("controls.lights.white", "White"),
    ("controls.lights.off", "Off"),
    ("controls.priority", "Priority of the pads"),
    ("controls.priority.help", "An Auto player takes the first connected pad of the highest entry. The list is read from the top: the first entry that matches a pad takes it."),
    ("controls.priority.outside", "Not in the list (takes a player only when used): {0}"),
    ("controls.priority.take_over", "A pad higher in the list takes the place of a lower one"),
    ("controls.priority.take_over.help", "When a pad ranked higher than an Auto player's pad is connected, it takes that player and the other pad goes to the next free player. A pad the player chose itself is kept."),
    ("controls.priority.reset", "Default priority"),
    ("controls.priority.signature", "Signature: {0}"),
    ("controls.priority.never", "never reached: {0} above catches it"),
    ("controls.priority.never.badge", "NEVER REACHED"),
    ("controls.signature.advanced", "Advanced: pad signatures"),
    ("controls.signature.help", "A signature tells some pads apart from the others of their type (by their USB ids, their name, what XInput says of them), so that they come before or after them in the list. It only ranks the pad: the pad keeps the buttons of its type. A new signature goes to the top of the list; under the type that also matches its pads it would never be reached."),
    ("controls.signature.device", "Detected pad"),
    ("controls.signature.create", "Create a signature"),
    ("controls.signature.none_detected", "No pad is connected: plug in the pad to make a signature from."),
    ("controls.signature.edit", "Edit"),
    ("controls.signature.delete", "Delete"),
    ("controls.signature.new_title", "New signature from {0}"),
    ("controls.signature.edit_title", "Signature being edited"),
    ("controls.signature.facts", "What the system says of this pad"),
    ("controls.signature.name", "Name"),
    ("controls.signature.criteria", "Criteria: every ticked one must match; a fact the system did not give never matches."),
    ("controls.signature.matches", "Matches now: {0}"),
    ("controls.signature.matches_none", "Matches no connected pad"),
    ("controls.signature.save", "Insert at the top of the list"),
    ("controls.signature.save_edit", "Save"),
    ("controls.signature.cancel", "Cancel"),
    ("controls.signature.problem.name", "Give the signature a name."),
    ("controls.signature.problem.criterion", "Tick at least one criterion, with a value."),
    ("controls.signature.problem.id", "{0}: one to four hexadecimal digits (054C)."),
    ("controls.signature.handheld", "Signatures are created in the Controls window of the desktop version. Here they can be moved and deleted."),
    ("controls.signature.handheld.label", "Pad signatures"),
    ("controls.signature.handheld.count", "{0} in the list"),
    ("controls.criterion.sdl_vendor", "SDL VID"),
    ("controls.criterion.sdl_product", "SDL PID"),
    ("controls.criterion.sdl_revision", "SDL REV"),
    ("controls.criterion.name", "SDL name contains"),
    ("controls.criterion.guid", "GUID"),
    ("controls.criterion.guid.equals", "is exactly"),
    ("controls.criterion.guid.contains", "contains"),
    ("controls.criterion.guid_equals", "GUID is"),
    ("controls.criterion.guid_contains", "GUID contains"),
    ("controls.criterion.xinput_vendor", "XInput real VID"),
    ("controls.criterion.xinput_product", "XInput real PID"),
    ("controls.criterion.sub_type", "XInput sub-type"),
    ("controls.criterion.virtual", "Probably virtual"),
    ("controls.fact.name", "SDL name"),
    ("controls.fact.vendor", "SDL VID"),
    ("controls.fact.product", "SDL PID"),
    ("controls.fact.revision", "SDL REV"),
    ("controls.fact.guid", "GUID"),
    ("controls.fact.path", "Path"),
    ("controls.fact.mapped", "SDL mapping"),
    ("controls.fact.type", "Pad type"),
    ("controls.fact.player", "SDL player index"),
    ("controls.fact.xinput", "XInput"),
    ("controls.fact.not_xinput", "not known to be an XInput device"),
    ("controls.fact.xslot", "XInput slot"),
    ("controls.fact.xsub", "XInput sub-type"),
    ("controls.fact.xvendor", "XInput real VID"),
    ("controls.fact.xproduct", "XInput real PID"),
    ("controls.fact.xrevision", "XInput real REV"),
    ("controls.fact.virtual", "Probably virtual"),
    ("controls.fact.unknown", "unknown"),
    ("controls.fact.yes", "yes"),
    ("controls.fact.no", "no"),
    ("controls.devices", "Devices found"),
    ("controls.devices.device", "Device"),
    ("controls.devices.type", "Type"),
    ("controls.devices.role", "Role now"),
    ("controls.test", "Test"),
    ("controls.test.stop", "Stop"),
    ("controls.test.of", "Test of {0}:"),
    ("controls.test.nothing", "press its controls"),
    ("controls.type.xbox", "Xbox / XInput"),
    ("controls.type.playstation", "PlayStation"),
    ("controls.type.nintendo", "Nintendo"),
    ("controls.type.wiiremote", "Wii Remote"),
    ("controls.type.generic", "Generic pad"),
    ("controls.type.unmapped", "Pad without a mapping"),
    ("controls.type.handheld", "Handheld console"),
    ("controls.type.keyboard", "Keyboard"),
    ("controls.type.mouse", "Mouse or gun (RawInput)"),
    ("controls.role.player", "Player {0}"),
    ("controls.role.aim", "Aims the Zapper (port {0})"),
    ("controls.role.trigger", "Zapper trigger (port {0})"),
    ("controls.role.shortcuts", "Shortcuts"),
    ("controls.role.none", "\u{2014}"),
    ("controls.mouse.left", "Left button"),
    ("controls.mouse.right", "Right button"),
    ("controls.mouse.middle", "Middle button"),
    ("controls.pads.settings_for", "Settings for"),
    ("controls.pads.every", "Every pad of this type"),
    ("controls.pads.this_pad", "{0} only"),
    ("controls.pads.none_connected", "No pad of this type is connected."),
    ("controls.pads.keyboard_set", "Keys of"),
    ("controls.pads.layout", "Face buttons"),
    ("controls.layout.position", "By position (A on the right, B at the bottom)"),
    ("controls.layout.label", "By label (A on A, B on B)"),
    ("controls.pads.left_stick", "The left stick also plays the d-pad"),
    ("controls.pads.button", "NES button"),
    ("controls.pads.control", "Control"),
    ("controls.pads.exception", "(exception)"),
    ("controls.pads.copy", "Copy from another type"),
    ("controls.pads.reset", "Zaxnes defaults"),
    ("controls.pads.clear_exceptions", "Remove this pad's exceptions"),
    ("controls.pads.note", "The other controls of a pad are shortcuts: see the Shortcuts section."),
    ("controls.change", "Change"),
    ("controls.capture.press", "Press a control... ({0} s, Esc: give up)"),
    ("controls.capture.cancel", "Cancel"),
    ("controls.nes.Up", "Up"),
    ("controls.nes.Down", "Down"),
    ("controls.nes.Left", "Left"),
    ("controls.nes.Right", "Right"),
    ("controls.nes.A", "A"),
    ("controls.nes.B", "B"),
    ("controls.nes.Select", "Select"),
    ("controls.nes.Start", "Start"),
    ("controls.remove", "None"),
    ("controls.default", "Default"),
    ("controls.mouse.other", "Button {0}"),
    ("controls.tag.keyboard", "Keyboard"),
    ("controls.tag.mouse", "Mouse"),
    ("controls.tag.player_pad", "P{0}'s pad"),
    ("controls.capture.title", "Press a control"),
    ("controls.capture.nes", "NES button {0}"),
    ("controls.capture.keyboard_of", "keyboard of player {0}"),
    ("controls.capture.listens", "Listening to: {0}"),
    ("controls.capture.device.keyboard", "the keyboard"),
    ("controls.capture.device.pads", "every pad"),
    ("controls.capture.device.raw", "the guns and mice (RawInput)"),
    ("controls.capture.device.mouse", "the mouse"),
    ("controls.capture.combination", "Hold {0} and press a control for a combination ({0} + control)."),
    ("controls.capture.hotkey_refused", "{0} is the Hotkey button: it cannot be bound here."),
    ("controls.capture.received", "Received:"),
    ("controls.capture.used", "Already used by: {0}."),
    ("controls.capture.keep", "Keep and move"),
    ("controls.capture.retry", "Try again"),
    ("controls.accessories.later", "Other accessories (keyboards, Turbo File, Battle Box...): later."),
    ("controls.zapper.intro", "The Zapper of port 2 is the one of most games; the second Zapper is for the games that take two. Each has its own settings."),
    ("controls.zapper.main", "Zapper (port 2)"),
    ("controls.zapper.second", "Second Zapper (port 1)"),
    ("controls.zapper.mode", "Aim"),
    ("controls.zapper.mode.pointer", "System pointer"),
    ("controls.zapper.mode.raw", "Gun or mouse (RawInput)"),
    ("controls.zapper.mode.stick_absolute", "Joystick, absolute"),
    ("controls.zapper.mode.stick_relative", "Joystick, relative"),
    ("controls.zapper.mode.pointer.help", "The mouse pointer (or the finger) aims, through the window."),
    ("controls.zapper.mode.raw.help", "One gun or one mouse of its own, apart from the system pointer."),
    ("controls.zapper.mode.stick_absolute.help", "The position of the stick is the aim: the centre at rest, the edge of the zone with the stick held all the way."),
    ("controls.zapper.mode.stick_relative.help", "The stick moves a sight, which stays where it is when the stick comes back to rest."),
    ("controls.zapper.mode.wiiremote", "Wii Remote (IR camera)"),
    ("controls.zapper.mode.wiiremote.help", "The Wii Remote's camera sees the IR emitters around the screen: point it at the screen. B fires, A shoots off the screen."),
    ("controls.wiimote.hold", "Wii Remote alone: d-pad"),
    ("controls.wiimote.hold.auto", "Automatic"),
    ("controls.wiimote.hold.sideways", "Held sideways (NES pad)"),
    ("controls.wiimote.hold.pointing", "Pointing at the screen"),
    ("controls.wiimote.hold.help", "Which way is up on the d-pad of a Wii Remote without an extension. Automatic: as printed while its camera sees the emitters (a remote used as a Zapper), turned a quarter otherwise. The buttons keep their roles."),
    ("controls.pairing.off", "Turn the Wii Remotes off when Zaxnes closes"),
    ("controls.pairing.system.title", "Wii Remotes: pairing"),
    ("controls.pairing.system.linux", "On Linux, pair the Wii Remote in the system's Bluetooth settings (press its SYNC button, or hold 1 and 2). Zaxnes then finds it by itself, as long as your user may open its hidraw device: see the udev rule in the documentation."),
    ("controls.pairing.system.none", "The Wii Remote is not handled on this system."),
    ("controls.pairing.title", "Wii Remotes: Windows' Bluetooth"),
    ("controls.pairing.intro", "Zaxnes pairs the Wii Remotes with Windows' Bluetooth itself: no need for Windows' settings. A remote paired with its SYNC button (under the battery cover) is kept: it comes back by itself at the press of any button."),
    ("controls.pairing.noradio", "Windows has no working Bluetooth adapter."),
    ("controls.pairing.search", "Search for a Wii Remote"),
    ("controls.pairing.search.help", "Then press the remote's SYNC button."),
    ("controls.pairing.searching", "Searching: press the remote's SYNC button (or hold 1 and 2)..."),
    ("controls.pairing.nothing", "No Wii Remote answered."),
    ("controls.pairing.kept", "{0} paired: it will come back by itself."),
    ("controls.pairing.passing", "{0} connected without a pairing: it will need a search each time (use SYNC rather than 1 and 2)."),
    ("controls.pairing.failed", "{0} could not be connected (error {1})."),
    ("controls.pairing.always", "Keep searching"),
    ("controls.pairing.always.help", "Remotes are linked as soon as SYNC is pressed or 1 and 2 are held, without the button above. A search that never stops can disturb other Bluetooth devices (audio)."),
    ("controls.pairing.known", "Remotes Windows remembers:"),
    ("controls.pairing.known.help", "A remote that no longer comes back (paired with a console since): forget it, then search again."),
    ("controls.passthrough.title", "Wii Remotes: dedicated Bluetooth adapter"),
    ("controls.passthrough.intro", "A Bluetooth adapter given to Zaxnes alone, as Dolphin's passthrough does: the remotes paired with it reconnect at the press of a button, without Windows' Bluetooth. The adapter stops being a Bluetooth adapter for Windows while it has the WinUSB driver: never choose the one your other devices use."),
    ("controls.passthrough.adapter", "Adapter"),
    ("controls.passthrough.adapter.none", "None"),
    ("controls.passthrough.adapter.absent", "{0} (not plugged in)"),
    ("controls.passthrough.refresh", "Look again"),
    ("controls.passthrough.driver.unknown", "driver unknown"),
    ("controls.passthrough.driver.ready", "WinUSB driver: ready."),
    ("controls.passthrough.driver.restore", "Give it back to Windows"),
    ("controls.passthrough.driver.needed", "This adapter has Windows' Bluetooth driver. Zaxnes can put the WinUSB driver of Windows on it (administrator rights asked); Windows then no longer uses it for Bluetooth until you give it back."),
    ("controls.passthrough.driver.libusbk", "This adapter has the libusbK driver, as Dolphin's guide sets it: Dolphin can use it, Zaxnes cannot yet. Zaxnes can put the WinUSB driver of Windows on it instead (administrator rights asked); whether Dolphin still takes it with WinUSB is not confirmed."),
    ("controls.passthrough.driver", "Driver"),
    ("controls.passthrough.driver.install", "Install the WinUSB driver"),
    ("controls.passthrough.driver.running", "Waiting for Windows..."),
    ("controls.passthrough.enabled", "Use this adapter for the Wii Remotes"),
    ("controls.passthrough.retry", "Try again"),
    ("controls.passthrough.failed", "The adapter stopped answering: {0}"),
    ("controls.passthrough.up", "Adapter {0}, remotes connected: {1}"),
    ("controls.passthrough.starting", "The adapter is starting..."),
    ("controls.passthrough.sync", "SYNC"),
    ("controls.passthrough.sync.help", "then press the red SYNC button of the remote, under its battery cover."),
    ("controls.passthrough.paired", "Remotes paired:"),
    ("controls.passthrough.connected", "connected"),
    ("controls.passthrough.forget", "Forget"),
    ("controls.passthrough.dolphin", "Dolphin.ini"),
    ("controls.passthrough.dolphin.find", "Use the one found"),
    ("controls.passthrough.dolphin.missing", "This file is not there."),
    ("controls.passthrough.dolphin.help", "Optional: Dolphin's configuration file. The pairings are then read from it and written to it, so that a remote paired in one program works in the other with the same adapter. Close Dolphin while Zaxnes uses the adapter."),
    ("controls.zapper.ir.layout", "IR emitters"),
    ("controls.zapper.ir.square", "Square (two bars, above and below)"),
    ("controls.zapper.ir.square.help", "Four emitters at the corners of a rectangle: two bars, one above and one below the screen (the OpenFIRE layout)."),
    ("controls.zapper.ir.diamond", "Diamond (middle of each edge)"),
    ("controls.zapper.ir.diamond.help", "Four emitters at the middle of the screen's edges."),
    ("controls.zapper.ir.bar", "One sensor bar"),
    ("controls.zapper.ir.bar.help", "One Wii sensor bar: the aim is only exact where it was calibrated."),
    ("controls.zapper.ir.guide", "Where to put the emitters"),
    ("controls.zapper.ir.guide.square", "Two emitters above the screen and two below, on the marks: a third in from each side. Two sensor bars also do, centred above and below."),
    ("controls.zapper.ir.guide.diamond", "One emitter at the middle of each edge of the screen, on the marks."),
    ("controls.zapper.ir.guide.bar", "One sensor bar centred above the screen (or below it)."),
    ("controls.zapper.ir.guide.note", "A few centimetres off is fine: the calibration takes it up."),
    ("controls.zapper.ir.bar.hint", "Two emitters or fewer are seen: with a plain sensor bar, choose \"One sensor bar\" above."),
    ("controls.zapper.ir.sensitivity", "Camera sensitivity"),
    ("controls.zapper.ir.smoothing", "Steady the aim"),
    ("controls.zapper.ir.level", "Level {0}"),
    ("controls.zapper.ir.seen", "Emitters seen: {0} of 4"),
    ("controls.zapper.ir.none", "The remote is not there, or its camera sees nothing yet."),
    ("controls.zapper.ir.calibrate.note", "Aim at each corner of the screen and pull the trigger (B)."),
    ("controls.zapper.gunmote", "Import from Gunmote..."),
    ("controls.zapper.gunmote.help", "Its emitter layout and its calibration (settings.json and CalibrationData.json in Gunmote's folder)."),
    ("controls.zapper.gunmote.title", "Gunmote's folder"),
    ("controls.zapper.gunmote.nothing", "Nothing to import in that folder."),
    ("controls.zapper.gunmote.done", "Imported: {0}."),
    ("controls.zapper.gunmote.done_calibrated", "Imported: {0}, with its calibration."),
    ("notice.aim.remote", "camera of {0}"),
    ("controls.zapper.pad", "Pad"),
    ("controls.zapper.pad.player", "Player {0}'s pad"),
    ("controls.zapper.pad.player_now", "Player {0}'s pad ({1})"),
    ("controls.zapper.pad.missing", "This pad is not connected: the mouse aims meanwhile."),
    ("controls.zapper.axis", "Axis {0}"),
    ("controls.zapper.axis.named", "Axis {0} \u{b7} {1}"),
    ("controls.zapper.axis.left_x", "left stick X"),
    ("controls.zapper.axis.left_y", "left stick Y"),
    ("controls.zapper.axis.right_x", "right stick X"),
    ("controls.zapper.axis.right_y", "right stick Y"),
    ("controls.zapper.axis.left_trigger", "left trigger (L2)"),
    ("controls.zapper.axis.right_trigger", "right trigger (R2)"),
    ("controls.zapper.axis.horizontal", "Horizontal axis"),
    ("controls.zapper.axis.vertical", "Vertical axis"),
    ("controls.zapper.axis.invert", "Invert"),
    ("controls.zapper.detect", "Detect: push right, then down"),
    ("controls.zapper.detect.right", "Push the stick to the right..."),
    ("controls.zapper.detect.release", "Let the stick go..."),
    ("controls.zapper.detect.down", "Push the stick down..."),
    ("controls.zapper.detect.done", "Both axes are found."),
    ("controls.zapper.dead_zone", "Dead zone"),
    ("controls.zapper.speed", "Sight speed"),
    ("controls.zapper.zone", "Aim zone"),
    ("controls.zapper.zone.visible", "Visible picture, without the overscan"),
    ("controls.zapper.zone.picture", "Whole picture, 256x240"),
    ("controls.zapper.zone.window", "Whole window"),
    ("controls.zapper.zone.visible.help", "The full travel covers the part of the game picture that is shown, whatever the camera, the zoom or the widescreen."),
    ("controls.zapper.zone.picture.help", "The full travel covers the whole game picture, the sides the overscan cuts included."),
    ("controls.zapper.zone.window.help", "The full travel covers the window; the aim then goes through the 3D camera, as the mouse does."),
    ("controls.zapper.zone.gun", "The zone is for a mouse that moves a sight. A gun that reports a point of the screen always aims at the screen."),
    ("controls.zapper.crosshair", "Sight picture"),
    ("controls.zapper.crosshair.default", "Built-in cross"),
    ("controls.zapper.crosshair.title", "Choose a sight"),
    ("controls.zapper.crosshair.help", "The PNG files of {0} (512 pixels at most, transparency kept)."),
    ("controls.zapper.crosshair.none", "No picture in the folder yet: put PNG files there, then look again."),
    ("controls.zapper.crosshair.refresh", "Look again"),
    ("controls.zapper.crosshair.close", "Close"),
    ("controls.zapper.reach", "Light seen around the aim (pixels)"),
    ("controls.zapper.reach.help", "A real Zapper's lens takes in a patch of the screen, not a point: the gun sees light this many pixels around where it aims. 0 is the exact pixel under the sight (the strictest); 4 is the default."),
    ("controls.zapper.sight", "Show the sight"),
    ("controls.zapper.sight.pointer", "The system pointer is the sight. In full screen with the pointer hidden (Options, Display), this sight is drawn in its place; without it, the pointer shows."),
    ("controls.zapper.raw.device", "Device"),
    ("controls.zapper.raw.all", "Every gun and mouse"),
    ("controls.zapper.raw.none", "No RawInput device found (Windows only)."),
    ("controls.zapper.raw.kind.all", "Every mouse together moves the sight by steps: nothing to calibrate. Choose one device to aim with a light gun."),
    ("controls.zapper.raw.kind.point", "This device reports a point of the screen, as a light gun does: the sight goes where it points."),
    ("controls.zapper.raw.kind.steps", "This device moves by steps, as a mouse does: it pushes the sight, nothing to calibrate. The aim zone below sets what its travel covers."),
    ("controls.zapper.raw.kind.unknown", "Move the device or press one of its buttons: what it is (a light gun or a mouse) shows here."),
    ("controls.zapper.calibrate.how", "The calibration is for a light gun only, once, if its sight falls beside where it points: aim at each corner of the screen in turn and pull the trigger. Without one, the gun's own point is used as it is."),
    ("controls.zapper.gun_area", "What the gun covers"),
    ("controls.zapper.gun_area.screen", "The whole screen"),
    ("controls.zapper.gun_area.centred-4-3", "A centred 4:3 area"),
    ("controls.zapper.gun_area.help", "As set in the gun's own tool (the 4:3 mode of a GUN4IR, for one). A gun set up there aims right away: the calibration below is optional."),
    ("controls.barcode", "Barcode reader"),
    ("controls.keyboard", "Keyboard and tape"),
    ("controls.keyboard.intro", "Family BASIC and Playbox BASIC are typed on the Famicom keyboard, and save programs on tape (the Data Recorder); the Subor learning machines' cartridges on the Subor keyboard, some with its mouse. Excitebike, Wrecking Crew, Mach Rider and Lode Runner save the levels made in their editor on tape too."),
    ("controls.keyboard.typing", "The PC keyboard types on the game's keyboard (Scroll Lock)"),
    ("controls.keyboard.typing.detail", "While it types, the keyboard plays no player and runs no shortcut. Letters follow what the keys print; GRPH = left Alt, KANA = right Alt, STOP = Pause or End, CLR HOME = Home, DEL = Backspace, the JIS symbols right of P, L and 0."),
    ("controls.keyboard.typing.subor", "The Subor keyboard is a PC keyboard: every key is its own (letters as they print, the keypad, F1 to F12)."),
    ("controls.keyboard.typing.pc", "This keyboard is laid out as a PC's: each key types its own (letters as they print, the keypad, F1 to F12)."),
    ("controls.keyboard.subor_mouse", "Subor's mouse is set in the Mouse tab, as the Super NES mouse."),
    ("controls.keyboard.no_keyboard", "The game in play has no keyboard."),
    ("controls.keyboard.tape", "Data Recorder"),
    ("controls.keyboard.no_recorder", "The game in play saves nothing on tape."),
    ("controls.keyboard.stopped", "Stopped."),
    ("controls.keyboard.recording", "Recording: {0}"),
    ("controls.keyboard.playing", "Playing: {0} / {1}"),
    ("controls.keyboard.record", "Record"),
    ("controls.keyboard.stop", "Stop"),
    ("controls.keyboard.play", "Play a tape (newest first):"),
    ("controls.keyboard.no_tapes", "No tape yet: record one, or put a tape file (MesenCE's format) in the folder."),
    ("controls.keyboard.saved", "Tape saved: {0}"),
    ("controls.keyboard.folder", "Open the tapes' folder"),
    ("keyboard.typing_on", "Famicom keyboard: typing (Scroll Lock to play)"),
    ("keyboard.typing_off", "Famicom keyboard: off, the keyboard plays (Scroll Lock to type)"),
    ("keyboard.no_recorder", "The game in play has no Data Recorder."),
    ("controls.barcode.intro", "The Bandai Datach games (Dragon Ball Z, SD Gundam Wars, Ultraman Club, Yu Yu Hakusho, J.League, Battle Rush, Crayon Shin-chan) and Barcode World read cards: the game takes the digits under the bars. Yu Yu Hakusho and Barcode World take any product's barcode."),
    ("controls.barcode.source", "The code comes from"),
    ("controls.barcode.typed", "The code typed (reader window: keyboard, keypad, random code, known cards)"),
    ("controls.barcode.camera", "A camera"),
    ("controls.barcode.camera.unavailable", "This build of Zaxnes has no camera support."),
    ("controls.barcode.camera.refresh", "Refresh"),
    ("controls.barcode.camera.error", "No camera list: {0}"),
    ("controls.barcode.camera.none", "No camera found."),
    ("controls.barcode.camera.hint", "The reader window (Ctrl+B) shows what the camera sees; a card it reads is swiped. Hold the card 15 to 25 cm away, in good light."),
    ("controls.barcode.open", "Open the reader (Ctrl+B)"),
    ("controls.barcode.game", "This game reads cards."),
    ("controls.zapper.calibrate", "Calibrate (aim at the 4 corners)"),
    ("controls.zapper.calibrate.choose", "Choose one precise device first."),
    ("controls.zapper.calibrated", "calibrated"),
    ("controls.zapper.not_calibrated", "not calibrated"),
    ("controls.zapper.calibration.forget", "Forget"),
    ("controls.zapper.gun_note", "An absolute gun always aims at the screen: its calibration says where the four corners are."),
    ("controls.zapper.calibration.aim", "Aim at the {0} corner and pull the trigger ({1}/4)."),
    ("controls.zapper.calibration.pull", "The gun reports a position: pull its trigger on the corner."),
    ("controls.zapper.calibration.no_emitters", "The camera follows no emitter yet: aim at the middle of the screen so that it sees the four of them once. After that, one in sight is enough."),
    ("controls.zapper.calibration.ir_legend", "Dots: what the camera sees. Rings: where the four emitters are, out of the white frame when out of its sight."),
    ("controls.zapper.calibrate.targets", "Calibrate (aim at the 4 targets)"),
    ("controls.zapper.calibrate.margin", "Targets' margin"),
    ("controls.zapper.calibrate.margin.help", "How far inside the whole screen (not the window) the four calibration targets stand. A larger margin keeps more emitters in the camera's sight; 0 % aims at the screen's own corners. The aim still covers the whole screen."),
    ("controls.zapper.calibration.aim_target", "Aim at the {0} target and pull the trigger ({1}/4)."),
    ("controls.zapper.calibration.full_screen", "The targets are placed in the whole screen and this window does not show them all: put Zaxnes in full screen (Alt+Enter)."),
    ("controls.zapper.calibration.no_point", "This device reports no point of the screen yet (move it; a plain mouse cannot be calibrated)."),
    ("controls.zapper.calibration.failed", "These four corners enclose nothing: start again. Escape: give up."),
    ("controls.zapper.calibration.leave", "Escape, or View + Menu on a pad: give up."),
    ("controls.zapper.corner.top_left", "top left"),
    ("controls.zapper.corner.top_right", "top right"),
    ("controls.zapper.corner.bottom_right", "bottom right"),
    ("controls.zapper.corner.bottom_left", "bottom left"),
    ("controls.zapper.actions", "Actions"),
    ("controls.zapper.action", "Action"),
    ("controls.zapper.triggers", "Triggered by (two at most)"),
    ("controls.zapper.hyper_shot", "Bandai Hyper Shot in the game that asks for one"),
    ("controls.zapper.hyper_shot.help", "Space Shadow is played with this gun, which has buttons of its own besides the trigger: they are set in the table below. Player 1's pad and keys press them too. Unticked, the game gets a plain Zapper."),
    ("controls.zapper.action.grenade", "Hyper Shot: grenade (B)"),
    ("controls.zapper.action.start", "Hyper Shot: Start"),
    ("controls.zapper.action.select", "Hyper Shot: Select"),
    ("controls.zapper.action.up", "Hyper Shot: up"),
    ("controls.zapper.action.down", "Hyper Shot: down"),
    ("controls.zapper.action.left", "Hyper Shot: left"),
    ("controls.zapper.action.right", "Hyper Shot: right"),
    ("controls.zapper.paddle", "Arkanoid paddle"),
    ("controls.zapper.mouse", "SNES mouse"),
    ("controls.zapper.mat", "Mat"),
    ("controls.zapper.runner", "Konami Hyper Shot"),
    ("controls.paddle.source.triggers.help", "Player one's R2 turns the knob one way and L2 the other, the deeper the faster. In paddle games the shortcuts on L2 and R2 move to Hotkey + trigger (Guide + L2, Guide + R2)."),
    ("controls.paddle.source.axis", "Axis of a pad or joystick"),
    ("controls.paddle.source.axis.help", "Where the axis is, is where the knob is: a stick, or a rotary sensor seen as a one-axis joystick."),
    ("controls.paddle.source.raw", "Mouse (RawInput)"),
    ("controls.paddle.source.raw.help", "The chosen mouse's movement to the right or left turns the knob."),
    ("controls.paddle.device", "Device"),
    ("controls.paddle.device.player_one", "Player one's pad ({0})"),
    ("controls.paddle.axis", "Axis"),
    ("controls.paddle.invert", "Turned round"),
    ("controls.paddle.knob_now", "Knob now"),
    ("controls.paddle.raw_speed", "Speed"),
    ("controls.paddle.button", "Paddle button"),
    ("controls.paddle.button.default", "Bound to nothing: A of player one's pad (and the chosen mouse's left button) press it."),
    ("controls.paddle.source", "Knob"),
    ("controls.paddle.source.triggers", "Pad triggers (L2 / R2)"),
    ("controls.paddle.speed", "Speed"),
    ("controls.paddle.speed.help", "How many times the knob crosses its whole travel in a second with a trigger pressed all the way."),
    ("controls.shortcuts.badge.paddle", "{0} in paddle games"),
    ("controls.tablet", "Oeka Kids tablet"),
    ("controls.tablet.intro", "Bandai's drawing tablet (Oeka Kids: Anpanman to Oekaki Shiyou, Anpanman no Hiragana Daisuki): the pen follows the pointer on the picture, it touches the tablet below the picture's top 48 lines, its button is the left mouse button (as in MesenCE)."),
    ("controls.tablet.game_uses", "The game in play is made for it."),
    ("controls.tablet.plugged", "Plug it in the games made for it"),
    ("controls.zapper.boxes", "Other controllers"),
    ("controls.boxes.intro", "Controllers some Japanese games plug on the Famicom's expansion port, beside the pads. A button bound to nothing has the default shown in grey."),
    ("controls.boxes.game_uses", "The game in play is made for this one."),
    ("controls.box.party_tap", "Party Tap"),
    ("controls.box.party_tap.intro", "Yonezawa's six quiz buttons, one a player (Gimmi a Break, Project Q, Casino Derby, The Gorilla Man)."),
    ("controls.box.boxing", "Exciting Boxing"),
    ("controls.box.boxing.intro", "Konami's inflatable punching bag and its eight sensors (Exciting Boxing)."),
    ("controls.box.mahjong", "Jissen Mahjong"),
    ("controls.box.mahjong.intro", "Capcom's mahjong controller: the fourteen tiles, the calls, Select and Start (Ide Yousuke Meijin no Jissen Mahjong)."),
    ("controls.box.party_tap.0", "Button 1"),
    ("controls.box.party_tap.1", "Button 2"),
    ("controls.box.party_tap.2", "Button 3"),
    ("controls.box.party_tap.3", "Button 4"),
    ("controls.box.party_tap.4", "Button 5"),
    ("controls.box.party_tap.5", "Button 6"),
    ("controls.box.boxing.0", "Left hook"),
    ("controls.box.boxing.1", "Move right"),
    ("controls.box.boxing.2", "Move left"),
    ("controls.box.boxing.3", "Right hook"),
    ("controls.box.boxing.4", "Left jab"),
    ("controls.box.boxing.5", "Body"),
    ("controls.box.boxing.6", "Right jab"),
    ("controls.box.boxing.7", "Straight"),
    ("controls.box.mahjong.0", "Tile A"),
    ("controls.box.mahjong.1", "Tile B"),
    ("controls.box.mahjong.2", "Tile C"),
    ("controls.box.mahjong.3", "Tile D"),
    ("controls.box.mahjong.4", "Tile E"),
    ("controls.box.mahjong.5", "Tile F"),
    ("controls.box.mahjong.6", "Tile G"),
    ("controls.box.mahjong.7", "Tile H"),
    ("controls.box.mahjong.8", "Tile I"),
    ("controls.box.mahjong.9", "Tile J"),
    ("controls.box.mahjong.10", "Tile K"),
    ("controls.box.mahjong.11", "Tile L"),
    ("controls.box.mahjong.12", "Tile M"),
    ("controls.box.mahjong.13", "Tile N"),
    ("controls.box.mahjong.14", "Select"),
    ("controls.box.mahjong.15", "Start"),
    ("controls.box.mahjong.16", "Kan"),
    ("controls.box.mahjong.17", "Pon"),
    ("controls.box.mahjong.18", "Chii"),
    ("controls.box.mahjong.19", "Riichi"),
    ("controls.box.mahjong.20", "Ron"),
    ("controls.pachinko", "Pachinko controller"),
    ("controls.pachinko.intro", "Coconuts' pachinko controller (Pachinko Daisakusen, Pachio-kun 4 and 5): a pad with a lever that launches the balls. Its buttons are player one's pad; its lever is read here."),
    ("controls.pachinko.game_uses", "The game in play is made for it."),
    ("controls.pachinko.plugged", "Plug it in the games made for it"),
    ("controls.pachinko.lever", "Lever"),
    ("controls.pachinko.lever.trigger", "Right trigger"),
    ("controls.pachinko.lever.trigger.help", "Player one's right trigger, as deep as it is pressed; the paddle's button above pulls it all the way. In those games a shortcut on the trigger moves to Hotkey + trigger."),
    ("controls.pachinko.lever.knob", "Paddle knob"),
    ("controls.pachinko.lever.knob.help", "Where the paddle's knob is, as set above (rotary sensor, mouse, stick): one end is the lever at rest, the other pulled all the way."),
    ("controls.shortcuts.badge.pachinko", "{0} in pachinko games"),
    ("controls.runner.intro", "Konami's Hyper Shot: a Run and a Jump button for each of two players, for Hyper Olympic and Hyper Sports. Start, Select and the d-pad stay on the pads."),
    ("controls.runner.game_uses", "The game in play is made for it."),
    ("controls.runner.game_ignores", "The game in play is not made for it."),
    ("controls.runner.plugged", "Plug it in the games made for it"),
    ("controls.runner.run1", "Player 1 Run"),
    ("controls.runner.jump1", "Player 1 Jump"),
    ("controls.runner.run2", "Player 2 Run"),
    ("controls.runner.jump2", "Player 2 Jump"),
    ("controls.runner.default_b", "B of player {0} (left to nothing: that B then goes to the Hyper Shot only)"),
    ("controls.runner.default_a", "A of player {0} (left to nothing: that A then goes to the Hyper Shot only)"),
    ("controls.paddle.intro", "The Arkanoid paddle (Vaus): a knob and a button. Plugged by itself for the games that take one (Arkanoid, Arkanoid II, Chase H.Q.)."),
    ("controls.mouse.intro", "The Super NES mouse, for the few games and homebrews that read one: the system pointer moves it, or a RawInput mouse of its own. Its two buttons are that mouse's left and right ones."),
    ("controls.mouse.source", "Moved by"),
    ("controls.mouse.speed", "Speed"),
    ("controls.mat.intro", "The Power Pad and the Family Trainer: twelve buttons, each on a key or a button of a pad. Which side of the mat is up comes from the game database (side B for a game it does not know)."),
    ("controls.mat.button", "Button {0}"),
    ("controls.zapper.action.trigger", "Trigger"),
    ("controls.zapper.action.offscreen", "Shot off the screen"),
    ("controls.zapper.no_trigger", "nothing"),
    ("controls.zapper.add_trigger", "Add"),
    ("controls.zapper.actions.reset", "Default triggers of this mode"),
    ("controls.zapper.test", "Test in full screen"),
    ("controls.zapper.test.help", "The picture framed, the sight, a dot per shot. Escape or View + Menu leaves."),
    ("controls.zapper.feedback", "Feedback to the gun (step 2)"),
    ("controls.zapper.feedback.recoil", "Recoil on each shot"),
    ("controls.zapper.feedback.hotr", "Hook Of The Reaper output"),
    ("controls.test.on", "ON"),
    ("controls.test.off", "off"),
    ("controls.test.outside", "outside the picture"),
    ("controls.test.through_camera", "through the camera"),
    ("controls.test.strip", "Trigger: {0}    Off screen: {1}    Stick: {2}    NES pixel aimed at: {3}    Shots: {4}"),
    ("controls.test.leave", "Escape, or View + Menu on a pad: leave."),
    ("controls.shortcuts.hotkey", "Hotkey button of the pads"),
    ("controls.shortcuts.rule.title", "The rule (no setting)"),
    ("controls.shortcuts.rule", "In a game whose accessory takes the control of a pad shortcut, that shortcut moves to Hotkey + control, in that game only. While a shortcut is moved, the console menu opens on a double press of Guide: a single press only serves as Hotkey."),
    ("controls.shortcuts.menu.press", "Now: Guide opens the console menu at once."),
    ("controls.shortcuts.menu.release", "Now: the console menu opens when Guide, pressed alone, is let go (Guide + control is a combination)."),
    ("controls.guide_again", "Press Guide again to open the menu"),
    ("controls.shortcuts.menu.double", "Now: a shortcut is moved in this game, Guide pressed alone shows a notice, a second press within two seconds opens the console menu."),
    ("controls.shortcuts.column", "Pad column"),
    ("controls.shortcuts.search", "Search a shortcut, a key, a button"),
    ("controls.shortcuts.reset_layout", "Default RetroArch layout"),
    ("controls.shortcuts.reset_layout.help", "Every keyboard shortcut back on the RetroArch keys, and the pad shortcuts of the type shown back on their defaults. The NES buttons stay."),
    ("controls.shortcuts.nothing_found", "No shortcut answers to this search."),
    ("controls.shortcuts.shortcut", "Shortcut"),
    ("controls.shortcuts.keyboard", "Keyboard"),
    ("controls.shortcuts.pad", "Pad"),
    ("controls.shortcuts.held", "(held)"),
    ("controls.shortcuts.fixed", "(fixed)"),
    ("controls.shortcuts.badge.game", "{0} in this game"),
    ("controls.shortcuts.badge.zapper", "{0} in Zapper games"),
    ("controls.shortcuts.badge.microphone", "{0} in microphone games"),
    ("controls.handheld.on", "On"),
    ("controls.handheld.off", "Off"),
    ("controls.handheld.capture.press", "Press a control... ({0} s)"),
    ("controls.handheld.hint.open", "Open"),
    ("controls.handheld.hint.order", "Higher / lower"),
    ("controls.handheld.hint.copy", "Copy"),
    ("controls.handheld.window", "Controls window of the desktop..."),
    ("controls.handheld.window.help", "Leaves the console mode for the Controls window: the keys of the keyboard, the test of a device, the search of a shortcut."),
    ("controls.handheld.pad_type", "Pad type"),
    ("controls.handheld.scope.help", "Every pad of the type, or one connected pad: what is changed for one pad is its exception."),
    ("controls.handheld.type_only", "Belongs to the type: set it for every pad of a type that has a mapping."),
    ("controls.handheld.copy.help", "Left and Right choose the type; A copies its eight NES buttons and its left-stick setting."),
    ("controls.handheld.calibration.forget", "Forget the calibration"),
    ("controls.handheld.detect", "Detect the axes"),
    ("controls.handheld.detect.help", "A, then push the stick to the right, then down. The value is the stick as it reads now."),
    ("controls.handheld.add_trigger", "{0}: add"),
    ("controls.handheld.trigger.help", "Two triggers at most for each action: a control of the pad, a key, a button of a gun."),
    ("controls.handheld.test.help", "The picture framed, the sight, a dot per shot. Menu, or View + Menu on a pad, leaves."),
    ("controls.handheld.column.help", "The pad type, or the connected pad, whose shortcuts are shown and changed."),
    ("controls.handheld.keyboard", "Keyboard: {0}."),
    ("controls.handheld.fixed.help", "This button is fixed."),
    ("controls.handheld.moved", "(moved)"),
    ("controls.handheld.driver", "Port {0} driven by"),
    ("controls.handheld.driver.help", "A opens {0}, where this is set."),
    ("controls.handheld.why.help", "What each of the five sources says of each port, strongest first."),
    ("controls.handheld.reset.nothing", "Nothing was chosen for this game: everything is automatic."),
    ("controls.raw.ps2", "Mouse or touchpad (PS/2)"),
    ("controls.raw.numbered", "RawInput mouse {0}"),
    ("controls.raw.unnamed", "RawInput mouse"),
    ("cmd.ui.show_assignments", "Assignments…"),
    ("cmd.ui.show_console_assignments", "Assignments, console side…"),
    ("assign.title", "Assignments"),
    ("assign.for_game", "Computed for: {0}"),
    ("assign.global", "Global assignments (no game in play)"),
    ("assign.tab.keyboard", "Keyboard"),
    ("assign.tab.mouse", "Mouse"),
    ("assign.tab.player", "{0} · player {1}"),
    ("assign.show_layer", "Show the {0} layer"),
    ("assign.free", "free"),
    ("assign.legend", "Blue: assigned · bright: pressed now · cyan: changed by this game · coloured: with the modifier of the same colour"),
    ("assign.layer_button", "{0} layer (hold)"),
    ("assign.layer_button_any", "{0} layer (hold, on any pad)"),
    ("assign.snes_mouse.left", "Super NES mouse: left button"),
    ("assign.snes_mouse.right", "Super NES mouse: right button"),
    ("assign.from.left_stick", "{0} > {1} > Left stick plays the d-pad"),
    ("assign.from.file", "the configuration file (not in this window)"),
    ("assign.file_only", "Set in the configuration file only"),
    ("assign.other_controls", "Other controls of this pad"),
    ("assign.fixed.aim_missing", "The Zapper aims with the pointer: the device it is set to is missing. These are the pointer mode's triggers, set with the Zapper in pointer mode."),
    ("assign.fixed.builtin", "Built in: the program does this by itself, nothing sets it."),
    ("assign.from.fixed", "built in"),
    ("assign.from.aim_missing", "pointer mode, while the aiming device is missing"),
    ("assign.select_start_menu", "Select + Start (tap): game menu"),
    ("assign.robot_camera", "Camera on R.O.B. and back"),
    ("assign.wii_aim", "Its camera aims the Zapper"),
    ("assign.slow_motion", "Slow motion (hold)"),
    ("assign.camera_drag", "Drag: turn the camera"),
    ("assign.camera_wheel", "Camera zoom"),
    ("assign.mouse.wheel", "Wheel"),
    ("assign.device_notes", "Whole device"),
    ("assign.by_default", "{0} (default)"),
    ("assign.part.aim", "Aim"),
    ("assign.part.lever", "Lever"),
    ("assign.part.lever_full", "Lever pulled all the way"),
    ("assign.part.knob", "Knob"),
    ("assign.part.paddle_button", "Button"),
    ("assign.part.pen", "Pen"),
    ("assign.part.pen_touch", "Pen touches"),
    ("assign.console.legend", "Each device of the console, with the real controls that drive it. A line under the pointer says where it is set; a click goes there."),
    ("assign.battery", "Battery"),
    ("assign.side.devices", "My devices"),
    ("assign.side.devices.hint", "what each of my keys and buttons does"),
    ("assign.side.console", "Console side"),
    ("assign.side.console.hint", "what drives each device of the console"),
    ("assign.console.pad", "NES pad {0}"),
    ("assign.console.pad_off", "{0} (port taken)"),
    ("assign.console.port_taken", "This player's port holds an accessory in this game: these buttons do not reach the game."),
    ("assign.console.robot", "R.O.B."),
    ("assign.console.emulator", "Emulator"),
    ("controls.devices.kept_type", "{0} (settings: {1})"),
    ("assign.on_robot", "{0} (R.O.B.'s view)"),
    ("assign.on_picture", "{0} (pulls the picture)"),
    ("assign.fixed.console", "A fixed button of the console, the same on every pad: nothing sets it."),
    ("assign.from.console", "fixed button of the console"),
    ("assign.fixed.select_start", "Set by the option \"Menu = Select + Start\" (Options)."),
    ("assign.from.select_start", "Options > Menu = Select + Start"),
    ("assign.shake_microphone", "Shaken: blows into the microphone"),
    ("assign.picture_drag", "Drag: pull the picture (2D head on)"),
    ("assign.nes_player", "NES pad {0}: {1}"),
    ("assign.nes", "NES pad: {0}"),
    ("assign.microphone", "Famicom microphone"),
    ("assign.barcode.datach", "Datach (barcode reader)"),
    ("assign.barcode.battler", "Barcode Battler II"),
    ("assign.barcode.slot", "Card reader"),
    ("assign.barcode.reads", "reads the cards"),
    ("assign.barcode.camera", "Camera: {0}"),
    ("assign.fixed.barcode_camera", "The camera chosen in Accessories > Barcode reader: it reads the cards while the reader window (Ctrl+B) is open."),
    ("assign.zapper_aim", "Zapper: aim"),
    ("assign.paddle_left", "Paddle: turn left"),
    ("assign.paddle_right", "Paddle: turn right"),
    ("assign.pachinko", "Pachinko lever"),
    ("assign.motion.zapper", "Zapper aim"),
    ("assign.motion.paddle", "Arkanoid paddle knob"),
    ("assign.motion.snes_mouse", "Super NES mouse"),
    ("assign.motion.tablet", "Oeka Kids pen"),
    ("assign.slot.main", "Zapper"),
    ("assign.slot.second", "Second Zapper"),
    ("assign.slot.paddle", "Paddle"),
    ("assign.slot.mouse", "Super NES mouse"),
    ("assign.slot.mat", "Mat"),
    ("assign.slot.konami_hyper_shot", "Hyper Shot (Konami)"),
    ("assign.slot.bandai", "Hyper Shot (Bandai)"),
    ("assign.console.tablet", "Oeka Kids tablet"),
    ("assign.console.pachinko", "Pachinko controller"),
    ("assign.slot.button_boxes", "Buttons"),
    ("assign.mouse.left", "Left button"),
    ("assign.mouse.middle", "Middle button"),
    ("assign.mouse.right", "Right button"),
    ("assign.mouse.motion", "Motion"),
    ("assign.all_keys", "Every assigned key"),
    ("assign.hover", "Point at a key, or click it to keep it, to see everything it does."),
    ("assign.wii.d_pad", "D-pad"),
    ("assign.wii.nunchuk_stick", "Nunchuk stick"),
    ("assign.tab.pointer", "System pointer"),
    ("assign.dir.up", "Up"),
    ("assign.dir.down", "Down"),
    ("assign.dir.left", "Left"),
    ("assign.dir.right", "Right"),
    ("assign.dir.click", "Click"),
    ("assign.pad.left_stick", "Left stick"),
    ("assign.pad.right_stick", "Right stick"),
    ("assign.pad.d_pad", "D-pad"),
    ("assign.mod.control", "Ctrl"),
    ("assign.mod.shift", "Shift"),
    ("assign.mod.alt", "Alt"),
    ("assign.mod.left", "{0} L"),
    ("assign.mod.right", "{0} R"),
    ("assign.legend.alone", "Alone"),
    ("controls.section.assignments", "Visualise"),
    ("controls.summary.assignments", "What each key and button of each device does right now, layer by layer."),
    ("controls.scope.assignments", "as things stand now"),
    ("controls.section.console", "Visualise (console)"),
    ("controls.summary.console", "Each device of the console (pads, Zapper, mat...) with the real keys and buttons that drive it right now."),
    ("controls.scope.console", "as things stand now"),
    ("controls.back_to_console", "Back to Visualise (console)"),
    ("assign.from.hotkey", "{0} > Hotkey button"),
    ("assign.from.keyboard", "{0} > Keyboard, player {1}"),
    ("assign.from.pad", "{0} > {1}"),
    ("assign.from.pad_exception", "{0} > {1} > this pad only"),
    ("assign.go", "Set in {0}. Click to go there."),
    ("assign.click_line", "(click a line to go where it is set)"),
    ("controls.back_to_assignments", "Back to Visualise"),
    ("assign.from.shortcut_pad", "{0} > this pad only"),
    ("assign.paddle_button", "Paddle: button"),
    ("assign.pachinko_full", "Pachinko lever, all the way"),
    ("assign.tablet_touch", "Oeka Kids pen: touch"),
];
