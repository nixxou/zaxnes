//! The Super Mario Club service: the far end of Nintendo's Famicom Network System service for
//! retailers and publishers (release calendars, sales data, reviews). A Rust port of
//! `ThroatyMumbo`'s `SMC-Server` (MIT, reverse-engineered from the cartridge's own code): the frame
//! codec of `frame.py`, the replies of `server.py`, the service of `site_page.py` and its
//! `site/` data, which is invented (see `smc-site/LICENSE-SMC-Server.txt`). The card-side
//! checkers of the original are not ported: the tests compare this port's replies with the
//! original's, byte for byte.
//!
//! A session: the card logs in ("0001"), the server answers "0002" with a message; the card
//! sends its member number and PIN digits ("0004"), the server answers "0005" with the menu;
//! then each "13" request asks for a page, by menu code or by a choice on the page shown.

use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;

mod halfwidth;
pub mod live;
pub mod text;

use super::{Reply, Service, Session};
use text::{MenuEntry, END, EOT, ETX};

// ---- the frame codec (frame.py) -------------------------------------------------------------

const REPLY_DATA_LEN: usize = 35;
const BLOCK_DATA_MAX: usize = 252 - 10 - 3;

/// `$F058`: the card's checksum.
#[must_use]
pub fn checksum(payload: &[u8]) -> [u8; 2] {
    let (mut a, mut x, mut c) = (0u8, 0u8, 0u8);
    for &b in payload {
        let (sum, carry) = a.overflowing_add(b);
        a = sum;
        c = u8::from(carry);
        if carry {
            x = x.wrapping_add(1);
        }
    }
    let t = (u16::from(a) << 1) | u16::from(c);
    let c2 = u8::from(t & 0x100 != 0);
    let saved = t.to_le_bytes()[0];
    [((x << 1) | c2) | 0x80, (saved >> 1) | 0x80]
}

fn header(data_len: usize, cont: u8, seq: u8) -> Vec<u8> {
    let mut out = format!("10{data_len:03}000").into_bytes();
    out.extend_from_slice(&[cont, seq]);
    out
}

/// `build_reply`: one block, `pad` filling the data to 35 bytes (`None`: unpadded).
fn reply_block(data: &[u8], cont: u8, seq: u8, pad: Option<u8>) -> Vec<u8> {
    let mut data = data.to_vec();
    if let Some(pad) = pad {
        if data.len() < REPLY_DATA_LEN {
            data.resize(REPLY_DATA_LEN, pad);
        }
    }
    let mut payload = header(data.len(), cont, seq);
    payload.extend_from_slice(&data);
    let check = checksum(&payload);
    payload.extend_from_slice(&check);
    payload.push(ETX);
    payload
}

/// `build_blocks`: a message cut in blocks of at most 239 data bytes, continuation codes
/// `4` (alone), `1` (first), `2` (middle), `3` (last), sequence digits from `0`.
fn blocks(data: &[u8]) -> Vec<Vec<u8>> {
    let chunks: Vec<&[u8]> = if data.is_empty() {
        vec![&[]]
    } else {
        data.chunks(BLOCK_DATA_MAX).collect()
    };
    let count = chunks.len();
    let mut seq = b'0';
    chunks
        .into_iter()
        .enumerate()
        .map(|(i, chunk)| {
            let last = i + 1 == count;
            let code = match (i == 0, last) {
                (true, true) => b'4',
                (true, false) => b'1',
                (false, true) => b'3',
                (false, false) => b'2',
            };
            let block = reply_block(chunk, code, seq, None);
            seq = if seq == b'9' { b'0' } else { seq + 1 };
            block
        })
        .collect()
}

/// Splits the card's byte stream into frames: `<payload> <ck1> <ck2>`, then `$03` or `$0D` or
/// both; leading line noise is skipped (`server.Framer`).
#[derive(Default)]
struct Framer {
    buffer: Vec<u8>,
}

impl Framer {
    fn feed(&mut self, chunk: &[u8]) -> Vec<Vec<u8>> {
        self.buffer.extend_from_slice(chunk);
        let mut frames = Vec::new();
        while let Some(end) = self.buffer.iter().position(|&b| b == ETX || b == 0x0D) {
            let candidate: Vec<u8> = self.buffer.drain(..=end).collect();
            let candidate = &candidate[..candidate.len() - 1];
            let body = candidate.strip_suffix(&[ETX]).unwrap_or(candidate);
            if body.len() < 3 {
                continue;
            }
            let found = (0..=body.len() - 2).find_map(|start| {
                let (payload, check) = body[start..].split_at(body.len() - 2 - start);
                (!payload.is_empty() && checksum(payload) == check).then(|| payload.to_vec())
            });
            if let Some(payload) = found {
                frames.push(payload);
            }
        }
        frames
    }
}

// ---- the site (site_page.py) ----------------------------------------------------------------

const B0_MENU: u8 = 0x81;
const B0_PARENT: u8 = 0x82;
const B1_FORM: u8 = 0x91;
const B1_LEAF: u8 = 0x80;
const COL: u8 = 4;
const LIST_COL: u8 = 4;
const TEXT_COL: u8 = 2;
const TEXT_WIDTH: u8 = 27;
const PROSE_COL: u8 = TEXT_COL + 1;
const VALUE_COL: u8 = TEXT_COL + 10;
const VALUE_CELLS: usize = 29 - VALUE_COL as usize;
const ROW_TITLE: u8 = 3;
const DIAMOND: &str = "\u{25C6}";
const DIA_COL_L: u8 = 4;
const DIA_COL_R: u8 = 28;
const TITLE_COL: u8 = DIA_COL_L + 2;
const TITLE_CELLS: usize = (DIA_COL_R - TITLE_COL) as usize;
const ROW_FIRST: u8 = 6;
const ROW_HINT: u8 = 26;
const LINE_STEP: u8 = 2;
const ROW_LAST: u8 = ROW_HINT + LINE_STEP - 1;
const MAX_LIST: usize = 9;
const WIDTH: usize = 25;
const LABEL_CELLS: usize = 29 - LIST_COL as usize + 1;
const DATE_CELLS: usize = 5;
const TOP_MARK: &str = "\u{270C}";

