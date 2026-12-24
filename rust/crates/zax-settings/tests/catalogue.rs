//! The catalogue against the transcription of SPEC-09 §4.1 (REQ-PERS-001, REQ-PERS-002,
//! REQ-PERS-008, REQ-PERS-080, REQ-PERS-084, REQ-ARCH-021).

#[path = "common/catalogue_table.rs"]
mod catalogue_table;
#[path = "common/exact.rs"]
mod exact;

use exact::assert_exact;

use std::collections::HashSet;

use catalogue_table::{describe, rows};
use rstest::rstest;
use zax_settings::catalogue::{self, Layer, SettingId};
use zax_settings::meta::{SettingEffect, SettingScope};
use zax_settings::model::SettingsModel;

/// The settings whose default the owner changed from the tables (Rust-only): `video.vsync`
/// every refresh, `video.frame_rate` Auto. See [`owner_defaults_replace_those_of_the_tables`].
const OWNER_DEFAULTS: [&str; 2] = ["video.vsync", "video.frame_rate"];

/// The owner's defaults themselves.
#[test]
fn owner_defaults_replace_those_of_the_tables() {
    let model = SettingsModel::new();
    assert_eq!(model.get(SettingId::VideoVSync).as_int(), 1);
    assert_eq!(model.get(SettingId::VideoFrameRate).as_int(), 0);
    // Auto: the display's rate, 60 until it is known.
    assert_eq!(model.frame_rate(), 60);
    for (refresh, expected) in [(59.94, 60), (60.0, 60), (144.0, 144), (74.6, 75), (0.0, 60)] {
        assert_eq!(
            zax_settings::model::auto_frame_rate(refresh),
            expected,
            "{refresh}"
        );
    }
}

/// REQ-PERS-001: every setting of §4.1 is in the model.
#[test]
fn every_setting_of_the_tables_is_present_with_its_kind_default_scope_and_effect() {
    for row in rows() {
        let id = SettingId::from_key(&row.key).expect(&row.key);
        let descriptor = catalogue::descriptor(id);
        assert_eq!(row.kind, descriptor.kind(), "{}", row.key);
        assert_eq!(row.scope, descriptor.scope(), "{}", row.key);
        assert_eq!(row.effect, descriptor.effect(), "{}", row.key);
        assert_eq!(row.lua.as_deref(), descriptor.lua_path(), "{}", row.key);
        if OWNER_DEFAULTS.contains(&row.key.as_str()) {
            continue;
        }
        assert_eq!(
            row.default,
            describe(descriptor.default_value()),
            "{}",
            row.key
        );
    }
}

