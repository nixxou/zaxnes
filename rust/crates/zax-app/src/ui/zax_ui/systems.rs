//! Lot SYSTEMS (owner request, 2026-12-10): the Systems window. For each machine of
//! [`crate::systems::MACHINES`]: its BIOS (expected name, size and MD5, found or missing, the
//! files of its folder that are not one), its tapes or floppies, its folders; a computer is
//! powered on from its BIOS and off, and its drive takes the floppies listed.
//!
//! The folders are read (and the BIOS hashed) when the window opens and on "Refresh", not every
//! frame.

use std::path::PathBuf;

use imgui::{Condition, StyleColor, TreeNodeFlags, Ui, WindowFlags};

use super::{centre, UiEffect, ZaxUi};
use crate::application::AppHost;
use crate::emulation::commands::{Command, CommandArgs};
use crate::systems::{self, FoundBios, Machine, Media};
use crate::ui::strings;

const GOOD: [f32; 4] = [0.45, 0.92, 0.55, 1.0];
const BAD: [f32; 4] = [1.0, 0.45, 0.35, 1.0];

/// What the window read of one machine's folders.
#[derive(Debug, Clone)]
struct MachineScan {
    machine: &'static Machine,
    bios_folder: PathBuf,
    bios: Vec<FoundBios>,
    /// The media folders and the names of their files.
    media: Vec<(Media, PathBuf, Vec<PathBuf>)>,
}

/// The window's fields.
#[derive(Debug, Clone, Default)]
pub(super) struct SystemsWindow {
    scans: Option<Vec<MachineScan>>,
}

impl SystemsWindow {
    /// Forgets what was read, so that the next frame reads the folders again.
    pub(super) fn refresh(&mut self) {
        self.scans = None;
    }
}

/// Reads every machine's folders under `root`.
fn scan(root: &std::path::Path) -> Vec<MachineScan> {
    systems::MACHINES
        .iter()
        .map(|machine| {
            let bios_folder = systems::folder_in(root, machine.id, Media::Bios);
            let mut bios = systems::scan_bios(machine, &bios_folder);
            // The places a BIOS was read from before lot SYSTEMS, still read: beside the program
            // and in its `firmware` folder. Only the known BIOS found there are shown.
            let executable = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
            for folder in executable
                .iter()
                .flat_map(|folder| [folder.clone(), folder.join("firmware")])
            {
                bios.extend(
                    systems::scan_known_bios(machine, &folder)
                        .into_iter()
                        .filter(|found| found.known.is_some()),
                );
            }
            let media = machine
                .media
                .iter()
                .filter(|media| **media != Media::Bios)
                .map(|media| {
                    let folder = systems::folder_in(root, machine.id, *media);
                    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
                        .map(|entries| {
                            entries
                                .filter_map(Result::ok)
                                .map(|entry| entry.path())
                                .filter(|path| path.is_file())
                                .collect()
                        })
                        .unwrap_or_default();
                    files.sort();
                    (*media, folder, files)
                })
                .collect();
            MachineScan {
                machine,
                bios_folder,
                bios,
                media,
            }
        })
        .collect()
}

fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

impl ZaxUi {
    pub(super) fn draw_systems(&mut self, ui: &Ui, host: &mut AppHost) {
        let mut open = self.state.systems;
        if self.systems.scans.is_none() {
            self.systems.scans = Some(scan(&host.paths().root));
        }
        let window = ui
            .window(format!("{}###systems", strings::get("systems.title")))
            .size([600.0, 520.0], Condition::Appearing)
            .position(centre(ui, 600.0, 520.0), Condition::Appearing)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS)
            .opened(&mut open)
            .begin();
        let mut reveal: Option<PathBuf> = None;
        let mut command: Option<(Command, CommandArgs)> = None;
        let mut refresh = false;
        if window.is_some() {
            ui.text_wrapped(strings::get("systems.intro"));
            if ui.button(strings::get("systems.refresh")) {
                refresh = true;
            }
            ui.same_line();
            if ui.button(strings::get("systems.open_root")) {
                reveal = Some(host.paths().root.join(systems::SYSTEMS_FOLDER));
            }
            let running = host.current_machine();
            let scans = self.systems.scans.clone().unwrap_or_default();
            for scan in &scans {
                let _id = ui.push_id(scan.machine.id);
                draw_machine(ui, host, scan, running, &mut reveal, &mut command);
            }
        }
        drop(window);
        if refresh {
            self.systems.refresh();
        }
        if let Some(folder) = reveal {
            self.effects.push(UiEffect::RevealFolder(folder));
        }
        if let Some((command, args)) = command {
            host.enqueue(command, args);
        }
        self.state.systems = open;
        if !open {
            self.systems.refresh();
        }
    }
}