type Res<T> = Result<T, String>;

fn s(value: &Value, key: &str) -> String {
    match value.get(key) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// A JSON object's members in the order of the file (Python's `dict` keeps it, and a stable
/// sort of the games depends on it).
fn ordered(text: &str) -> Res<Vec<(String, Value)>> {
    use serde::de::{Deserializer, MapAccess, Visitor};
    struct Ordered;
    impl<'de> Visitor<'de> for Ordered {
        type Value = Vec<(String, Value)>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some(entry) = map.next_entry::<String, Value>()? {
                out.push(entry);
            }
            Ok(out)
        }
    }
    let mut deserializer = serde_json::Deserializer::from_str(text);
    deserializer
        .deserialize_map(Ordered)
        .map_err(|e| e.to_string())
}

/// The service's data, as the JSON files of `smc-site` hold it.
pub struct Site {
    config: Value,
    games: Vec<(String, Value)>,
    nodes: HashMap<String, Value>,
    menu_entries: Vec<MenuEntry>,
    menu_codes: HashMap<String, String>,
    menu_content: Option<Vec<u8>>,
    title_palette: u8,
    title_emphasis: bool,
    hit_palette: u8,
    action: u8,
    cursor_lists: bool,
}

/// The files of the built-in site.
const SITE_FILES: &[(&str, &str)] = &include!("site_files.rs");

impl Site {
    /// The site this crate carries.
    ///
    /// # Errors
    ///
    /// A file of it that does not load (a bug of the crate).
    pub fn built_in() -> Res<Self> {
        Self::from_files(Self::built_in_files().into_iter())
    }

    /// The files of the built-in site, by name (`site.json`, `pages/cal/full.json`...).
    #[must_use]
    pub fn built_in_files() -> Vec<(String, String)> {
        SITE_FILES
            .iter()
            .map(|(n, t)| ((*n).to_owned(), (*t).to_owned()))
            .collect()
    }

    /// A site from a base's files with others laid over them (the same name replaces).
    ///
    /// # Errors
    ///
    /// A file missing or not JSON.
    pub fn layered(base: Vec<(String, String)>, over: Vec<(String, String)>) -> Res<Self> {
        let mut files: HashMap<String, String> = base.into_iter().collect();
        files.extend(over);
        Self::from_files(files.into_iter())
    }

    /// Renders every page, as a session would: an error names the first that cannot be
    /// drawn (a title too long, a character the font lacks...).
    ///
    /// # Errors
    ///
    /// The first page that does not render.
    pub fn check_pages(self) -> Res<Self> {
        let site = std::sync::Arc::new(self);
        let session = SmcSession {
            site: std::sync::Arc::clone(&site),
            framer: Framer::default(),
            nav: Navigation::default(),
        };
        let mut ids: Vec<&String> = site.nodes.keys().collect();
        ids.sort();
        for id in ids {
            session
                .render(id, None, None)
                .map_err(|e| format!("page {id}: {e}"))?;
        }
        drop(session);
        std::sync::Arc::try_unwrap(site).map_err(|_| "the site is shared".to_owned())
    }

    /// A site from a folder laid out like `smc-site` (`site.json`, `games.json`,
    /// `publishers.json`, `stores.json`, `pages/**/*.json`).
    ///
    /// # Errors
    ///
    /// A file missing or not JSON.
    pub fn from_folder(folder: &std::path::Path) -> Res<Self> {
        Self::from_files(Self::folder_files(folder)?.into_iter())
    }

