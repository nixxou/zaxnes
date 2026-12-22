//! The new options window (lot REWRITE-UI, `docs/progress/REWRITE-UI.md`): a simple mode (the
//! Essentials tab and the Controllers tab) and an advanced mode (every tab of the classic
//! window as well). On Essentials, a performance ↔ fidelity slider of five presets, a box saying
//! what the chosen one turns on, and the preset's own check boxes. The classic window stays,
//! one button away, so that the two can be compared.

use imgui::{Condition, StyleColor, TabBarFlags, TabItem, Ui, WindowFlags};
use zax_settings::catalogue::SettingId;
use zax_settings::meta::SettingEffect;
use zax_settings::values::SettingValue;

use super::{centre, play, ZaxUi};
use crate::application::AppHost;
use crate::audio::UiSound;
use crate::emulation::host::hack_options;
use crate::ui::handheld::hacks::HacksView;
use crate::ui::options::{self, OptionsGroup, OptionsTab, TabEntry};
use crate::ui::presets::{self, matches, reset_with, PRESETS};
use crate::ui::{strings, text};

/// The window's default size, as the classic one's.
const WINDOW_SIZE: [f32; 2] = [820.0, 640.0];

/// The accent of the interface (the console mode's yellow).
const ACCENT: [f32; 4] = [1.0, 0.835, 0.18, 1.0];

/// The mark of a row of the advanced mode.
const ADVANCED_MARK: [f32; 4] = [0.55, 0.75, 1.0, 1.0];

/// The amber of a "takes effect later" note.
const LATER: [f32; 4] = [1.0, 0.82, 0.48, 1.0];

