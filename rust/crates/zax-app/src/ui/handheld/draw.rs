//! The drawing of the handheld screens: thin, since the models decide what is shown. Rows are
//! painted on the window's draw list rather than as widgets, because the selection belongs to the
//! models and the gamepad moves it; the focus is a bright bar with dark text. Each row and each
//! hint records where it lies, for the mouse of the desktop's console mode ([`super::pointer`]).

use std::cell::{Cell, RefCell};

use imgui::{Condition, DrawListMut, StyleColor, StyleVar, Ui, WindowFlags, WindowToken};
use zax_settings::catalogue::SettingId;

use super::achievements::{AchievementsRow, SpecialKey, SPECIAL_KEYS};
use super::compat::Tone;
use super::game_options::{GameRow, GAME_MAIN};
use super::layout::{self, Hint, Metrics};
use super::options;
use super::overlay::OverlayItem;
use super::overscan;
use super::pointer::{self, Zone, ZoneAction};
use super::rom_list::{first_visible, ProfileMatch, RomEntry, RomListModel};
use super::states::{SlotState, StatesMode};
use super::{slot_state, HandheldUi, Screen, STATE_PICTURE_ID};
use crate::achievements::KnownGame;
use crate::emulation::commands::Command;
use crate::persistence::save_slots::numbered_slot_id;
use crate::ui::confirm_dialog::ConfirmationView;
use crate::ui::menu_bar;
use crate::ui::zax_ui::{UiFrame, ZaxUi};
use super::controls::{Entry, Tone as LineTone};
use crate::ui::{keys, strings, text};

/// The track of a list's scrollbar.
const SCROLL_TRACK: [f32; 4] = [1.0, 1.0, 1.0, 0.10];
/// Its thumb: the rows shown.
const SCROLL_THUMB: [f32; 4] = [1.0, 1.0, 1.0, 0.45];
const BACKGROUND: [f32; 4] = [0.03, 0.03, 0.06, 1.0];
const PANEL: [f32; 4] = [0.05, 0.05, 0.09, 0.96];
const TEXT: [f32; 4] = [0.96, 0.96, 0.96, 1.0];
const DIM: [f32; 4] = [0.68, 0.72, 0.8, 1.0];
const FOCUS: [f32; 4] = [1.0, 0.82, 0.16, 1.0];
const ON_FOCUS: [f32; 4] = [0.04, 0.04, 0.04, 1.0];
const PROFILE: [f32; 4] = [0.45, 0.92, 0.55, 1.0];
const PROFILE_ON_FOCUS: [f32; 4] = [0.02, 0.32, 0.08, 1.0];
const BAR: [f32; 4] = [0.1, 0.1, 0.16, 1.0];
const WARNING: [f32; 4] = [1.0, 0.45, 0.35, 1.0];
/// The [W] of a game whose ROM was not studied yet: its profile or its name says a hack.
const UNSTUDIED: [f32; 4] = [0.42, 0.44, 0.5, 1.0];
/// A value a game has of its own, and the hint of the list when the game has some.
const GAME_OWN: [f32; 4] = [0.3, 0.9, 1.0, 1.0];
const GAME_OWN_ON_FOCUS: [f32; 4] = [0.0, 0.3, 0.4, 1.0];
/// RO-3 §2 rule 1: what marks a row holding the game's own value rather than the global one. Drawn
/// in [`GAME_OWN`], as a badge before the value, so that the value's own span — what a click on the
/// desktop's console mode steps — keeps its place.
const GAME_OWN_MARKER: &str = "*";
/// A group title of the option tree (RO-3): dimmer than [`DIM`], which is a value.
const GROUP_TITLE: [f32; 4] = [0.5, 0.54, 0.62, 1.0];
/// The save state screen when it saves, and when it loads: two colours apart from each other and
/// from the orange and red of the states that do not load as they are.
const SAVE_ACCENT: [f32; 4] = [0.84, 0.46, 1.0, 1.0];
const LOAD_ACCENT: [f32; 4] = [0.36, 0.68, 1.0, 1.0];
/// A state made with the built-in patches set the other way (it loads once they are switched).
const OTHER_MODE: [f32; 4] = [1.0, 0.62, 0.2, 1.0];

/// The path of pages open over the main one, as the title band spells it out: "Advanced options >
/// 3D rendering > Enhanced effects". Empty on the main page (RO-3).
fn page_path(path: &[options::OptionsPage]) -> String {
    path.iter()
        .map(|page| strings::get(page.title_key()))
        .collect::<Vec<_>>()
        .join(" > ")
}

/// A few games for the screenshots of a machine with no ROM folder.
pub(super) fn sample_roms() -> RomListModel {
    let entry = |name: &str, profile: Option<&str>| {
        let mut entry = RomEntry::new(std::path::PathBuf::from(format!("/roms/{name}.nes")));
        entry.profile = profile.map(|title| ProfileMatch {
            id: title.to_lowercase(),
            title: title.to_owned(),
            two_dimensional: false,
        });
        entry
    };
    RomListModel::new(vec![
        entry("Adventure Island", Some("Adventure Island")),
        entry("Brick Breaker", None),
        entry("Castle Quest (U)", Some("Castle Quest")),
        entry("Dungeon Dash", None),
        entry("Escape From Mars", Some("Escape From Mars")),
        entry("Forest Runner", None),
        entry("Galaxy Raiders", Some("Galaxy Raiders")),
        entry("Haunted Halls", None),
        entry("Ice Climber Jr", None),
        entry("Jungle Jump", Some("Jungle Jump")),
    ])
}

/// What the painting of one screen needs.
struct Painter<'ui> {
    ui: &'ui Ui,
    list: DrawListMut<'ui>,
    metrics: Metrics,
    size: [f32; 2],
    heading: Option<imgui::FontId>,
    /// Where the rows and the hints drawn lie.
    zones: &'ui RefCell<Vec<Zone>>,
    /// The widescreen button being held (owner request): its hint's label and how far the hold
    /// is to the widescreen's settings, 0 to 1, drawn as a ring filling round the label.
    hold_ring: Option<(&'static str, f32)>,
    /// How many lines the hints drawn took, for the sizes of the next frame.
    hint_lines: &'ui Cell<u8>,
    /// How much lower the next rows lie, for the rows drawn on two lines above them.
    lift: Cell<f32>,
    /// How far right the rows start: the room of the list's scrollbar, when it has one.
    inset: Cell<f32>,
    /// The rank of the first row of the list drawn (group titles not counted), and how many
    /// titles it drew so far: the rank of each row's zone.
    rank_base: Cell<usize>,
    titles: Cell<usize>,
    /// The rank of the selected row of the list drawn, for the clicks.
    focus_rank: &'ui Cell<Option<usize>>,
    /// The rows it shows and how many a selection can rest on, for Page Up and Page Down.
    list_span: &'ui Cell<(usize, usize)>,
    /// The first row the scrollbar, the wheel or a finger scrolled the list to; none while the
    /// list follows its selection (owner request).
    view_first: Option<usize>,
}

/// One row of a list, as a screen describes it before the painter lays the list out.
enum RowSpec {
    /// A group title (RO-3).
    Group(String),
    /// A label, badges and a value in its colour.
    Row {
        left: String,
        badges: Vec<(&'static str, [f32; 4])>,
        right: String,
        colour: [f32; 4],
    },
}

/// Ends the value of a row that draws a gear at its far right (the widescreen row, owner
/// 2026-12-24): a click on the gear opens the widescreen's settings ([`ZoneAction::Settings`]).
pub const GEAR: &str = "\u{2699}";

impl Painter<'_> {
    /// The room the gear of a row takes at its right end.
    fn gear_room(&self) -> f32 {
        self.metrics.font * 1.6
    }

    /// The gear of a row whose right end is `x1`, `top` and `height` its band: drawn, and its
    /// zone recorded over the row's own.
    fn gear(&self, x1: f32, top: f32, height: f32, colour: [f32; 4]) {
        let room = self.gear_room();
        let centre = [x1 - room * 0.5, top + self.metrics.row * 0.5];
        let r = self.metrics.font * 0.42;
        for tooth in 0..8 {
            #[allow(clippy::cast_precision_loss)] // eight teeth
            let angle = tooth as f32 * std::f32::consts::FRAC_PI_4;
            let (sin, cos) = angle.sin_cos();
            self.list
                .add_line(
                    [centre[0] + cos * r * 0.6, centre[1] + sin * r * 0.6],
                    [centre[0] + cos * r * 1.05, centre[1] + sin * r * 1.05],
                    colour,
                )
                .thickness(r * 0.42)
                .build();
        }
        self.list
            .add_circle(centre, r * 0.62, colour)
            .thickness(r * 0.36)
            .num_segments(20)
            .build();
        self.zone([x1 - room, top], [x1, top + height], ZoneAction::Settings);
    }

    fn zone(&self, min: [f32; 2], max: [f32; 2], action: ZoneAction) {
        self.zones.borrow_mut().push(Zone { min, max, action });
    }

    fn text(&self, x: f32, y: f32, colour: [f32; 4], text: &str) {
        self.list.add_text([x, y], colour, text);
    }

    fn width(&self, text: &str) -> f32 {
        self.ui.calc_text_size(text)[0]
    }

    /// The title band: the heading on the left, `right` in the body face on the right.
    fn title(&self, title: &str, right: &str) {
        let metrics = &self.metrics;
        self.list
            .add_rect([0.0, 0.0], [self.size[0], metrics.title_band()], BAR)
            .filled(true)
            .build();
        {
            let _heading = self.heading.map(|font| self.ui.push_font(font));
            self.text(metrics.padding, metrics.padding, FOCUS, title);
        }
        if !right.is_empty() {
            let x = self.size[0] - metrics.padding - self.width(right);
            let y = (metrics.title_band() - metrics.font) * 0.5;
            self.text(x, y, DIM, right);
        }
    }

    /// The top of the row `slot` of a list that starts under the title.
    fn row_top(&self, slot: usize) -> f32 {
        let slots = f32::from(u16::try_from(slot).unwrap_or(u16::MAX));
        self.metrics.title_band()
            + self.metrics.padding * 0.5
            + slots * self.metrics.row
            + self.lift.get()
    }

    /// The step from a label to its value set under it (owner request): a line of text, closer
    /// than the next row.
    fn wrap_step(&self) -> f32 {
        (self.metrics.font + self.metrics.padding * 0.3).round()
    }

    /// Whether `left`, its `badges` and `right` overflow a row from `x0` to `x1`: the value then
    /// goes under the label.
    fn wraps(
        &self,
        left: &str,
        badges: &[(&str, [f32; 4])],
        right: &str,
        (x0, x1): (f32, f32),
    ) -> bool {
        if left.is_empty() || right.is_empty() {
            return false;
        }
        let padding = self.metrics.padding;
        let badges: f32 = badges
            .iter()
            .map(|(badge, _)| self.width(badge) + padding)
            .sum();
        x0 + padding + self.width(left) + padding + badges + self.width(right) + padding > x1
    }

    /// The height of a row, on one line or on two.
    fn row_height(&self, wrapped: bool) -> f32 {
        self.metrics.row + if wrapped { self.wrap_step() } else { 0.0 }
    }

    /// The first row of a list of `total` rows, `rows` of them shown, its selection `selected`:
    /// where the scrollbar put it, else round the selection. Draws the scrollbar, and records
    /// the ranks of the rows the list draws.
    fn window(&self, selected: usize, rows: usize, total: usize) -> usize {
        let first = self.view_first.map_or_else(
            || first_visible(selected, rows, total),
            |first| first.min(total.saturating_sub(rows)),
        );
        self.rank_base.set(first);
        self.titles.set(0);
        self.focus_rank.set(Some(selected));
        self.list_span.set((rows, total));
        self.scrollbar(first, rows, total);
        first
    }