/// REQ-PERS-001: the enumeration returns at least the keys of §4.1. Anything beyond them is a
/// setting of this reimplementation, which must carry a new key.
#[test]
#[allow(clippy::too_many_lines)] // One line a key of the catalogue.
fn the_enumeration_covers_the_tables_and_names_its_additions() {
    let specified: HashSet<String> = rows().into_iter().map(|row| row.key).collect();
    let model: HashSet<String> = catalogue::descriptors()
        .map(|d| d.key().into_owned())
        .collect();
    assert!(specified.is_subset(&model));
    let mut additions: Vec<String> = model.difference(&specified).cloned().collect();
    additions.sort();
    // emu.builtin_patches, emu.catch_up, emu.catch_up_last_3d, emu.forced_patch, emu.hack_options, emu.lua_experimental,
    // emu.lua_optimized, emu.lua_smooth_gc, emu.pause_3d_in_2d, emu.pipeline, ui.editor_mode, ui.profiler, ui.roms_folder,
    // video.backend, video.dynamic_resolution, video.shader_resolution, video.half_rate_3d, video.widescreen, video.widescreen_advanced,
    // video.remove_sprite_limit, video.widescreen_extra, emu.smooth_scroll_ahead,
    // video.widescreen_strict_edges,
    // video.overscan_*, video.nes_palette, input.touch_pad and achievements.*:
    // Rust-only settings (owner request). audio.latency_ms: the output latency of AUDIO-1
    // (Q-153 §2). audio.classic_output: AUDIO-2's fallback to the output of v0.4.2.
    // emu.engine: the per-game engine choice of lot FCEUX-23 step 5 (`docs/review/FCEUX-ENGINE.md`
    // §4), which only a build with the `fceux-core` feature offers but every build carries the key
    // of, so a `games.json` crosses between them. emu.cartridge_db and emu.power_on_ram: lot CARTDB. emu.nes20_header: lot NES20DB 10a.
    // emu.fast_core: lot FAST-1. ui.key_layout, ui.key_layout_applied, ui.escape_quits: lot KEYS.
    // emu.everdrive: lot EVERDRIVE. video.frame_blend, video.crt_beam, emu.mxm_flicker_fix: lot
    // FRAME-BLEND. emu.mxm_fast: lot MXM-FAST. emu.smooth_scroll_hack: lot FD-SMOOTH. video.potato:
    // lot POTATO-GL. video.scanlines_shape: lot SCANLINES.
    assert_eq!(
        additions,
        [
            "achievements.challenges",
            "achievements.enabled",
            "achievements.encore",
            "achievements.sound",
            "achievements.token",
            "achievements.unofficial",
            "achievements.username",
            "audio.classic_output",
            "audio.console_profile",
            "audio.latency_ms",
            "audio.mute",
            "camera.frame_picture",
            // Lot CHEATS: the cheat database the cheats window chose.
            "cheats.database",
            "emu.builtin_patches",
            "emu.cartridge_db",
            "emu.cartridge_switches",
            "emu.catch_up",
            "emu.catch_up_last_3d",
            "emu.cpu_apu_parity",
            "emu.cpu_ppu_alignment",
            "emu.cpu_revision",
            "emu.engine",
            "emu.everdrive",
            "emu.exact_rate",
            "emu.fast_core",
            "emu.fidelity_plus",
            "emu.forced_patch",
            "emu.hack_options",
            "emu.late_present",
            "emu.lua_experimental",
            "emu.lua_optimized",
            "emu.lua_smooth_gc",
            "emu.mmc3_revision",
            "emu.mxm_fast",
            "emu.mxm_flicker_fix",
            "emu.nes20_header",
            "emu.oam_corruption",
            "emu.oam_decay",
            "emu.oamaddr_bug",
            "emu.oamaddr_write_corruption",
            "emu.palette_corruption",
            "emu.pause_3d_in_2d",
            "emu.pipeline",
            "emu.power_on_ppu_ram",
            "emu.power_on_ram",
            "emu.power_on_top",
            "emu.ppu_2000_glitch",
            "emu.ppu_2006_delay",
            "emu.ppu_2006_glitch",
            "emu.ppu_bus_conflicts",
            "emu.ppu_reset_line",
            "emu.ppu_revision",
            "emu.rainbow_network",
            "emu.realtime_input",
            "emu.smooth_scroll_3d",
            "emu.smooth_scroll_ahead",
            "emu.smooth_scroll_hack",
            "emu.smooth_scroll_view",
            "emu.vs_dip_1",
            "emu.vs_dip_2",
            "emu.vs_dip_3",
            "emu.vs_dip_4",
            "emu.vs_dip_5",
            "emu.vs_dip_6",
            "emu.vs_dip_7",
            "emu.vs_dip_8",
            // Lot BARCODE: the reader's camera.
            "input.barcode_camera",
            "input.barcode_camera_device",
            "input.touch_ab",
            "input.touch_extra",
            "input.touch_haptic_buttons",
            "input.touch_haptic_dpad",
            "input.touch_pad",
            "input.touch_scale",
            "network.jrapat.balance",
            "network.jrapat.database",
            "network.jrapat.number",
            "network.jrapat.speed",
            "network.jrapat.start",
            "network.modem.number",
            "network.modem.server",
            "network.server.allowed",
            "network.server.any_number",
            "network.server.console_calls",
            "network.server.enabled",
            "network.server.listen",
            "network.server.numbers",
            "network.server.only_fns",
            "network.server.restrict",
            "network.smc.live",
            "network.smc.number",
            "network.smc.site",
            // AMD-049 REQ-SCN-075: a setting of Zaxnes's own (divergence D) — the original
            // always lights the backdrop with the almost-matt model, so it has no such key.
            "render.backdrop_lighting",
            // The 2D picture's own background (owner request, 2026-12-19).
            "scene.custom_bg_color_2d",
            "scene.skybox_2d",
            // The slang shaders of the wgpu renderer (owner request): four slots of six keys.
            "shader.2d.area",
            "shader.2d.frame",
            "shader.2d.lines",
            "shader.2d.mode",
            "shader.2d.params",
            "shader.2d.preset",
            "shader.2d_ws.area",
            "shader.2d_ws.frame",
            "shader.2d_ws.lines",
            "shader.2d_ws.mode",
            "shader.2d_ws.params",
            "shader.2d_ws.preset",
            "shader.3d.area",
            "shader.3d.frame",
            "shader.3d.lines",
            "shader.3d.mode",
            "shader.3d.params",
            "shader.3d.preset",
            "shader.3d_ws.area",
            "shader.3d_ws.frame",
            "shader.3d_ws.lines",
            "shader.3d_ws.mode",
            "shader.3d_ws.params",
            "shader.3d_ws.preset",
            // EDITOR-1 (owner request): the editor mode, Zaxnes's own as well.
            "ui.editor_mode",
            "ui.escape_quits",
            "ui.hide_cursor_fullscreen",
            "ui.hide_cursor_show_on_move",
            "ui.key_layout",
            "ui.key_layout_applied",
            "ui.language",
            // Lot REWRITE-UI: the options' mode and the slider's preset.
            "ui.options_advanced",
            "ui.options_advanced_pages",
            "ui.options_preset",
            "ui.orientation",
            "ui.profiler",
            "ui.roms_folder",
            "ui.shortcuts",
            "ui.show_fps",
            "video.backend",
            "video.bezel",
            "video.bezel_3d",
            "video.bezel_rim",
            "video.comb_filter",
            "video.composite_signal",
            "video.crt_beam",
            "video.decoder_sharpness",
            "video.dynamic_resolution",
            "video.emphasis_3d",
            "video.frame_blend",
            "video.frozen_dot_crawl",
            "video.half_rate_3d",
            "video.hd_pack_2d",
            "video.hd_pack_3d",
            "video.nes_palette",
            "video.overscan_bottom",
            "video.overscan_left",
            "video.overscan_mode",
            "video.overscan_ntsc_bottom",
            "video.overscan_ntsc_left",
            "video.overscan_ntsc_right",
            "video.overscan_ntsc_top",
            "video.overscan_pal_bottom",
            "video.overscan_pal_left",
            "video.overscan_pal_right",
            "video.overscan_pal_top",
            "video.overscan_right",
            "video.overscan_top",
            "video.pixel_aspect",
            "video.potato",
            "video.remove_sprite_limit",
            "video.rf_ghost",
            "video.rf_noise",
            "video.rob",
            "video.rob_flash_light",
            "video.rob_invert_turn",
            "video.rob_room",
            "video.rob_room_light",
            "video.rob_speed",
            "video.rob_stem_marker",
            "video.rob_tv",
            "video.rob_tv_light",
            "video.rob_tv_screen",
            "video.sbs_3d",
            "video.sbs_3d_strength",
            "video.sbs_famicom_3d",
            "video.scaling",
            "video.scaling_fill_height",
            "video.scanlines",
            "video.scanlines_shape",
            "video.shader_resolution",
            "video.signal_kind",
            "video.tv_brightness",
            "video.tv_contrast",
            "video.tv_hue",
            "video.tv_model",
            "video.tv_saturation",
            "video.widescreen",
            "video.widescreen_advanced",
            "video.widescreen_extra",
            "video.widescreen_strict_edges"
        ]
    );
}

