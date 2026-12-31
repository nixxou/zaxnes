//! The menu bar (REQ-UI-200).

use std::path::PathBuf;

use imgui::Ui;
use zax_settings::catalogue::SettingId;

use super::ZaxUi;
use crate::application::AppHost;
use crate::emulation::commands::{Command, CommandArgs};
use crate::ui::commands::UiCommand;
use crate::ui::handheld::game_options::{self, GameOptionsModel, GameRow};
use crate::ui::handheld::hacks::{HackRow, HacksModel, HacksView};
use crate::ui::handheld::options::{OptionRow, OptionsPage};
use crate::ui::handheld::{options, overscan};
use crate::ui::menu_bar::{Menu, MenuBarModel, MenuItem, MenuItemKind, MenuWarning, Submenu};
use crate::ui::{keys, strings};

/// The title of the game options menu when the game has some (owner request).
const GAME_OWN: [f32; 4] = [0.3, 0.9, 1.0, 1.0];

impl ZaxUi {
    /// Draws the bar and returns its height, and whether one of its menus is open or the
    /// pointer is over it.
    pub(super) fn draw_menu_bar(&mut self, ui: &Ui, host: &mut AppHost) -> (f32, bool) {
        let Some(_bar) = ui.begin_main_menu_bar() else {
            return (0.0, false);
        };
        let mut engaged = ui.is_window_hovered();
        let height = ui.window_size()[1];
        // The capture aid of --ui-shots: the popup identifier a menu-bar entry opens is the one
        // its label hashes to in this very window, so asking for it here is the same thing a
        // click would do.
        if let Some(forced) = self.force_open_menu.take() {
            ui.open_popup(forced);
        }
        let mut chosen = None;
        for Menu { title, items } in self.menu_bar.menus() {
            if let Some(_menu) = ui.begin_menu(title) {
                engaged = true;
                chosen = chosen.or(draw_items(ui, items, host));
            }
        }
        let (open, hacks) = self.draw_game_options(ui, host);
        engaged |= open;
        if hacks {
            self.open_hacks(host, HacksView::Widescreen);
            self.menu_chosen = true;
        }
        match chosen {
            Some(Chosen::Host(command, args)) => {
                Self::activate(host, command, args);
                self.menu_chosen = true;
            }
            Some(Chosen::Ui(command)) => self.run_ui_command(command),
            None => {}
        }
        (height, engaged)
    }
}