    /// The scrollbar of a list longer than the screen, on its left (owner request): the track
    /// over the list's height and the thumb of the rows shown. The rows start after it.
    fn scrollbar(&self, first: usize, rows: usize, total: usize) {
        if rows == 0 || total <= rows {
            self.inset.set(0.0);
            return;
        }
        let metrics = &self.metrics;
        // Four times the first width (owner request): wide enough for a finger.
        let width = (metrics.padding * 2.0).max(24.0).round();
        let left = (metrics.padding * 0.25).round();
        let top = metrics.title_band() + metrics.padding * 0.5;
        let room = self.list_room();
        let bottom = top + room;
        self.list
            .add_rect([left, top], [left + width, bottom], SCROLL_TRACK)
            .filled(true)
            .rounding(width * 0.5)
            .build();
        #[allow(clippy::cast_precision_loss)] // A list of a few thousand rows at most.
        let (thumb, offset) = {
            let thumb = (room * rows as f32 / total as f32).max(room * 0.05);
            let hidden = (total - rows) as f32;
            (
                thumb,
                (room - thumb) * first.min(total - rows) as f32 / hidden,
            )
        };
        self.list
            .add_rect(
                [left, top + offset],
                [left + width, top + offset + thumb],
                SCROLL_THUMB,
            )
            .filled(true)
            .rounding(width * 0.5)
            .build();
        self.zone(
            [0.0, top],
            [left + width + left, bottom],
            ZoneAction::Scrollbar { first, rows, total },
        );
        self.inset.set(width + left);
    }

    /// The pixels a list has between the title and the hints.
    fn list_room(&self) -> f32 {
        self.size[1] - self.metrics.title_band() - self.metrics.hint_band() - self.metrics.padding
    }

    /// The height `spec` takes on a full-width row.
    fn spec_height(&self, spec: &RowSpec) -> f32 {
        match spec {
            RowSpec::Group(_) => self.metrics.row,
            RowSpec::Row {
                left,
                badges,
                right,
                ..
            } => {
                let (right, room) = match right.strip_suffix(GEAR) {
                    Some(text) => (text, self.gear_room()),
                    None => (right.as_str(), 0.0),
                };
                let span = (
                    self.metrics.padding * 0.5,
                    self.size[0] - self.metrics.padding * 0.5 - room,
                );
                self.row_height(self.wraps(left, badges, right, span))
            }
        }
    }

    /// Draws the window of `specs` that shows `selected`, in `room` pixels (the whole list's room
    /// unless something takes some of it), rows of two lines included.
    fn spec_list(&self, specs: &[RowSpec], selected: usize, room: f32) {
        let heights: Vec<f32> = specs.iter().map(|spec| self.spec_height(spec)).collect();
        let rows = self.metrics.visible_rows(self.size[1]);
        // Scrolled (owner request): the rows from there, the end of the list kept full.
        let (first, count) = if let Some(first) = self.view_first {
            let first = first.min(specs.len().saturating_sub(1));
            layout::list_window(&heights, first, room, first)
        } else {
            let start = first_visible(selected, rows, specs.len());
            layout::list_window(&heights, selected, room, start)
        };
        let titles_before = |index: usize| {
            specs[..index.min(specs.len())]
                .iter()
                .filter(|spec| matches!(spec, RowSpec::Group(_)))
                .count()
        };
        self.rank_base.set(first - titles_before(first));
        self.titles.set(0);
        self.focus_rank
            .set(Some(selected.saturating_sub(titles_before(selected))));
        self.list_span
            .set((count, specs.len() - titles_before(specs.len())));
        self.scrollbar(first, count, specs.len());
        let x1 = self.size[0] - self.metrics.padding * 0.5;
        for (slot, (index, spec)) in specs.iter().enumerate().skip(first).take(count).enumerate() {
            match spec {
                RowSpec::Group(title) => self.group_row(slot, title),
                RowSpec::Row {
                    left,
                    badges,
                    right,
                    colour,
                } => self.row_parts(
                    slot,
                    (index == selected, FOCUS),
                    left,
                    badges,
                    (right, *colour),
                    x1,
                ),
            }
        }
    }

    /// One row of a list: `left` clipped to leave room for `right`.
    fn row(&self, slot: usize, selected: bool, left: &str, right: (&str, [f32; 4])) {
        let x1 = self.size[0] - self.metrics.padding * 0.5;
        self.row_to(slot, (selected, FOCUS), left, right, x1);
    }

    /// One row of a list that ends at `x1`, its focus bar of `focus` when selected.
    fn row_to(
        &self,
        slot: usize,
        (selected, focus): (bool, [f32; 4]),
        left: &str,
        right: (&str, [f32; 4]),
        x1: f32,
    ) {
        self.row_parts(slot, (selected, focus), left, &[], right, x1);
    }

    /// One row of a list with `badges` before `right`, left to right (the [W] of a game a
    /// widescreen hack is made for, the share of its achievements the player has).
    fn row_badged(
        &self,
        slot: usize,
        selected: bool,
        left: &str,
        badges: &[(&str, [f32; 4])],
        right: (&str, [f32; 4]),
    ) {
        let x1 = self.size[0] - self.metrics.padding * 0.5;
        self.row_parts(slot, (selected, FOCUS), left, badges, right, x1);
    }

    /// One row of a list that ends at `x1`: `left`, then `badges`, then `right`.
    fn row_parts(
        &self,
        slot: usize,
        (selected, focus): (bool, [f32; 4]),
        left: &str,
        badges: &[(&str, [f32; 4])],
        right: (&str, [f32; 4]),
        x1: f32,
    ) {
        let metrics = &self.metrics;
        // The widescreen row ends with its gear: the texts stop before it.
        let (right, gear) = match right.0.strip_suffix(GEAR) {
            Some(text) => ((text, right.1), true),
            None => (right, false),
        };
        let x_end = x1;
        let x1 = if gear { x1 - self.gear_room() } else { x1 };
        let top = self.row_top(slot);
        let x0 = metrics.padding * 0.5 + self.inset.get();
        // Owner request: a value that does not fit beside its label goes under it.
        let wrapped = self.wraps(left, badges, right.0, (x0, x1));
        let height = self.row_height(wrapped);
        if wrapped {
            self.lift.set(self.lift.get() + self.wrap_step());
        }
        if selected {
            self.list
                .add_rect([x0, top], [x_end, top + height], focus)
                .filled(true)
                .rounding(metrics.padding * 0.4)
                .build();
        }
        let y = top + (metrics.row - metrics.font) * 0.5;
        // Grey on the bright bar would not read: the focus keeps dark text.
        let (main, side) = if selected {
            (ON_FOCUS, if right.1 == DIM { ON_FOCUS } else { right.1 })
        } else {
            (TEXT, right.1)
        };
        let right_width = self.width(right.0);
        let (right_x, right_y) = if wrapped {
            (x0 + metrics.padding * 2.0, y + self.wrap_step())
        } else {
            (x1 - metrics.padding - right_width, y)
        };
        if !right.0.is_empty() {
            self.text(right_x, right_y, side, right.0);
        }
        let value_end = if wrapped {
            right_x + right_width + metrics.padding
        } else {
            x1
        };
        let value = right.0.starts_with('<').then_some((right_x, value_end));
        self.zone(
            [x0, top],
            [x_end, top + height],
            ZoneAction::Row {
                rank: (self.rank_base.get() + slot).saturating_sub(self.titles.get()),
                selected,
                value,
            },
        );
        if gear {
            self.gear(x_end, top, height, main);
        }
        let mut clip_to = if right.0.is_empty() || wrapped {
            x1
        } else {
            right_x - metrics.padding
        };
        for &(badge, colour) in badges.iter().rev() {
            let badge_x = clip_to - self.width(badge);
            // On the bright bar the badge sits on a dark pill, so it keeps its own colour.
            if selected {
                let pad = metrics.padding * 0.3;
                self.list
                    .add_rect(
                        [badge_x - pad, y - pad * 0.5],
                        [
                            badge_x + self.width(badge) + pad,
                            y + metrics.font + pad * 0.5,
                        ],
                        BAR,
                    )
                    .filled(true)
                    .rounding(pad)
                    .build();
            }
            self.text(badge_x, y, colour, badge);
            clip_to = badge_x - metrics.padding;
        }
        self.list
            .with_clip_rect_intersect([x0, top], [clip_to, top + metrics.row], || {
                self.text(x0 + metrics.padding, y, main, left);
            });
    }

    /// A group title (RO-3): a label and nothing else, drawn smaller and dimmed. It records **no**
    /// zone, so the mouse of the desktop's console mode cannot select what the pad cannot.
    fn group_row(&self, slot: usize, title: &str) {
        const SCALE: f32 = 0.8;
        let metrics = &self.metrics;
        let top = self.row_top(slot);
        self.titles.set(self.titles.get() + 1);
        self.ui.set_window_font_scale(SCALE);
        let y = top + (metrics.row - metrics.font * SCALE) * 0.6;
        self.text(
            metrics.padding * 1.5 + self.inset.get(),
            y,
            GROUP_TITLE,
            title,
        );
        self.ui.set_window_font_scale(1.0);
    }

    /// The bar of hints at the bottom.
    fn hints(&self, hints: &[Hint]) {
        let texts: Vec<(&str, String)> = hints
            .iter()
            .map(|hint| (hint.button, strings::get(hint.meaning)))
            .collect();
        self.hint_texts(&texts);
    }

    /// The bar of hints at the bottom, each a button and what it does, already in words.
    fn hint_texts(&self, hints: &[(&str, String)]) {
        let entries: Vec<(&str, String, [f32; 4])> = hints
            .iter()
            .map(|(button, meaning)| (*button, meaning.clone(), TEXT))
            .collect();
        self.hint_entries(&entries);
    }

    /// The same, each meaning in a colour of its own.
    /// Hints that do not fit the width go on a line under the others (owner request); the band
    /// grows upwards and the next frame's rows make room for it.
    fn hint_entries(&self, hints: &[(&str, String, [f32; 4])]) {
        let mut metrics = self.metrics;
        let gap = metrics.padding * 1.6;
        let room = self.size[0] - metrics.padding;
        let mut lines: Vec<usize> = Vec::new();
        let mut used = metrics.padding;
        for (index, (button, meaning, _)) in hints.iter().enumerate() {
            let wide = self.width(button) + metrics.padding * 0.5 + self.width(meaning);
            if index > 0 && used + wide > room {
                lines.push(index);
                used = metrics.padding;
            }
            used += wide + gap;
        }
        let count = u8::try_from(lines.len() + 1).unwrap_or(u8::MAX);
        self.hint_lines.set(count);
        metrics.hint_lines = count;
        let top = self.size[1] - metrics.hint_band();
        self.list
            .add_rect([0.0, top], self.size, BAR)
            .filled(true)
            .build();
        let mut y = top + metrics.padding;
        let mut x = metrics.padding;
        let mut band_top = top;
        for (index, (button, meaning, colour)) in hints.iter().enumerate() {
            if lines.contains(&index) {
                y += metrics.hint_line_step();
                x = metrics.padding;
                band_top = y - metrics.padding * 0.5;
            }
            let start = x;
            if let Some((_, progress)) = self.hold_ring.filter(|(label, _)| label == button) {
                self.ring(x, y, button, progress);
            }
            self.text(x, y, FOCUS, button);
            x += self.width(button) + metrics.padding * 0.5;
            self.text(x, y, *colour, meaning);
            x += self.width(meaning) + metrics.padding * 1.6;
            if let Some(action) = pointer::hint_action(button) {
                let half_gap = metrics.padding * 0.8;
                let band_bottom = if lines.iter().any(|&next| next > index) {
                    y + metrics.font + metrics.padding * 0.25
                } else {
                    self.size[1]
                };
                self.zone(
                    [start - half_gap, band_top],
                    [x - half_gap, band_bottom],
                    action,
                );
            }
        }
    }