    /// The JSON files of a folder laid out like `smc-site`, by name.
    ///
    /// # Errors
    ///
    /// A file that cannot be read.
    pub fn folder_files(folder: &std::path::Path) -> Res<Vec<(String, String)>> {
        let mut files = Vec::new();
        let mut stack = vec![folder.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "json") {
                    let relative = path
                        .strip_prefix(folder)
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .replace('\\', "/");
                    let text = std::fs::read_to_string(&path)
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    files.push((relative, text));
                }
            }
        }
        Ok(files)
    }

    fn from_files(files: impl Iterator<Item = (String, String)>) -> Res<Self> {
        let files: HashMap<String, String> = files.collect();
        let get = |name: &str| {
            files
                .get(name)
                .ok_or_else(|| format!("the site has no {name}"))
        };
        let parse = |name: &str| -> Res<Value> {
            serde_json::from_str(get(name)?).map_err(|e| format!("{name}: {e}"))
        };
        let site = parse("site.json")?;
        let games = ordered(get("games.json")?)?;
        let publishers = ordered(get("publishers.json")?)?;
        let stores = ordered(get("stores.json")?)?;
        let options = site.get("options").cloned().unwrap_or(Value::Null);
        let number =
            |key: &str, default: u64| options.get(key).and_then(Value::as_u64).unwrap_or(default);
        let action = u8::from_str_radix(
            options
                .get("action_byte")
                .and_then(Value::as_str)
                .unwrap_or("83"),
            16,
        )
        .map_err(|e| e.to_string())?;
        let mut this = Self {
            menu_entries: Vec::new(),
            menu_codes: HashMap::new(),
            menu_content: None,
            title_palette: u8::try_from(number("title_palette", 3)).unwrap_or(3),
            title_emphasis: options
                .get("title_emphasis")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            hit_palette: u8::try_from(number("hit_palette", 2)).unwrap_or(2),
            action,
            cursor_lists: options
                .get("list_style")
                .and_then(Value::as_str)
                .unwrap_or("cursor")
                == "cursor",
            nodes: HashMap::new(),
            games,
            config: site,
        };
        for entry in this.config["menu"].as_array().cloned().unwrap_or_default() {
            let mut name = s(&entry, "name").into_bytes();
            if name.len() > 16 {
                return Err(format!("menu name {name:?} is over 16 bytes"));
            }
            name.resize(16, b' ');
            let mut items = Vec::new();
            for line in entry["lines"].as_array().cloned().unwrap_or_default() {
                items.push(text::submenu_record(&s(&line, "code"), &s(&line, "title"))?);
                this.menu_codes.insert(s(&line, "code"), s(&line, "goto"));
            }
            this.menu_entries.push(MenuEntry { name, items });
        }
        let mut nodes: Vec<(String, Value)> = files
            .iter()
            .filter_map(|(name, text)| {
                let id = name.strip_prefix("pages/")?.strip_suffix(".json")?;
                Some((id.to_owned(), text.clone()))
            })
            .map(|(id, text)| {
                serde_json::from_str(&text)
                    .map(|v| (id.clone(), v))
                    .map_err(|e| format!("{id}: {e}"))
            })
            .collect::<Res<_>>()?;
        nodes.sort_by(|a, b| a.0.cmp(&b.0));
        this.expand(nodes, &publishers, &stores)?;
        if options.get("today_first").and_then(Value::as_bool) == Some(true) {
            let id = options
                .get("today_node")
                .and_then(Value::as_str)
                .unwrap_or("");
            let mut today = this.nodes.get(id).cloned().ok_or("no today node")?;
            today["back"] = Value::from("menu");
            this.menu_content = Some(this.render_prose(&today)?);
        }
        Ok(this)
    }

    fn game_sort(game: &Value) -> (i64, i64) {
        // Lot SMC-LIVE: the live site's games carry their date as one number (years apart).
        if let Some(order) = game.get("order").and_then(Value::as_i64) {
            return (order, 0);
        }
        let day = s(game, "day");
        let day = if day.is_empty() {
            "TBD".to_owned()
        } else {
            day
        };
        let month = s(game, "month").parse().unwrap_or(0);
        let late = match day.as_str() {
            "MID" => 40,
            "LATE" => 50,
            "TBD" => 60,
            _ => 70,
        };
        (month, day.parse().unwrap_or(late))
    }

    fn game_label(id: &str, game: &Value) -> Res<Vec<u8>> {
        let day = s(game, "day");
        let day = if day.is_empty() {
            "TBD".to_owned()
        } else {
            day
        };
        let month = s(game, "month");
        let date = if day.chars().all(|c| c.is_ascii_digit()) && !day.is_empty() {
            format!("{month}/{day:>2}")
        } else {
            format!("{month}/{day}")
        };
        if date.len() > DATE_CELLS {
            return Err(format!("{id}: date {date:?} is too long"));
        }
        let mark = if game.get("top").and_then(Value::as_bool) == Some(true) {
            TOP_MARK
        } else {
            " "
        };
        let head = text::halfwidth(&format!("{date:>DATE_CELLS$}{mark}"), false)?;
        let hw_name = s(game, "hw");
        let hw = match text::hardware(&hw_name) {
            Some(pair) => pair,
            None => text::halfwidth(&hw_name, false)?,
        };
        let short = game
            .get("short")
            .and_then(Value::as_str)
            .map_or_else(|| s(game, "title"), str::to_owned);
        let tail = text::halfwidth(&format!(" {short}"), false)?;
        if text::cells(&head) + text::cells(&hw) + text::cells(&tail) > LABEL_CELLS {
            return Err(format!("{id}: {short:?} is over the row"));
        }
        Ok([head, hw, tail].concat())
    }

    fn matches(game: &Value, key: &str, value: &Value) -> bool {
        if key == "month_from" {
            let want = match value {
                Value::Number(n) => n.as_i64().unwrap_or(0),
                other => other.as_str().and_then(|t| t.parse().ok()).unwrap_or(0),
            };
            return s(game, "month").parse::<i64>().unwrap_or(0) >= want;
        }
        game.get(key) == Some(value)
    }

    fn query_items(
        &self,
        query: &Value,
        back_catalog: bool,
        goto: &str,
        newest_first: bool,
    ) -> Res<Vec<Value>> {
        let query = query.as_object().cloned().unwrap_or_default();
        let mut got: Vec<&(String, Value)> = self
            .games
            .iter()
            .filter(|(_, g)| {
                (back_catalog || g.get("db_only").and_then(Value::as_bool) != Some(true))
                    && query
                        .iter()
                        .filter(|(k, _)| k.as_str() != "db")
                        .all(|(k, v)| Self::matches(g, k, v))
            })
            .collect();
        if newest_first {
            got.sort_by(|a, b| Self::game_sort(&b.1).cmp(&Self::game_sort(&a.1)));
        } else {
            got.sort_by_key(|p| Self::game_sort(&p.1));
        }
        got.into_iter()
            .map(|(id, g)| {
                let label = Self::game_label(id, g)?;
                Ok(serde_json::json!({
                    "label_bytes": label,
                    "text": s(g, "title"),
                    "goto": goto.replace("{gid}", id),
                    "hit": g.get("top").and_then(Value::as_bool) == Some(true),
                }))
            })
            .collect()
    }

    fn expand(
        &mut self,
        nodes: Vec<(String, Value)>,
        publishers: &[(String, Value)],
        stores: &[(String, Value)],
    ) -> Res<()> {
        for (id, mut node) in nodes {
            match node["type"].as_str().unwrap_or("") {
                "list" => {
                    if let Some(query) = node.get("query").cloned() {
                        let goto = node
                            .get("goto")
                            .and_then(Value::as_str)
                            .unwrap_or("game/{gid}")
                            .to_owned();
                        let newest =
                            node.get("newest_first").and_then(Value::as_bool) == Some(true);
                        node["items"] =
                            Value::Array(self.query_items(&query, false, &goto, newest)?);
                    }
                    if node["items"].as_array().is_none_or(Vec::is_empty) {
                        node["items"] = serde_json::json!([
                            {"label": "Nothing listed yet", "goto": id, "sibling": true}
                        ]);
                    }
                    self.nodes.insert(id, node);
                }
                "quest-num" => {
                    self.nodes.insert(format!("{id}@entry"), node.clone());
                    self.nodes.insert(id, node);
                }
                "quest-choice" => {
                    self.nodes.insert(format!("{id}@entry"), node.clone());
                    self.nodes.insert(format!("{id}@confirm"), node.clone());
                    self.nodes.insert(id, node);
                }
                _ => {
                    self.nodes.insert(id, node);
                }
            }
        }
        for (id, game) in &self.games {
            self.nodes
                .entry(format!("game/{id}"))
                .or_insert_with(|| serde_json::json!({"type": "detail", "game": id}));
            if let Some(rating) = game.get("rating") {
                let body: Vec<String> = rating["scores"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|pair| format!("{:<12}{}", value_text(&pair[0]), value_text(&pair[1])))
                    .collect();
                let body = format!(
                    "Member ratings of a top pick.\n\n{}\n\nFrom {} member replies.",
                    body.join("\n"),
                    value_text(&rating["replies"])
                );
                self.nodes.entry(format!("vr/rating/{id}")).or_insert_with(|| {
                    serde_json::json!({"type": "prose", "title": s(game, "title"), "back": "parent", "body": body})
                });
            }
        }
        for (id, publisher) in publishers {
            self.nodes.entry(format!("members/pub/{id}")).or_insert_with(|| {
                serde_json::json!({"type": "prose", "title": s(publisher, "name"), "back": "parent", "body": s(publisher, "body")})
            });
        }
        for (id, store) in stores {
            self.nodes.entry(format!("retail/store/{id}")).or_insert_with(|| {
                serde_json::json!({
                    "type": "record", "title": s(store, "name"), "back": "parent",
                    "fields": store["fields"], "panes": store.get("panes").cloned().unwrap_or(Value::Array(vec![])),
                })
            });
        }
        Ok(())
    }

    // ---- rendering ----

    #[allow(clippy::unused_self)] // the line of `site_page._line`, a method like its peers
    fn line_bytes(
        &self,
        body: &[u8],
        row: u8,
        col: u8,
        cond: u8,
        palette: u8,
        emph: bool,
    ) -> Res<Vec<u8>> {
        let style = text::STYLE_PLAIN
            | text::style_palette(palette)
            | if emph { text::STYLE_EMPHASIS } else { 0 };
        let cells = text::cells(body);
        let width = u8::try_from(cells + 1).map_err(|_| "a line too long")?;
        if usize::from(col) + usize::from(width) > 32 {
            return Err(format!("{cells} cells at column {col} run off the screen"));
        }
        if row + LINE_STEP - 1 > ROW_LAST {
            return Err(format!("row {row} runs off the bottom"));
        }
        text::text_token(body, col, row, width, cond, style)
    }

    fn line(
        &self,
        body: &str,
        row: u8,
        col: u8,
        cond: u8,
        palette: u8,
        emph: bool,
    ) -> Res<Vec<u8>> {
        self.line_bytes(&text::halfwidth(body, true)?, row, col, cond, palette, emph)
    }

    fn wrap_lines(text_in: &str, width: usize) -> Res<Vec<Vec<u8>>> {
        let body = text::wrapped(text_in, width, false)?;
        Ok(body
            .split_by_newrow()
            .into_iter()
            .filter(|line| !line.is_empty())
            .map(|line| [line, END.to_vec()].concat())
            .collect())
    }

    fn title(&self, node: &Value, cond: u8) -> Res<Vec<u8>> {
        let title = s(node, "title");
        if text::text_cells(&title)? > TITLE_CELLS {
            return Err(format!("title {title:?} is too long"));
        }
        Ok([
            self.line(DIAMOND, ROW_TITLE, DIA_COL_L, cond, 0, false)?,
            self.line(
                &title,
                ROW_TITLE,
                TITLE_COL,
                cond,
                self.title_palette,
                self.title_emphasis,
            )?,
            self.line(DIAMOND, ROW_TITLE, DIA_COL_R, cond, 0, false)?,
        ]
        .concat())
    }

    fn b0(node: &Value) -> u8 {
        if node.get("back").and_then(Value::as_str).unwrap_or("parent") == "menu" {
            B0_MENU
        } else {
            B0_PARENT
        }
    }

    fn buttons(&self, labels: &[&str], row: u8) -> Res<Vec<u8>> {
        let mut col = COL;
        let mut alternatives = Vec::new();
        for label in labels {
            alternatives.push(self.line(&format!("[{label}]"), row, col, 1, 0, false)?);
            col += u8::try_from(label.len()).unwrap_or(0) + 3;
        }
        Ok(text::option_group(&alternatives, 1))
    }

    fn page(&self, node: &Value, tokens: &[u8], interactive: bool) -> Vec<u8> {
        if interactive {
            text::build_content(tokens, Self::b0(node), B1_FORM, &[self.action])
        } else {
            text::build_content(tokens, Self::b0(node), B1_LEAF, &[])
        }
    }

    fn item_label(item: &Value) -> Res<Vec<u8>> {
        if let Some(bytes) = item.get("label_bytes").and_then(Value::as_array) {
            return Ok(bytes
                .iter()
                .filter_map(Value::as_u64)
                .filter_map(|b| u8::try_from(b).ok())
                .collect());
        }
        text::halfwidth(&s(item, "label"), false)
    }

    fn render_list(&self, node: &Value) -> Res<Vec<u8>> {
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        let mut rows = Vec::new();
        for (i, item) in node["items"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            let pane = u8::try_from(i / MAX_LIST + 1).unwrap_or(31);
            let row = ROW_FIRST + u8::try_from(i % MAX_LIST).unwrap_or(0) * LINE_STEP;
            let label = text::clip(&Self::item_label(item)?, LABEL_CELLS, true);
            let palette = if item.get("hit").and_then(Value::as_bool) == Some(true) {
                self.hit_palette
            } else {
                0
            };
            rows.push(self.line_bytes(&label, row, LIST_COL, text::pane(pane), palette, false)?);
        }
        if self.cursor_lists {
            tokens.extend(text::group(&rows.concat(), 0x90));
        } else {
            let alternatives: Vec<Vec<u8>> = rows;
            tokens.extend(text::option_group(&alternatives, 1));
        }
        Ok(self.page(node, &tokens, true))
    }

    fn render_record(&self, node: &Value) -> Res<Vec<u8>> {
        let panes = node
            .get("panes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let total = 1 + panes.len();
        let cond1 = if total > 1 { text::pane(1) } else { 1 };
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        let mut y = ROW_FIRST;
        for field in node["fields"].as_array().cloned().unwrap_or_default() {
            tokens.extend(self.line(&value_text(&field[0]), y, TEXT_COL, cond1, 0, false)?);
            let mut lines = Self::wrap_lines(&value_text(&field[1]), VALUE_CELLS)?;
            if lines.is_empty() {
                lines.push(text::halfwidth("", true)?);
            }
            for line in lines {
                tokens.extend(self.line_bytes(&line, y, VALUE_COL, cond1, 0, false)?);
                y += LINE_STEP;
            }
        }
        for (n, pane) in (2u8..).zip(panes.iter()) {
            tokens.extend(self.line(
                &s(pane, "head"),
                ROW_FIRST,
                TEXT_COL,
                text::pane(n),
                0,
                false,
            )?);
            let mut y2 = ROW_FIRST + LINE_STEP;
            for line in Self::wrap_lines(&s(pane, "body"), usize::from(TEXT_WIDTH - 1))? {
                tokens.extend(self.line_bytes(&line, y2, TEXT_COL, text::pane(n), 0, false)?);
                y2 += LINE_STEP;
            }
        }
        for n in 1..=total {
            let cond = if total > 1 {
                text::pane(u8::try_from(n).unwrap_or(1))
            } else {
                1
            };
            tokens.extend(self.line(
                &format!("{n}/{total}"),
                ROW_HINT,
                TEXT_COL,
                cond,
                0,
                false,
            )?);
        }
        Ok(self.page(node, &tokens, false))
    }

    fn render_detail(&self, node: &Value) -> Res<Vec<u8>> {
        let id = s(node, "game");
        let game = &self
            .games
            .iter()
            .find(|(g, _)| *g == id)
            .ok_or_else(|| format!("no game {id}"))?
            .1;
        let day = {
            let d = s(game, "day");
            if d.is_empty() {
                "TBD".to_owned()
            } else {
                d
            }
        };
        let or = |key: &str, default: String| game.get(key).map_or(default, value_text);
        let fields = [
            ("Publisher:", s(game, "publisher")),
            ("Hardware:", or("spec", s(game, "hw"))),
            (
                "Released:",
                or("released", format!("{}.{day} '91", s(game, "month"))),
            ),
            ("Price:", or("price", "TBD".to_owned())),
            ("Genre:", or("genre_name", s(game, "genre"))),
            ("Continue:", or("cont", "None".to_owned())),
            ("Notes:", or("notes", String::new())),
        ];
        let record = serde_json::json!({
            "type": "record",
            "title": s(game, "title"),
            "back": node.get("back").cloned().unwrap_or(Value::from("parent")),
            "fields": fields.iter().filter(|(_, b)| !b.is_empty()).map(|(a, b)| vec![*a, b.as_str()]).collect::<Vec<_>>(),
            "panes": game.get("extra_panes").cloned().unwrap_or(Value::Array(vec![])),
        });
        self.render_record(&record)
    }

    fn render_prose(&self, node: &Value) -> Res<Vec<u8>> {
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        tokens.extend(text::para_token(
            &s(node, "body"),
            PROSE_COL,
            ROW_FIRST,
            TEXT_WIDTH - 2,
            ROW_HINT - ROW_FIRST,
            text::STYLE_PLAIN,
        )?);
        Ok(self.page(node, &tokens, false))
    }

    fn render_question(&self, node: &Value) -> Res<Vec<u8>> {
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        let mut y = ROW_FIRST;
        for line in Self::wrap_lines(&s(node, "question"), WIDTH - 1)? {
            tokens.extend(self.line_bytes(&line, y, COL, 1, 0, false)?);
            y += LINE_STEP;
        }
        tokens.extend(self.buttons(&["Next"], ROW_HINT)?);
        Ok(self.page(node, &tokens, true))
    }

    fn render_quest_entry(&self, node: &Value, values: Option<&[String]>) -> Res<Vec<u8>> {
        let digits = u8::try_from(node["digits"].as_u64().unwrap_or(1)).unwrap_or(1);
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        for (i, label) in node["items"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            let row = ROW_FIRST + u8::try_from(i).unwrap_or(0) * LINE_STEP;
            tokens.extend(self.line(
                &format!("{}. {}", i + 1, value_text(label)),
                row,
                COL,
                1,
                0,
                false,
            )?);
            let value = values.and_then(|v| v.get(i)).map(|v| ascii_replace(v));
            tokens.extend(text::number_token(
                digits,
                28 - digits,
                row,
                text::STYLE_PLAIN,
                value.as_deref(),
            ));
        }
        tokens.extend(self.buttons(&["OK", "Fix", "Quit"], ROW_HINT)?);
        Ok(self.page(node, &tokens, true))
    }

    fn render_choice_entry(&self, node: &Value) -> Res<Vec<u8>> {
        let items: Vec<Value> = node["answers"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(i, a)| serde_json::json!({"label": format!("{}. {}", i + 1, value_text(a)), "goto": null}))
            .collect();
        let list = serde_json::json!({
            "title": node["title"],
            "back": node.get("back").cloned().unwrap_or(Value::from("parent")),
            "items": items,
        });
        self.render_list(&list)
    }

    fn render_confirm(&self, node: &Value, answer: &str) -> Res<Vec<u8>> {
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        let mut y = ROW_FIRST;
        for part in s(node, "text").split('\n') {
            for line in Self::wrap_lines(&part.replace("{answer}", answer), WIDTH - 1)? {
                tokens.extend(self.line_bytes(&line, y, COL, 1, 0, false)?);
                y += LINE_STEP;
            }
        }
        tokens.extend(self.buttons(&["OK", "Fix", "Quit"], ROW_HINT)?);
        Ok(self.page(node, &tokens, true))
    }

    fn render_search(&self, node: &Value) -> Res<Vec<u8>> {
        let mut tokens = self.title(node, text::PANE_ALWAYS)?;
        tokens.extend(self.line("Type a title. The . key", ROW_FIRST, COL, 1, 0, false)?);
        tokens.extend(self.line(
            "opens the keyboard.",
            ROW_FIRST + LINE_STEP,
            COL,
            1,
            0,
            false,
        )?);
        tokens.extend(self.line("Name:", 12, 3, 1, 0, false)?);
        let width =
            u8::try_from(node.get("width").and_then(Value::as_u64).unwrap_or(12)).unwrap_or(12);
        tokens.extend(text::input_token(width, 10, 12, text::STYLE_PLAIN));
        tokens.extend(self.buttons(&["Search", "All"], ROW_HINT)?);
        Ok(self.page(node, &tokens, true))
    }
}