impl ZaxUi {
    /// The options of the game in play (Rust-only, owner request): the widescreen (a click turns
    /// it on with everything or off, its settings a window), the hacks (a submenu of the aids), a
    /// submenu per option with its values, "Use Global" first, an entry that puts everything
    /// back, and — since RO-2 part 1 — the game's achievements at the end. Greyed with no game.
    /// Returns whether the menu is open, and whether the widescreen's settings were asked for.
    fn draw_game_options(&mut self, ui: &Ui, host: &mut AppHost) -> (bool, bool) {
        let title = strings::get(keys::HANDHELD_HINT_GAME_OPTIONS);
        let Some(rom) = host.current_rom_path().map(str::to_owned) else {
            // Greyed: there is no game to set options for, nor achievements to list.
            drop(ui.begin_menu_with_enabled(&title, false));
            return (false, false);
        };
        let options = host.game_options(&rom);
        let own = options
            .iter()
            .any(|(id, _)| game_options::is_game_row_setting(*id));
        let colour = own.then(|| ui.push_style_color(imgui::StyleColor::Text, GAME_OWN));
        let menu = ui.begin_menu(&title);
        drop(colour);
        let Some(_menu) = menu else {
            return (false, false);
        };
        // The hacks are studied as the menu opens, and kept while it is open.
        let path = std::path::Path::new(&rom);
        if ui.is_window_appearing()
            || self
                .menu_hacks
                .as_ref()
                .is_none_or(|hacks| hacks.rom() != path)
        {
            self.menu_hacks = Some(
                HacksModel::for_rom(host, path, host.current_game_title())
                    .with_view(HacksView::Aids),
            );
        }
        let name = host.current_game_title().unwrap_or_default().to_owned();
        let mut model = GameOptionsModel::new(PathBuf::from(&rom), name, host.settings(), options);
        let mut changed = false;
        let mut hacks = false;
        // The first level is the console's main page, row for row and in its order: the game's
        // own entries, its region and volume, then the global options' pages (owner request,
        // 2026-11-29).
        let mut pages = false;
        for (index, row) in game_options::GAME_MAIN.iter().enumerate() {
            let _id = ui.push_id_usize(index);
            match row {
                GameRow::ResetAll => {
                    if ui
                        .menu_item_config(strings::get(keys::HANDHELD_GAME_OPTIONS_RESET))
                        .enabled(model.has_options())
                        .build()
                    {
                        model.reset_all();
                        changed = true;
                    }
                    ui.separator();
                }
                GameRow::Widescreen => {
                    hacks |= self
                        .menu_hacks
                        .as_mut()
                        .is_some_and(|model| draw_widescreen(ui, host, model));
                }
                GameRow::Hacks => {
                    if let Some(aids) = self.menu_hacks.as_mut() {
                        draw_aids(ui, host, aids);
                    }
                    ui.separator();
                }
                GameRow::Option(OptionRow::Page(page)) => {
                    if !pages {
                        ui.separator();
                        pages = true;
                    }
                    changed |= draw_game_page(ui, host, &mut model, *page);
                }
                GameRow::Option(row) => {
                    changed |= draw_game_rows(ui, host, &mut model, std::slice::from_ref(row), 0);
                }
            }
        }
        ui.separator();
        if ui.menu_item(strings::get("cmd.ui.show_assignments")) {
            self.run_ui_command(crate::ui::commands::UiCommand::ShowAssignments);
            self.menu_chosen = true;
        }
        if ui.menu_item(strings::get("cmd.ui.show_console_assignments")) {
            self.run_ui_command(crate::ui::commands::UiCommand::ShowConsoleAssignments);
            self.menu_chosen = true;
        }
        self.draw_cheats_entries(ui, host);
        ui.separator();
        self.draw_achievements_entry(ui, host);
        if changed {
            host.set_game_options(&rom, model.options());
        }
        (true, hacks)
    }
}

/// A submenu per row of `rows`, labelled "Name: value" as the console page labels them, with
/// "Use Global" first and a tick on the value in force. Returns whether a value changed.
///
/// `id_base` keeps the identifier of a row of one group apart from the row of another group at
/// the same level of the menu, whatever their labels.
fn draw_game_rows(
    ui: &Ui,
    host: &AppHost,
    model: &mut GameOptionsModel,
    rows: &[options::OptionRow],
    id_base: usize,
) -> bool {
    let mut changed = false;
    for (index, row) in rows.iter().enumerate() {
        let _id = ui.push_id_usize(id_base + index);
        let own = model.is_own(*row);
        let label = format!("{}: {}", options::label(*row), model.value_text(*row));
        let colour = own.then(|| ui.push_style_color(imgui::StyleColor::Text, GAME_OWN));
        let submenu = ui.begin_menu(&label);
        drop(colour);
        let Some(_submenu) = submenu else {
            continue;
        };
        let global =
            GameOptionsModel::new(PathBuf::new(), String::new(), host.settings(), Vec::new());
        if *row == options::OptionRow::Overscan {
            changed |= draw_game_overscan(ui, model, &global);
            continue;
        }
        // Q-103: a profile whose scripts change the core runs at 0 whatever this row says, and
        // the note is the only place the menu can explain it.
        if let Some(note) = crate::ui::options::forced_run_ahead_note(
            SettingId::EmuRunAhead,
            *row == options::OptionRow::Setting(SettingId::EmuRunAhead)
                && host
                    .session()
                    .is_some_and(crate::game_session::GameSession::forces_run_ahead_to_zero),
        ) {
            ui.text_disabled(&note);
            ui.separator();
        }
        let use_global = global.value_text(*row);
        if ui.menu_item_config(&use_global).selected(!own).build() {
            model.use_global(*row);
            changed = true;
        }
        ui.separator();
        let current = own.then(|| model.value_text(*row));
        for (choice, text) in model.choices(*row).iter().enumerate() {
            let _choice = ui.push_id_usize(choice);
            if ui
                .menu_item_config(text)
                .selected(current.as_deref() == Some(text.as_str()))
                .build()
            {
                model.choose(*row, choice);
                changed = true;
            }
        }
    }
    changed
}