    /// A ring round the label `button` drawn at `x`, `y`, filled clockwise from the top to
    /// `progress` (0 to 1): a held button's way to its long press.
    fn ring(&self, x: f32, y: f32, button: &str, progress: f32) {
        const SEGMENTS: f32 = 40.0;
        let width = self.width(button);
        let height = self.ui.text_line_height();
        let centre = [x + width * 0.5, y + height * 0.5];
        let radius = width.max(height) * 0.5 + self.metrics.padding * 0.35;
        // At least two points, a short arc at the start of the hold.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 1 to 40.
        let steps = (SEGMENTS * progress).ceil().max(1.0) as usize;
        let points: Vec<[f32; 2]> = (0..=steps)
            .map(|step| {
                #[allow(clippy::cast_precision_loss)] // at most 40
                let angle = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::TAU * progress * (step as f32 / steps as f32);
                [
                    centre[0] + radius * angle.cos(),
                    centre[1] + radius * angle.sin(),
                ]
            })
            .collect();
        self.list
            .add_polyline(points, FOCUS)
            .thickness(self.metrics.padding * 0.18)
            .build();
    }

    /// A paragraph in small print under the row `slot` of the list area.
    fn note(&self, slot: usize, text: &str) {
        let metrics = &self.metrics;
        let width = self.size[0] - 4.0 * metrics.padding;
        self.ui
            .set_cursor_pos([2.0 * metrics.padding, self.row_top(slot) + metrics.padding]);
        let _wrap = self
            .ui
            .push_text_wrap_pos_with_pos(2.0 * metrics.padding + width);
        let _colour = self.ui.push_style_color(StyleColor::Text, DIM);
        self.ui.text_wrapped(text);
    }

    /// Paragraphs one under the other from the top of the list area, each in its colour.
    fn lines(&self, lines: &[(String, [f32; 4])]) {
        let metrics = &self.metrics;
        let width = self.size[0] - 4.0 * metrics.padding;
        self.ui
            .set_cursor_pos([2.0 * metrics.padding, self.row_top(0) + metrics.padding]);
        let _wrap = self
            .ui
            .push_text_wrap_pos_with_pos(2.0 * metrics.padding + width);
        for (text, colour) in lines {
            let y = self.ui.cursor_pos()[1];
            self.ui.set_cursor_pos([2.0 * metrics.padding, y]);
            let _colour = self.ui.push_style_color(StyleColor::Text, *colour);
            self.ui.text_wrapped(text);
        }
    }

    /// A paragraph in the middle of the list area.
    fn message(&self, text: &str, colour: [f32; 4]) {
        let metrics = &self.metrics;
        let width = self.size[0] - 4.0 * metrics.padding;
        self.ui
            .set_cursor_pos([2.0 * metrics.padding, self.row_top(1)]);
        let _wrap = self
            .ui
            .push_text_wrap_pos_with_pos(2.0 * metrics.padding + width);
        let _colour = self.ui.push_style_color(StyleColor::Text, colour);
        self.ui.text_wrapped(text);
    }
}

/// A window over the whole display, with no frame, no scrolling and no focus of its own.
/// The share of the achievements of the game in `path` the player has, as the list studied it
/// (owner request: RetroAchievements on).
fn achievement_percent(frame: &UiFrame<'_>, path: &std::path::Path) -> Option<String> {
    frame
        .host
        .achievements
        .known_game(path)
        .flatten()
        .and_then(KnownGame::percent)
        .map(|percent| crate::ui::achievements_view::percent_text(percent, 100))
}

/// Whether RetroAchievements is on, the ROM in `path` was not studied yet, and the list of games
/// with achievements (`gamedb::ra_game`) has its data MD5 (lot GAMEHASH): provisional, the study
/// says.
fn achievements_expected(frame: &UiFrame<'_>, path: &std::path::Path) -> bool {
    let achievements = &frame.host.achievements;
    achievements.is_enabled()
        && achievements.known_game(path).is_none()
        && frame
            .host
            .known_rom_hashes(path)
            .is_some_and(|hashes| crate::gamedb::ra_game(&hashes.data_md5_hex()).is_some())
}

/// The achievement selected in the grid, told at `y`: its title and points, its description.
fn draw_grid_choice(
    painter: &Painter<'_>,
    achievement: &crate::achievements::KnownAchievement,
    y: f32,
) {
    let metrics = &painter.metrics;
    let points = strings::format(
        &strings::get(keys::ACH_POINTS),
        &[&achievement.points.to_string()],
    );
    let colour = if achievement.unlocked { FOCUS } else { TEXT };
    painter.text(
        metrics.padding,
        y,
        colour,
        &format!("{}  {points}", achievement.title),
    );
    painter.text(
        metrics.padding,
        y + metrics.font * 1.2,
        DIM,
        &achievement.description,
    );
}

fn full_screen<'ui>(ui: &'ui Ui, name: &str, background: [f32; 4]) -> Option<WindowToken<'ui>> {
    full_screen_with(
        ui,
        name,
        background,
        WindowFlags::NO_BRING_TO_FRONT_ON_FOCUS,
    )
}

/// The same, over every other window: Dear `ImGui` files a window that is not brought to the
/// front behind all the others when it first appears, which would hide a question.
fn full_screen_over<'ui>(
    ui: &'ui Ui,
    name: &str,
    background: [f32; 4],
) -> Option<WindowToken<'ui>> {
    full_screen_with(ui, name, background, WindowFlags::empty())
}

fn full_screen_with<'ui>(
    ui: &'ui Ui,
    name: &str,
    background: [f32; 4],
    extra: WindowFlags,
) -> Option<WindowToken<'ui>> {
    let _padding = ui.push_style_var(StyleVar::WindowPadding([0.0, 0.0]));
    let _border = ui.push_style_var(StyleVar::WindowBorderSize(0.0));
    let _rounding = ui.push_style_var(StyleVar::WindowRounding(0.0));
    let _background = ui.push_style_color(StyleColor::WindowBg, background);
    ui.window(name)
        .position([0.0, 0.0], Condition::Always)
        .size(ui.io().display_size, Condition::Always)
        .flags(
            WindowFlags::NO_DECORATION
                | WindowFlags::NO_MOVE
                | WindowFlags::NO_SAVED_SETTINGS
                | WindowFlags::NO_NAV
                | extra,
        )
        .begin()
}

impl HandheldUi {
    /// Draws the screen in front, the hold of the exit combination and the notification.
    pub fn draw(&mut self, ui: &Ui, frame: &mut UiFrame<'_>) {
        self.zones.get_mut().clear();
        self.focus_rank.set(None);
        self.list_span.set((0, 0));
        let size = ui.io().display_size;
        // By the shorter side: the sizes of the landscape in portrait (owner request), which are
        // the sizes the fonts were baked at.
        self.metrics = self.metrics_for(size[0].min(size[1]));
        self.metrics.hint_lines = self.hint_lines.get();
        let _body = self.body_font().map(|font| ui.push_font(font));
        self.follow_the_state_picture(frame.host);
        match self.screen {
            Screen::Home => self.draw_home(ui, frame),
            Screen::GameOptions => self.draw_game_options(ui, frame),
            Screen::Hacks => self.draw_hacks(ui),
            Screen::Profiles => self.draw_profiles(ui),
            Screen::Options => self.draw_options(ui, frame),
            Screen::Controls => self.draw_controls(ui, frame),
            Screen::Overscan => self.draw_overscan(ui, frame),
            Screen::Overlay => self.draw_overlay(ui, frame),
            Screen::States => self.draw_states(ui, frame),
            Screen::Achievements => self.draw_achievements(ui, frame),
            Screen::Keyboard => self.draw_keyboard(ui),
            Screen::AchievementList => self.draw_achievement_list(ui, frame),
            Screen::AchievementGrid => self.draw_achievement_grid(ui, frame),
            Screen::Cheats => self.draw_cheats(ui, frame),
            Screen::InGame => {}
        }
        if let Some(question) = ZaxUi::confirmation(frame.host) {
            self.draw_confirmation(ui, question);
        } else if let Some(window) = frame.host.bezel_window() {
            self.draw_bezel_window(ui, window);
        }
        self.draw_exit_hold(ui);
        let margin = self.metrics.hint_band() + self.metrics.padding;
        ZaxUi::draw_notification(ui, frame.host, margin);
    }

    fn painter<'ui>(&'ui self, ui: &'ui Ui) -> Painter<'ui> {
        Painter {
            ui,
            list: ui.get_window_draw_list(),
            metrics: self.metrics,
            size: ui.io().display_size,
            heading: self.heading_font,
            zones: &self.zones,
            hint_lines: &self.hint_lines,
            lift: Cell::new(0.0),
            inset: Cell::new(0.0),
            rank_base: Cell::new(0),
            titles: Cell::new(0),
            focus_rank: &self.focus_rank,
            list_span: &self.list_span,
            view_first: self.scroll.first,
            hold_ring: self
                .widescreen_hold
                .as_ref()
                .filter(|hold| hold.held > 0.0)
                // Only A is held for the widescreen now: L1 on the list opens its settings.
                .map(|hold| ("A", (hold.held / super::WIDESCREEN_HOLD_SECONDS).min(1.0))),
        }
    }