/// What the simple mode shows of a page.
#[derive(Clone, Copy)]
enum Simple {
    /// One setting.
    Row(SettingId),
    /// Every row of a group of the classic tab (its compact rows included).
    Group(OptionsGroup),
    /// The whole classic tab.
    All,
    /// The button that opens the shaders window.
    Shaders,
    /// A folder setting, drawn as the classic window draws it.
    Folder(SettingId),
    /// The buttons that open the widescreen and the hacks of the game in play.
    GameHacks,
    /// The 2D picture's rendering: built in or a RetroArch shader (owner request, 2026-11-28).
    Render2d,
    /// A setting of the built-in rendering of the 2D picture, greyed while a RetroArch shader
    /// draws it.
    Builtin(SettingId),
    /// The button that downloads every bezel (or stops it).
    DownloadBezels,
    /// The defaults of every game's widescreen and hacks, in two parts, each option under the
    /// one it needs (owner request, 2026-12-22).
    WidescreenPage,
    /// The video signal: off (the palette), composite, S-Video or RF, one list over
    /// `video.composite_signal` and `video.signal_kind` (lot REWRITE-UI).
    Signal,
    /// A heading (a string key).
    Heading(&'static str),
    /// The button that puts the four knobs of the television back at rest.
    TvNeutral,
    /// The DIP switches and solder pads of the cartridge in play, as the switch table names
    /// them (lot NES20DB 10i); nothing for a game the table does not list.
    CartridgeSwitches,
}

/// The television's knobs (`video.tv_*`).
const TV_KNOBS: [SettingId; 4] = [
    SettingId::VideoTvHue,
    SettingId::VideoTvSaturation,
    SettingId::VideoTvContrast,
    SettingId::VideoTvBrightness,
];

/// One entry of a page: an item, shown in the simple mode or only in the advanced one, in place
/// among the others (owner request, 2026-11-28: an option never moves when the advanced rows
/// show).
#[derive(Clone, Copy)]
struct Entry {
    advanced: bool,
    item: Simple,
}

/// An entry of the simple mode.
const fn s(item: Simple) -> Entry {
    Entry {
        advanced: false,
        item,
    }
}

/// An entry of the advanced mode only.
const fn a(item: Simple) -> Entry {
    Entry {
        advanced: true,
        item,
    }
}

/// One tab of the new window, the same pages as the console's (owner request, 2026-11-28).
struct Page {
    /// The page's key, for its own advanced mode (`ui.options_advanced_pages`).
    key: &'static str,
    /// The classic tab whose groups its [`Simple::Group`] entries read, and whose title it takes
    /// without one of its own.
    tab: OptionsTab,
    /// A title of its own (a string key) instead of the classic tab's.
    title: Option<&'static str>,
    entries: &'static [Entry],
}

impl Page {
    fn title(&self) -> String {
        self.title
            .map_or_else(|| options::title_of(self.tab), strings::get)
    }
}

use Simple::{Group, Heading, Row};

/// The pages between Essentials and Controllers (owner request, 2026-11-28; see
/// `docs/OPTIONS-REORG.md`).
const PAGES: [Page; 10] = [
    Page {
        key: "display",
        tab: OptionsTab::Display,
        title: None,
        entries: &[
            // Owner request, 2026-11-29: the graphics API first.
            s(Row(SettingId::VideoBackend)),
            s(Row(SettingId::UiFullscreen)),
            s(Row(SettingId::UiHideCursorFullscreen)),
            s(Row(SettingId::UiHideCursorShowOnMove)),
            s(Row(SettingId::VideoVSync)),
            a(Row(SettingId::VideoFrameRate)),
            s(Row(SettingId::VideoAntiAlias)),
            s(Row(SettingId::VideoSkipFrame)),
            a(Heading("group.resolution")),
            a(Row(SettingId::VideoRenderMethod)),
            a(Row(SettingId::VideoResScale)),
            a(Row(SettingId::VideoDynamicResolution)),
            s(Heading("options.group.relief")),
            s(Row(SettingId::VideoSbs3d)),
            a(Row(SettingId::VideoSbs3dStrength)),
            a(Row(SettingId::VideoSbsFamicom3d)),
            a(Heading("group.performance")),
            a(Row(SettingId::EmuCatchUp)),
            a(Row(SettingId::EmuCatchUpLast3d)),
            a(Row(SettingId::EmuPause3dIn2d)),
            a(Row(SettingId::EmuLuaSmoothGc)),
            a(Row(SettingId::EmuLuaOptimized)),
            a(Row(SettingId::EmuPipeline)),
            a(Row(SettingId::EmuLuaExperimental)),
            a(Row(SettingId::VideoMaxQueuedFrames)),
        ],
    },
    Page {
        key: "picture_2d",
        tab: OptionsTab::NesPicture,
        title: Some("options.new.tab.picture_2d"),
        entries: &[
            s(Simple::Render2d),
            s(Heading("menu.video.render_builtin")),
            s(Simple::Builtin(SettingId::VideoScaling)),
            a(Simple::Builtin(SettingId::VideoScalingFillHeight)),
            s(Simple::Builtin(SettingId::VideoScanlines)),
            s(Simple::Builtin(SettingId::VideoScanlinesShape)),
            a(Simple::Builtin(SettingId::VideoCrtBeam)),
            s(Simple::Builtin(SettingId::VideoPotato)),
            s(Heading("menu.video.render_shader")),
            s(Simple::Shaders),
            a(Row(SettingId::VideoShaderResolution)),
            s(Heading("menu.video.for_both")),
            s(Row(SettingId::VideoPixelAspect)),
            s(Row(SettingId::VideoHdPack2d)),
            s(Group(OptionsGroup::Overscan)),
            s(Row(SettingId::SceneSkybox2d)),
            s(Row(SettingId::SceneCustomBgColor2d)),
            s(Heading("menu.video.bezels")),
            s(Row(SettingId::VideoBezel)),
            a(Simple::Builtin(SettingId::VideoBezelRim)),
            a(Row(SettingId::VideoBezel3d)),
            s(Simple::DownloadBezels),
            // Lot ROB: the virtual robot's room, as on the classic page (and in Controls >
            // Accessories > R.O.B.).
            s(Heading("menu.video.rob")),
            s(Row(SettingId::VideoRobEnabled)),
            a(Row(SettingId::VideoRobRoom)),
            a(Row(SettingId::VideoRobTv)),
            a(Row(SettingId::VideoRobTvScreen)),
            a(Row(SettingId::VideoRobRoomLight)),
            a(Row(SettingId::VideoRobTvLight)),
            a(Row(SettingId::VideoRobFlashLight)),
            a(Row(SettingId::VideoRobStemMarker)),
            s(Row(SettingId::VideoRobInvertTurn)),
            s(Row(SettingId::VideoRobSpeed)),
        ],
    },
    Page {
        key: "signal",
        tab: OptionsTab::NesPicture,
        title: Some("options.new.tab.signal"),
        entries: &[
            s(Simple::Signal),
            s(Row(SettingId::VideoTvModel)),
            s(Row(SettingId::VideoNesPalette)),
            a(Row(SettingId::VideoEmphasis3d)),
            a(Heading("options.new.signal.decoder")),
            a(Row(SettingId::VideoDecoderSharpness)),
            a(Row(SettingId::VideoCombFilter)),
            a(Row(SettingId::VideoFrozenDotCrawl)),
            a(Row(SettingId::VideoRfNoise)),
            a(Row(SettingId::VideoRfGhost)),
            a(Heading("options.new.signal.knobs")),
            a(Simple::TvNeutral),
            a(Row(SettingId::VideoTvHue)),
            a(Row(SettingId::VideoTvSaturation)),
            a(Row(SettingId::VideoTvContrast)),
            a(Row(SettingId::VideoTvBrightness)),
            a(Row(SettingId::VideoRemoveSpriteLimit)),
        ],
    },
    // The defaults of every game whose ROM has a widescreen patch; a game's own choices, in its
    // hacks window, come first (owner, 2026-11-18).
    Page {
        key: "widescreen",
        tab: OptionsTab::NesPicture,
        title: Some("options.new.tab.widescreen"),
        // Owner request, 2026-12-22: no advanced mode here; a part for the widescreen, each of
        // its options under the one it needs, and a part for the hacks (the aids).
        entries: &[s(Simple::WidescreenPage), s(Simple::GameHacks)],
    },
    // The 3D render takes the light and the camera, which are the 3D scene's alone.
    Page {
        key: "render_3d",
        tab: OptionsTab::Render3d,
        title: None,
        entries: &[
            a(Row(SettingId::SceneSkybox)),
            a(Row(SettingId::SceneCustomBgColor)),
            s(Row(SettingId::RenderVisualStyle)),
            a(Row(SettingId::RenderStyleVoxelGrid)),
            s(Row(SettingId::RenderStyleReflections)),
            a(Row(SettingId::RenderStyleSsrShine)),
            a(Row(SettingId::RenderStyleSsrClarity)),
            a(Row(SettingId::RenderStyleSsrLength)),
            a(Row(SettingId::RenderStyleSsrQuality)),
            s(Group(OptionsGroup::Geometry)),
            a(Row(SettingId::RenderMeshAlgo)),
            // Owner, 2026-12-22: a 3D matter, moved here from the widescreen page.
            a(Row(SettingId::VideoWidescreenStrictEdges)),
            s(Heading("options.tab.light")),
            s(Row(SettingId::LightIntensity)),
            s(Row(SettingId::RenderShadow)),
            a(Row(SettingId::RenderBackdropLighting)),
            a(Row(SettingId::RenderStylePixelShadow)),
            a(Row(SettingId::RenderStyleAo)),
            a(Row(SettingId::RenderStyleAoStrength)),
            a(Row(SettingId::RenderStyleAoRadius)),
            a(Row(SettingId::RenderStyleAoThickness)),
            a(Row(SettingId::RenderStyleAoQuality)),
            s(Heading("options.tab.camera")),
            s(Row(SettingId::CameraFov)),
            a(Row(SettingId::CameraFramePicture)),
        ],
    },
    Page {
        key: "emulation",
        tab: OptionsTab::Emulation,
        title: None,
        entries: &[
            a(Row(SettingId::EmuGameSpeed)),
            s(Row(SettingId::EmuRunAhead)),
            s(Row(SettingId::EmuSmoothScrollAhead)),
            a(Row(SettingId::EmuSmoothScroll3d)),
            a(Row(SettingId::EmuSmoothScrollView)),
            s(Row(SettingId::EmuRainbowNetwork)),
            s(Row(SettingId::EmuEverDrive)),
            // Owner, 2026-12-18: the fix of the MXM boards' flicker, here with the boards'.
            s(Row(SettingId::EmuMxmFlickerFix)),
            // Owner, 2026-12-18: the MXM board's optimised paths, on their own switch.
            s(Row(SettingId::EmuMxmFast)),
            s(Simple::CartridgeSwitches),
            s(Row(SettingId::EmuExactRate)),
            s(Row(SettingId::EmuRealtimeInput)),
            a(Row(SettingId::EmuLatePresent)),
            a(Group(OptionsGroup::Region)),
            a(Heading("group.advanced")),
            a(Row(SettingId::InputEmulatedMenuButton)),
            a(Row(SettingId::EmuCore)),
            a(Row(SettingId::EmuEngine)),
            a(Row(SettingId::EmuCartridgeDb)),
            a(Row(SettingId::EmuNes20Header)),
            a(Row(SettingId::EmuPowerOnRam)),
            a(Row(SettingId::EmuPowerOnPpuRam)),
            a(Row(SettingId::EmuPpuRevision)),
            a(Row(SettingId::EmuMmc3Revision)),
            a(Row(SettingId::EmuCpuRevision)),
            a(Row(SettingId::EmuOamaddrWriteCorruption)),
            a(Row(SettingId::EmuOamCorruption)),
            a(Row(SettingId::EmuPpuBusConflicts)),
            a(Row(SettingId::EmuOamaddrBug)),
            a(Row(SettingId::EmuOamDecay)),
            a(Row(SettingId::EmuVsDip1)),
            a(Row(SettingId::EmuVsDip2)),
            a(Row(SettingId::EmuVsDip3)),
            a(Row(SettingId::EmuVsDip4)),
            a(Row(SettingId::EmuVsDip5)),
            a(Row(SettingId::EmuVsDip6)),
            a(Row(SettingId::EmuVsDip7)),
            a(Row(SettingId::EmuVsDip8)),
            a(Row(SettingId::EmuPowerOnTop)),
            a(Row(SettingId::EmuPpu2006Delay)),
            a(Row(SettingId::EmuPpu2006Glitch)),
            a(Row(SettingId::EmuPpu2000Glitch)),
            a(Row(SettingId::EmuPaletteCorruption)),
            a(Row(SettingId::EmuPpuResetLine)),
            a(Row(SettingId::EmuCpuPpuAlignment)),
            a(Row(SettingId::EmuCpuApuParity)),
            a(Row(SettingId::EmuFidelityPlus)),
            a(Row(SettingId::EmuFastCore)),
        ],
    },
    Page {
        key: "audio",
        tab: OptionsTab::Audio,
        title: None,
        entries: &[
            s(Row(SettingId::AudioVolume)),
            s(Row(SettingId::AudioConsoleProfile)),
            a(Row(SettingId::AudioLatencyMs)),
            a(Row(SettingId::AudioClassicOutput)),
        ],
    },
    Page {
        key: "interface",
        tab: OptionsTab::Interface,
        title: None,
        entries: &[
            s(Row(SettingId::UiLanguage)),
            s(Simple::Folder(SettingId::UiRomsFolder)),
            a(Row(SettingId::UiSortOption)),
            a(Row(SettingId::UiEscapeQuits)),
            s(Row(SettingId::UiShowFps)),
            a(Row(SettingId::UiProfiler)),
            a(Row(SettingId::UiEditorMode)),
        ],
    },
    Page {
        key: "achievements",
        tab: OptionsTab::Achievements,
        title: None,
        entries: &[s(Simple::All)],
    },
    Page {
        key: "network",
        tab: OptionsTab::Network,
        title: None,
        entries: &[s(Simple::All)],
    },
];

/// The note of a setting that takes effect later; none for one that acts at once.
fn later_note(id: SettingId) -> Option<String> {
    match zax_settings::catalogue::descriptor(id).effect() {
        SettingEffect::NextGameLoad | SettingEffect::NextRomLoad => {
            Some(strings::get("options.new.next_game"))
        }
        SettingEffect::Restart => Some(strings::get("options.new.next_start")),
        SettingEffect::Immediate | SettingEffect::NoEffect => None,
    }
}

impl ZaxUi {
    /// The new options window.
    pub(super) fn draw_options_new(&mut self, ui: &Ui, host: &mut AppHost) {
        let mut open = self.state.options;
        let window = ui
            .window(text::options_title())
            .size(WINDOW_SIZE, Condition::FirstUseEver)
            .position(
                centre(ui, WINDOW_SIZE[0], WINDOW_SIZE[1]),
                Condition::FirstUseEver,
            )
            .flags(WindowFlags::NO_COLLAPSE)
            .opened(&mut open)
            .begin();
        // The mode and the preset are settings, shared with the console screens.
        self.options_advanced = presets::advanced(host.settings());
        self.options_preset = presets::chosen(host.settings());
        if let Some(_window) = window {
            if ui.checkbox(
                strings::get("options.new.advanced"),
                &mut self.options_advanced,
            ) {
                let advanced = self.options_advanced;
                host.update_settings(|model| presets::set_advanced(model, advanced));
            }
            ui.same_line();
            ui.text_disabled(if self.options_advanced {
                strings::get("options.new.advanced_line")
            } else {
                strings::get("options.new.simple_line")
            });
            ui.separator();
            if let Some(_bar) =
                ui.tab_bar_with_flags("##options_new", TabBarFlags::FITTING_POLICY_SCROLL)
            {
                if let Some(_tab) =
                    TabItem::new(strings::get("options.new.tab.essentials")).begin(ui)
                {
                    self.draw_essentials(ui, host);
                }
                for page in &PAGES {
                    // A page asked for (the shots' plan, the achievements' shortcut) opens once.
                    let flags = if self.force_options_tab == Some(page.tab) {
                        self.force_options_tab = None;
                        imgui::TabItemFlags::SET_SELECTED
                    } else {
                        imgui::TabItemFlags::empty()
                    };
                    let Some(_tab) = TabItem::new(page.title()).flags(flags).begin(ui) else {
                        continue;
                    };
                    let advanced = presets::page_advanced(host.settings(), page.key);
                    self.draw_page_reset(ui, host, page, advanced);
                    if let Some(_child) = ui.child_window("##page").begin() {
                        self.draw_entries(ui, host, page, advanced);
                    }
                }
                if let Some(_tab) =
                    TabItem::new(strings::get("options.new.tab.controllers")).begin(ui)
                {
                    ui.text_wrapped(strings::get("options.new.controllers_line"));
                    ui.spacing();
                    // Lot CONTROLLER: the one window of everything that is a control.
                    if ui.button(strings::get("controls.open")) {
                        self.open_controls(host.current_game_id().is_some());
                        play(host, UiSound::Confirm);
                    }
                }
            }
        }
        self.state.options = open;
    }