/// One page of the game tree as a submenu (RO-3 §3): its title in the colour of a game's own
/// value as soon as one value under it — on this page or on a page of it — is the game's own, and
/// one entry per row, a page of its own becoming a submenu in its turn. Returns whether a value
/// changed.
fn draw_game_page(
    ui: &Ui,
    host: &AppHost,
    model: &mut GameOptionsModel,
    page: OptionsPage,
) -> bool {
    let own = model.own_count(page) > 0;
    let colour = own.then(|| ui.push_style_color(imgui::StyleColor::Text, GAME_OWN));
    let submenu = ui.begin_menu(strings::get(page.title_key()));
    drop(colour);
    if submenu.is_none() {
        return false;
    }
    let mut changed = false;
    for (index, row) in page.game_rows().iter().enumerate() {
        let _id = ui.push_id_usize(index);
        match row {
            OptionRow::Group(key) => {
                ui.separator();
                ui.text_disabled(strings::get(key));
            }
            OptionRow::Page(under) => changed |= draw_game_page(ui, host, model, *under),
            row => changed |= draw_game_rows(ui, host, model, std::slice::from_ref(row), 0),
        }
    }
    changed
}

/// The game's overscan (Rust-only, owner request): a submenu per side, "Global" (its region's)
/// or 0 to 32 pixels, and one for the mode, "Use Global" first. Returns whether a value changed.
fn draw_game_overscan(ui: &Ui, model: &mut GameOptionsModel, global: &GameOptionsModel) -> bool {
    let mut changed = false;
    // Lot SCALING (owner request, 2026-11-27): a preset that sets the four sides at once.
    {
        use crate::overscan_preset::{Preset, GAME_PRESETS, GAME_SIDES};
        let values = GAME_SIDES.map(|id| model.edited().get(id).as_int());
        let current = Preset::of(values, &GAME_PRESETS);
        let label = format!(
            "{}: {}",
            strings::get("overscan.preset"),
            strings::get(current.key())
        );
        if let Some(_submenu) = ui.begin_menu(&label) {
            for (preset, sides) in GAME_PRESETS {
                let name = strings::get(preset.key());
                if ui
                    .menu_item_config(&name)
                    .selected(preset == current)
                    .build()
                {
                    for (id, value) in GAME_SIDES.into_iter().zip(sides) {
                        model.set_setting(id, value);
                    }
                    changed = true;
                }
            }
        }
    }
    for (index, id) in overscan::GAME_ROWS.iter().enumerate() {
        let _id = ui.push_id_usize(index);
        let own = model.edited().has_game_value(*id);
        let value = overscan::value_text(*id, model.edited());
        let label = format!("{}: {value}", overscan::label(*id));
        let colour = own.then(|| ui.push_style_color(imgui::StyleColor::Text, GAME_OWN));
        let submenu = ui.begin_menu(&label);
        drop(colour);
        let Some(_submenu) = submenu else {
            continue;
        };
        let current = model.edited().get(*id).as_int();
        if *id == SettingId::VideoOverscanMode {
            let global_value = global.edited().get(*id).as_int();
            let use_global = strings::format(
                &strings::get(keys::HANDHELD_USE_GLOBAL),
                &[&overscan::value_text(*id, global.edited())],
            );
            if ui.menu_item_config(&use_global).selected(!own).build() {
                model.set_setting(*id, global_value);
                changed = true;
            }
            ui.separator();
        }
        for (value, text) in overscan::choices(*id) {
            let _value = ui.push_id_int(value);
            let selected = value == current && (own || *id != SettingId::VideoOverscanMode);
            if ui.menu_item_config(&text).selected(selected).build() {
                model.set_setting(*id, value);
                changed = true;
            }
        }
    }
    changed
}