    #[allow(clippy::too_many_lines)] // One row per game, its badges in their order.
    fn draw_home(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##home", BACKGROUND) else {
            return;
        };
        let painter = self.painter(ui);
        let total = self.roms.entries().len();
        let position = if total == 0 {
            String::new()
        } else {
            let initial = self.roms.selected_entry().map_or('#', RomEntry::initial);
            format!("{initial}  {}/{total}", self.roms.selected() + 1)
        };
        painter.title(text::PRODUCT_NAME, &position);
        if self.filter_available() {
            self.draw_filter_field(&painter, &position);
        }
        if total == 0 {
            let folder = self.roms_directory.display().to_string();
            let message = strings::format(&strings::get(keys::HANDHELD_ROMS_EMPTY), &[&folder]);
            painter.message(&message, WARNING);
        }
        let rows = self.metrics.visible_rows(painter.size[1]);
        let first = painter.window(self.roms.selected(), rows, total);
        for (slot, (index, entry)) in self
            .roms
            .entries()
            .iter()
            .enumerate()
            .skip(first)
            .take(rows)
            .enumerate()
        {
            let selected = index == self.roms.selected();
            let tag = profile_tag(entry);
            // The share of the game's achievements the player has, once the list studied it
            // (owner request: RetroAchievements on).
            let percent = achievement_percent(frame, &entry.path);
            let mut badges: Vec<(&str, [f32; 4])> = Vec::new();
            let colour = if selected && tag.1 == PROFILE {
                PROFILE_ON_FOCUS
            } else {
                tag.1
            };
            // A game of a page of games, downloaded when it is played (web build).
            if entry.remote.is_some() {
                badges.push(("[web]", DIM));
            }
            // A game in an archive, or an archive of several (owner request).
            match entry.archive {
                Some("7Z") => badges.push(("[7Z]", DIM)),
                Some(_) => badges.push(("[ZIP]", DIM)),
                None => {}
            }
            if entry.widescreen || entry.widescreen_other.is_some() {
                // Grey while off, coloured once on, red for a version of the game the hack is
                // not made for (owner request).
                // Orange once forced and on; dark grey while the ROM was not studied.
                let badge = if entry.widescreen_forced && entry.widescreen_on {
                    OTHER_MODE
                } else if entry.widescreen_unstudied {
                    UNSTUDIED
                } else if entry.widescreen_other.is_some() {
                    WARNING
                } else if entry.widescreen_on {
                    GAME_OWN
                } else {
                    DIM
                };
                badges.push(("[W]", badge));
            }
            if let Some(percent) = &percent {
                badges.push((percent, FOCUS));
            } else if achievements_expected(frame, &entry.path) {
                // Lot GAMEHASH: RetroAchievements lists the ROM's hash; dark grey until the list
                // studies it and asks the server.
                badges.push(("[RA]", UNSTUDIED));
            }
            let label = home_row_label(entry);
            // An archive of several games: how many, where a game's profile goes.
            let tag = if entry.is_folder() {
                let count = entry.archive_games.to_string();
                (
                    strings::format(&strings::get(keys::HANDHELD_ARCHIVE_GAMES), &[&count]),
                    DIM,
                )
            } else {
                tag
            };
            let colour = if entry.is_folder() { DIM } else { colour };
            if entry.back_to_library || entry.close_archive {
                painter.row(slot, selected, &label, ("", DIM));
            } else if badges.is_empty() {
                painter.row(slot, selected, &label, (&tag.0, colour));
            } else {
                painter.row_badged(slot, selected, &label, &badges, (&tag.0, colour));
            }
        }
        // "Game options" in cyan when the selected game has some (owner request).
        let own = self
            .roms
            .selected_entry()
            .is_some_and(|entry| Self::has_game_options(frame.host, &entry.path));
        let mut hints: Vec<(&str, String, [f32; 4])> = layout::hints(Screen::Home)
            .iter()
            .map(|hint| {
                let colour = if own && hint.meaning == keys::HANDHELD_HINT_GAME_OPTIONS {
                    GAME_OWN
                } else {
                    TEXT
                };
                (hint.button, strings::get(hint.meaning), colour)
            })
            .collect();
        // L1 the widescreen of the selected game, in the colour of its [W]; R1 its hacks.
        if let Some(entry) = self
            .roms
            .selected_entry()
            .filter(|entry| entry.widescreen || entry.widescreen_other.is_some())
        {
            let colour = if entry.widescreen_forced && entry.widescreen_on {
                OTHER_MODE
            } else if entry.widescreen_unstudied {
                TEXT
            } else if entry.widescreen_other.is_some() {
                WARNING
            } else if entry.widescreen_on {
                GAME_OWN
            } else {
                TEXT
            };
            hints.push(("L1", strings::get(keys::HACK_WIDESCREEN), colour));
            hints.push(("R1", strings::get(keys::MENU_AIDS), TEXT));
        }
        // R2 the game's achievements, while RetroAchievements is on (owner request).
        if frame.host.achievements.is_enabled() && self.roms.selected_entry().is_some() {
            hints.push(("R2", strings::get(keys::TAB_ACHIEVEMENTS), TEXT));
        }
        painter.hint_entries(&hints);
    }

    fn draw_game_options(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let (Some(_window), Some(options)) = (
            full_screen(ui, "##game-options", BACKGROUND),
            &self.game_options,
        ) else {
            return;
        };
        let painter = self.painter(ui);
        let title = strings::format(
            &strings::get(keys::HANDHELD_GAME_OPTIONS_TITLE),
            &[options.name()],
        );
        let selected = options.selected_index();
        painter.title(&title, &page_path(&options.path()));
        // Q-103, read once for the screen, as the console's global pages do.
        let run_ahead_forced = frame
            .host
            .session()
            .is_some_and(crate::game_session::GameSession::forces_run_ahead_to_zero);
        // RO-3: the game's pages are the same tree as the global ones, reduced to what a game can
        // set. Every row of a page is an option row; the main screen has three that are not.
        let main: Vec<GameRow> = options.page_rows().map_or_else(
            || GAME_MAIN.to_vec(),
            |page| page.iter().copied().map(GameRow::Option).collect(),
        );
        let mut specs = Vec::with_capacity(main.len());
        for (index, row) in main.iter().enumerate() {
            let focused = index == selected;
            let own_colour = |own: bool| match (own, focused) {
                (true, true) => GAME_OWN_ON_FOCUS,
                (true, false) => GAME_OWN,
                (false, _) => DIM,
            };
            let plain = |left: String, right: String, colour: [f32; 4]| RowSpec::Row {
                left,
                badges: Vec::new(),
                right,
                colour,
            };
            specs.push(match row {
                GameRow::ResetAll => plain(
                    strings::get(keys::HANDHELD_GAME_OPTIONS_RESET),
                    String::new(),
                    own_colour(options.has_options()),
                ),
                GameRow::Widescreen | GameRow::Hacks => {
                    let (label, value) = zaxnes_row_text(*row, options.edited());
                    plain(label, value, DIM)
                }
                GameRow::Option(options::OptionRow::Group(key)) => {
                    RowSpec::Group(strings::get(key))
                }
                // RO-3 §2 rule 2: a row that climbs to a page says how many values of its own the
                // game has under it, and nothing when it has none.
                GameRow::Option(options::OptionRow::Page(page)) => {
                    let count = options.own_count_text(*page);
                    let shown = if count.is_empty() {
                        ">".to_owned()
                    } else {
                        format!("{count} >")
                    };
                    plain(
                        strings::get(page.title_key()),
                        shown,
                        own_colour(!count.is_empty()),
                    )
                }
                GameRow::Option(row) => {
                    let own = options.is_own(*row);
                    let shown = format!("< {} >", options.console_value_text(*row));
                    let shown = match options::forced_run_ahead_note(*row, run_ahead_forced) {
                        Some(note) => format!("{shown} {note}"),
                        None => shown,
                    };
                    let shown = match options::engine_lock_note(*row, options.edited()) {
                        Some(note) => format!("{shown} {note}"),
                        None => shown,
                    };
                    // RO-3 §2 rule 1: the global value is dimmed, the game's own is marked.
                    let badges = if own {
                        vec![(GAME_OWN_MARKER, GAME_OWN)]
                    } else {
                        Vec::new()
                    };
                    RowSpec::Row {
                        left: options::label(*row),
                        badges,
                        right: shown,
                        colour: own_colour(own),
                    }
                }
            });
        }
        painter.spec_list(&specs, selected, painter.list_room());
        painter.hints(layout::hints(Screen::GameOptions));
    }

    /// The hacks of one game: the widescreen, its ratio and margin, the options of its patch.
    fn draw_hacks(&self, ui: &Ui) {
        let (Some(_window), Some(hacks)) = (full_screen(ui, "##hacks", BACKGROUND), &self.hacks)
        else {
            return;
        };
        let painter = self.painter(ui);
        let title = strings::format(&strings::get(keys::HACKS_TITLE), &[hacks.name()]);
        painter.title(&title, "");
        // The detail of how the hack fits this ROM, in place of the rows.
        if hacks.compat_open() {
            let lines: Vec<_> = hacks
                .compat_lines()
                .into_iter()
                .map(|(text, tone)| {
                    let colour = match tone {
                        Tone::Good => PROFILE,
                        Tone::Warning => OTHER_MODE,
                        Tone::Bad => WARNING,
                        Tone::Plain => DIM,
                    };
                    (text, colour)
                })
                .collect();
            painter.lines(&lines);
            painter.hints(layout::hints(Screen::Hacks));
            return;
        }
        let rows = hacks.rows();
        if rows.is_empty() {
            match hacks.other_rom_message() {
                Some(message) => painter.message(&message, WARNING),
                None => painter.message(&strings::get(keys::HACKS_NONE), DIM),
            }
        }
        // Another version of the game: what it is, under the rows that force the patch.
        let other = hacks.other_rom_message().filter(|_| !rows.is_empty());
        // The note on the patch takes the place of a row or two at the bottom.
        let visible = self.metrics.visible_rows(painter.size[1]);
        let visible = if other.is_some() {
            visible.saturating_sub(3).max(1)
        } else if hacks.patch().is_some() {
            visible.saturating_sub(2).max(1)
        } else {
            visible
        };
        let selected = hacks.selected_index();
        let specs: Vec<RowSpec> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let colour = match (hacks.is_own(*row), index == selected) {
                    (true, true) => GAME_OWN_ON_FOCUS,
                    (true, false) => GAME_OWN,
                    (false, _) => DIM,
                };
                RowSpec::Row {
                    // The indent of the options window (owner, 2026-12-31).
                    left: format!("{}{}", "   ".repeat(hacks.indent(*row)), hacks.label(*row)),
                    badges: Vec::new(),
                    right: format!("< {} >", hacks.value_text(*row)),
                    colour,
                }
            })
            .collect();
        #[allow(clippy::cast_precision_loss)] // A few rows.
        let room = (visible as f32 * self.metrics.row).min(painter.list_room());
        painter.spec_list(&specs, selected, room);
        if let Some(other) = other {
            painter.note(visible, &other);
        } else if let Some(note) = hacks.patch_note() {
            painter.note(visible, &strings::get(note));
        }
        painter.hints(layout::hints(Screen::Hacks));
    }

    fn draw_profiles(&self, ui: &Ui) {
        let (Some(_window), Some(profiles)) =
            (full_screen(ui, "##profiles", BACKGROUND), &self.profiles)
        else {
            return;
        };
        let painter = self.painter(ui);
        let title = strings::format(
            &strings::get(keys::HANDHELD_PROFILE_FOR),
            &[profiles.name()],
        );
        painter.title(&title, "");
        let rows = self.metrics.visible_rows(painter.size[1]);
        let total = profiles.choices().len();
        let first = painter.window(profiles.selected(), rows, total);
        for (slot, (index, choice)) in profiles
            .choices()
            .iter()
            .enumerate()
            .skip(first)
            .take(rows)
            .enumerate()
        {
            painter.row(
                slot,
                index == profiles.selected(),
                &choice.title,
                (&choice.source_label(), DIM),
            );
        }
        painter.hints(layout::hints(Screen::Profiles));
    }

    fn draw_options(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##options", BACKGROUND) else {
            return;
        };
        let painter = self.painter(ui);
        // RO-3: the pages are three deep, so the title band spells the path out rather than the
        // innermost page's name alone.
        let page = page_path(&self.options.path());
        painter.title(&text::options_title(), &page);
        // The list scrolls with the selection when it is longer than the screen.
        let selected = self.options.selected_index();
        let list = self.options.rows();
        // Q-103: whether the game being played holds Run-ahead at 0, read once for the page.
        let run_ahead_forced = frame
            .host
            .session()
            .is_some_and(crate::game_session::GameSession::forces_run_ahead_to_zero);
        let mut specs = Vec::with_capacity(list.len());
        for row in list {
            if let options::OptionRow::Group(_) = row {
                specs.push(RowSpec::Group(options::label(*row)));
                continue;
            }
            let value = match row {
                options::OptionRow::PageAdvanced => text::label_of_option(
                    if self.options.page_advanced(frame.host.settings()) {
                        "enabled"
                    } else {
                        "disabled"
                    },
                ),
                _ => options::value_text(*row, frame.host.settings(), self.overlay.camera()),
            };
            let shown = match row {
                options::OptionRow::Controls => String::new(),
                options::OptionRow::Page(_) => ">".to_owned(),
                options::OptionRow::Overscan | options::OptionRow::Achievements => {
                    format!("{value} >")
                }
                _ => format!("< {value} >"),
            };
            // The setting is kept, so the row still steps; what it says is that this game runs
            // at 0 all the same.
            let shown = match options::forced_run_ahead_note(*row, run_ahead_forced) {
                Some(note) => format!("{shown} {note}"),
                None => shown,
            };
            // A control only Zaxnes's own engine has, while another engine is chosen.
            let shown = match options::engine_lock_note(*row, frame.host.settings()) {
                Some(note) => format!("{shown} {note}"),
                None => shown,
            };
            // An option of the advanced mode, where it stands among the others.
            let label = options::row_label(*row, frame.host.settings());
            let left = if self.options.is_advanced_row(*row) {
                format!("+ {label}")
            } else {
                label
            };
            specs.push(RowSpec::Row {
                left,
                badges: Vec::new(),
                right: shown,
                // Owner request, 2026-11-29: in red while OpenGL draws no RetroArch shader.
                colour: if *row == options::OptionRow::Render2d
                    && !options::shaders_available(frame.host.settings())
                {
                    [1.0, 0.35, 0.3, 1.0]
                } else {
                    DIM
                },
            });
        }
        painter.spec_list(&specs, selected, painter.list_room());
        painter.hints(layout::hints(Screen::Options));
    }

    /// The overscan (Rust-only): the NTSC and PAL sides and the mode, or a game's own.
    fn draw_overscan(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##overscan", BACKGROUND) else {
            return;
        };
        let painter = self.painter(ui);
        let game = self
            .game_options
            .as_ref()
            .filter(|_| self.overscan.is_game());
        let title = strings::get(keys::HANDHELD_OPTION_OVERSCAN);
        let title = game.map_or(title.clone(), |options| {
            format!("{title} : {}", options.name())
        });
        painter.title(&title, "");
        let entries = self.overscan.rows();
        let selected = self.overscan.selected_index();
        let mut specs = Vec::with_capacity(entries.len());
        for (index, entry) in entries.iter().enumerate() {
            let focused = index == selected;
            // Lot SCALING: a preset row, read back from the four sides it sets.
            let id = match entry {
                overscan::Entry::Setting(id) => id,
                overscan::Entry::Preset(sides) => {
                    let values = sides.map(|side| match game {
                        Some(options) => options.edited().get(side).as_int(),
                        None => frame.host.settings().get(side).as_int(),
                    });
                    let colour = if game.is_some() && focused {
                        GAME_OWN_ON_FOCUS
                    } else {
                        DIM
                    };
                    specs.push(RowSpec::Row {
                        left: overscan::preset_label(*sides),
                        badges: Vec::new(),
                        right: format!("< {} >", overscan::preset_text(*sides, values)),
                        colour,
                    });
                    continue;
                }
            };
            let (shown, colour) = match game {
                Some(options) => {
                    let own = options.edited().has_game_value(*id);
                    let value = overscan::value_text(*id, options.edited());
                    let colour = match (own, focused) {
                        (true, true) => GAME_OWN_ON_FOCUS,
                        (true, false) => GAME_OWN,
                        (false, _) => DIM,
                    };
                    let value = if own || *id != SettingId::VideoOverscanMode {
                        value
                    } else {
                        strings::format(&strings::get(keys::HANDHELD_USE_GLOBAL), &[&value])
                    };
                    (value, colour)
                }
                None => (overscan::value_text(*id, frame.host.settings()), DIM),
            };
            specs.push(RowSpec::Row {
                left: overscan::label(*id),
                badges: Vec::new(),
                right: format!("< {shown} >"),
                colour,
            });
        }
        painter.spec_list(&specs, selected, painter.list_room());
        painter.hints(layout::hints(Screen::Overscan));
    }

    /// The cheats of the game in play (lot CHEATS).
    fn draw_cheats(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##cheats", BACKGROUND) else {
            return;
        };
        let Some(page) = self.cheats.as_ref() else {
            return;
        };
        let painter = self.painter(ui);
        let name = frame.host.current_game_title().unwrap_or_default();
        painter.title(
            &strings::format(&strings::get(keys::CHEATS_TITLE), &[name]),
            "",
        );
        let specs: Vec<RowSpec> = page
            .rows(frame.host)
            .into_iter()
            .map(|row| RowSpec::Row {
                left: row.label,
                badges: Vec::new(),
                right: row.value,
                colour: if row.warning { GAME_OWN } else { DIM },
            })
            .collect();
        let note = page.note();
        let room = painter.list_room();
        painter.spec_list(&specs, page.selected(), room);
        if let Some(note) = note {
            painter.note(specs.len().min(8), &note);
        }
        painter.hints(layout::hints(Screen::Cheats));
    }

    /// The Controls screen (lot CONTROLLER, P6): the list of the section shown, the explanation
    /// of its selected row above the hints; the capture's message in place of the list while
    /// it listens; the aim test and the calibration of a gun over the whole display.
    fn draw_controls(&mut self, ui: &Ui, frame: &mut UiFrame<'_>) {
        if self.controls.model().fullscreen() {
            crate::ui::zax_ui::controls::draw_fullscreen(ui, self.controls.model_mut(), frame);
            return;
        }
        let Some(_window) = full_screen(ui, "##controls", BACKGROUND) else {
            return;
        };
        let view = self.controls.view(frame);
        let painter = self.painter(ui);
        painter.title(&view.title, &view.scope);
        if let Some(message) = &view.message {
            let lines: Vec<(String, [f32; 4])> = message
                .iter()
                .map(|(text, tone)| {
                    let colour = match tone {
                        LineTone::Heading => FOCUS,
                        LineTone::Plain => TEXT,
                        LineTone::Dim => DIM,
                        LineTone::Accent => WARNING,
                    };
                    (text.clone(), colour)
                })
                .collect();
            painter.lines(&lines);
            painter.hint_texts(&view.hints);
            return;
        }
        let specs: Vec<RowSpec> = view
            .entries
            .iter()
            .map(|entry| match entry {
                Entry::Group(title) => RowSpec::Group(title.clone()),
                Entry::Row(row) => RowSpec::Row {
                    left: row.label.clone(),
                    badges: Vec::new(),
                    // "< value >" is what the pointer steps by its halves.
                    right: match (&row.badge, row.steps && row.enabled) {
                        (Some(badge), true) => format!("< {} > {badge}", row.value),
                        (Some(badge), false) => format!("{} {badge}", row.value),
                        (None, true) => format!("< {} >", row.value),
                        (None, false) => row.value.clone(),
                    },
                    colour: match (row.enabled, row.accent) {
                        (false, _) => UNSTUDIED,
                        (true, true) => GAME_OWN,
                        (true, false) => DIM,
                    },
                },
            })
            .collect();
        // The explanation of the selected row keeps its room under the list.
        let metrics = self.metrics;
        let width = painter.size[0] - 4.0 * metrics.padding;
        let note_height = if view.note.is_empty() {
            0.0
        } else {
            ui.calc_text_size_with_opts(&view.note, false, width)[1] + metrics.padding
        };
        painter.spec_list(&specs, view.selected, painter.list_room() - note_height);
        if !view.note.is_empty() {
            let top = painter.size[1] - metrics.hint_band() - note_height;
            ui.set_cursor_pos([2.0 * metrics.padding, top]);
            let _wrap = ui.push_text_wrap_pos_with_pos(2.0 * metrics.padding + width);
            let _colour = ui.push_style_color(StyleColor::Text, DIM);
            ui.text_wrapped(&view.note);
        }
        painter.hint_texts(&view.hints);
    }

    fn draw_overlay(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let size = ui.io().display_size;
        ui.get_background_draw_list()
            .add_rect([0.0, 0.0], size, [0.0, 0.0, 0.0, 0.6])
            .filled(true)
            .build();
        let Some(_window) = full_screen(ui, "##overlay", [0.0, 0.0, 0.0, 0.0]) else {
            return;
        };
        let painter = self.painter(ui);
        let metrics = &self.metrics;
        // The menu is a panel in the middle, so the game stays visible around it.
        let panel_width = (size[0] - 4.0 * metrics.padding).min(metrics.font * 24.0);
        let left = (size[0] - panel_width) * 0.5;
        let heights: Vec<f32> = self
            .overlay
            .items()
            .iter()
            .map(|item| {
                let value = self.overlay_value(*item, frame);
                painter.row_height(Self::overlay_wraps(
                    &painter,
                    *item,
                    &value,
                    left,
                    panel_width,
                ))
            })
            .collect();
        // Taller than the screen (owner request): the rows scroll with the selection, as the
        // lists do, an arrow saying more rows are above or below.
        let room = (size[1] - metrics.hint_band() - metrics.title_band() - metrics.padding * 2.0)
            .max(metrics.row);
        let (first, last) = overlay_window(
            &heights,
            self.overlay.selected_index(),
            self.overlay_first.get(),
            room,
        );
        self.overlay_first.set(first);
        let rows: f32 = heights[first..last].iter().sum();
        let panel_height = metrics.title_band() + rows + metrics.padding;
        let top = ((size[1] - metrics.hint_band() - panel_height) * 0.5).max(0.0);
        painter
            .list
            .add_rect([left, top], [left + panel_width, top + panel_height], PANEL)
            .filled(true)
            .rounding(metrics.padding)
            .build();
        self.draw_overlay_rows(&painter, frame, (left, top, panel_width), (first, last));
        // Triangles drawn, not glyphs: the interface's face may lack them.
        let half = (metrics.font * 0.3).round();
        let x = left + panel_width - metrics.padding * 1.5 - half;
        let y = top + metrics.title_band() * 0.5;
        if first > 0 {
            painter
                .list
                .add_triangle(
                    [x - half, y - half * 0.3],
                    [x + half, y - half * 0.3],
                    [x, y - half * 1.5],
                    DIM,
                )
                .filled(true)
                .build();
        }
        if last < heights.len() {
            painter
                .list
                .add_triangle(
                    [x - half, y + half * 0.3],
                    [x + half, y + half * 0.3],
                    [x, y + half * 1.5],
                    DIM,
                )
                .filled(true)
                .build();
        }
        painter.hints(layout::hints(Screen::Overlay));
    }

    fn draw_overlay_rows(
        &self,
        painter: &Painter<'_>,
        frame: &UiFrame<'_>,
        (left, top, width): (f32, f32, f32),
        (first, last): (usize, usize),
    ) {
        let metrics = &self.metrics;
        {
            let _heading = painter.heading.map(|font| painter.ui.push_font(font));
            painter.text(
                left + metrics.padding,
                top + metrics.padding,
                FOCUS,
                &strings::get(keys::HANDHELD_MENU_TITLE),
            );
        }
        let mut row_top = top + metrics.title_band();
        for (index, item) in self
            .overlay
            .items()
            .iter()
            .enumerate()
            .take(last)
            .skip(first)
        {
            let selected = index == self.overlay.selected_index();
            let full = self.overlay_value(*item, frame);
            // The widescreen row ends with its gear: the value stops before it.
            let (value, room) = match full.strip_suffix(GEAR) {
                Some(text) => (text.to_owned(), painter.gear_room()),
                None => (full.clone(), 0.0),
            };
            // Owner request: a value that does not fit beside its label goes under it.
            let wrapped = Self::overlay_wraps(painter, *item, &full, left, width);
            let height = painter.row_height(wrapped);
            if selected {
                painter
                    .list
                    .add_rect(
                        [left + metrics.padding * 0.5, row_top],
                        [left + width - metrics.padding * 0.5, row_top + height],
                        FOCUS,
                    )
                    .filled(true)
                    .rounding(metrics.padding * 0.4)
                    .build();
            }
            let y = row_top + (metrics.row - metrics.font) * 0.5;
            let (value_x, value_y) = if wrapped {
                (left + metrics.padding * 2.5, y + painter.wrap_step())
            } else {
                (
                    left + width - metrics.padding * 1.5 - room - painter.width(&value),
                    y,
                )
            };
            let value_end = if wrapped {
                value_x + painter.width(&value) + metrics.padding
            } else {
                left + width
            };
            painter.zone(
                [left + metrics.padding * 0.5, row_top],
                [left + width - metrics.padding * 0.5, row_top + height],
                ZoneAction::Row {
                    rank: index,
                    selected,
                    value: (!value.is_empty()).then_some((value_x, value_end)),
                },
            );
            let colour = if selected { ON_FOCUS } else { TEXT };
            if room > 0.0 {
                painter.gear(
                    left + width - metrics.padding,
                    row_top,
                    height,
                    if selected { ON_FOCUS } else { DIM },
                );
            }
            painter.text(
                left + metrics.padding * 1.5,
                y,
                colour,
                &Self::overlay_label(*item),
            );
            if !value.is_empty() {
                painter.text(
                    value_x,
                    value_y,
                    if selected { ON_FOCUS } else { DIM },
                    &value,
                );
            }
            row_top += height;
        }
    }

    /// Whether the in-game menu's row `item` with `value` overflows the panel `width` wide at
    /// `left`: its value then goes under its label.
    fn overlay_wraps(
        painter: &Painter<'_>,
        item: OverlayItem,
        value: &str,
        left: f32,
        width: f32,
    ) -> bool {
        let padding = painter.metrics.padding;
        let (value, room) = match value.strip_suffix(GEAR) {
            Some(text) => (text, painter.gear_room()),
            None => (value, 0.0),
        };
        painter.wraps(
            &Self::overlay_label(item),
            &[],
            value,
            (left + padding, left + width - padding * 0.5 - room),
        )
    }

    fn overlay_label(item: OverlayItem) -> String {
        strings::get(match item {
            OverlayItem::Resume => keys::HANDHELD_MENU_RESUME,
            OverlayItem::SaveState => keys::HANDHELD_MENU_SAVE_STATE,
            OverlayItem::LoadState => keys::HANDHELD_MENU_LOAD_STATE,
            OverlayItem::Speed => keys::HANDHELD_MENU_GAME_SPEED,
            OverlayItem::Camera => keys::HANDHELD_OPTION_CAMERA,
            OverlayItem::RobotCamera => "handheld.menu.robot_camera",
            OverlayItem::Microphone => "handheld.menu.microphone",
            OverlayItem::Options => keys::WINDOW_OPTIONS,
            OverlayItem::Widescreen => keys::HACK_WIDESCREEN,
            OverlayItem::Hacks => keys::MENU_AIDS,
            OverlayItem::Cheats => keys::HANDHELD_MENU_CHEATS,
            OverlayItem::Achievements => keys::TAB_ACHIEVEMENTS,
            OverlayItem::QuitToList => keys::HANDHELD_MENU_QUIT_TO_LIST,
            OverlayItem::WebOpenRom => keys::HANDHELD_MENU_WEB_OPEN_ROM,
            OverlayItem::WebImportProfile => keys::HANDHELD_MENU_WEB_IMPORT_PROFILE,
            OverlayItem::WebManageCache => keys::HANDHELD_MENU_WEB_MANAGE_CACHE,
            OverlayItem::ExitToLauncher => keys::HANDHELD_MENU_EXIT,
        })
    }

    fn overlay_value(&self, item: OverlayItem, frame: &UiFrame<'_>) -> String {
        match item {
            OverlayItem::SaveState | OverlayItem::LoadState => {
                let slot = self.overlay.slot();
                let record = frame.host.slots.find(&numbered_slot_id(slot));
                format!("<{}>", menu_bar::slot_short_label(slot, record))
            }
            OverlayItem::Camera => format!("< {} >", options::camera_label(self.overlay.camera())),
            OverlayItem::Speed => format!(
                "< {} >",
                crate::emulation::speed_setting::factor_text(
                    f64::from(self.overlay.speed()) / 10.0
                )
            ),
            OverlayItem::RobotCamera => strings::get(if frame.host.robot_camera() {
                "handheld.menu.robot_camera.robot"
            } else {
                "handheld.menu.robot_camera.game"
            }),
            OverlayItem::Widescreen | OverlayItem::Hacks if !playing_with_hacks(frame.host) => {
                strings::get(keys::HANDHELD_ZAXNES_ONLY)
            }
            OverlayItem::Widescreen => {
                let settings = frame.host.settings();
                let on = settings.get(SettingId::VideoWidescreen).as_int() != 0;
                format!(
                    "{} - {}{GEAR}",
                    strings::get(if on { keys::HACK_ON } else { keys::HACK_OFF }),
                    strings::get(keys::HANDHELD_HOLD_FOR_SETTINGS)
                )
            }
            OverlayItem::ExitToLauncher if crate::restart::offered() => {
                strings::get("handheld.hold_to_restart")
            }
            _ => String::new(),
        }
    }

    /// The save state screen: the slots on the left, the thumbnail of the selected one on the
    /// right, in the colour of what A does (save or load), which the title says too.
    fn draw_states(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##states", BACKGROUND) else {
            return;
        };
        let painter = self.painter(ui);
        let metrics = &self.metrics;
        let states = self.states();
        let (accent, title) = match states.mode() {
            StatesMode::Save => (SAVE_ACCENT, keys::HANDHELD_STATES_SAVE_TITLE),
            StatesMode::Load => (LOAD_ACCENT, keys::HANDHELD_STATES_LOAD_TITLE),
        };
        let size = painter.size;
        let band = metrics.title_band();
        painter
            .list
            .add_rect([0.0, 0.0], [size[0], band], BAR)
            .filled(true)
            .build();
        painter
            .list
            .add_rect([0.0, band - metrics.padding * 0.3], [size[0], band], accent)
            .filled(true)
            .build();
        {
            let _heading = painter.heading.map(|font| ui.push_font(font));
            painter.text(
                metrics.padding,
                metrics.padding,
                accent,
                &strings::get(title),
            );
        }

        // The slots, on the left.
        let split = (size[0] * 0.56).round();
        let total = states.count();
        let rows = metrics.visible_rows(size[1]);
        let first = painter.window(states.selected_index(), rows, total);
        for (row, index) in (first..total).take(rows).enumerate() {
            let slot = states.slot_id_at(index);
            let record = frame.host.slots.find(&slot);
            let colour = match slot_state(frame.host, &slot) {
                SlotState::Empty => DIM,
                SlotState::Fits => TEXT,
                SlotState::OtherMode => OTHER_MODE,
                SlotState::OtherVersion => WARNING,
            };
            let label = menu_bar::slot_id_label(&slot, record);
            let (name, date) = label.split_once(" — ").unwrap_or((label.as_str(), ""));
            // The engine that made the state, when it is not Zaxnes or the game runs on another;
            // red when it is not the engine in play, whose state it cannot load.
            let (date, colour) = match menu_bar::slot_engine_note(frame.host, &slot) {
                Some(menu_bar::EngineNote::Shown(note)) => (format!("{date} · {note}"), colour),
                Some(menu_bar::EngineNote::Refused(_)) => {
                    let engine = frame.host.slot_engine(&slot);
                    let name = engine.map_or("?", zax_core_api::EngineKind::display_name);
                    (format!("{date} · {name}"), WARNING)
                }
                None => (date.to_owned(), colour),
            };
            painter.row_to(
                row,
                (index == states.selected_index(), accent),
                name,
                (&date, colour),
                split - metrics.padding * 0.5,
            );
        }

        self.draw_state_preview(&painter, frame, accent, split);
        painter.hints(layout::states_hints(states.mode()));
    }

    /// The thumbnail of the selected slot, framed in `accent`, right of `split`; under it, why
    /// the state does not load as it is, when it does not.
    fn draw_state_preview(
        &self,
        painter: &Painter<'_>,
        frame: &UiFrame<'_>,
        accent: [f32; 4],
        split: f32,
    ) {
        let ui = painter.ui;
        let metrics = &self.metrics;
        let size = painter.size;
        let states = self.states();
        let left = split + metrics.padding * 0.5;
        let right = size[0] - metrics.padding;
        let top = painter.row_top(0);
        let bottom = size[1] - metrics.hint_band() - metrics.padding;
        let width = (right - left).max(1.0);
        let height = (width * 0.75).min((bottom - top - 2.0 * metrics.row).max(1.0));
        let width = height / 0.75;
        let x = left + ((right - left) - width) * 0.5;
        painter
            .list
            .add_rect(
                [x - 3.0, top - 3.0],
                [x + width + 3.0, top + height + 3.0],
                accent,
            )
            .rounding(metrics.padding * 0.3)
            .thickness(3.0)
            .build();
        let slot = states.slot_id();
        if self.state_picture_shown() {
            painter
                .list
                .add_image(
                    imgui::TextureId::new(STATE_PICTURE_ID),
                    [x, top],
                    [x + width, top + height],
                )
                .build();
        } else {
            let empty = !frame.host.slots.is_occupied(&slot);
            let message = if empty {
                text::empty_slot()
            } else {
                strings::get(keys::HANDHELD_STATES_NO_PICTURE)
            };
            let message_x = x + (width - painter.width(&message)) * 0.5;
            painter.text(
                message_x,
                top + (height - metrics.font) * 0.5,
                DIM,
                &message,
            );
        }
        // Under it, why the state does not load as it is, when it does not.
        let caption = match slot_state(frame.host, &slot) {
            SlotState::OtherMode => Some((keys::SLOT_OTHER_PATCH, OTHER_MODE)),
            SlotState::OtherVersion => Some((keys::SLOT_OTHER_HACK_VERSION, WARNING)),
            SlotState::Empty | SlotState::Fits => None,
        };
        let caption = caption.map(|(key, colour)| (strings::get(key), colour));
        // A state of another engine than the game's says so first: that is what stops it.
        let caption = match menu_bar::slot_engine_note(frame.host, &slot) {
            Some(menu_bar::EngineNote::Refused(note)) => Some((note, WARNING)),
            Some(menu_bar::EngineNote::Shown(note)) if caption.is_none() => Some((note, DIM)),
            _ => caption,
        };
        if let Some((message, colour)) = caption {
            ui.set_cursor_pos([left, top + height + metrics.padding]);
            let _wrap = ui.push_text_wrap_pos_with_pos(right);
            let _colour = ui.push_style_color(StyleColor::Text, colour);
            ui.text_wrapped(message);
        }
    }

    /// A question of the host, over the screen: its title and text, A to agree, B to decline.
    fn draw_confirmation(&self, ui: &Ui, question: ConfirmationView<'_>) {
        let size = ui.io().display_size;
        let metrics = &self.metrics;
        let Some(_window) = full_screen_over(ui, "##question", [0.0, 0.0, 0.0, 0.75]) else {
            return;
        };
        // Only its buttons answer the pointer, not the screen under it.
        self.zones.borrow_mut().clear();
        let painter = self.painter(ui);
        let width = (size[0] - 4.0 * metrics.padding).min(metrics.font * 26.0);
        let left = (size[0] - width) * 0.5;
        let top = size[1] * 0.2;
        let bottom = size[1] - metrics.hint_band() - 2.0 * metrics.padding;
        painter
            .list
            .add_rect([left, top], [left + width, bottom], PANEL)
            .filled(true)
            .rounding(metrics.padding)
            .build();
        {
            let _heading = painter.heading.map(|font| ui.push_font(font));
            painter.text(
                left + metrics.padding,
                top + metrics.padding,
                FOCUS,
                question.title(),
            );
        }
        ui.set_cursor_pos([left + metrics.padding, top + metrics.title_band()]);
        let _wrap = ui.push_text_wrap_pos_with_pos(left + width - metrics.padding);
        let _colour = ui.push_style_color(StyleColor::Text, TEXT);
        ui.text_wrapped(question.message());
        // A message to acknowledge has no cancelling button.
        let cancel = question.cancel_label();
        if cancel.is_empty() {
            painter.hint_texts(&[("A", question.confirm_label())]);
        } else if let Some(alternative) = question.alternative_label() {
            painter.hint_texts(&[
                ("A", question.confirm_label()),
                ("X", alternative),
                ("B", cancel),
            ]);
        } else {
            painter.hint_texts(&[("A", question.confirm_label()), ("B", cancel)]);
        }
    }

    /// Lot BEZELS: the download of every bezel over the screen, its bar and counts; B cancels it,
    /// then closes the window once it is over.
    fn draw_bezel_window(&self, ui: &Ui, window: crate::emulation::host::BezelWindow) {
        let size = ui.io().display_size;
        let metrics = &self.metrics;
        let Some(_window) = full_screen_over(ui, "##bezels", [0.0, 0.0, 0.0, 0.75]) else {
            return;
        };
        self.zones.borrow_mut().clear();
        let painter = self.painter(ui);
        let width = (size[0] - 4.0 * metrics.padding).min(metrics.font * 26.0);
        let left = (size[0] - width) * 0.5;
        let top = size[1] * 0.2;
        let bottom = size[1] - metrics.hint_band() - 2.0 * metrics.padding;
        painter
            .list
            .add_rect([left, top], [left + width, bottom], PANEL)
            .filled(true)
            .rounding(metrics.padding)
            .build();
        {
            let _heading = painter.heading.map(|font| ui.push_font(font));
            painter.text(
                left + metrics.padding,
                top + metrics.padding,
                FOCUS,
                &strings::get(keys::BEZELS_WINDOW_TITLE),
            );
        }
        // The bar, its count in the middle.
        let bar_top = top + metrics.title_band();
        let (bar_left, bar_right) = (left + metrics.padding, left + width - metrics.padding);
        #[allow(clippy::cast_precision_loss)] // a few thousand
        let fraction = if window.total == 0 {
            1.0
        } else {
            window.done as f32 / window.total as f32
        };
        painter
            .list
            .add_rect([bar_left, bar_top], [bar_right, bar_top + metrics.row], DIM)
            .build();
        painter
            .list
            .add_rect(
                [bar_left, bar_top],
                [
                    bar_left + (bar_right - bar_left) * fraction,
                    bar_top + metrics.row,
                ],
                FOCUS,
            )
            .filled(true)
            .build();
        let count = strings::format(
            &strings::get(keys::BEZELS_WINDOW_PROGRESS),
            &[&window.done.to_string(), &window.total.to_string()],
        );
        let x = (bar_left + bar_right - ui.calc_text_size(&count)[0]) * 0.5;
        painter.text(
            x,
            bar_top + (metrics.row - metrics.font) * 0.5,
            TEXT,
            &count,
        );
        ui.set_cursor_pos([bar_left, bar_top + metrics.row + metrics.padding]);
        let _wrap = ui.push_text_wrap_pos_with_pos(bar_right);
        let _colour = ui.push_style_color(StyleColor::Text, TEXT);
        if window.failed > 0 {
            ui.text_wrapped(strings::format(
                &strings::get(keys::BEZELS_WINDOW_FAILED),
                &[&window.failed.to_string()],
            ));
        }
        if window.stopping {
            ui.text_wrapped(strings::get(keys::BEZELS_WINDOW_STOPPING));
        } else if window.over {
            let (failed, total) = (window.failed.to_string(), window.total.to_string());
            let text = if window.done < window.total {
                strings::get(keys::BEZELS_DOWNLOAD_STOPPED)
            } else if window.failed == 0 {
                strings::format(&strings::get(keys::BEZELS_DOWNLOADED), &[&total])
            } else {
                strings::format(
                    &strings::get(keys::BEZELS_DOWNLOAD_FAILED),
                    &[&failed, &total],
                )
            };
            ui.text_wrapped(text);
            if window.done < window.total {
                ui.text_wrapped(strings::get(keys::BEZELS_WINDOW_RESUME));
            }
        }
        if window.over {
            painter.hint_texts(&[("B", strings::get(keys::BUTTON_CLOSE))]);
        } else if !window.stopping {
            painter.hint_texts(&[("B", strings::get(keys::BUTTON_CANCEL))]);
        }
    }

    /// While Select + Start is held: how long until the application quits.
    fn draw_exit_hold(&self, ui: &Ui) {
        let progress = self.combo.progress();
        if progress <= 0.0 {
            return;
        }
        let list = ui.get_foreground_draw_list();
        let size = ui.io().display_size;
        let metrics = &self.metrics;
        let bottom = size[1] - metrics.hint_band() - metrics.padding;
        let top = bottom - metrics.row;
        list.add_rect([0.0, top], [size[0], bottom], [0.0, 0.0, 0.0, 0.85])
            .filled(true)
            .build();
        list.add_rect([0.0, top], [size[0] * progress, bottom], WARNING)
            .filled(true)
            .build();
        let message = strings::get(keys::HANDHELD_EXIT_HOLD);
        let x = (size[0] - ui.calc_text_size(&message)[0]) * 0.5;
        list.add_text([x, top + (metrics.row - metrics.font) * 0.5], TEXT, message);
    }
}