fn value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Python's `str.encode("ascii", "replace")`.
fn ascii_replace(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| {
            if c.is_ascii() {
                u8::try_from(u32::from(c)).unwrap_or(b'?')
            } else {
                b'?'
            }
        })
        .collect()
}

trait SplitNewrow {
    fn split_by_newrow(&self) -> Vec<Vec<u8>>;
}

impl SplitNewrow for Vec<u8> {
    fn split_by_newrow(&self) -> Vec<Vec<u8>> {
        let mut out = vec![Vec::new()];
        let mut i = 0;
        while i < self.len() {
            if self[i..].starts_with(&text::NEWROW) {
                out.push(Vec::new());
                i += 2;
            } else {
                if let Some(last) = out.last_mut() {
                    last.push(self[i]);
                }
                i += 1;
            }
        }
        out
    }
}

/// Where a session is in the site (`SESSION_STATE`).
#[derive(Default)]
struct Navigation {
    node: Option<String>,
    stack: Vec<Option<String>>,
    results: Option<(String, Value)>,
}

/// One call to Super Mario Club.
pub struct SmcSession {
    site: std::sync::Arc<Site>,
    framer: Framer,
    nav: Navigation,
}

impl SmcSession {
    fn node(&self, id: &str) -> Res<Value> {
        if let Some((rid, node)) = &self.nav.results {
            if rid == id {
                return Ok(node.clone());
            }
        }
        self.site
            .nodes
            .get(id)
            .cloned()
            .ok_or_else(|| format!("no node {id}"))
    }