    /// The settings a page shows in the mode in force, the ones its Default button resets.
    fn page_ids(&self, page: &Page, advanced: bool) -> Vec<SettingId> {
        let mut ids = Vec::new();
        for entry in page.entries {
            if entry.advanced && !advanced {
                continue;
            }
            match entry.item {
                Simple::Row(id) | Simple::Folder(id) | Simple::Builtin(id) => ids.push(id),
                Simple::WidescreenPage => ids.extend([
                    SettingId::VideoWidescreen,
                    SettingId::EmuSmoothScrollHack,
                ]),
                Simple::Signal => {
                    ids.extend([SettingId::VideoCompositeSignal, SettingId::VideoSignalKind]);
                }
                Simple::Render2d => {
                    ids.push(zax_settings::shader_slots::ShaderSlot::TwoD.ids().mode);
                }
                Simple::All => ids.extend(
                    self.options
                        .rows(page.tab)
                        .iter()
                        .map(|row| row.descriptor.id()),
                ),
                Simple::Group(group) => {
                    let mut inside = false;
                    for entry in self.options.entries(page.tab) {
                        match entry {
                            TabEntry::Group(heading) => inside = *heading == group,
                            TabEntry::Row(row) if inside => ids.push(row.descriptor.id()),
                            TabEntry::Compact(_, cells) if inside => {
                                ids.extend(cells.iter().map(|row| row.descriptor.id()));
                            }
                            _ => {}
                        }
                    }
                }
                // The common hack defaults live in `emu.hack_options` with the games' own
                // choices: the Default button takes out the common ones only.
                Simple::Shaders
                | Simple::GameHacks
                | Simple::TvNeutral
                | Simple::DownloadBezels
                | Simple::CartridgeSwitches
                | Simple::Heading(_) => {}
            }
        }
        ids
    }