impl HandheldUi {
    /// The filter's field of the list, left of its position in the title band (owner request):
    /// the text typed, a caret while it types, a hint while empty, and "x" to empty it.
    fn draw_filter_field(&self, painter: &Painter<'_>, position: &str) {
        let metrics = &painter.metrics;
        let band = metrics.title_band();
        let height = metrics.font + metrics.padding * 0.6;
        let right = painter.size[0]
            - metrics.padding * 2.0
            - if position.is_empty() {
                0.0
            } else {
                painter.width(position)
            };
        let width = (painter.size[0] * 0.28).max(metrics.font * 6.0);
        let left = (right - width).max(painter.size[0] * 0.35);
        let top = (band - height) * 0.5;
        let typing = self.filter_typing();
        painter
            .list
            .add_rect([left, top], [right, top + height], PANEL)
            .filled(true)
            .build();
        painter
            .list
            .add_rect(
                [left, top],
                [right, top + height],
                if typing { FOCUS } else { DIM },
            )
            .build();
        let inner = metrics.padding * 0.4;
        let text_y = top + (height - metrics.font) * 0.5;
        let clear = !self.filter().is_empty();
        let clear_width = if clear { painter.width("x") + inner * 2.0 } else { 0.0 };
        if self.filter().is_empty() && !typing {
            painter.text(
                left + inner,
                text_y,
                UNSTUDIED,
                &strings::get(keys::HANDHELD_FILTER_HINT),
            );
        } else {
            let shown = if typing {
                format!("{}|", self.filter())
            } else {
                self.filter().to_owned()
            };
            // The end of a long text shows, what is being typed.
            let room = right - left - inner * 2.0 - clear_width;
            let mut start = 0;
            while start < shown.len() && painter.width(&shown[start..]) > room {
                start = shown[start..]
                    .char_indices()
                    .nth(1)
                    .map_or(shown.len(), |(at, _)| start + at);
            }
            painter.text(left + inner, text_y, TEXT, &shown[start..]);
        }
        painter.zone(
            [left, top],
            [right - clear_width, top + height],
            ZoneAction::FilterField,
        );
        if clear {
            painter.text(right - clear_width + inner, text_y, FOCUS, "x");
            painter.zone(
                [right - clear_width, top],
                [right, top + height],
                ZoneAction::FilterClear,
            );
        }
    }
}