    fn render(&self, id: &str, values: Option<&[String]>, answer: Option<&str>) -> Res<Vec<u8>> {
        let node = self.node(id)?;
        let site = &self.site;
        match node["type"].as_str().unwrap_or("") {
            "quest-num" if id.ends_with("@entry") => site.render_quest_entry(&node, values),
            "quest-choice" if id.ends_with("@entry") => site.render_choice_entry(&node),
            "quest-choice" if id.ends_with("@confirm") => {
                site.render_confirm(&node, answer.unwrap_or("?"))
            }
            "quest-num" | "quest-choice" => site.render_question(&node),
            "list" => site.render_list(&node),
            "record" => site.render_record(&node),
            "detail" => site.render_detail(&node),
            "prose" => site.render_prose(&node),
            "search" => site.render_search(&node),
            other => Err(format!("a {other} page")),
        }
    }

    fn serve(&mut self, id: &str) -> Res<Vec<u8>> {
        self.nav.node = Some(id.to_owned());
        self.render(id, None, None)
    }

    fn push(&mut self, id: &str) {
        self.nav.stack.push(self.nav.node.clone());
        let _ = id;
    }

    fn pop(&mut self, n: usize) -> Res<Vec<u8>> {
        for _ in 0..n {
            if let Some(previous) = self.nav.stack.pop() {
                self.nav.node = previous;
            }
        }
        let id = self
            .nav
            .node
            .clone()
            .unwrap_or_else(|| s(&self.site.config, "preview"));
        self.serve(&id)
    }

