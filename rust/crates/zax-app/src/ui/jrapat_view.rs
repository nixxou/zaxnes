//! Lot FNS-MODEM: the JRA-PAT tab. The race database the server's `jrapat` service answers
//! from, the virtual date its clock starts at, and the subscribers' accounts (kept in the
//! "book" file, which the service reads and writes at every call).

use imgui::Ui;
use zax_settings::catalogue::SettingId;

use crate::application::AppHost;
use crate::ui::{keys, strings};

/// One text setting as a field; the setting changes when the edit is finished.
fn text_field(ui: &Ui, host: &mut AppHost, id: SettingId, label: &str, hint: &str) -> bool {
    let mut text = host.settings().get(id).as_text().to_owned();
    let width = ui.push_item_width(ui.text_line_height() * 16.0);
    ui.input_text(label, &mut text).hint(hint).build();
    drop(width);
    let finished = ui.is_item_deactivated_after_edit();
    if finished {
        let value = text.trim().to_owned();
        host.update_settings(|model| model.set(id, value.as_str()));
    }
    finished
}

/// The tab's panel. Answers whether a setting or an account changed.
pub fn draw(ui: &Ui, host: &mut AppHost) -> bool {
    let mut changed = false;
    ui.text_wrapped(strings::get(keys::JP_INTRO));
    ui.spacing();
    ui.separator();
    changed |= crate::ui::network_view::service_number(ui, host, SettingId::NetJrapatNumber);
    changed |= text_field(
        ui,
        host,
        SettingId::NetJrapatDatabase,
        &strings::get(keys::JP_DATABASE),
        "C:/jra/1995",
    );
    match host.jrapat_database_summary() {
        Ok(None) => ui.text_disabled(strings::get(keys::JP_DATABASE_NONE)),
        Ok(Some(summary)) => ui.text(strings::format(
            &strings::get(keys::JP_DATABASE_LOADED),
            &[
                &summary.days.to_string(),
                &summary.races.to_string(),
                &summary.first,
                &summary.last,
            ],
        )),
        Err(error) => ui.text_colored(
            [1.0, 0.45, 0.4, 1.0],
            strings::format(&strings::get(keys::JP_DATABASE_ERROR), &[&error]),
        ),
    }
    changed |= text_field(
        ui,
        host,
        SettingId::NetJrapatStart,
        &strings::get(keys::JP_START),
        &strings::get(keys::JP_START_HINT),
    );
    changed |= text_field(
        ui,
        host,
        SettingId::NetJrapatSpeed,
        &strings::get(keys::JP_SPEED),
        "1",
    );
    changed |= text_field(
        ui,
        host,
        SettingId::NetJrapatBalance,
        &strings::get(keys::JP_BALANCE),
        "100000",
    );
    let mut book = host.jrapat_book();
    if !book.now.is_empty() {
        ui.text(strings::format(&strings::get(keys::JP_NOW), &[&book.now]));
    }
    if ui.button(strings::get(keys::JP_RESTART)) {
        book.now.clear();
        book.start.clear();
        host.save_jrapat_book(&book);
        changed = true;
    }
    ui.spacing();
    ui.separator();
    ui.text(strings::get(keys::JP_ACCOUNTS));
    ui.text_disabled(strings::get(keys::JP_ACCOUNTS_HINT));
    if book.accounts.is_empty() {
        ui.text_disabled(strings::get(keys::JP_ACCOUNTS_NONE));
    }
    let opening = host
        .settings()
        .get(SettingId::NetJrapatBalance)
        .as_text()
        .trim()
        .parse::<u64>()
        .unwrap_or(100_000);
    let mut edited = false;
    let mut deleted = None;
    for (number, account) in &mut book.accounts {
        let _id = ui.push_id(number.as_str());
        ui.text(strings::format(
            &strings::get(keys::JP_ACCOUNT_ROW),
            &[
                number,
                &account.balance.to_string(),
                &account.limit.to_string(),
                &account.bets.len().to_string(),
            ],
        ));
        ui.same_line();
        if ui.small_button(strings::get(keys::JP_CREDIT)) {
            account.balance += 10_000;
            account.limit = account.limit.max(account.balance);
            edited = true;
        }
        ui.same_line();
        if ui.small_button(strings::get(keys::JP_RESET)) {
            account.balance = opening;
            account.limit = opening;
            account.bets.clear();
            edited = true;
        }
        ui.same_line();
        if ui.small_button(strings::get(keys::JP_DELETE)) {
            deleted = Some(number.clone());
        }
    }
    if let Some(number) = deleted {
        book.accounts.remove(&number);
        edited = true;
    }
    if edited {
        host.save_jrapat_book(&book);
        changed = true;
    }
    ui.spacing();
    changed
}