/// The name a row of the home list shows. AMD-053 REQ-UI-210: a favourite entry is distinguished;
/// the form is free, and this one is a star before the name. REQ-LOOP-076: the Resume row says
/// what it is, with the title of its game.
fn home_row_label(entry: &RomEntry) -> String {
    if entry.back_to_library {
        strings::get(keys::HANDHELD_BACK_TO_LIBRARY)
    } else if entry.close_archive {
        format!("< {}", entry.name)
    } else if entry.resume {
        format!(
            "{} — {}",
            strings::get(&Command::ResumeLast.label_key()),
            entry.name
        )
    } else {
        entry.name.clone()
    }
}

/// The tag at the right of a game: its 3D profile, or "2D" when it has none.
fn profile_tag(entry: &RomEntry) -> (String, [f32; 4]) {
    match &entry.profile {
        Some(profile) if !profile.two_dimensional => (profile.title.clone(), PROFILE),
        _ => (strings::get(keys::HANDHELD_TAG_2D), DIM),
    }
}

/// RetroAchievements in the console mode (Rust-only, owner request).
impl HandheldUi {
    /// The switches and the account.
    fn draw_achievements(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##achievements", BACKGROUND) else {
            return;
        };
        let painter = self.painter(ui);
        let system = &frame.host.achievements;
        painter.title(
            &strings::get(keys::TAB_ACHIEVEMENTS),
            &crate::ui::achievements_view::account_text(system),
        );
        let signed_in = matches!(
            system.account(),
            crate::achievements::Account::SignedIn { .. }
        );
        let settings = frame.host.settings();
        let rows = self.metrics.visible_rows(painter.size[1]).saturating_sub(1);
        let selected = self.achievements.selected_index();
        let all = super::achievements::ROWS;
        let first = painter.window(selected, rows, all.len());
        for (slot, (index, row)) in all.iter().enumerate().skip(first).take(rows).enumerate() {
            let switch = |id| {
                let on = settings.get(id).as_bool();
                format!(
                    "< {} >",
                    text::label_of_option(if on { "enabled" } else { "disabled" })
                )
            };
            let (label, value) = match row {
                AchievementsRow::Username => (
                    strings::get(keys::ACH_USERNAME),
                    format!("{} >", self.achievements.username),
                ),
                AchievementsRow::Password => (
                    strings::get(keys::ACH_PASSWORD),
                    format!(
                        "{} >",
                        "\u{2022}".repeat(self.achievements.password.chars().count())
                    ),
                ),
                AchievementsRow::Account if signed_in => {
                    (strings::get(keys::ACH_SIGN_OUT), String::new())
                }
                AchievementsRow::Account => (strings::get(keys::ACH_SIGN_IN), String::new()),
                AchievementsRow::List => (
                    strings::get(keys::ACH_LIST),
                    system.game().map_or_else(String::new, |game| {
                        format!("{}/{} >", game.summary.unlocked, game.summary.core)
                    }),
                ),
                switch_row => (
                    switch_row
                        .setting()
                        .map(|id| text::label_of(zax_settings::catalogue::descriptor(id)))
                        .unwrap_or_default(),
                    switch_row.setting().map(switch).unwrap_or_default(),
                ),
            };
            painter.row(slot, index == selected, &label, (&value, DIM));
        }
        let note = if settings.get(SettingId::AchievementsEnabled).as_bool() {
            strings::get(keys::ACH_SOFTCORE_HINT)
        } else {
            strings::get(keys::ACH_TURN_ON_HINT)
        };
        painter.note(rows.min(all.len()), &note);
        painter.hints(layout::hints(Screen::Achievements));
    }

    /// The keyboard on the screen: the text typed, then the rows of keys and the bottom row.
    fn draw_keyboard(&self, ui: &Ui) {
        let Some(_window) = full_screen(ui, "##keyboard", BACKGROUND) else {
            return;
        };
        let Some(keyboard) = self.keyboard.as_ref() else {
            return;
        };
        let painter = self.painter(ui);
        let metrics = self.metrics;
        let title = match keyboard.field() {
            super::achievements::Field::Username => strings::get(keys::ACH_USERNAME),
            super::achievements::Field::Password => strings::get(keys::ACH_PASSWORD),
        };
        painter.title(&title, "");
        let width = painter.size[0];
        let field_top = metrics.title_band() + metrics.padding;
        painter
            .list
            .add_rect(
                [metrics.padding, field_top],
                [width - metrics.padding, field_top + metrics.row],
                BAR,
            )
            .filled(true)
            .rounding(metrics.padding * 0.4)
            .build();
        let shown = format!("{}_", keyboard.shown_text());
        painter.text(
            metrics.padding * 2.0,
            field_top + (metrics.row - metrics.font) * 0.5,
            TEXT,
            &shown,
        );
        let keys_top = field_top + metrics.row + metrics.padding;
        let room = painter.size[1] - metrics.hint_band() - metrics.padding - keys_top;
        let key_height = (room / 5.0).min(metrics.row);
        let (cursor_row, cursor_column) = keyboard.cursor();
        let gap = metrics.padding * 0.3;
        let draw_key = |left: f32, top: f32, key_width: f32, label: &str, selected: bool| {
            let colour = if selected { FOCUS } else { PANEL };
            painter
                .list
                .add_rect(
                    [left + gap, top + gap],
                    [left + key_width - gap, top + key_height - gap],
                    colour,
                )
                .filled(true)
                .rounding(metrics.padding * 0.3)
                .build();
            let text_colour = if selected { ON_FOCUS } else { TEXT };
            painter.text(
                left + (key_width - painter.width(label)) * 0.5,
                top + (key_height - metrics.font) * 0.5,
                text_colour,
                label,
            );
        };
        let usable = width - 2.0 * metrics.padding;
        for (row, characters) in keyboard.rows().iter().enumerate() {
            let count = characters.chars().count();
            #[allow(clippy::cast_precision_loss)] // at most ten keys
            let key_width = usable / 10.0;
            #[allow(clippy::cast_precision_loss)] // at most ten keys
            let left = metrics.padding + (usable - key_width * count as f32) * 0.5;
            #[allow(clippy::cast_precision_loss)] // five rows
            let top = keys_top + key_height * row as f32;
            for (column, character) in characters.chars().enumerate() {
                #[allow(clippy::cast_precision_loss)] // at most ten keys
                let x = left + key_width * column as f32;
                let selected = (row, column) == (cursor_row, cursor_column);
                draw_key(x, top, key_width, &character.to_string(), selected);
            }
        }
        let shift = ["abc", "ABC", "#+="][(keyboard.layout() + 1) % 3];
        let top = keys_top + key_height * 4.0;
        #[allow(clippy::cast_precision_loss)] // four keys
        let key_width = usable / SPECIAL_KEYS.len() as f32;
        for (column, key) in SPECIAL_KEYS.iter().enumerate() {
            let label = match key {
                SpecialKey::Shift => shift.to_owned(),
                SpecialKey::Space => strings::get(keys::ACH_KEY_SPACE),
                SpecialKey::Delete => strings::get(keys::ACH_KEY_DELETE),
                SpecialKey::Done => strings::get(keys::ACH_KEY_DONE),
            };
            #[allow(clippy::cast_precision_loss)] // four keys
            let x = metrics.padding + key_width * column as f32;
            let selected = (4, column) == (cursor_row, cursor_column);
            draw_key(x, top, key_width, &label, selected);
        }
        painter.hints(layout::hints(Screen::Keyboard));
    }

    /// The game's achievements, scrolled with the gamepad.
    /// A game's achievements as a grid of icons (owner request): the unlocked first, the
    /// others grey; the selected one told under the grid.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )] // small positive counts and sizes
    fn draw_achievement_grid(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let (Some(_window), Some((grid, _))) = (
            full_screen(ui, "##achievement_grid", BACKGROUND),
            &self.grid,
        ) else {
            return;
        };
        let painter = self.painter(ui);
        let metrics = self.metrics;
        let system = &frame.host.achievements;
        let Some(game) = super::achievement_grid::game_of(grid.source(), system) else {
            painter.title(&strings::get(keys::ACH_LIST), "");
            let studying = match grid.source() {
                super::achievement_grid::GridSource::Rom(path) => system.is_studying(path),
                super::achievement_grid::GridSource::Playing => false,
            };
            let message = if studying {
                strings::get(keys::ACH_GRID_STUDYING)
            } else if !matches!(
                system.account(),
                crate::achievements::Account::SignedIn { .. }
            ) {
                strings::get(keys::ACH_GRID_SIGNED_OUT)
            } else {
                strings::get(keys::ACH_GRID_NONE)
            };
            painter.message(&message, DIM);
            painter.hints(layout::hints(Screen::AchievementGrid));
            return;
        };
        let total = game.achievements.len();
        let unlocked = game.unlocked();
        let count = format!(
            "{unlocked}/{total}  {}",
            crate::ui::achievements_view::percent_text(
                u32::try_from(unlocked).unwrap_or(0),
                u32::try_from(total).unwrap_or(1)
            )
        );
        painter.title(&game.title, &count);
        let top = metrics.title_band() + metrics.padding * 0.5;
        let info = metrics.row * 2.0;
        let bottom = painter.size[1] - metrics.hint_band() - info;
        let icon = metrics.row * 1.4;
        let gap = metrics.padding * 0.6;
        let cell = icon + gap;
        let width = painter.size[0] - 2.0 * metrics.padding;
        let columns = (((width + gap) / cell).floor() as usize).max(1);
        grid.laid_out(columns, total);
        let lines = (((bottom - top + gap) / cell).floor() as usize).max(1);
        let selected = grid.selected();
        let line = selected / columns;
        let first_line = (line + 1).saturating_sub(lines);
        let x0 = (painter.size[0] - (columns as f32 * cell - gap)) * 0.5;
        for (index, achievement) in game.achievements.iter().enumerate() {
            let line = index / columns;
            if line < first_line || line >= first_line + lines {
                continue;
            }
            let x = x0 + (index % columns) as f32 * cell;
            let y = top + (line - first_line) as f32 * cell;
            if index == selected {
                let pad = gap * 0.45;
                painter
                    .list
                    .add_rect([x - pad, y - pad], [x + icon + pad, y + icon + pad], FOCUS)
                    .filled(true)
                    .rounding(pad)
                    .build();
            }
            let url = if achievement.unlocked {
                &achievement.badge_url
            } else {
                &achievement.badge_locked_url
            };
            match system.badge(url) {
                Some(id) => painter
                    .list
                    .add_image(imgui::TextureId::new(id), [x, y], [x + icon, y + icon])
                    .build(),
                None => painter
                    .list
                    .add_rect([x, y], [x + icon, y + icon], BAR)
                    .filled(true)
                    .build(),
            }
        }
        if let Some(achievement) = game.achievements.get(selected) {
            draw_grid_choice(&painter, achievement, bottom + metrics.padding * 0.3);
        }
        painter.hints(layout::hints(Screen::AchievementGrid));
    }

    fn draw_achievement_list(&self, ui: &Ui, frame: &UiFrame<'_>) {
        let Some(_window) = full_screen(ui, "##achievement_list", BACKGROUND) else {
            return;
        };
        let painter = self.painter(ui);
        let metrics = self.metrics;
        painter.title(&strings::get(keys::ACH_LIST), "");
        let top = metrics.title_band() + metrics.padding * 0.5;
        let height = painter.size[1] - metrics.hint_band() - top;
        ui.set_cursor_pos([metrics.padding, top]);
        ui.child_window("##achievement_list_items")
            .size([painter.size[0] - 2.0 * metrics.padding, height])
            .scroll_bar(false)
            .build(|| {
                ui.set_scroll_y(self.list_scroll);
                crate::ui::achievements_view::draw_list(ui, &frame.host.achievements);
                self.list_scroll_max.set(ui.scroll_max_y());
            });
        painter.hints(layout::hints(Screen::AchievementList));
    }
}