    fn pick(&self, pay: &[u8]) -> Res<i64> {
        if self.site.cursor_lists {
            if pay.len() < 3 {
                return Err(format!("a cursor list submit is 3+ bytes, got {pay:?}"));
            }
            Ok(i64::from(pay[pay.len() - 2] & 15) * 10 + i64::from(pay[pay.len() - 1] & 15) - 1)
        } else {
            Ok(i64::from(pay.last().copied().unwrap_or(0) & 15) - 1)
        }
    }

    #[allow(clippy::too_many_lines)] // one arm a kind of page, as `site_page._submit`
    fn submit(&mut self, pay: &[u8]) -> Res<Vec<u8>> {
        let id = self.nav.node.clone().unwrap_or_default();
        let node = self.node(&id)?;
        let want = i64::from(pay.last().copied().unwrap_or(0)) - 48;
        match node["type"].as_str().unwrap_or("") {
            "list" => {
                let items = node["items"].as_array().cloned().unwrap_or_default();
                let index = self.pick(pay)?;
                let item = usize::try_from(index)
                    .ok()
                    .and_then(|i| items.get(i))
                    .ok_or_else(|| format!("selection {pay:?} out of range on {id}"))?;
                let target = s(item, "goto");
                if item.get("sibling").and_then(Value::as_bool) != Some(true) {
                    self.push(&target);
                }
                self.serve(&target)
            }
            "search" => {
                let text_in = String::from_utf8_lossy(&pay[1..pay.len().saturating_sub(1).max(1)])
                    .trim()
                    .to_owned();
                let query = node
                    .get("query")
                    .cloned()
                    .unwrap_or(Value::Object(serde_json::Map::new()));
                let mut matches = self.site.query_items(&query, true, "game/{gid}", false)?;
                if want == 1 && !text_in.is_empty() {
                    let upper = text_in.to_uppercase();
                    matches.retain(|m| s(m, "text").to_uppercase().contains(&upper));
                }
                let title = node
                    .get("results_title")
                    .cloned()
                    .unwrap_or_else(|| node["title"].clone());
                if matches.is_empty() {
                    matches.push(
                        serde_json::json!({"label": "Nothing found", "goto": id, "sibling": true}),
                    );
                }
                let list = serde_json::json!({"type": "list", "title": title, "back": "parent", "items": matches});
                self.nav.results = Some(("@results".to_owned(), list));
                self.push("@results");
                self.serve("@results")
            }
            "quest-num" => {
                if !id.ends_with("@entry") {
                    let entry = format!("{id}@entry");
                    self.push(&entry);
                    return self.serve(&entry);
                }
                let n = node["items"].as_array().map_or(0, Vec::len);
                let digits = usize::try_from(node["digits"].as_u64().unwrap_or(1)).unwrap_or(1);
                let values: Vec<String> = (0..n)
                    .map(|i| {
                        let start = (1 + i * digits).min(pay.len());
                        let end = (1 + (i + 1) * digits).min(pay.len());
                        String::from_utf8_lossy(&pay[start..end]).into_owned()
                    })
                    .collect();
                match want {
                    1 => {
                        let thanks = s(&node, "thanks");
                        self.push(&thanks);
                        self.serve(&thanks)
                    }
                    2 => {
                        self.nav.node = Some(id.clone());
                        self.render(&id, Some(&values), None)
                    }
                    _ => self.pop(1),
                }
            }
            "quest-choice" => {
                if id.ends_with("@confirm") {
                    return match want {
                        1 => {
                            let thanks = s(&node, "thanks");
                            self.push(&thanks);
                            self.serve(&thanks)
                        }
                        2 => self.pop(1),
                        _ => self.pop(2),
                    };
                }
                if let Some(base) = id.strip_suffix("@entry") {
                    let answers = node["answers"].as_array().cloned().unwrap_or_default();
                    let index = self.pick(pay)?;
                    let answer = usize::try_from(index)
                        .ok()
                        .and_then(|i| answers.get(i))
                        .map(value_text)
                        .ok_or_else(|| format!("answer {pay:?} out of range on {id}"))?;
                    let confirm = format!("{base}@confirm");
                    self.push(&confirm);
                    self.nav.node = Some(confirm.clone());
                    return self.render(&confirm, None, Some(&answer));
                }
                let entry = format!("{id}@entry");
                self.push(&entry);
                self.serve(&entry)
            }
            kind => Err(format!("a {kind} page ({id}) takes no submit")),
        }
    }