impl ZaxUi {
    /// Opens the hacks window on the game in play, showing the rows of `view`.
    pub(super) fn open_hacks(&mut self, host: &AppHost, view: HacksView) {
        let Some(rom) = host.current_rom_path() else {
            return;
        };
        self.hacks = Some(
            HacksModel::for_rom(host, std::path::Path::new(rom), host.current_game_title())
                .with_view(view),
        );
        self.state.hacks = true;
    }
}

/// The widescreen of the game in play: a check turning it on with its advanced mode and every
/// option of it, or off, and an entry that opens its settings in a window. Returns whether the
/// settings were asked for. RO-3 §3 split this from the aids, which the console main page puts at
/// the other end of the list.
fn draw_widescreen(ui: &Ui, host: &mut AppHost, hacks: &mut HacksModel) -> bool {
    if hacks.is_capable()
        && ui
            .menu_item_config(strings::get(keys::HACK_WIDESCREEN))
            .selected(hacks.widescreen_all_on())
            .build()
    {
        let defaults = hacks.default_options(host);
        hacks.toggle_widescreen_all(&defaults);
        hacks.apply(host);
    }
    ui.menu_item(strings::get(keys::MENU_WIDESCREEN_SETTINGS))
}

/// The hacks of the game in play: a submenu with a check per aid, which works with or without the
/// widescreen.
fn draw_aids(ui: &Ui, host: &mut AppHost, hacks: &mut HacksModel) {
    let mut changed = false;
    let rows = hacks.rows();
    let menu = ui.begin_menu_with_enabled(strings::get(keys::MENU_AIDS), !rows.is_empty());
    if let Some(_menu) = menu {
        for row in rows {
            if let HackRow::PatchOption(_) = row {
                if ui
                    .menu_item_config(hacks.label(row))
                    .selected(hacks.is_on(row))
                    .build()
                {
                    hacks.step(row, 1);
                    changed = true;
                }
            }
        }
    }
    if changed {
        hacks.apply(host);
    }
}

/// What the user chose in a menu: a command of the host, or one of the interface.
enum Chosen {
    Host(Command, CommandArgs),
    Ui(UiCommand),
}

/// Draws the entries of a menu and returns the command the user chose, if any.
fn draw_items(ui: &Ui, items: &[MenuItem], host: &mut AppHost) -> Option<Chosen> {
    let mut chosen = None;
    for (index, item) in items.iter().enumerate() {
        if item.kind == MenuItemKind::Separator {
            ui.separator();
            continue;
        }
        let _id = ui.push_id_usize(index);
        if let Some(submenu) = item.submenu {
            let menu = ui.begin_menu(&item.label);
            // A submenu whose title runs a command when clicked (lot REWRITE-UI).
            if let Some(command) = item.ui_command {
                if ui.is_item_clicked() {
                    chosen = chosen.or(Some(Chosen::Ui(command)));
                }
            }
            if let Some(_menu) = menu {
                if submenu.is_drawn_apart() {
                    chosen = chosen.or(draw_apart(ui, submenu, host));
                } else {
                    let children = MenuBarModel::children(submenu, host);
                    chosen = chosen.or(draw_items(ui, &children, host));
                }
            }
            continue;
        }
        let enabled = MenuBarModel::is_enabled(item, host);
        let ticked = MenuBarModel::is_checked(item, host);
        // A state made with the built-in hack set the other way (orange) or with another
        // version of it (red).
        let _warning = match item.warning {
            MenuWarning::None => None,
            MenuWarning::Switch => {
                Some(ui.push_style_color(imgui::StyleColor::Text, [1.0, 0.65, 0.2, 1.0]))
            }
            MenuWarning::Blocked => {
                Some(ui.push_style_color(imgui::StyleColor::Text, [0.95, 0.35, 0.3, 1.0]))
            }
        };
        let activated = ui
            .menu_item_config(&item.label)
            .shortcut(&item.shortcut)
            .selected(ticked)
            .enabled(enabled)
            .build();
        if activated {
            if let Some(command) = item.command {
                chosen = chosen.or(Some(Chosen::Host(command, item.args.clone())));
            } else if let Some(command) = item.ui_command {
                chosen = chosen.or(Some(Chosen::Ui(command)));
            }
        }
    }
    chosen
}