/// Whether the engine of the game in play carries the widescreen extension and the hack packs
/// (or no game is in play): Zaxnes, and NesHawk since lot NESHAWK-HACKS; FCEUX has not got them.
pub(super) fn playing_with_hacks(host: &crate::application::AppHost) -> bool {
    host.session().is_none_or(|session| {
        zax_core_api::Capabilities::of_kind(session.core().kind())
            .has(zax_core_api::Capability::Widescreen)
    })
}

/// The label and value of the widescreen and hacks rows of a game's main options screen: what
/// they open, or that they are Zaxnes's own while the game runs on another engine.
fn zaxnes_row_text(row: GameRow, model: &zax_settings::model::SettingsModel) -> (String, String) {
    let label = strings::get(if row == GameRow::Widescreen {
        keys::HACK_WIDESCREEN
    } else {
        keys::MENU_AIDS
    });
    let capability = if row == GameRow::Widescreen {
        zax_core_api::Capability::Widescreen
    } else {
        zax_core_api::Capability::HackPacks
    };
    let value = if !crate::ui::options::engine_has(model, capability) {
        strings::get(keys::HANDHELD_ZAXNES_ONLY)
    } else if row == GameRow::Widescreen {
        format!("{}{GEAR}", strings::get(keys::HANDHELD_HOLD_FOR_SETTINGS))
    } else {
        ">".to_owned()
    };
    (label, value)
}

