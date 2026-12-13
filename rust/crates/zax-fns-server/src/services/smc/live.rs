//! Lot SMC-LIVE: Super Mario Club's pages from Nintendo's own site instead of the invented
//! 1991 ones: the software calendar from the store's "coming soon" and "new releases" lists,
//! and the news from "What's new".
//!
//! The pages are server-rendered Next.js: each carries its data as JSON in
//! `<script id="__NEXT_DATA__">` (the first 40 games of a list, the latest 30 articles), read
//! here without running any script. What is fetched is kept in a cache file ([`LiveData`]);
//! the site the service serves is the built-in one (or the configured folder) with the files
//! [`site_files`] makes laid over it. Nothing of Nintendo's is in the repository: the cache is
//! the user's.

use std::fmt::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Where the data comes from.
pub const NEWS_URL: &str = "https://www.nintendo.com/us/whatsnew/";
/// The store's upcoming games.
pub const UPCOMING_URL: &str = "https://www.nintendo.com/us/store/games/coming-soon/";
/// The store's latest games.
pub const RECENT_URL: &str = "https://www.nintendo.com/us/store/games/new-releases/";

/// A cache older than this is fetched again when the service starts (seconds).
pub const STALE_AFTER: u64 = 6 * 3600;

/// A game of the store's lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Game {
    /// The store's id (`urlKey`), or its NSUID.
    pub id: String,
    pub name: String,
    /// `yyyy-mm-dd`, empty when the store gives none.
    pub release: String,
    /// What the store shows instead of a date ("TBD", "2027").
    pub release_display: String,
    pub publisher: String,
    /// "Nintendo Switch 2", "Nintendo Switch".
    pub platform: String,
    /// The store's genre codes (`ACTION`, `ROLE_PLAYING`...).
    pub genres: Vec<String>,
    /// "$69.99", empty when the store gives no price.
    pub price: String,
    pub rating: String,
    pub players: String,
}

/// An article of "What's new".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct News {
    pub title: String,
    /// `yyyy-mm-dd`.
    pub date: String,
    /// The site's own excerpt (about 250 characters).
    pub excerpt: String,
}

/// What a fetch got, kept as the cache file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LiveData {
    /// When it was fetched, seconds since 1970 (UTC).
    pub fetched: u64,
    pub upcoming: Vec<Game>,
    pub recent: Vec<Game>,
    pub news: Vec<News>,
}

impl LiveData {
    /// The cache file, if there is one and it reads.
    #[must_use]
    pub fn load(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// Writes the cache file (through a temporary file, so a reader never sees half of it).
    ///
    /// # Errors
    ///
    /// The file cannot be written.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temporary = path.with_extension("tmp");
        std::fs::write(&temporary, text).map_err(|e| format!("{}: {e}", temporary.display()))?;
        std::fs::rename(&temporary, path).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Whether it is older than [`STALE_AFTER`].
    #[must_use]
    pub fn is_stale(&self, now: u64) -> bool {
        now.saturating_sub(self.fetched) > STALE_AFTER
    }
}

/// Seconds since 1970, UTC.
#[must_use]
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The JSON a Next.js page carries.
#[must_use]
pub fn next_data(html: &str) -> Option<Value> {
    let start = html.find("<script id=\"__NEXT_DATA__\"")?;
    let body = &html[start..];
    let open = body.find('>')? + 1;
    let close = body[open..].find("</script>")?;
    serde_json::from_str(&body[open..open + close]).ok()
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned()
}

/// The date part of an ISO time (`2027-03-04T00:00:00.000Z`).
fn iso_date(time: &str) -> String {
    let date: String = time.chars().take(10).collect();
    let ok = date.len() == 10
        && date.chars().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        });
    if ok {
        date
    } else {
        String::new()
    }
}