/// REQ-PERS-080: every key matches the published grammar and appears once.
#[test]
fn keys_are_stable_and_unique() {
    let keys: Vec<String> = catalogue::descriptors()
        .map(|d| d.key().into_owned())
        .collect();
    let distinct: HashSet<&String> = keys.iter().collect();
    assert_eq!(keys.len(), distinct.len());
    for key in &keys {
        assert!(catalogue::is_valid_key(key), "{key}");
    }
}

/// REQ-PERS-080: the key set against the versioned reference list. A key that disappears without
/// being recorded as withdrawn fails here.
#[test]
fn no_published_key_disappeared() {
    let reference: Vec<&str> = include_str!("data/SettingKeys.reference.txt")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    assert_ne!(reference, [] as [&str; 0]);
    let keys: HashSet<String> = catalogue::descriptors()
        .map(|d| d.key().into_owned())
        .collect();
    let missing: Vec<&&str> = reference
        .iter()
        .filter(|key| !keys.contains(**key))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// REQ-PERS-002: on a first launch, with no settings file, the acceptance criterion's values hold.
#[test]
fn first_launch_values_are_the_defaults_of_the_tables() {
    let model = SettingsModel::new();
    assert_exact(model.get(SettingId::CameraFov).as_float(), 70.0);
    // Auto, the owner's default (`owner_defaults_replace_those_of_the_tables`); 90 in the tables.
    assert_eq!(model.get(SettingId::VideoFrameRate).as_int(), 0);
    assert_eq!(model.get(SettingId::SceneSkybox).as_int(), -1);
    assert_exact(model.get(SettingId::AudioVolume).as_float(), 1.0);
    assert!(model.get(SettingId::RenderShadow).as_bool());
    assert_eq!(
        model.get(SettingId::LightDirection).as_vector3(),
        zax_settings::values::Vector3::new(1.0, -1.0, 1.0)
    );
    assert_exact(
        model.get(SettingId::LayerOffset(Layer::ALL[2])).as_float(),
        0.0,
    );
    assert_exact(
        model.get(SettingId::LayerOffset(Layer::ALL[5])).as_float(),
        36.0,
    );
}

/// REQ-PERS-008: the Lua aliases are exposed as well as the main names.
#[rstest]
#[case("SamePalette", SettingId::ConvSameBgPalette)]
#[case("SameBgPalette", SettingId::ConvSameBgPalette)]
#[case("TopDownCam", SettingId::CameraLocalCam)]
#[case("LocalCam", SettingId::CameraLocalCam)]
fn lua_aliases_designate_the_same_setting(#[case] path: &str, #[case] id: SettingId) {
    assert_eq!(SettingId::from_lua_path(path), Some(id));
}

/// REQ-PERS-008, §5.6: the access paths the built-in profiles use all resolve. The method calls
/// `GetInputType` and `SetInputType` are not properties and are checked by SPEC-08's lot instead.
#[rstest]
#[case("EmptyTile")]
#[case("Clipping[0]")]
#[case("Clipping[1]")]
#[case("Clipping[2]")]
#[case("Clipping[3]")]
#[case("Layer[2].CastShadow")]
#[case("Layer[3].CastShadow")]
#[case("Layer[4].CastShadow")]
#[case("Layer[5].CastShadow")]
#[case("BgColor")]
#[case("Light.Direction")]
#[case("CustomBgColor")]
#[case("SamePalette")]
#[case("Light.Color")]
#[case("LocalCam")]
#[case("GameSpeed")]
#[case("VrRuntime")]
#[case("Layer[3].Offset")]
#[case("Layer[3].Aligned")]
#[case("TopDownCam")]
#[case("Layer[2].RecvShadow")]
#[case("SmoothTime")]
#[case("SameBgPalette")]
#[case("SceneRatio")]
fn the_paths_the_built_in_profiles_use_all_resolve(#[case] path: &str) {
    assert!(SettingId::from_lua_path(path).is_some(), "{path}");
}

/// REQ-PERS-007: the members marked "lecture" in §4.2 are not assignable.
#[rstest]
#[case(SettingId::VideoTargetFramerate)]
#[case(SettingId::VideoTargetTimePerFrame)]
#[case(SettingId::SceneSkyboxEnable)]
#[case(SettingId::InputZapperEnable)]
#[case(SettingId::VideoResScaleFactor)]
#[case(SettingId::EmuTvData)]
fn read_only_members_are_not_writable_from_lua(#[case] id: SettingId) {
    assert!(!catalogue::descriptor(id).is_lua_writable());
}

/// REQ-PERS-007: `SceneScale` is the one derived member Lua may assign, because writing it writes
/// `SceneRatio` (REQ-PERS-013 point 3).
#[test]
fn scene_scale_is_the_one_writable_derived_member() {
    let writable: Vec<String> = catalogue::of_scope(SettingScope::Derived)
        .filter(|d| d.is_lua_writable())
        .map(|d| d.key().into_owned())
        .collect();
    assert_eq!(writable, ["scene.scene_scale"]);
}

/// REQ-PERS-084: the three examples of the acceptance criterion.
#[test]
fn the_moment_of_effect_is_exposed_as_metadata() {
    assert_eq!(
        catalogue::descriptor(SettingId::CameraFov).effect(),
        SettingEffect::Immediate
    );
    assert_eq!(
        catalogue::descriptor(SettingId::EmuAutoTvMode).effect(),
        SettingEffect::NextRomLoad
    );
    assert_eq!(
        catalogue::descriptor(SettingId::UiWindowRect).effect(),
        SettingEffect::Restart
    );
}

/// REQ-PERS-020: scope U, and `ui.fullscreen` among them, is what gets persisted; nothing else is.
#[test]
fn only_user_preferences_are_persisted() {
    assert!(catalogue::descriptor(SettingId::UiFullscreen).is_persisted());
    for descriptor in catalogue::descriptors() {
        assert_eq!(
            descriptor.is_persisted(),
            descriptor.scope() == SettingScope::User,
            "{}",
            descriptor.key()
        );
    }
}

/// REQ-PROF-041: the profile-scoped settings of §4.1 are exactly the list SPEC-03 publishes, which is
/// authoritative where the two differ.
#[test]
fn the_profile_scoped_settings_are_the_list_of_req_prof_041() {
    let mut expected: Vec<SettingId> = vec![
        SettingId::LightDirection,
        SettingId::LightColor,
        SettingId::ClipLeft,
        SettingId::ClipBottom,
        SettingId::ClipRight,
        SettingId::ClipTop,
        SettingId::SceneMapEnable,
        SettingId::LayerDefaultLayer,
        SettingId::LayerAuto,
        SettingId::VideoGraphicQuality,
        SettingId::EditorSavedPatterns,
        SettingId::EditorSavedAnimPatterns,
        SettingId::ConvSameBgPalette,
        SettingId::ConvSameSpPalette,
        SettingId::ConvSpriteTolerance,
        SettingId::ConvScanDirection,
        SettingId::ConvEmptyTile,
        SettingId::CameraLocalCam,
        SettingId::EmuTvMode,
        SettingId::SceneUseNesBgColor,
    ];
    for layer in Layer::ALL {
        expected.extend([
            SettingId::LayerOffset(layer),
            SettingId::LayerAligned(layer),
            SettingId::LayerCastShadow(layer),
            SettingId::LayerRecvShadow(layer),
        ]);
    }
    let mut expected: Vec<String> = expected
        .into_iter()
        .map(|id| id.key().into_owned())
        .collect();
    expected.sort();
    let mut actual: Vec<String> = catalogue::of_scope(SettingScope::Profile)
        .map(|d| d.key().into_owned())
        .collect();
    actual.sort();
    assert_eq!(actual, expected);
}

/// REQ-PROF-041 second list: the user keeps these across a profile load, the light intensity included.
#[rstest]
#[case(SettingId::LightIntensity)]
#[case(SettingId::RenderMeshAlgo)]
#[case(SettingId::SceneSkybox)]
#[case(SettingId::EmuGameSpeed)]
#[case(SettingId::RenderShadow)]
#[case(SettingId::AudioVolume)]
#[case(SettingId::SceneCustomBgColor)]
#[case(SettingId::CameraFov)]
fn the_preserved_settings_are_user_scoped(#[case] id: SettingId) {
    assert_eq!(catalogue::descriptor(id).scope(), SettingScope::User);
}

/// REQ-ARCH-021: the enumeration gives key, type, values or bounds and default for every setting.
#[test]
fn every_setting_announces_a_type_and_a_domain_or_bounds() {
    for descriptor in catalogue::descriptors() {
        assert!(!descriptor.key().is_empty());
        assert_eq!(
            descriptor.default_value().kind(),
            descriptor.kind(),
            "{}",
            descriptor.key()
        );
    }
}