    /// `site_page.page`: the content of a "13" request.
    fn page(&mut self, section: &str, pay: &[u8]) -> Res<Vec<u8>> {
        if pay == b"M" {
            return self.pop(1);
        }
        if pay.len() == 1 {
            if let Some(target) = self.site.menu_codes.get(section).cloned() {
                self.nav.stack.clear();
                self.nav.results = None;
                return self.serve(&target);
            }
        }
        if self.nav.node.is_none() {
            if let Some(target) = self.site.menu_codes.get(section).cloned() {
                return self.serve(&target);
            }
            return self.render(&s(&self.site.config, "preview"), None, None);
        }
        self.submit(pay)
    }

    fn login_reply(&self) -> Vec<u8> {
        let message = text::sjis(&s(&self.site.config, "login"), true);
        let key = s(&self.site.config, "login_key").into_bytes();
        let mut data = b"0002".to_vec();
        data.extend_from_slice(b"000000");
        data.push(key.first().copied().unwrap_or(b'0'));
        data.extend_from_slice(&message);
        reply_block(&data, b'4', b'0', Some(b'0'))
    }

    fn menu_reply(&self) -> Res<Vec<Vec<u8>>> {
        let mut data = b"0005000000".to_vec();
        data.extend(text::build_record(&self.site.menu_entries)?);
        if let Some(content) = &self.site.menu_content {
            data.push(EOT);
            data.extend_from_slice(content);
        }
        Ok(blocks(&data))
    }

    fn handle(&mut self, payload: &[u8]) -> Vec<Vec<u8>> {
        let data = payload.get(10..).unwrap_or_default();
        let is_page = data.first() == Some(&b'1')
            && data.get(6..10) == Some(b"0000")
            && data.get(4..6) == Some(b"13");
        if data.starts_with(b"0001") {
            return vec![self.login_reply()];
        }
        if data.starts_with(b"0004") {
            return self.menu_reply().unwrap_or_default();
        }
        if is_page {
            let section = String::from_utf8_lossy(&data[1..4]).into_owned();
            let pay = data[10..].to_vec();
            if let Ok(content) = self.page(&section, &pay) {
                let mut body = b"020212".to_vec();
                body.extend_from_slice(b"0000");
                body.extend_from_slice(&content);
                return blocks(&body);
            }
        }
        // Anything else gets no answer: the card times out (4300), as the original does.
        Vec::new()
    }
}