/// A submenu of the choices of the setting `id`, which writes it as the options window does.
fn choice_submenu(ui: &Ui, host: &mut AppHost, id: SettingId) {
    choice_submenu_enabled(ui, host, id, true);
}

/// The choices of the setting `id`, in the submenu open.
fn choice_items(ui: &Ui, host: &mut AppHost, id: SettingId) {
    use zax_settings::catalogue;
    use zax_settings::values::SettingValue;
    let descriptor = catalogue::descriptor(id);
    let current = host.settings().get(id).as_int();
    for option in descriptor.domain().options().unwrap_or_default() {
        #[allow(clippy::cast_possible_truncation)] // A few choices.
        let value = option.value as i32;
        let label = crate::ui::text::label_of_option(&option.label);
        if ui
            .menu_item_config(&label)
            .selected(value == current)
            .build()
        {
            host.update_settings(|model| model.set(id, SettingValue::Enum(value)));
        }
    }
}

/// [`choice_submenu`], greyed unless `enabled`.
fn choice_submenu_enabled(ui: &Ui, host: &mut AppHost, id: SettingId, enabled: bool) {
    use zax_settings::catalogue;
    use zax_settings::values::SettingValue;

    let descriptor = catalogue::descriptor(id);
    let current = host.settings().get(id).as_int();
    if let Some(_submenu) =
        ui.begin_menu_with_enabled(crate::ui::text::label_of(descriptor), enabled)
    {
        for option in descriptor.domain().options().unwrap_or_default() {
            #[allow(clippy::cast_possible_truncation)] // A few choices.
            let value = option.value as i32;
            let label = crate::ui::text::label_of_option(&option.label);
            if ui
                .menu_item_config(&label)
                .selected(value == current)
                .build()
            {
                host.update_settings(|model| model.set(id, SettingValue::Enum(value)));
            }
        }
    }
}

/// The submenus of the Video menu drawn here (owner request, 2026-11-28: one submenu a subject):
/// they write the settings as the options window does.
fn draw_apart(ui: &Ui, submenu: Submenu, host: &mut AppHost) -> Option<Chosen> {
    match submenu {
        Submenu::Picture2d => return draw_picture_2d(ui, host),
        Submenu::Bezels => draw_bezels(ui, host),
        Submenu::Signal => draw_signal(ui, host),
        Submenu::AudioProfile => {
            choice_items(ui, host, SettingId::AudioConsoleProfile);
        }
        Submenu::Relief => draw_side_by_side(ui, host),
        _ => {}
    }
    None
}

/// Whether a slang preset draws the 2D picture: the 2D slot's mode on a preset, which the
/// built-in scaling, scanlines and bezel give way to.
/// Whether the renderer draws the RetroArch shaders: Vulkan or DirectX 12 (OpenGL draws none).
pub fn shaders_available(host: &AppHost) -> bool {
    use crate::ui::shader_panel::ShaderState;
    !matches!(host.shader_report.state, ShaderState::NoWgpu)
        && crate::ui::handheld::options::shaders_available(host.settings())
}

pub fn shader_draws_2d(host: &AppHost) -> bool {
    use crate::ui::shader_panel::ShaderState;
    use zax_settings::shader_slots::{ShaderSlot, PRESET};
    let ids = ShaderSlot::TwoD.ids();
    host.settings().get(ids.mode).as_int() == PRESET
        && !host.settings().get(ids.preset).as_text().is_empty()
        && !matches!(host.shader_report.state, ShaderState::NoWgpu)
}