/// One machine's part of the window.
fn draw_machine(
    ui: &Ui,
    host: &mut AppHost,
    scan: &MachineScan,
    running: Option<&'static str>,
    reveal: &mut Option<PathBuf>,
    command: &mut Option<(Command, CommandArgs)>,
) {
    let machine = scan.machine;
    let is_running = running == Some(machine.id);
    let missing = !machine.bios.is_empty() && scan.bios.iter().all(|found| found.known.is_none());
    let state = if is_running {
        strings::get("systems.running")
    } else if missing {
        strings::get("systems.bios_missing")
    } else {
        String::new()
    };
    let header = if state.is_empty() {
        format!("{}###{}", machine.name, machine.id)
    } else {
        format!("{}  ({state})###{}", machine.name, machine.id)
    };
    if !ui.collapsing_header(&header, TreeNodeFlags::empty()) {
        return;
    }
    ui.indent();

    // The BIOS.
    ui.text(strings::get("systems.bios"));
    if machine.bios.is_empty() {
        ui.text_disabled(strings::get("systems.bios_cartridge"));
    }
    for known in machine.bios {
        let found = scan.bios.iter().find(|found| found.known == Some(known));
        let (colour, mark) = match found {
            Some(_) => (GOOD, strings::get("systems.present")),
            None => (BAD, strings::get("systems.missing")),
        };
        {
            let _colour = ui.push_style_color(StyleColor::Text, colour);
            ui.text(format!("{mark}  {}", known.label));
        }
        ui.indent();
        ui.text_disabled(strings::format(
            &strings::get("systems.expected"),
            &[known.file, &known.size.to_string()],
        ));
        ui.text_disabled(match known.data_md5 {
            Some(md5) => format!("MD5 {md5}"),
            None => strings::get("systems.no_md5"),
        });
        if let Some(found) = found {
            ui.text_disabled(file_name(&found.path));
            if machine.boots_alone && !is_running {
                let label = format!("{}##on{}", strings::get("systems.power_on"), known.file);
                if ui.button(label) {
                    *command = Some((
                        Command::OpenRom,
                        CommandArgs::of_text(&found.path.to_string_lossy()),
                    ));
                }
            }
        }
        ui.unindent();
    }
    let strangers: Vec<&FoundBios> = scan
        .bios
        .iter()
        .filter(|found| found.known.is_none())
        .collect();
    if !strangers.is_empty() {
        ui.text(strings::get("systems.unknown_files"));
        ui.indent();
        for found in strangers {
            ui.text_disabled(format!(
                "{}  ({} B, MD5 {})",
                file_name(&found.path),
                found.size,
                found.data_md5
            ));
        }
        ui.unindent();
    }
    if is_running && ui.button(strings::get("systems.power_off")) {
        *command = Some((Command::Stop, CommandArgs::default()));
    }
    if ui.button(strings::get("systems.open_bios")) {
        *reveal = Some(scan.bios_folder.clone());
    }

    // The tapes and floppies.
    for (media, folder, files) in &scan.media {
        ui.spacing();
        let title = match media {
            Media::Tapes => "systems.tapes",
            Media::Floppies => "systems.floppies",
            Media::Bios => "systems.bios",
        };
        ui.text(strings::format(
            &strings::get(title),
            &[&files.len().to_string()],
        ));
        ui.indent();
        let drive = *media == Media::Floppies && is_running;
        if drive {
            match host.floppy_in_drive() {
                Some(path) => {
                    let name = file_name(path);
                    ui.text_colored(
                        GOOD,
                        strings::format(&strings::get("systems.in_drive"), &[&name]),
                    );
                    ui.same_line();
                    if ui.button(strings::get("controls.floppy.eject")) {
                        if let Err(error) = host.eject_floppy() {
                            host.show_notification(&error, true);
                        }
                    }
                }
                None => ui.text_disabled(strings::get("controls.floppy.empty")),
            }
        }
        for path in files {
            let name = file_name(path);
            if drive {
                if ui.selectable(format!("{name}##{}", path.display())) {
                    if let Err(error) = host.insert_floppy(path) {
                        host.show_notification(&error, true);
                    }
                }
            } else {
                ui.text_disabled(&name);
            }
        }
        if drive {
            for name in host.archive_floppies() {
                let label = format!(
                    "{name} {}##zip{name}",
                    strings::get("controls.from_archive")
                );
                if ui.selectable(label) {
                    if let Err(error) = host.insert_archive_floppy(&name) {
                        host.show_notification(&error, true);
                    }
                }
            }
        }
        if drive && !files.is_empty() {
            ui.text_disabled(strings::get("systems.reset_after_insert"));
        }
        ui.unindent();
        if ui.button(format!(
            "{}##{}",
            strings::get("systems.open_folder"),
            title
        )) {
            *reveal = Some(folder.clone());
        }
    }
    ui.unindent();
    ui.separator();
}
