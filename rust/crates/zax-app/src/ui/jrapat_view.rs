//! Lot FNS-MODEM: the JRA-PAT tab. The race database the server's `jrapat` service answers
//! from, the virtual date its clock starts at, and the subscribers' accounts (kept in the
//! "book" file, which the service reads and writes at every call).

use imgui::{TableFlags, Ui};
use zax_fns_server::services::jrapat::accounts::{Account, Book};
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
    let opening = host
        .settings()
        .get(SettingId::NetJrapatBalance)
        .as_text()
        .trim()
        .parse::<u64>()
        .unwrap_or(100_000);
    let mut edited = if book.accounts.is_empty() {
        ui.text_disabled(strings::get(keys::JP_ACCOUNTS_NONE));
        false
    } else {
        draw_accounts(ui, &mut book, opening)
    };
    edited |= draw_new_account(ui, &mut book, opening);
    ui.spacing();
    ui.separator();
    edited |= draw_erase_all(ui, &mut book);
    if edited {
        host.save_jrapat_book(&book);
        changed = true;
    }
    ui.spacing();
    changed
}

/// What the page keeps from one frame to the next: the new account being typed, the account
/// whose deletion waits for its confirmation.
#[derive(Default)]
struct Form {
    number: String,
    password: String,
    birth: String,
    deleting: Option<String>,
}

thread_local! {
    static FORM: std::cell::RefCell<Form> = std::cell::RefCell::default();
}

/// `text` is `length` digits.
fn digits(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| b.is_ascii_digit())
}

/// One field of a cell; `text` takes the new value when its edit ends and `valid` accepts it.
fn cell(ui: &Ui, label: &str, text: &mut String, valid: impl Fn(&str) -> bool) -> bool {
    let mut draft = text.clone();
    let width = ui.push_item_width(-1.0);
    ui.input_text(label, &mut draft).build();
    drop(width);
    let value = draft.trim();
    if ui.is_item_deactivated_after_edit() && valid(value) && value != text.as_str() {
        value.clone_into(text);
        return true;
    }
    false
}

/// A number of yen as a field.
fn yen_cell(ui: &Ui, label: &str, yen: &mut u64) -> bool {
    let mut text = yen.to_string();
    if cell(ui, label, &mut text, |t| t.parse::<u64>().is_ok()) {
        *yen = text.parse().unwrap_or(*yen);
        return true;
    }
    false
}

/// Every account, each of its fields editable: password, birth date, balance, day limit.
fn draw_accounts(ui: &Ui, book: &mut Book, opening: u64) -> bool {
    let mut edited = false;
    let mut delete = None;
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_V | TableFlags::SIZING_STRETCH_PROP;
    if let Some(_table) = ui.begin_table_with_flags("##jrapat_accounts", 7, flags) {
        for key in [
            "jrapat.account.number",
            "jrapat.account.password",
            "jrapat.account.birth",
            "jrapat.account.balance",
            "jrapat.account.limit",
            "jrapat.account.bets",
        ] {
            ui.table_setup_column(strings::get(key));
        }
        ui.table_setup_column("##actions");
        ui.table_headers_row();
        for (number, account) in &mut book.accounts {
            let _id = ui.push_id(number.as_str());
            ui.table_next_row();
            ui.table_next_column();
            ui.text(number);
            ui.table_next_column();
            edited |= cell(ui, "##password", &mut account.password, |t| digits(t, 4));
            ui.table_next_column();
            edited |= cell(ui, "##birth", &mut account.birth, |t| {
                t.is_empty() || digits(t, 8)
            });
            ui.table_next_column();
            edited |= yen_cell(ui, "##balance", &mut account.balance);
            ui.table_next_column();
            edited |= yen_cell(ui, "##limit", &mut account.limit);
            ui.table_next_column();
            ui.text(account.bets.len().to_string());
            ui.table_next_column();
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
                delete = Some(number.clone());
            }
        }
    }
    ui.text_disabled(strings::get("jrapat.account.edit_hint"));
    let title = strings::get("jrapat.account.delete_title");
    if let Some(number) = delete {
        FORM.with_borrow_mut(|form| form.deleting = Some(number));
        ui.open_popup(&title);
    }
    ui.modal_popup_config(&title)
        .always_auto_resize(true)
        .build(|| {
            let deleting = FORM
                .with_borrow(|form| form.deleting.clone())
                .unwrap_or_default();
            ui.text(strings::format(
                &strings::get("jrapat.account.delete_warning"),
                &[&deleting],
            ));
            ui.spacing();
            if ui.button(strings::get(keys::JP_DELETE)) {
                book.accounts.remove(&deleting);
                book.lines.retain(|_, subscriber| *subscriber != deleting);
                edited = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button(strings::get("jrapat.cancel")) {
                ui.close_current_popup();
            }
        });
    edited
}

/// A new account: its subscriber number, password and birth date, with the opening balance.
fn draw_new_account(ui: &Ui, book: &mut Book, opening: u64) -> bool {
    ui.spacing();
    ui.text(strings::get("jrapat.account.new"));
    FORM.with_borrow_mut(|form| {
        let width = ui.push_item_width(ui.text_line_height() * 6.0);
        ui.input_text(strings::get("jrapat.account.number"), &mut form.number)
            .hint("12345678")
            .build();
        ui.same_line();
        ui.input_text(strings::get("jrapat.account.password"), &mut form.password)
            .hint("1234")
            .build();
        ui.same_line();
        ui.input_text(strings::get("jrapat.account.birth"), &mut form.birth)
            .hint("19700101")
            .build();
        drop(width);
        let (number, password, birth) = (
            form.number.trim().to_owned(),
            form.password.trim().to_owned(),
            form.birth.trim().to_owned(),
        );
        let valid = digits(&number, 8)
            && digits(&password, 4)
            && (birth.is_empty() || digits(&birth, 8))
            && !book.accounts.contains_key(&number);
        ui.same_line();
        let _disabled = ui.begin_disabled(!valid);
        if ui.button(strings::get("jrapat.account.add")) {
            book.accounts
                .insert(number, Account::new(&password, &birth, opening));
            *form = Form::default();
            return true;
        }
        false
    })
}

/// Erases everything the service keeps (accounts, bets, lines, the clock), after a warning.
fn draw_erase_all(ui: &Ui, book: &mut Book) -> bool {
    let title = strings::get("jrapat.erase_title");
    if ui.button(strings::get("jrapat.erase")) {
        ui.open_popup(&title);
    }
    let mut erased = false;
    ui.modal_popup_config(&title)
        .always_auto_resize(true)
        .build(|| {
            ui.text_colored([1.0, 0.6, 0.4, 1.0], strings::get("jrapat.erase_warning"));
            ui.spacing();
            if ui.button(strings::get("jrapat.erase_confirm")) {
                *book = Book::default();
                erased = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button(strings::get("jrapat.cancel")) {
                ui.close_current_popup();
            }
        });
    erased
}