/// Whether the renderer has no slang shaders (the OpenGL one: the web build, Android, the GL
/// backend), the one the CRT television look is made for.
pub fn renderer_is_gl(host: &AppHost) -> bool {
    use crate::ui::shader_panel::ShaderState;
    matches!(host.shader_report.state, ShaderState::NoWgpu)
}

/// Lot POTATO-GL: whether the CRT television look draws the 2D picture (`video.potato` with the
/// built-in rendering: the OpenGL renderer's own chain, the slang preset it comes from on the
/// others), which replaces the scaling and the built-in scanlines.
pub fn potato_draws_2d(host: &AppHost) -> bool {
    host.settings().get(SettingId::VideoPotato).as_bool() && !shader_draws_2d(host)
}

/// A greyed heading of a submenu.
fn heading(ui: &Ui, text: &str) {
    ui.text_disabled(text);
}

/// Owner, 2026-12-19: the burgundy line under an entry this renderer or mode cannot use.
fn note(ui: &Ui, text: &str) {
    ui.text_colored([0.78, 0.25, 0.32, 1.0], text);
}

/// A switch of the setting `id`, greyed unless `enabled`.
fn toggle(ui: &Ui, host: &mut AppHost, id: SettingId, enabled: bool) {
    use zax_settings::values::SettingValue;
    let on = host.settings().get(id).as_bool();
    let label = crate::ui::text::label_of(zax_settings::catalogue::descriptor(id));
    if ui
        .menu_item_config(&label)
        .selected(on)
        .enabled(enabled)
        .build()
    {
        host.update_settings(|model| model.set(id, SettingValue::Bool(!on)));
    }
}

/// Lot SCANLINES (owner request, 2026-12-19): the scanlines as one submenu, off or a shape
/// (`video.scanlines` and `video.scanlines_shape`), the television models under a heading.
fn scanlines_submenu(ui: &Ui, host: &mut AppHost, enabled: bool) {
    use zax_settings::catalogue;
    use zax_settings::values::SettingValue;

    let on = host.settings().get(SettingId::VideoScanlines).as_bool();
    let current = host.settings().get(SettingId::VideoScanlinesShape).as_int();
    let label = crate::ui::text::label_of(catalogue::descriptor(SettingId::VideoScanlines));
    let Some(_submenu) = ui.begin_menu_with_enabled(label, enabled) else {
        return;
    };
    if ui
        .menu_item_config(strings::get("menu.video.scanlines_off"))
        .selected(!on)
        .build()
    {
        host.update_settings(|model| model.set(SettingId::VideoScanlines, SettingValue::Bool(false)));
    }
    let descriptor = catalogue::descriptor(SettingId::VideoScanlinesShape);
    for option in descriptor.domain().options().unwrap_or_default() {
        #[allow(clippy::cast_possible_truncation)] // A few choices.
        let value = option.value as i32;
        if value == zax_render::scene::SCANLINES_FIRST_SET {
            ui.separator();
            heading(ui, &strings::get("menu.video.scanlines_sets"));
        }
        let label = crate::ui::text::label_of_option(&option.label);
        if ui
            .menu_item_config(&label)
            .selected(on && value == current)
            .build()
        {
            host.update_settings(|model| {
                model.set(SettingId::VideoScanlines, SettingValue::Bool(true));
                model.set(SettingId::VideoScanlinesShape, SettingValue::Enum(value));
            });
        }
    }
}