/// The games of a store list page (its server-rendered grid), each once.
#[must_use]
pub fn parse_games(page: &Value) -> Vec<Game> {
    let grid = page
        .pointer("/props/pageProps/page/content/merchandisedGrid/0")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut games: Vec<Game> = Vec::new();
    for item in &grid {
        // The grid's entry has most of the game's fields; its first variation, the same
        // product with the rest (the platform, sometimes the date or the price).
        let variation = item.pointer("/variations/0/product");
        let field = |pointer: &str| -> Option<&Value> {
            item.pointer(pointer)
                .filter(|v| !v.is_null() && v.as_str() != Some(""))
                .or_else(|| variation.and_then(|p| p.pointer(pointer)))
                .filter(|v| !v.is_null())
        };
        let string = |pointer: &str| -> String {
            field(pointer)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned()
        };
        let name = string("/name");
        if name.is_empty() {
            continue;
        }
        let id = [string("/urlKey"), string("/nsuid")]
            .into_iter()
            .find(|s| !s.is_empty())
            .unwrap_or_else(|| name.clone());
        if games.iter().any(|g| g.id == id) {
            continue;
        }
        let genres = field("/genres")
            .or_else(|| field("/tags/genres"))
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|g| {
                        g.as_str()
                            .map(str::to_owned)
                            .or_else(|| g.get("code").and_then(Value::as_str).map(str::to_owned))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let price = field("/prices/finalPrice")
            .and_then(Value::as_f64)
            .filter(|p| *p > 0.0)
            .map_or_else(String::new, |p| format!("${p:.2}"));
        games.push(Game {
            id,
            name,
            release: iso_date(&string("/releaseDate")),
            release_display: string("/releaseDateDisplay"),
            publisher: string("/softwarePublisher"),
            platform: string("/platform/label"),
            genres,
            price,
            rating: string("/contentRating/label"),
            players: string("/playerCountDescription"),
        });
    }
    games
}

/// The articles of "What's new", newest first.
#[must_use]
pub fn parse_news(page: &Value) -> Vec<News> {
    let state = page
        .pointer("/props/pageProps/initialApolloState")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut news: Vec<News> = state
        .values()
        .filter(|v| v.get("__typename").and_then(Value::as_str) == Some("NewsArticle"))
        .filter_map(|article| {
            let title = text(article, "title");
            let date = iso_date(&text(article, "publishDate"));
            if title.is_empty() || date.is_empty() {
                return None;
            }
            // The excerpt is stored under the query that asked for it
            // (`text({"characterLimit":250})`).
            let excerpt = article
                .get("body")
                .and_then(Value::as_object)
                .and_then(|body| {
                    body.iter()
                        .find(|(k, _)| k.starts_with("text"))
                        .and_then(|(_, v)| v.as_str())
                })
                .unwrap_or("")
                .trim()
                .to_owned();
            Some(News {
                title,
                date,
                excerpt,
            })
        })
        .collect();
    news.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));
    news
}

/// Fetches the three pages. Runs for seconds: call it off the emulation's thread.
///
/// # Errors
///
/// A page that does not load or carries no data.
#[cfg(not(target_os = "emscripten"))]
pub fn fetch() -> Result<LiveData, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .build()
        .into();
    let get = |url: &str| -> Result<Value, String> {
        let mut response = agent
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (compatible; Zaxnes FNS server)")
            .call()
            .map_err(|e| format!("{url}: {e}"))?;
        let html = response
            .body_mut()
            .with_config()
            .limit(16 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| format!("{url}: {e}"))?;
        next_data(&html).ok_or_else(|| format!("{url}: no page data"))
    };
    let data = LiveData {
        fetched: now(),
        upcoming: parse_games(&get(UPCOMING_URL)?),
        recent: parse_games(&get(RECENT_URL)?),
        news: parse_news(&get(NEWS_URL)?),
    };
    if data.upcoming.is_empty() && data.recent.is_empty() && data.news.is_empty() {
        return Err("Nintendo's pages carried nothing this server can read".to_owned());
    }
    Ok(data)
}

/// The web build has no network stack here.
///
/// # Errors
///
/// Always.
#[cfg(target_os = "emscripten")]
pub fn fetch() -> Result<LiveData, String> {
    Err("no network in this build".to_owned())
}