    /// A page's Default button, and its own advanced mode beside it: what the page shows goes
    /// back to the chosen preset's values, and to the settings' own defaults where the preset has
    /// none. The preset stays chosen.
    fn draw_page_reset(&mut self, ui: &Ui, host: &mut AppHost, page: &Page, advanced: bool) {
        if ui.button(text::reset_defaults()) {
            let ids = self.page_ids(page, advanced);
            let common = Self::shows_hack_defaults(page, advanced);
            let preset = &PRESETS[self.options_preset.min(PRESETS.len() - 1)];
            host.update_settings(|model| {
                reset_with(model, preset, &ids);
                if common {
                    let stored = model.get(SettingId::EmuHackOptions);
                    let text = hack_options::without_common(stored.as_text());
                    model.set(SettingId::EmuHackOptions, SettingValue::Text(text));
                }
            });
            play(host, UiSound::Confirm);
        }
        if page.entries.iter().any(|entry| entry.advanced) {
            ui.same_line();
            let mut on = advanced;
            if ui.checkbox(strings::get("options.new.page_advanced"), &mut on) {
                host.update_settings(|model| presets::set_page_advanced(model, page.key, on));
                play(host, UiSound::Confirm);
            }
        }
        ui.separator();
    }

    /// Whether the page shows common hack defaults in the mode in force.
    fn shows_hack_defaults(page: &Page, advanced: bool) -> bool {
        page.entries.iter().any(|entry| {
            (advanced || !entry.advanced)
                && matches!(entry.item, Simple::WidescreenPage)
        })
    }