/// The 2D picture (owner request, 2026-11-28): first how it is rendered, built in or by a
/// RetroArch slang preset, each with its own settings (the other's greyed), then what serves
/// both.
fn draw_picture_2d(ui: &Ui, host: &mut AppHost) -> Option<Chosen> {
    use zax_settings::shader_slots::ShaderSlot;
    let mut chosen = None;
    // Owner request, 2026-11-29: no RetroArch shader in a build without Vulkan.
    if !cfg!(feature = "wgpu") {
        // Lot POTATO-GL: these builds draw with OpenGL only, so the CRT television look is
        // always there (owner remark, 2026-12-19: the web build did not offer it).
        let potato = potato_draws_2d(host);
        choice_submenu_enabled(ui, host, SettingId::VideoScaling, !potato);
        scanlines_submenu(ui, host, !potato);
        if potato {
            note(ui, &strings::get("menu.video.replaced_by_potato"));
        }
        toggle(ui, host, SettingId::VideoPotato, true);
        ui.separator();
        choice_submenu(ui, host, SettingId::VideoPixelAspect);
        choice_submenu(ui, host, SettingId::SceneSkybox2d);
        draw_region_overscan(ui, host);
        toggle(ui, host, SettingId::VideoHdPack2d, true);
        return chosen;
    }
    let shader = shader_draws_2d(host);
    let ids = ShaderSlot::TwoD.ids();
    heading(ui, &strings::get("menu.video.render_2d"));
    if ui
        .menu_item_config(strings::get("menu.video.render_builtin"))
        .selected(!shader)
        .build()
        && shader
    {
        host.update_settings(|model| crate::ui::handheld::options::set_2d_rendering(model, false));
    }
    let available = shaders_available(host);
    let gl = renderer_is_gl(host);
    if ui
        .menu_item_config(strings::get("menu.video.render_shader"))
        .selected(shader)
        .enabled(available)
        .build()
        && !shader
    {
        // The preset last chosen, or the shaders' window to choose one.
        if host.settings().get(ids.preset).as_text().is_empty() {
            chosen = Some(Chosen::Ui(UiCommand::ShowShaders));
        } else {
            host.update_settings(|model| {
                crate::ui::handheld::options::set_2d_rendering(model, true)
            });
        }
    }
    if gl {
        note(ui, &strings::get("menu.video.shader_not_on_gl"));
    }
    // Owner, 2026-12-19: only the chosen rendering's own entries are shown.
    let shader = shader_draws_2d(host);
    ui.separator();
    if shader {
        heading(ui, &strings::get("menu.video.render_shader"));
        if ui.menu_item(strings::get("menu.video.choose_shader")) {
            chosen = Some(Chosen::Ui(UiCommand::ShowShaders));
        }
        for command in [Command::NextShader, Command::PreviousShader] {
            let item = MenuItem::of(command, None, CommandArgs::default());
            if ui
                .menu_item_config(&item.label)
                .shortcut(&item.shortcut)
                .build()
            {
                chosen = Some(Chosen::Host(command, CommandArgs::default()));
            }
        }
    } else {
        heading(ui, &strings::get("menu.video.render_builtin"));
        let potato = potato_draws_2d(host);
        choice_submenu_enabled(ui, host, SettingId::VideoScaling, !potato);
        scanlines_submenu(ui, host, !potato);
        if potato {
            note(ui, &strings::get("menu.video.replaced_by_potato"));
        }
        // Every renderer: the OpenGL one's own chain, the slang preset it comes from on the
        // others (owner's Retroid in Vulkan, 2026-12-19).
        toggle(ui, host, SettingId::VideoPotato, true);
    }
    ui.separator();
    heading(ui, &strings::get("menu.video.for_both"));
    toggle(ui, host, SettingId::VideoCrtBeam, !gl);
    if gl {
        note(ui, &strings::get("menu.video.beam_not_on_gl"));
    }
    choice_submenu(ui, host, SettingId::VideoPixelAspect);
    choice_submenu(ui, host, SettingId::SceneSkybox2d);
    draw_region_overscan(ui, host);
    toggle(ui, host, SettingId::VideoHdPack2d, true);
    chosen
}