/// The text as the content font draws it: ASCII, the punctuation Nintendo uses replaced, other
/// characters dropped (the font has nothing else Latin).
#[must_use]
pub fn ascii(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        let replacement = match ch {
            ' '..='~' if !matches!(ch, '{' | '}' | '\\') => {
                out.push(ch);
                continue;
            }
            '{' => "(",
            '}' => ")",
            '\\' => "/",
            '\u{2018}' | '\u{2019}' | '\u{2032}' => "'",
            '\u{201C}' | '\u{201D}' | '\u{00AB}' | '\u{00BB}' => "\"",
            '\u{2013}' | '\u{2014}' | '\u{2212}' => "-",
            '\u{2026}' => "...",
            '\u{00A0}' | '\n' | '\t' | '\r' => " ",
            '\u{00D7}' => "x",
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => "a",
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => "A",
            'ç' => "c",
            'Ç' => "C",
            'è' | 'é' | 'ê' | 'ë' => "e",
            'È' | 'É' | 'Ê' | 'Ë' => "E",
            'ì' | 'í' | 'î' | 'ï' => "i",
            'Ì' | 'Í' | 'Î' | 'Ï' => "I",
            'ñ' => "n",
            'Ñ' => "N",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => "o",
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => "O",
            'ù' | 'ú' | 'û' | 'ü' => "u",
            'Ù' | 'Ú' | 'Û' | 'Ü' => "U",
            'ß' => "ss",
            '\u{00B0}' => " deg",
            // Footnote marks ("online¹") and the rest: the font has nothing for them.
            _ => "",
        };
        out.push_str(replacement);
    }
    let mut squeezed = String::new();
    for word in out.split(' ').filter(|w| !w.is_empty()) {
        if !squeezed.is_empty() {
            squeezed.push(' ');
        }
        squeezed.push_str(word);
    }
    squeezed
}

/// The first `cells` characters of an ASCII text, at a word's end when one is close.
#[must_use]
pub fn clip(text: &str, cells: usize) -> String {
    if text.len() <= cells {
        return text.to_owned();
    }
    let cut = &text[..cells];
    match cut.rfind(' ') {
        Some(space) if space * 3 >= cells * 2 => cut[..space].to_owned(),
        _ => cut.to_owned(),
    }
}