/// The rows `first..last` of a menu whose rows are `heights` tall that fit in `room`: from
/// `previous` (the first row shown before), moved only as far as the `selected` row needs; all
/// of them when they fit.
fn overlay_window(heights: &[f32], selected: usize, previous: usize, room: f32) -> (usize, usize) {
    let total = heights.len();
    if total == 0 || heights.iter().sum::<f32>() <= room {
        return (0, total);
    }
    let selected = selected.min(total - 1);
    // The end of the rows from `first` that fit (one at least).
    let fit = |first: usize| {
        let mut used = 0.0;
        let mut last = first;
        while last < total && (last == first || used + heights[last] <= room) {
            used += heights[last];
            last += 1;
        }
        last
    };
    let mut first = previous.min(selected);
    while fit(first) <= selected {
        first += 1;
    }
    // No empty room at the bottom while rows wait above.
    while first > 0 && fit(first - 1) >= total {
        first -= 1;
    }
    (first, fit(first))
}

#[cfg(test)]
mod overlay_window_tests {
    use super::overlay_window;

    #[test]
    fn the_menu_scrolls_only_when_it_does_not_fit() {
        let rows = [1.0; 10];
        assert_eq!((0, 10), overlay_window(&rows, 9, 0, 10.0));
        assert_eq!((0, 4), overlay_window(&rows, 0, 0, 4.0));
        assert_eq!((0, 4), overlay_window(&rows, 3, 0, 4.0));
        assert_eq!((1, 5), overlay_window(&rows, 4, 0, 4.0));
        // Going back up keeps the window until the selection leaves it.
        assert_eq!((1, 5), overlay_window(&rows, 2, 1, 4.0));
        assert_eq!((0, 4), overlay_window(&rows, 0, 1, 4.0));
        // Wrapping round to the last row shows the end.
        assert_eq!((6, 10), overlay_window(&rows, 9, 0, 4.0));
    }
}