    /// The widescreen of every game by default: on or off, and its ratio when on.
    fn draw_widescreen_default(ui: &Ui, host: &mut AppHost, with_ratio: bool) {
        ui.text_wrapped(strings::get("options.new.widescreen_line"));
        ui.spacing();
        let value = host.settings().get(SettingId::VideoWidescreen).as_int();
        let mut on = value != 0;
        if ui.checkbox(strings::get("options.new.widescreen_default"), &mut on) {
            host.update_settings(|model| {
                model.set(
                    SettingId::VideoWidescreen,
                    SettingValue::Enum(i32::from(on)),
                );
            });
            play(host, UiSound::Confirm);
        }
        if on && with_ratio {
            let descriptor = zax_settings::catalogue::descriptor(SettingId::VideoWidescreen);
            // The ratios: every choice but Off.
            let ratios: Vec<(i32, String)> = (1..=4)
                .map(|ratio| {
                    (
                        ratio,
                        descriptor
                            .domain()
                            .label_of(f64::from(ratio))
                            .unwrap_or_default()
                            .to_owned(),
                    )
                })
                .collect();
            let mut index = ratios
                .iter()
                .position(|&(ratio, _)| ratio == value)
                .unwrap_or(0);
            ui.same_line();
            ui.set_next_item_width(140.0);
            if ui.combo(
                strings::get("options.new.widescreen_ratio"),
                &mut index,
                &ratios,
                |(_, label)| label.as_str().into(),
            ) {
                let ratio = ratios[index].0;
                host.update_settings(|model| {
                    model.set(SettingId::VideoWidescreen, SettingValue::Enum(ratio));
                });
            }
        }
    }

    /// The common default of a hack pack option, for every pack that has it; whether it is on.
    fn draw_hack_default(ui: &Ui, host: &mut AppHost, key: &'static str) -> bool {
        let Some(pack_default) = hack_options::common_default(key) else {
            return false;
        };
        let stored = host.settings().get(SettingId::EmuHackOptions);
        let mut on = hack_options::common_value(stored.as_text(), key).unwrap_or(pack_default);
        if ui.checkbox(strings::get(&format!("options.new.hack.{key}")), &mut on) {
            let text = hack_options::with_common(stored.as_text(), key, on);
            host.update_settings(|model| {
                model.set(SettingId::EmuHackOptions, SettingValue::Text(text));
            });
            play(host, UiSound::Confirm);
        }
        on
    }

    /// The defaults of every game's widescreen and hacks (owner request, 2026-12-22): the
    /// widescreen, the margins' enemies under it and their own options under them, then the
    /// widescreen's other options; then the hacks, which work with or without the widescreen.
    /// An option is greyed while the one it needs is off.
    fn draw_widescreen_page(
        ui: &Ui,
        host: &mut AppHost,
        run_ahead_forced: bool,
        fceux_validation: crate::emulation::fceux_validated::Status,
    ) {
        ui.text_wrapped(strings::get("options.new.widescreen_line"));
        ui.spacing();
        ui.text_colored(ACCENT, strings::get("options.new.section.widescreen"));
        Self::draw_widescreen_default(ui, host, true);
        let wide = host.settings().get(SettingId::VideoWidescreen).as_int() != 0;
        ui.indent();
        {
            let _off = ui.begin_disabled(!wide);
            let enemies = Self::draw_hack_default(ui, host, "margin_enemies");
            ui.indent();
            {
                let _off = ui.begin_disabled(!enemies);
                Self::draw_hack_default(ui, host, "attacks_4_3");
                let asleep = Self::draw_hack_default(ui, host, "margin_freeze");
                ui.indent();
                {
                    let _off = ui.begin_disabled(!asleep);
                    Self::draw_hack_default(ui, host, "margin_freeze_tint");
                    Self::draw_hack_default(ui, host, "margin_freeze_slotless");
                }
                ui.unindent();
            }
            ui.unindent();
            Self::draw_hack_default(ui, host, "margin_edge_spawns");
            Self::draw_hack_default(ui, host, "margin_reserve");
            Self::draw_hack_default(ui, host, "no_slowdown");
        }
        ui.unindent();
        ui.spacing();
        ui.text_colored(ACCENT, strings::get("options.new.section.hacks"));
        ui.text_disabled(strings::get("options.new.hacks_line"));
        Self::draw_hack_default(ui, host, "invincible");
        Self::draw_hack_default(ui, host, "level_select");
        let row = options::row_of(SettingId::EmuSmoothScrollHack);
        super::options::draw_row(ui, host, &row, run_ahead_forced, fceux_validation);
    }