/// Pieces of at most `cells` characters, cut between words.
fn chunks(text: &str, cells: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for word in text.split(' ') {
        if !current.is_empty() && current.len() + 1 + word.len() > cells {
            out.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// (year, month, day) of `yyyy-mm-dd`.
fn ymd(date: &str) -> Option<(u32, u32, u32)> {
    let mut parts = date.split('-').map(str::parse::<u32>);
    let (y, m, d) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    (1..=12).contains(&m).then_some((y, m, d))
}

fn month_short(m: u32) -> &'static str {
    MONTHS[usize::try_from(m.saturating_sub(1)).unwrap_or(0).min(11)]
}

/// The store's platform as the list's short mark, and the hardware page it goes to.
fn hardware(platform: &str) -> (&'static str, &'static str) {
    if platform.contains("Switch 2") {
        ("S2", "Nintendo Switch 2")
    } else if platform.contains("Switch") {
        ("SW", "Nintendo Switch")
    } else {
        ("--", "Other")
    }
}

/// The site's genre codes, from the store's.
const GENRES: [(&str, &str, &[&str]); 8] = [
    ("ACT", "Action", &["ACTION", "PLATFORMER", "FIGHTING"]),
    ("SHT", "Shooting", &["SHOOTING", "SHOOTER"]),
    ("SPT", "Sports", &["SPORTS", "RACING"]),
    (
        "RPG",
        "Role-Playing",
        &["ROLE_PLAYING", "ROLE-PLAYING", "RPG"],
    ),
    ("SIM", "Simulation", &["SIMULATION", "STRATEGY"]),
    ("ADV", "Adventure", &["ADVENTURE"]),
    ("PUZ", "Puzzle", &["PUZZLE", "TABLETOP"]),
    ("OTH", "Other", &[]),
];

fn genre(codes: &[String]) -> (&'static str, &'static str) {
    for code in codes {
        let code = code.to_ascii_uppercase().replace(' ', "_");
        if let Some((short, name, _)) = GENRES.iter().find(|(_, _, of)| of.contains(&code.as_str()))
        {
            return (short, name);
        }
    }
    ("OTH", "Other")
}

/// A list label's room for the title: the row (26 cells) less the date (5), the mark (1),
/// the hardware (2) and a space.
const SHORT_CELLS: usize = 26 - 5 - 1 - 2 - 1;
/// A page's title (`TITLE_CELLS`).
const TITLE_CELLS: usize = 22;

/// The calendar key of a game: `yyyy-mm`, or `tba`.
fn calendar_key(game: &Game) -> String {
    ymd(&game.release).map_or_else(|| "tba".to_owned(), |(y, m, _)| format!("{y:04}-{m:02}"))
}

fn game_id(game: &Game) -> String {
    let id: String = game
        .id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    format!("live-{}", id.trim_matches('-'))
}

fn game_record(game: &Game, upcoming: bool, order: &mut u32) -> (String, Value) {
    let name = ascii(&game.name);
    let (hw, hw_name) = hardware(&game.platform);
    let (genre_code, genre_name) = genre(&game.genres);
    let date = ymd(&game.release);
    let (month, day, released) = match date {
        Some((y, m, d)) => (
            m.to_string(),
            d.to_string(),
            format!("{} {d} {y}", month_short(m)),
        ),
        None => (
            String::new(),
            String::new(),
            ascii(&game.release_display)
                .chars()
                .take(16)
                .collect::<String>(),
        ),
    };
    // The order the lists sort on: the site's own sort knows months, not years.
    *order += 1;
    let sort = date.map_or(999_999, |(y, m, d)| (y * 100 + m) * 100 + d);
    let title = clip(&name, TITLE_CELLS);
    let mut notes = Vec::new();
    if title != name {
        notes.push(name.clone());
    }
    if !game.players.is_empty() {
        notes.push(format!("{} players", ascii(&game.players)));
    }
    let mut panes = Vec::new();
    if !game.rating.is_empty() {
        panes.push(json!({"head": "Rating", "body": ascii(&game.rating)}));
    }
    (
        game_id(game),
        json!({
            "title": title,
            "short": clip(&name, SHORT_CELLS),
            "hw": hw,
            "hw_name": hw_name,
            "spec": hw_name,
            "month": month,
            "day": day,
            "order": sort,
            "cal": calendar_key(game),
            "upcoming": upcoming,
            "recent": !upcoming,
            "publisher": clip(&ascii(&game.publisher), 34),
            "released": if released.is_empty() { "TBD".to_owned() } else { released },
            "price": if game.price.is_empty() { "TBD".to_owned() } else { game.price.clone() },
            "genre": genre_code,
            "genre_name": genre_name,
            "cont": "",
            "notes": notes.join(". "),
            "extra_panes": panes,
        }),
    )
}

fn page(id: &str, node: &Value) -> (String, String) {
    (format!("pages/{id}.json"), node.to_string())
}

/// A menu line: the label, then the date as the built-in site writes it (`12.11`).
fn menu_title(label: &str, date: Option<(u32, u32, u32)>) -> String {
    match date {
        Some((_, m, d)) => format!("{label:<16}{m:>2}.{d:>2}"),
        None => label.to_owned(),
    }
}

/// The files laid over the base site: `site.json` (its menu), `games.json` and the pages of
/// the calendar, the new releases, the news and the day's guide. The base's other pages stay
/// (the questionnaire), unreachable ones included.
///
/// # Errors
///
/// The base's `site.json` is not JSON.
#[allow(clippy::too_many_lines)] // one section a part of the site
pub fn site_files(data: &LiveData, base_site_json: &str) -> Result<Vec<(String, String)>, String> {
    let mut site: Value = serde_json::from_str(base_site_json).map_err(|e| e.to_string())?;
    let mut order = 0;
    let mut games = serde_json::Map::new();
    for game in &data.upcoming {
        let (id, record) = game_record(game, true, &mut order);
        games.insert(id, record);
    }
    for game in &data.recent {
        let (id, record) = game_record(game, false, &mut order);
        games.entry(id).or_insert(record);
    }
    let mut files = vec![(
        "games.json".to_owned(),
        Value::Object(games.clone()).to_string(),
    )];

    // The calendar: the months of the upcoming games, in order, then those with no date.
    let mut months: Vec<String> = data.upcoming.iter().map(calendar_key).collect();
    months.sort();
    months.dedup();
    let mut month_items = Vec::new();
    for key in &months {
        let label = if key == "tba" {
            "Date to be announced".to_owned()
        } else {
            let (y, m) = (&key[..4], key[5..].parse::<usize>().unwrap_or(1));
            format!("{} {y}", MONTH_NAMES[m.clamp(1, 12) - 1])
        };
        let id = format!("cal/m-{key}");
        files.push(page(
            &id,
            &json!({"type": "list", "title": clip(&label, TITLE_CELLS), "back": "parent",
                    "query": {"upcoming": true, "cal": key}}),
        ));
        month_items.push(json!({"label": label, "goto": id}));
    }
    files.push(page(
        "cal/full",
        &json!({"type": "list", "title": "Coming Soon", "back": "menu", "items": month_items}),
    ));
    let mut hw_items = Vec::new();
    for (mark, name) in [("S2", "Nintendo Switch 2"), ("SW", "Nintendo Switch")] {
        let id = format!("cal/hw-{}", mark.to_ascii_lowercase());
        files.push(page(
            &id,
            &json!({"type": "list", "title": name, "back": "parent",
                    "query": {"upcoming": true, "hw": mark}}),
        ));
        hw_items.push(json!({"label": name, "goto": id}));
    }
    files.push(page(
        "cal/hw",
        &json!({"type": "list", "title": "Calendar by Hardware", "back": "menu", "items": hw_items}),
    ));
    let mut genre_items = Vec::new();
    for (code, name, _) in GENRES {
        let id = format!("cal/genre-{}", code.to_ascii_lowercase());
        files.push(page(
            &id,
            &json!({"type": "list", "title": name, "back": "parent", "query": {"genre": code}}),
        ));
        genre_items.push(json!({"label": name, "goto": id}));
    }
    files.push(page(
        "cal/genre",
        &json!({"type": "list", "title": "Games by Genre", "back": "menu", "items": genre_items}),
    ));
    files.push(page(
        "cal/recent",
        &json!({"type": "list", "title": "New Releases", "back": "menu",
                "query": {"recent": true}, "newest_first": true}),
    ));

    // The news: a list, an article a record (the headline, then the excerpt in panes).
    let mut news_items = Vec::new();
    for (i, article) in data.news.iter().enumerate() {
        let id = format!("news/{i}");
        let published = ymd(&article.date);
        let when = published.map_or_else(String::new, |(y, m, d)| {
            format!("{} {d} {y}", month_short(m))
        });
        let mut panes = Vec::new();
        let excerpt = ascii(&article.excerpt);
        let pieces = chunks(&excerpt, 200);
        let count = pieces.len();
        for (n, piece) in pieces.into_iter().enumerate() {
            let head = if count > 1 {
                format!("Summary {}/{count}", n + 1)
            } else {
                "Summary".to_owned()
            };
            panes.push(json!({"head": head, "body": piece}));
        }
        files.push(page(
            &id,
            &json!({"type": "record", "title": "Nintendo News", "back": "parent",
                    "fields": [["Date:", when], ["Title:", clip(&ascii(&article.title), 17 * 7)]],
                    "panes": panes}),
        ));
        let tag = published.map_or_else(String::new, |(_, m, d)| format!("{m}/{d} "));
        // 24 cells: the list's own room (26) runs under the window's right edge.
        news_items.push(
            json!({"label": clip(&format!("{tag}{}", ascii(&article.title)), 24), "goto": id}),
        );
    }
    if news_items.is_empty() {
        news_items
            .push(json!({"label": "No news fetched yet", "goto": "news/list", "sibling": true}));
    }
    files.push(page(
        "news/list",
        &json!({"type": "list", "title": "Nintendo News", "back": "menu", "items": news_items}),
    ));

    // The day's guide, first after the login.
    let next = data
        .upcoming
        .iter()
        .filter_map(|g| ymd(&g.release).map(|d| (d, g)))
        .min_by_key(|(d, _)| *d);
    let mut today = format!(
        "\u{30FB}Coming soon: {} titles\n\u{30FB}New releases: {} titles\n",
        data.upcoming.len(),
        data.recent.len()
    );
    if let Some(((_, m, d), game)) = next {
        let _ = writeln!(
            today,
            "\u{30FB}Next: {m}/{d} {}",
            clip(&ascii(&game.name), 40)
        );
    }
    if let Some(article) = data.news.first() {
        let _ = write!(today, "\u{30FB}News: {}", clip(&ascii(&article.title), 60));
    }
    files.push(page(
        "office/today",
        &json!({"type": "prose", "title": "Todays Info Guide", "back": "menu", "body": today}),
    ));

    // The menu: the live groups, then the base's club office (its questionnaire).
    let latest_news = data.news.first().and_then(|a| ymd(&a.date));
    let next_date = next.map(|(d, _)| d);
    let latest_release = data.recent.iter().filter_map(|g| ymd(&g.release)).max();
    let fetched = {
        let days = data.fetched / 86_400;
        civil(days)
    };
    let mut menu = vec![
        json!({"name": "SW Calendar", "lines": [
            {"code": "101", "title": menu_title("Coming Soon", next_date), "goto": "cal/full"},
            {"code": "102", "title": "By Hardware", "goto": "cal/hw"},
            {"code": "103", "title": "By Genre", "goto": "cal/genre"}]}),
        json!({"name": "New Releases", "lines": [
            {"code": "111", "title": menu_title("Latest Releases", latest_release), "goto": "cal/recent"}]}),
        json!({"name": "Nintendo News", "lines": [
            {"code": "121", "title": menu_title("Latest News", latest_news), "goto": "news/list"}]}),
    ];
    let office: Vec<Value> = site["menu"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|g| g["name"] == "Club Office")
        .map(|mut g| {
            let lines: Vec<Value> = g["lines"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|l| {
                    matches!(
                        l["goto"].as_str(),
                        Some("quest/menu" | "office/results" | "office/today")
                    )
                })
                .map(|mut l| {
                    if l["goto"] == "office/today" {
                        l["title"] = Value::from(menu_title("Todays Info", Some(fetched)));
                    }
                    l
                })
                .collect();
            g["lines"] = Value::Array(lines);
            g
        })
        .collect();
    menu.extend(office);
    site["menu"] = Value::Array(menu);
    site["preview"] = Value::from("cal/full");
    files.push(("site.json".to_owned(), site.to_string()));
    Ok(files)
}

/// (year, month, day) of a day count since 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil(days: u64) -> (u32, u32, u32) {
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (
        u32::try_from(y).unwrap_or(1970),
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> LiveData {
        LiveData {
            fetched: 1_765_000_000,
            upcoming: vec![
                Game {
                    id: "kirby-world-beyond".into(),
                    name: "Kirby\u{2122} and the World Beyond \u{2013} a very long subtitle".into(),
                    release: "2027-03-04".into(),
                    publisher: "Nintendo".into(),
                    platform: "Nintendo Switch 2".into(),
                    price: "$69.99".into(),
                    rating: "Everyone 10+".into(),
                    ..Game::default()
                },
                Game {
                    id: "later".into(),
                    name: "Some Game".into(),
                    release_display: "TBD".into(),
                    platform: "Nintendo Switch".into(),
                    ..Game::default()
                },
            ],
            recent: vec![Game {
                id: "xeno".into(),
                name: "Xenoblade Chronicles\u{2122} 3".into(),
                release: "2026-12-03".into(),
                platform: "Nintendo Switch 2".into(),
                genres: vec!["ROLE_PLAYING".into()],
                ..Game::default()
            }],
            news: vec![News {
                title: "A new way to play \u{201C}Minecraft\u{201D} on Nintendo Switch\u{a0}2"
                    .into(),
                date: "2026-12-11".into(),
                excerpt: "word ".repeat(80),
            }],
        }
    }

    #[test]
    fn ascii_keeps_what_the_font_draws() {
        assert_eq!(
            ascii("Pok\u{e9}mon\u{2122} \u{2018}Legends\u{2019}"),
            "Pokemon 'Legends'"
        );
        assert_eq!(ascii("a{b}\\c"), "a(b)/c");
    }

    #[test]
    fn next_data_reads_the_script() {
        let html = r#"<html><script id="__NEXT_DATA__" type="application/json">{"a":1}</script>"#;
        assert_eq!(next_data(html), Some(json!({"a": 1})));
        assert_eq!(next_data("<html></html>"), None);
    }

    #[test]
    fn parses_a_store_grid_and_news() {
        let store = json!({"props": {"pageProps": {"page": {"content": {"merchandisedGrid": [[
            {"name": "Game A", "urlKey": "game-a", "releaseDate": "2027-01-02T00:00:00.000Z",
             "softwarePublisher": "Pub", "platform": {"label": "Nintendo Switch 2"},
             "prices": {"finalPrice": 59.99}, "genres": [{"code": "ACTION"}],
             "contentRating": {"label": "Teen"}},
            {"name": "Game A", "urlKey": "game-a"},
            {"variations": [{"product": {"name": "Game B", "nsuid": "7001"}}]}
        ]]}}}}});
        let games = parse_games(&store);
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].release, "2027-01-02");
        assert_eq!(games[0].price, "$59.99");
        assert_eq!(games[0].genres, ["ACTION"]);
        assert_eq!(games[1].id, "7001");
        let news = json!({"props": {"pageProps": {"initialApolloState": {
            "NewsArticle:1": {"__typename": "NewsArticle", "title": "Old", "publishDate": "2026-01-01T00:00:00.000Z",
                              "body": {"text({\"characterLimit\":250})": "x"}},
            "NewsArticle:2": {"__typename": "NewsArticle", "title": "New", "publishDate": "2026-12-01T00:00:00.000Z"}
        }}}});
        let news = parse_news(&news);
        assert_eq!(
            news.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(),
            ["New", "Old"]
        );
        assert_eq!(news[1].excerpt, "x");
    }

    #[test]
    fn the_live_site_loads_and_serves() {
        let base = super::super::Site::built_in_files();
        let site_json = base
            .iter()
            .find(|(n, _)| n == "site.json")
            .unwrap()
            .1
            .clone();
        let files = site_files(&sample(), &site_json).unwrap();
        let site = super::super::Site::layered(base, files).unwrap();
        // Every page renders (titles, labels and lines fit the font and the screen).
        site.check_pages().unwrap();
    }

    /// Fetches Nintendo's pages for real and renders the site they make: run by hand
    /// (`cargo test -p zax-fns-server live_fetch -- --ignored --nocapture`); `SMC_LIVE_CACHE`
    /// keeps what it got.
    #[test]
    #[ignore = "network"]
    fn live_fetch_builds_a_site() {
        let data = fetch().unwrap();
        println!(
            "{} upcoming, {} recent, {} news",
            data.upcoming.len(),
            data.recent.len(),
            data.news.len()
        );
        if let Ok(path) = std::env::var("SMC_LIVE_CACHE") {
            data.save(Path::new(&path)).unwrap();
        }
        let base = super::super::Site::built_in_files();
        let site_json = base
            .iter()
            .find(|(n, _)| n == "site.json")
            .unwrap()
            .1
            .clone();
        let files = site_files(&data, &site_json).unwrap();
        super::super::Site::layered(base, files)
            .unwrap()
            .check_pages()
            .unwrap();
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_434), (2025, 12, 12));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