/// The overscan presets of each region, as the options window sets them.
fn draw_region_overscan(ui: &Ui, host: &mut AppHost) {
    use crate::overscan_preset::{Preset, NTSC_SIDES, PAL_SIDES, REGION_PRESETS};
    use zax_settings::values::SettingValue;
    for sides in [NTSC_SIDES, PAL_SIDES] {
        let values = sides.map(|id| host.settings().get(id).as_int());
        let current = Preset::of(values, &REGION_PRESETS);
        let label = format!(
            "Overscan {}: {}",
            if sides == NTSC_SIDES { "NTSC" } else { "PAL" },
            strings::get(current.key())
        );
        let Some(_submenu) = ui.begin_menu(&label) else {
            continue;
        };
        for (preset, wanted) in REGION_PRESETS {
            let name = strings::get(preset.key());
            if ui
                .menu_item_config(&name)
                .selected(preset == current)
                .build()
            {
                host.update_settings(|model| {
                    for (id, value) in sides.into_iter().zip(wanted) {
                        model.set(id, SettingValue::Enum(value));
                    }
                });
            }
        }
    }
}

/// The video signal, the television and the palette (owner request, 2026-11-29), as the options'
/// page sets them. They serve the built-in rendering and a RetroArch shader alike: the signal is
/// the 2D picture's, the palette the 3D scene's too.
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
        crate::ui::text::label_of_option("Composite"),
        crate::ui::text::label_of_option("S-Video"),
        crate::ui::text::label_of_option("RF"),
    ];
    let label = format!("{}: {}", strings::get("options.new.signal"), names[current]);
    if let Some(_submenu) = ui.begin_menu(&label) {
        for (index, name) in names.iter().enumerate() {
            if ui.menu_item_config(name).selected(index == current).build() && index != current {
                host.update_settings(|model| {
                    crate::ui::handheld::options::signal_choose(model, index);
                });
            }
        }
    }
    choice_submenu(ui, host, SettingId::VideoTvModel);
    choice_submenu(ui, host, SettingId::VideoNesPalette);
}

/// The game's bezel: in 2D (built in, or the Mega Bezel's background with a slang preset), in
/// 3D, its rim (built in only) and the download of them all.
fn draw_bezels(ui: &Ui, host: &mut AppHost) {
    let shader = shader_draws_2d(host);
    toggle(ui, host, SettingId::VideoBezel, true);
    if shader {
        heading(ui, &strings::get("menu.video.bezel_with_shader"));
    }
    toggle(ui, host, SettingId::VideoBezel3d, true);
    choice_submenu_enabled(ui, host, SettingId::VideoBezelRim, !shader);
    ui.separator();
    let label = if host.bezels_downloading() {
        crate::ui::keys::BEZELS_DOWNLOAD_STOP
    } else {
        crate::ui::keys::BEZELS_DOWNLOAD_ALL
    };
    if ui.menu_item(crate::ui::strings::get(label)) {
        host.download_all_bezels();
    }
}

/// Lot SBS (owner request): the two side by side outputs, a submenu of their values each, the
/// 3D one with its strength. They write the settings as the options window does.
fn draw_side_by_side(ui: &Ui, host: &mut AppHost) {
    use zax_settings::catalogue;
    use zax_settings::values::SettingValue;

    for id in [SettingId::VideoSbs3d, SettingId::VideoSbsFamicom3d] {
        let descriptor = catalogue::descriptor(id);
        let current = host.settings().get(id).as_int();
        let Some(_submenu) = ui.begin_menu(crate::ui::text::label_of(descriptor)) else {
            continue;
        };
        for option in descriptor.domain().options().unwrap_or_default() {
            #[allow(clippy::cast_possible_truncation)] // 0 to 2.
            let value = option.value as i32;
            let label = crate::ui::text::label_of_option(&option.label);
            if ui
                .menu_item_config(&label)
                .selected(value == current)
                .build()
            {
                host.update_settings(|model| model.set(id, SettingValue::Enum(value)));
            }
        }
        if id == SettingId::VideoSbs3d {
            ui.separator();
            let strength = SettingId::VideoSbs3dStrength;
            let mut value = host.settings().get(strength).as_float();
            let label = crate::ui::text::label_of(catalogue::descriptor(strength));
            if ui.slider(&label, 0.25, 3.0, &mut value) {
                host.update_settings(|model| model.set(strength, SettingValue::Float(value)));
            }
        }
    }
}