    /// The buttons that open the widescreen and the hacks of the game in play (its own hacks
    /// window), greyed without a game.
    fn draw_game_hacks(&mut self, ui: &Ui, host: &mut AppHost) {
        ui.spacing();
        ui.separator();
        ui.text_disabled(strings::get("options.new.game_hacks_line"));
        let no_game = host.current_rom_path().is_none();
        let _disabled = ui.begin_disabled(no_game);
        if ui.button(strings::get("options.new.game_widescreen")) {
            self.open_hacks(host, HacksView::Widescreen);
            play(host, UiSound::Confirm);
        }
        ui.same_line();
        if ui.button(strings::get("options.new.game_hacks")) {
            self.open_hacks(host, HacksView::Aids);
            play(host, UiSound::Confirm);
        }
        if no_game {
            ui.text_disabled(strings::get("options.new.no_game"));
        }
    }

    /// The entries of a page in the mode in force, the advanced ones marked where they stand.
    ///
    /// (The cartridge switches are drawn by [`draw_cartridge_switches`].)
    fn draw_entries(&mut self, ui: &Ui, host: &mut AppHost, page: &Page, advanced: bool) {
        let shader = super::menu::shader_draws_2d(host);
        for (index, entry) in page.entries.iter().enumerate() {
            if entry.advanced && !advanced {
                continue;
            }
            // Owner request, 2026-11-29: the settings of the rendering chosen alone, and no
            // RetroArch shader at all in a build without Vulkan.
            if !cfg!(feature = "wgpu")
                && matches!(
                    entry.item,
                    Simple::Render2d
                        | Simple::Shaders
                        | Simple::Heading("menu.video.render_builtin" | "menu.video.render_shader")
                        | Simple::Row(SettingId::VideoShaderResolution)
                        | Simple::Builtin(SettingId::VideoCrtBeam)
                )
            {
                continue;
            }
            match entry.item {
                Simple::Builtin(_) | Simple::Heading("menu.video.render_builtin") if shader => {
                    continue;
                }
                // Owner, 2026-12-19: only the chosen rendering's own entries, as in the menu.
                Simple::Heading("menu.video.render_shader")
                | Simple::Shaders
                | Simple::Row(SettingId::VideoShaderResolution)
                    if !shader =>
                {
                    continue;
                }
                _ => {}
            }
            let _id = ui.push_id_usize(index);
            let marked = entry.advanced
                && !matches!(
                    entry.item,
                    Simple::Heading(_) | Simple::Group(_) | Simple::All
                );
            if marked {
                ui.text_colored(ADVANCED_MARK, "+");
                if ui.is_item_hovered() {
                    ui.tooltip_text(strings::get("options.new.advanced_row"));
                }
                ui.same_line();
            }
            self.draw_item(ui, host, page.tab, entry.item, advanced, shader);
        }
    }