/// Seconds between the blocks of a reply of several (the original's `BLOCK_GAP`).
const BLOCK_GAP: Duration = Duration::from_millis(250);

impl Session for SmcSession {
    fn connected(&mut self) -> Vec<Reply> {
        // CPU2 searches for "COM" from the second byte it receives: the CR LF before it counts.
        vec![Reply {
            delay: Duration::from_secs(1),
            bytes: b"\r\nCOM\r\n".to_vec(),
        }]
    }

    fn received(&mut self, bytes: &[u8]) -> Vec<Reply> {
        let mut replies = Vec::new();
        for frame in self.framer.feed(bytes) {
            for (i, block) in self.handle(&frame).into_iter().enumerate() {
                replies.push(Reply {
                    delay: if i == 0 { Duration::ZERO } else { BLOCK_GAP },
                    bytes: block,
                });
            }
        }
        replies
    }
}

/// The service.
pub struct Smc {
    site: std::sync::RwLock<std::sync::Arc<Site>>,
    live: Option<Live>,
}

/// Lot SMC-LIVE: where the live pages come from.
struct Live {
    /// The site the fetched pages are laid over.
    base: Vec<(String, String)>,
    /// The cache file `live::fetch` writes.
    cache: std::path::PathBuf,
    /// The cache's modification time when the site was last built from it.
    loaded: std::sync::Mutex<Option<std::time::SystemTime>>,
}

impl Smc {
    /// The service with the site this crate carries.
    ///
    /// # Errors
    ///
    /// The site does not load (a bug of the crate).
    pub fn new() -> Res<Self> {
        Ok(Self::with_site(Site::built_in()?))
    }

    /// The service with a site of one's own.
    #[must_use]
    pub fn with_site(site: Site) -> Self {
        Self {
            site: std::sync::RwLock::new(std::sync::Arc::new(site)),
            live: None,
        }
    }

    /// Lot SMC-LIVE: the service with Nintendo's current games and news laid over `base` (the
    /// built-in site's files, or a folder's), from the cache file `cache`. The base alone is
    /// served until the cache holds something; a cache missing or older than
    /// [`live::STALE_AFTER`] is fetched again in the background (`fetch_in_background`), and
    /// each call takes the cache as it is when the call starts.
    ///
    /// # Errors
    ///
    /// The base does not load.
    pub fn live(
        base: Vec<(String, String)>,
        cache: std::path::PathBuf,
        fetch_in_background: bool,
    ) -> Res<Self> {
        let this = Self {
            site: std::sync::RwLock::new(std::sync::Arc::new(Site::layered(
                base.clone(),
                Vec::new(),
            )?)),
            live: Some(Live {
                base,
                cache: cache.clone(),
                loaded: std::sync::Mutex::new(None),
            }),
        };
        this.reload();
        let stale = live::LiveData::load(&cache).is_none_or(|data| data.is_stale(live::now()));
        if fetch_in_background && stale {
            let _ = std::thread::Builder::new()
                .name("smc-live-fetch".into())
                .spawn(move || {
                    if let Ok(data) = live::fetch() {
                        let _ = data.save(&cache);
                    }
                });
        }
        Ok(this)
    }

    /// Builds the site again from the cache if the file changed since; a cache that does not
    /// read or build keeps the site as it was.
    fn reload(&self) {
        let Some(live) = &self.live else { return };
        let modified = std::fs::metadata(&live.cache)
            .and_then(|m| m.modified())
            .ok();
        let Ok(mut loaded) = live.loaded.lock() else {
            return;
        };
        if modified.is_none() || *loaded == modified {
            return;
        }
        *loaded = modified;
        let Some(data) = live::LiveData::load(&live.cache) else {
            return;
        };
        let Some(site_json) = live
            .base
            .iter()
            .find(|(n, _)| n == "site.json")
            .map(|(_, t)| t.clone())
        else {
            return;
        };
        let built = live::site_files(&data, &site_json)
            .and_then(|files| Site::layered(live.base.clone(), files))
            .and_then(Site::check_pages);
        if let (Ok(site), Ok(mut current)) = (built, self.site.write()) {
            *current = std::sync::Arc::new(site);
        }
    }

    /// A session, for tests that drive one without a server.
    #[must_use]
    pub fn session(&self) -> SmcSession {
        self.reload();
        let site = self.site.read().map_or_else(
            |poisoned| std::sync::Arc::clone(&poisoned.into_inner()),
            |s| std::sync::Arc::clone(&s),
        );
        SmcSession {
            site,
            framer: Framer::default(),
            nav: Navigation::default(),
        }
    }
}

impl Service for Smc {
    fn id(&self) -> &'static str {
        "smc"
    }

    fn open(&self) -> Box<dyn Session> {
        Box::new(self.session())
    }
}

/// A card frame around `data`: header, data, checksum, `$03`, CR (`frame.encode_data`).
#[must_use]
pub fn card_frame(data: &[u8]) -> Vec<u8> {
    let mut payload = header(data.len(), b'0', b'0');
    payload.extend_from_slice(data);
    let check = checksum(&payload);
    payload.extend_from_slice(&check);
    payload.extend_from_slice(&[ETX, 0x0D]);
    payload
}

impl SmcSession {
    /// The replies to one card frame's data, for tests.
    pub fn replies_to(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        self.received(&card_frame(data))
            .into_iter()
            .map(|r| r.bytes)
            .collect()
    }
}