    /// One item of a page: a row, a group of the classic tab, all of it, or one of the page's
    /// own widgets.
    #[allow(clippy::too_many_lines)] // one arm a kind of item
    fn draw_item(
        &mut self,
        ui: &Ui,
        host: &mut AppHost,
        tab: OptionsTab,
        item: Simple,
        _advanced: bool,
        shader: bool,
    ) {
        let run_ahead_forced = host
            .session()
            .is_some_and(crate::game_session::GameSession::forces_run_ahead_to_zero);
        let fceux_validation = host.fceux_validation();
        {
            match item {
                Simple::All => self.draw_tab_entries(ui, host, tab),
                Simple::GameHacks => self.draw_game_hacks(ui, host),
                Simple::CartridgeSwitches => draw_cartridge_switches(ui, host),
                Simple::Render2d => self.draw_render_2d(ui, host, shader),
                Simple::Builtin(id) => {
                    {
                        let _disabled = ui.begin_disabled(shader);
                        let row = options::row_of(id);
                        super::options::draw_row(
                            ui,
                            host,
                            &row,
                            run_ahead_forced,
                            fceux_validation,
                        );
                    }
                    if shader {
                        ui.same_line();
                        ui.text_disabled(strings::get("menu.video.replaced_by_shader"));
                    }
                }
                Simple::DownloadBezels => {
                    let label = if host.bezels_downloading() {
                        crate::ui::keys::BEZELS_DOWNLOAD_STOP
                    } else {
                        crate::ui::keys::BEZELS_DOWNLOAD_ALL
                    };
                    if ui.button(strings::get(label)) {
                        host.download_all_bezels();
                        play(host, UiSound::Confirm);
                    }
                }
                Simple::WidescreenPage => {
                    Self::draw_widescreen_page(ui, host, run_ahead_forced, fceux_validation);
                }
                Simple::Signal => Self::draw_signal(ui, host),
                Simple::Heading(key) => {
                    ui.spacing();
                    ui.text_colored(ACCENT, strings::get(key));
                }
                Simple::TvNeutral => {
                    if ui.small_button(strings::get("options.new.signal.neutral")) {
                        host.update_settings(|model| {
                            for id in TV_KNOBS {
                                model.reset(id);
                            }
                        });
                        play(host, UiSound::Confirm);
                    }
                }
                Simple::Folder(id) => {
                    let row = options::row_of(id);
                    self.draw_folder_row(ui, host, &row);
                }
                Simple::Shaders => {
                    if ui.button(strings::get("options.new.shaders_open")) {
                        self.state.shaders = true;
                        play(host, UiSound::Confirm);
                    }
                }
                Simple::Row(id) if !options::is_shown(zax_settings::catalogue::descriptor(id)) => {}
                Simple::Row(id) => {
                    let row = options::row_of(id);
                    super::options::draw_row(ui, host, &row, run_ahead_forced, fceux_validation);
                    if let Some(note) = later_note(id) {
                        ui.same_line();
                        ui.text_colored(LATER, note);
                    }
                }
                Simple::Group(group) => {
                    ui.spacing();
                    ui.text_colored(ACCENT, group.title());
                    let mut inside = false;
                    for entry in self.options.entries(tab).to_vec() {
                        match entry {
                            TabEntry::Group(heading) => inside = heading == group,
                            TabEntry::Row(row) if inside => super::options::draw_row(
                                ui,
                                host,
                                &row,
                                run_ahead_forced,
                                fceux_validation,
                            ),
                            TabEntry::Compact(compact, cells) if inside => {
                                super::options::draw_compact_row(ui, host, compact, &cells);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    /// The 2D picture's rendering (owner request, 2026-11-28): built in, or a RetroArch shader
    /// (the 2D slot's preset, the last one chosen; the shaders' window when there is none yet).
    fn draw_render_2d(&mut self, ui: &Ui, host: &mut AppHost, shader: bool) {
        use zax_settings::shader_slots::ShaderSlot;
        let ids = ShaderSlot::TwoD.ids();
        ui.text(strings::get("menu.video.render_2d"));
        if ui.radio_button_bool(strings::get("menu.video.render_builtin"), !shader) && shader {
            host.update_settings(|model| {
                crate::ui::handheld::options::set_2d_rendering(model, false)
            });
            play(host, UiSound::Confirm);
        }
        ui.same_line();
        let available = super::menu::shaders_available(host);
        let disabled = ui.begin_disabled(!available);
        let chosen = ui.radio_button_bool(strings::get("menu.video.render_shader"), shader);
        drop(disabled);
        if !available {
            ui.same_line();
            ui.text_colored(
                [1.0, 0.35, 0.3, 1.0],
                strings::get("menu.video.shader_needs_wgpu"),
            );
        }
        if chosen && !shader && available {
            if host.settings().get(ids.preset).as_text().is_empty() {
                self.state.shaders = true;
            } else {
                host.update_settings(|model| {
                    crate::ui::handheld::options::set_2d_rendering(model, true)
                });
            }
            play(host, UiSound::Confirm);
        }
    }

    /// The video signal (lot REWRITE-UI): one list over `video.composite_signal` and
    /// `video.signal_kind`.
    fn draw_signal(ui: &Ui, host: &mut AppHost) {
        let on = host
            .settings()
            .get(SettingId::VideoCompositeSignal)
            .as_bool();
        let kind = host.settings().get(SettingId::VideoSignalKind).as_int();
        let current = if on {
            usize::try_from(kind.clamp(0, 2) + 1).unwrap_or(1)
        } else {
            0
        };
        let names = [
            strings::get("options.new.signal.off"),
            text::label_of_option("Composite"),
            text::label_of_option("S-Video"),
            text::label_of_option("RF"),
        ];
        let mut chosen = current;
        if ui.combo_simple_string(strings::get("options.new.signal"), &mut chosen, &names)
            && chosen != current
        {
            host.update_settings(|model| {
                crate::ui::handheld::options::signal_choose(model, chosen);
            });
            play(host, UiSound::Confirm);
        }
        if ui.is_item_hovered() {
            ui.tooltip_text(strings::get("options.new.signal.help"));
        }
        if on {
            ui.text_disabled(strings::get("options.new.signal.palette_note"));
        }
    }

    /// The Essentials tab: the slider, its box and check boxes, then the essential settings.
    fn draw_essentials(&mut self, ui: &Ui, host: &mut AppHost) {
        if ui.button(text::reset_defaults()) {
            let preset = &PRESETS[self.options_preset.min(PRESETS.len() - 1)];
            host.update_settings(|model| {
                for &(id, value, _) in preset.values {
                    model.set(id, value.value());
                }
            });
            play(host, UiSound::Confirm);
        }
        ui.separator();
        ui.spacing();
        ui.text(strings::get("options.new.preset_title"));
        let chosen = self.options_preset.min(PRESETS.len() - 1);
        let modified = !matches(host.settings(), &PRESETS[chosen]);
        ui.same_line();
        let name = strings::get(&format!("options.preset.{}.name", PRESETS[chosen].key));
        ui.text_colored(ACCENT, &name);
        if modified {
            ui.same_line();
            ui.text_disabled(strings::get("options.new.modified"));
        }

        // The slider: five steps side by side, the chosen one in the accent.
        let gap = 6.0;
        let full = ui.content_region_avail()[0];
        #[allow(clippy::cast_precision_loss)] // Five steps.
        let step_width = (full - gap * (PRESETS.len() as f32 - 1.0)) / PRESETS.len() as f32;
        for (index, preset) in PRESETS.iter().enumerate() {
            if index > 0 {
                ui.same_line_with_spacing(0.0, gap);
            }
            let selected = index == chosen;
            let colors = selected.then(|| {
                (
                    ui.push_style_color(StyleColor::Button, ACCENT),
                    ui.push_style_color(StyleColor::ButtonHovered, ACCENT),
                    ui.push_style_color(StyleColor::Text, [0.08, 0.08, 0.12, 1.0]),
                )
            });
            let label = strings::get(&format!("options.preset.{}.name", preset.key));
            if ui.button_with_size(format!("{label}##preset{index}"), [step_width, 34.0]) {
                self.options_preset = index;
                host.update_settings(|model| presets::choose(model, index));
                play(host, UiSound::Confirm);
            }
            drop(colors);
        }
        ui.text_disabled(strings::get("options.new.faster"));
        let right = strings::get("options.new.truer");
        ui.same_line_with_pos(ui.window_content_region_max()[0] - ui.calc_text_size(&right)[0]);
        ui.text_disabled(&right);
        ui.spacing();

        // What the preset turns on.
        let preset = &PRESETS[chosen];
        let summary = strings::get(&format!("options.preset.{}.summary", preset.key));
        let acts = strings::get(&format!("options.preset.{}.acts", preset.key));
        let lines = acts.lines().count();
        #[allow(clippy::cast_precision_loss)] // A few lines.
        let height = ui.text_line_height_with_spacing() * (lines as f32 + 3.0) + 12.0;
        if let Some(_child) = ui
            .child_window("##preset_box")
            .size([0.0, height])
            .border(true)
            .begin()
        {
            ui.text_wrapped(&summary);
            for act in acts.lines() {
                ui.bullet_text(act);
            }
        }
        ui.spacing();

        // The preset's own check boxes: the real settings, with a note when one waits.
        ui.text_disabled(strings::get("options.new.preset_options"));
        let run_ahead_forced = host
            .session()
            .is_some_and(crate::game_session::GameSession::forces_run_ahead_to_zero);
        let fceux_validation = host.fceux_validation();
        for &(id, _, shown) in preset.values {
            if !shown {
                continue;
            }
            let row = options::row_of(id);
            super::options::draw_row(ui, host, &row, run_ahead_forced, fceux_validation);
            if let Some(note) = later_note(id) {
                ui.same_line();
                ui.text_colored(LATER, note);
            }
            // Owner request, 2026-12-22: the hacks' own smooth scrolling on the same line, the
            // setting of the Widescreen & Hacks page's hacks part.
            if id == SettingId::EmuSmoothScrollAhead {
                ui.same_line_with_spacing(0.0, 24.0);
                let mut on = host.settings().get(SettingId::EmuSmoothScrollHack).as_bool();
                if ui.checkbox(strings::get("options.new.essentials.smooth_hack"), &mut on) {
                    host.update_settings(|model| {
                        model.set(SettingId::EmuSmoothScrollHack, SettingValue::Bool(on));
                    });
                    play(host, UiSound::Confirm);
                }
                if ui.is_item_hovered() {
                    ui.tooltip_text(strings::get("detail.emu.smooth_scroll_hack"));
                }
            }
        }
    }
}

/// The cartridge's DIP switches and solder pads (lot NES20DB 10i), as a named list; nothing
/// for a game the switch table does not list.
fn draw_cartridge_switches(ui: &Ui, host: &mut AppHost) {
    if super::cartridge_switches::current(host).is_none() {
        return;
    }
    ui.spacing();
    ui.separator();
    super::cartridge_switches::draw_list(ui, host);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::options::{LayoutEntry, LAYOUT};
    use std::collections::HashSet;

    /// The settings of a group of a classic tab.
    fn group_ids(tab: OptionsTab, group: OptionsGroup) -> Vec<SettingId> {
        let entries = LAYOUT
            .iter()
            .find(|(own, _)| *own == tab)
            .map_or(&[][..], |(_, entries)| *entries);
        let mut inside = false;
        let mut ids = Vec::new();
        for entry in entries {
            match *entry {
                LayoutEntry::Group(heading) => inside = heading == group,
                other if inside => ids.extend(other.settings()),
                _ => {}
            }
        }
        ids
    }

    /// The reorganisation of 2026-11-28 loses no option of the classic window, and places none
    /// twice.
    #[test]
    fn every_classic_option_has_one_place() {
        let mut placed = Vec::new();
        for page in &PAGES {
            for entry in page.entries {
                match entry.item {
                    Simple::Row(id) | Simple::Builtin(id) | Simple::Folder(id) => placed.push(id),
                    Simple::Signal => {
                        placed.extend([SettingId::VideoCompositeSignal, SettingId::VideoSignalKind])
                    }
                    Simple::Group(group) => placed.extend(group_ids(page.tab, group)),
                    Simple::WidescreenPage => placed.push(SettingId::EmuSmoothScrollHack),
                    Simple::All => placed.extend(
                        LAYOUT
                            .iter()
                            .filter(|(tab, _)| *tab == page.tab)
                            .flat_map(|(_, entries)| entries.iter())
                            .flat_map(|entry| entry.settings()),
                    ),
                    _ => {}
                }
            }
        }
        let unique: HashSet<SettingId> = placed.iter().copied().collect();
        assert_eq!(unique.len(), placed.len(), "an option placed twice");
        let missing: Vec<SettingId> = LAYOUT
            .iter()
            .flat_map(|(_, entries)| entries.iter())
            .flat_map(|entry| entry.settings())
            .filter(|id| !unique.contains(id))
            // The widescreen group's row is on the widescreen page; the others are listed.
            .collect();
        assert!(missing.is_empty(), "options without a page: {missing:?}");
    }
}
