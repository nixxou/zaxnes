//! The centres' replies, built from the race database at the clock's virtual time and from the
//! caller's account. Offsets count from 0 after the 38-digit header, as in
//! `docs/JRAPAT-PROTOCOL.md`; fields not mapped yet stay zero.

use std::fmt::Write as _;

use super::accounts::{Account, Bet, Book};
use super::clock::Moment;
use super::data::{BetType, Date, Meeting, Race, Runner};
use super::text;
use super::Centre;

/// A race stops selling this many minutes before its post time.
const CLOSING: u16 = 2;
/// Its results and payouts are known this many minutes after its post time.
const RESULTS: u16 = 15;

/// The subscriber the caller's line stands for, opened if need be.
fn account<'a>(centre: &Centre, book: &'a mut Book, line: &str) -> &'a mut Account {
    let number = book.lines.get(line).cloned().unwrap_or_else(|| {
        format!(
            "{:0>8}",
            text::halfwidth(line)
                .chars()
                .filter(char::is_ascii_digit)
                .collect::<String>()
        )
    });
    book.lines.insert(line.to_owned(), number.clone());
    book.accounts
        .entry(number)
        .or_insert_with(|| Account::new("", "", centre.balance))
}

/// Settles every bet whose race's results are known: the payout of each winning bet goes to
/// the account.
pub(super) fn settle(centre: &Centre, book: &mut Book) {
    let now = centre.clock.now();
    for account in book.accounts.values_mut() {
        let mut won = 0;
        for bet in account.bets.iter_mut().filter(|b| b.paid.is_none()) {
            let Some(date) = Date::parse(&bet.date) else {
                continue;
            };
            let Some(race) = centre
                .db
                .races_at(date, bet.course)
                .into_iter()
                .find(|r| r.number == bet.race)
            else {
                continue;
            };
            if (Moment {
                date,
                minute: race.post + RESULTS,
            }) > now
            {
                continue;
            }
            let payouts = centre.db.payouts_of(date, bet.course, bet.race);
            // Bets and payouts both keep the smaller horse or bracket first.
            let paid = payouts
                .iter()
                .find(|p| {
                    p.kind.digit() == bet.kind && (p.first, p.second) == (bet.first, bet.second)
                })
                .map_or(0, |p| u64::from(p.yen) * bet.yen / 100);
            bet.paid = Some(paid);
            won += paid;
        }
        account.balance += won;
    }
}

// ------------------------------------------------------------------------------ betting centre

/// The betting centre's reply to a request, `None` for a request not known.
pub(super) fn betting(
    centre: &Centre,
    book: &mut Book,
    line: &str,
    request: &str,
) -> Option<String> {
    match request.get(..2)? {
        "11" => Some(registration(centre, book, line, request)),
        "01" => Some(guidelines(centre, account(centre, book, line))),
        "21" => Some(bets(centre, account(centre, book, line), request)),
        "31" => Some(latest_bet(centre, account(centre, book, line), request)),
        "37" => Some(receipts(centre, account(centre, book, line), request)),
        _ => None,
    }
}

/// A reply: its type, the result code, 32 header digits, the body.
fn reply(kind: &str, code: &str, body: &str) -> String {
    format!("{kind}{code}{}{body}", "0".repeat(32))
}

/// `body` grown to `len` digits with zeros.
fn sized(mut body: String, len: usize) -> String {
    body.truncate(len);
    body.push_str(&"0".repeat(len - body.len()));
    body
}

fn put(body: &mut String, at: usize, digits: &str) {
    body.replace_range(at..at + digits.len(), digits);
}

fn number(value: u64, width: usize) -> String {
    String::from_utf8(text::digits(value, width)).unwrap_or_default()
}

/// Subscriber registration: `11`, `20`, `2013`, 14 zeros, the subscriber number (8), the
/// password on 8, `08`, the birth date `yyyymmdd`, `00000`. It opens the account (or sets its
/// password again) and ties the caller's line to it.
///
/// The reply's body: four 15-digit records (1 and 2 may not both start `00`, nor 3 and 4,
/// `$9AAC`), four check digits. What the records hold is not known; `01` and zeros pass.
fn registration(centre: &Centre, book: &mut Book, line: &str, request: &str) -> String {
    let subscriber = request.get(22..30).unwrap_or("00000000").to_owned();
    let password = request
        .get(30..38)
        .unwrap_or_default()
        .trim_start_matches('0')
        .to_owned();
    let birth = request.get(40..48).unwrap_or_default().to_owned();
    let account = book
        .accounts
        .entry(subscriber.clone())
        .or_insert_with(|| Account::new(&password, &birth, centre.balance));
    account.password = password;
    account.birth = birth;
    book.lines.insert(line.to_owned(), subscriber);
    let records = format!("01{0}00{0}01{0}00{0}0000", "0".repeat(13));
    reply("12", "0000", &records)
}

/// The day's betting guidelines (投票要項), `02`: 114 digits, then one 580-digit course slot.
///
/// 0-9 the time `yymmddhhmm`; 10-69 four 15-digit records (not known; `01`, `00`, `01`, `00`
/// pass the check); 70-72 the betting calls left today; 76-81 the bet limit left today in
/// hundreds of yen; yen on 8 digits: 82-89
/// the bank deposit, 90-97 bought today, 98-105 paid back today, 106-113 added to the payout
/// line (`$8665` sums the two; 0 here).
///
/// The slot: 0 its number (1-3), 1-2 course, 3-4 year, 5 meeting, 6 day, 7-30 the bet types on
/// sale per race (two digits: 1 win, 2 place, 4 bracket, 8 quinella), then one 38-digit record
/// per race: 0-17 the horses on sale (`7`), 22-29 the brackets on sale (`7`).
fn guidelines(centre: &Centre, account: &Account) -> String {
    let now = centre.clock.now();
    let today = now.date.to_string();
    let mut body = sized(now.stamp(), 114 + 580);
    let staked = account.staked_on(&today);
    // The four records the registration's check (`$9B1C`) also reads: `01` / `00` pass.
    for (k, lead) in ["01", "00", "01", "00"].into_iter().enumerate() {
        put(&mut body, 10 + 15 * k, lead);
    }
    // The bet limit left today, in hundreds of yen (`$85CF` prints it from `$6B58`).
    let left = account.limit.saturating_sub(staked);
    put(&mut body, 76, &number(left / 100, 6));
    // The betting calls left today (`$864A` prints them from `$6B52` on the receipt and the
    // inquiry). The JRA's own daily cap is not known: this one allows 99, less the day's
    // receipts.
    put(
        &mut body,
        70,
        &number(BET_CALLS.saturating_sub(account.receipts_on(&today)), 3),
    );
    for (k, value) in [account.balance, staked, account.paid_on(&today)]
        .into_iter()
        .enumerate()
    {
        put(&mut body, 82 + 8 * k, &number(value, 8));
    }
    if let Some(meeting) = centre.db.meetings_on(now.date).first() {
        put(&mut body, 114, &slot(centre, meeting, now));
    } else {
        put(&mut body, 114, "1");
    }
    reply("02", "0000", &body)
}

/// One course's slot of the guidelines (487 digits; the 93 after it, advance sales, stay 0).
fn slot(centre: &Centre, meeting: &Meeting, now: Moment) -> String {
    let mut slot = format!(
        "1{:02}{:02}{}{}",
        meeting.course,
        meeting.date.year % 100,
        meeting.kai % 10,
        meeting.day % 10
    );
    let races = centre.db.races_at(meeting.date, meeting.course);
    let mut records = String::new();
    for number in 1..=12u8 {
        let race = races.iter().find(|r| r.number == number);
        let open = race.filter(|r| on_sale(r, now));
        // The bet types of every race the meeting has, closed ones too: the cartridge reads
        // them to accept a race on the information forms (results, bank 5 `$B892`); a closed
        // race sells nothing through its horses' flags below.
        let types = race.map_or(0, |r| r.bet_types);
        let _ = write!(slot, "{types:02}");
        let mut record = "0".repeat(38);
        if let Some(race) = open {
            for runner in centre.db.runners_of(race.date, race.course, race.number) {
                if runner.scratched {
                    continue;
                }
                if (1..=18).contains(&runner.horse) {
                    put(&mut record, usize::from(runner.horse) - 1, "7");
                }
                if (1..=8).contains(&runner.bracket) {
                    put(&mut record, 21 + usize::from(runner.bracket), "7");
                }
            }
        }
        records.push_str(&record);
    }
    slot.push_str(&records);
    slot
}

/// Whether a race still sells at `now`: its day, before its closing.
fn on_sale(race: &Race, now: Moment) -> bool {
    race.date == now.date && now.minute + CLOSING < race.post
}

/// One bet of a `21` request: index (3), course (2), race (2), type (1), horses (4: the
/// horse, or the two of a quinella), amount in hundreds of yen (4).
struct Wanted {
    course: u8,
    race: u8,
    kind: u8,
    first: u8,
    second: u8,
    yen: u64,
}

fn wanted(digits: &str) -> Option<Wanted> {
    let field = |from: usize, to: usize| digits.get(from..to)?.parse::<u64>().ok();
    let horses = field(8, 12)?;
    // A single horse sits in the last two digits (`0003`), a pair in both (`0307`).
    let (high, low) = (
        u8::try_from(horses / 100).ok()?,
        u8::try_from(horses % 100).ok()?,
    );
    let (first, second) = if high == 0 { (low, 0) } else { (high, low) };
    Some(Wanted {
        course: u8::try_from(field(3, 5)?).ok()?,
        race: u8::try_from(field(5, 7)?).ok()?,
        kind: u8::try_from(field(7, 8)?).ok()?,
        first,
        second,
        yen: field(12, 16)? * 100,
    })
}

/// Bets (`21`): 24 digits, the count, then 16 digits per bet. Accepted when every race still
/// sells, every horse runs, and the account can pay. The reply's body: 0-2 the betting calls
/// left today, 6-11 the bet limit left and 34-39 the yen bought (hundreds), 12-15 the receipt number, 16-19 the time, 32-33
/// the count (the cartridge checks it).
fn bets(centre: &Centre, account: &mut Account, request: &str) -> String {
    let now = centre.clock.now();
    let count = request
        .get(26..27)
        .and_then(|c| c.parse::<usize>().ok())
        .unwrap_or(0);
    let wanted: Vec<Wanted> = (0..count)
        .filter_map(|k| request.get(27 + 16 * k..43 + 16 * k).and_then(wanted))
        .collect();
    let total: u64 = wanted.iter().map(|w| w.yen).sum();
    let today = now.date.to_string();
    let valid = wanted.len() == count
        && count > 0
        && wanted.iter().all(|w| sells(centre, now, w))
        && total <= account.balance
        && account.staked_on(&today) + total <= account.limit;
    if !valid {
        return reply("22", REFUSED, &"0".repeat(806));
    }
    let receipt = account.next_receipt();
    account.balance -= total;
    for w in &wanted {
        let (first, second) = if w.second == 0 {
            (w.first, 0)
        } else {
            (w.first.min(w.second), w.first.max(w.second))
        };
        account.bets.push(Bet {
            receipt,
            bought: now.to_string(),
            date: today.clone(),
            course: w.course,
            race: w.race,
            kind: w.kind,
            first,
            second,
            yen: w.yen,
            paid: None,
        });
    }
    let mut body = "0".repeat(806);
    let left = account.limit.saturating_sub(account.staked_on(&today));
    let calls = BET_CALLS.saturating_sub(account.receipts_on(&today));
    put(&mut body, 0, &number(calls, 3));
    put(&mut body, 6, &number(left / 100, 6));
    put(&mut body, 12, &number(u64::from(receipt), 4));
    put(&mut body, 16, &now.hhmm());
    put(&mut body, 32, &number(count as u64, 2));
    put(&mut body, 34, &number(total / 100, 6));
    reply("22", "0000", &body)
}

/// The betting calls a subscriber may make in a day (not known; see `guidelines`).
const BET_CALLS: u64 = 99;

/// The result code of a refused bet. Not mapped yet: any code other than `0000` makes the
/// cartridge show a centre message instead of the receipt.
const REFUSED: &str = "0001";

/// Whether a wanted bet is on a race that sells, on runners that run.
fn sells(centre: &Centre, now: Moment, w: &Wanted) -> bool {
    let Some(race) = centre
        .db
        .races_at(now.date, w.course)
        .into_iter()
        .find(|r| r.number == w.race)
    else {
        return false;
    };
    let Some(kind) = BetType::from_digit(w.kind) else {
        return false;
    };
    if !on_sale(race, now) || race.bet_types & (1 << (w.kind - 1)) == 0 {
        return false;
    }
    let runners = centre.db.runners_of(now.date, w.course, w.race);
    let runs =
        |pick: fn(&Runner) -> u8, n: u8| runners.iter().any(|r| !r.scratched && pick(r) == n);
    match kind {
        BetType::Win | BetType::Place => runs(|r| r.horse, w.first) && w.second == 0,
        BetType::Quinella => {
            runs(|r| r.horse, w.first) && runs(|r| r.horse, w.second) && w.first != w.second
        }
        BetType::Bracket => runs(|r| r.bracket, w.first) && runs(|r| r.bracket, w.second),
    }
}

/// An inquiry (`31`): the bets of one receipt (the request ends with the receipt number, `0000`
/// for the latest). The reply's body: 49-52 receipt, 53-56 time, 57-64 the yen bought, 65-66
/// the count, from 67 the bets in the request's layout, the first digit of the index `7` for a
/// winning bet.
fn latest_bet(_centre: &Centre, account: &Account, request: &str) -> String {
    let asked = request
        .get(request.len().saturating_sub(4)..)
        .and_then(|r| r.parse::<u16>().ok())
        .unwrap_or(0);
    let receipt = if asked == 0 { account.receipt } else { asked };
    let lines: Vec<&Bet> = account
        .bets
        .iter()
        .filter(|b| b.receipt == receipt)
        .collect();
    let mut body = "0".repeat(867);
    if let Some(first) = lines.first() {
        put(&mut body, 49, &number(u64::from(receipt), 4));
        let time: String = first
            .bought
            .chars()
            .filter(char::is_ascii_digit)
            .skip(8)
            .collect();
        put(&mut body, 53, &format!("{time:0<4}")[..4]);
        put(
            &mut body,
            57,
            &number(lines.iter().map(|b| b.yen).sum::<u64>() / 100, 8),
        );
        put(&mut body, 65, &number(lines.len() as u64, 2));
        for (k, bet) in lines.iter().take(50).enumerate() {
            let status = if bet.paid.is_some_and(|p| p > 0) {
                7
            } else {
                0
            };
            let horses = if bet.second == 0 {
                u64::from(bet.first)
            } else {
                u64::from(bet.first) * 100 + u64::from(bet.second)
            };
            let line = format!(
                "{status}{:02}{:02}{:02}{}{}{}",
                k + 1,
                bet.course,
                bet.race,
                bet.kind,
                number(horses, 4),
                number(bet.yen / 100, 4)
            );
            put(&mut body, 67 + 16 * k, &line);
        }
    }
    reply("32", "0000", &body)
}

/// Receipts (`37`, `...01` today's, `...02` the day before's). The reply's body: 0-3 the time,
/// 49-50 the count, from 51 the receipt numbers.
fn receipts(centre: &Centre, account: &Account, request: &str) -> String {
    let now = centre.clock.now();
    let day = if request.ends_with("02") {
        Date::from_days(now.date.days() - 1)
    } else {
        now.date
    }
    .to_string();
    let mut numbers: Vec<u16> = account
        .bets
        .iter()
        .filter(|b| b.date == day)
        .map(|b| b.receipt)
        .collect();
    numbers.dedup();
    let mut body = "0".repeat(843);
    put(&mut body, 0, &now.hhmm());
    put(&mut body, 49, &number(numbers.len().min(99) as u64, 2));
    for (k, receipt) in numbers.iter().take(198).enumerate() {
        put(&mut body, 51 + 4 * k, &number(u64::from(*receipt), 4));
    }
    reply("38", "0000", &body)
}

// -------------------------------------------------------------------------- information centre

/// The information centre's reply types and body lengths (bank 3: the type is checked by
/// `$A8C3`, the body copied by `$A41D` with these lengths).
const INFO_REPLIES: [(&[u8; 2], &[u8; 2], usize); 12] = [
    (b"01", b"05", 231),
    (b"11", b"15", 1117),
    (b"21", b"25", 711),
    (b"22", b"26", 1063),
    (b"31", b"35", 556),
    (b"32", b"36", 797),
    (b"33", b"37", 556),
    (b"34", b"38", 666),
    (b"41", b"45", 547),
    (b"51", b"55", 699),
    (b"61", b"65", 1066),
    (b"71", b"75", 239),
];

/// The version of the notice titles every reply gives: one fixed version, so a cartridge asks
/// for the titles once.
const TITLES_VERSION: &[u8; 8] = b"00000001";

/// The information centre's reply to a request: `x1` asks, `x5` (or `26`, `36`-`38`)
/// answers, with the header and a body of the cartridge's length.
pub(super) fn information(centre: &Centre, request: &[u8]) -> Option<Vec<u8>> {
    let kind = request.get(..2)?;
    let &(_, reply_kind, len) = INFO_REPLIES
        .iter()
        .find(|(asked, _, _)| &asked[..] == kind)?;
    let fields = request.get(38..).unwrap_or_default();
    let field = |from: usize, to: usize| -> u8 {
        fields
            .get(from..to)
            .and_then(|f| std::str::from_utf8(f).ok())
            .and_then(|f| f.parse().ok())
            .unwrap_or(0)
    };
    let now = centre.clock.now();
    let course = field(0, 2);
    let mut body = vec![b'0'; len];
    // The versions of the notice titles and of the key information (bank 3 `$A616`-`$A622`):
    // titles that differ from the cartridge's make it ask for them, key information not blank
    // makes it ask for that.
    let versions = match reply_kind {
        b"05" => Some(4),
        b"25" | b"26" => Some(0),
        b"55" => Some(1),
        _ => None,
    };
    if let Some(at) = versions {
        write(&mut body, at, TITLES_VERSION);
        write(&mut body, at + 8, b"        ");
    }
    match reply_kind {
        b"05" => meetings(centre, now, &mut body),
        b"15" => card(centre, now, course, field(3, 5), &mut body),
        b"75" => weights(centre, now, course, field(2, 4), &mut body),
        b"25" => odds(centre, now, course, field(3, 5), &mut body),
        b"65" => body = changes(centre, now, course, field(2, 3)),
        b"26" => quinella_odds(centre, now, course, field(3, 5), &mut body),
        b"45" => {
            let wanted = (field(2, 4), field(4, 5), field(5, 6));
            results(centre, now, course, wanted, field(6, 8), &mut body);
        }
        b"35" | b"36" | b"37" | b"38" => {
            let wanted = (field(2, 4), field(4, 5), field(5, 6));
            payouts(centre, now, reply_kind, course, wanted, &mut body);
        }
        b"55" => notices(fields, &mut body),
        _ => {}
    }
    let mut reply = reply_kind.to_vec();
    reply.extend_from_slice(b"0000");
    // The rest of the header as the request had it (its last bytes look like the versions of
    // the notice titles and key info the cartridge holds; zeros make it say they changed).
    match (std::env::var_os("JRAPAT_HDR_ECHO"), request.get(6..38)) {
        (Some(_), Some(rest)) => reply.extend_from_slice(rest),
        _ => reply.extend_from_slice(&[b'0'; 32]),
    }
    reply.extend_from_slice(&body);
    Some(reply)
}

fn write(body: &mut [u8], at: usize, bytes: &[u8]) {
    if let Some(target) = body.get_mut(at..at + bytes.len()) {
        target.copy_from_slice(bytes);
    }
}

/// The layout of a payouts reply (`35` win, `36` place, `37` bracket quinella, `38`
/// quinella): 0-5 year, 6 meeting, 7 day, then a group per race from 10, then three totals the
/// cartridge checks (`$B505`, bank 3, tables at `$B48D`): the sum of the combinations' digits,
/// of the amounts, and of the refund field.
struct PayoutLayout {
    kind: BetType,
    /// Digits of a race group: 0-1 race, 2 state, the items, the refund field.
    group: usize,
    items: usize,
    /// Width of an item's combination; the amount follows on 8 digits, right-aligned with
    /// spaces (a digit in the amount's second place shows "High pay").
    combination: usize,
    /// `(at, width)` of the combinations' total, then the amounts' total (10 digits) and the
    /// refund total.
    totals: [(usize, usize); 3],
}

const PAYOUT_LAYOUTS: [(&[u8; 2], PayoutLayout); 4] = [
    (
        b"35",
        PayoutLayout {
            kind: BetType::Win,
            group: 44,
            items: 3,
            combination: 2,
            totals: [(538, 3), (541, 10), (551, 4)],
        },
    ),
    (
        b"36",
        PayoutLayout {
            kind: BetType::Place,
            group: 64,
            items: 5,
            combination: 2,
            totals: [(778, 4), (782, 10), (792, 4)],
        },
    ),
    (
        b"37",
        PayoutLayout {
            kind: BetType::Bracket,
            group: 44,
            items: 3,
            combination: 3,
            totals: [(538, 4), (542, 10), (552, 3)],
        },
    ),
    (
        b"38",
        PayoutLayout {
            kind: BetType::Quinella,
            group: 53,
            items: 3,
            combination: 5,
            totals: [(646, 5), (651, 10), (661, 4)],
        },
    ),
];

/// A race's state in a payouts reply.
const NOT_FINAL: u8 = b'0';
const PAID: u8 = b'1';
const VOID: u8 = b'3';
const NO_SALES: u8 = b'5';

/// The value of the digits of a field, other characters skipped (as the cartridge's check
/// reads them).
fn digits_value(field: &[u8]) -> u64 {
    field
        .iter()
        .filter(|b| b.is_ascii_digit())
        .fold(0, |value, b| value * 10 + u64::from(b - b'0'))
}

/// The payouts (`35`-`38`) of a meeting, asked by course, year, meeting and day. A race shows
/// its winning combinations once its results are known, "Not final" before; the horses
/// scratched are its refunds (brackets: those whose every horse was scratched).
fn payouts(
    centre: &Centre,
    now: Moment,
    reply_kind: &[u8],
    course: u8,
    (year, kai, day): (u8, u8, u8),
    body: &mut [u8],
) {
    let Some((_, layout)) = PAYOUT_LAYOUTS.iter().find(|(k, _)| &k[..] == reply_kind) else {
        return;
    };
    let item = layout.combination + 8;
    let refunds_at = 3 + layout.items * item;
    // Every group blank: races the meeting does not have show nothing.
    for race in 0..12 {
        let at = 10 + race * layout.group;
        write(body, at, &vec![b' '; layout.group]);
    }
    let meeting = meeting_asked(centre, now, course, (year, kai, day));
    if let Some(meeting) = &meeting {
        write(body, 0, &text::digits(u64::from(meeting.date.year), 6));
        write(body, 6, &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10]);
        let races = centre.db.races_at(meeting.date, course);
        for (k, race) in races.iter().take(12).enumerate() {
            let at = 10 + k * layout.group;
            let group = &mut body[at..at + layout.group];
            group[..2].copy_from_slice(&text::digits(u64::from(race.number), 2));
            group[2] = race_payouts(centre, now, layout, race, &mut group[3..refunds_at]);
            if group[2] == NOT_FINAL {
                continue;
            }
            let runners = centre.db.runners_of(race.date, race.course, race.number);
            let refunds = &mut group[refunds_at..];
            if layout.kind == BetType::Bracket {
                let refunded = |b: u8| {
                    let in_bracket: Vec<_> = runners.iter().filter(|r| r.bracket == b).collect();
                    !in_bracket.is_empty() && in_bracket.iter().all(|r| r.scratched)
                };
                if (1..=8).any(refunded) {
                    for (b, cell) in (1..=8).zip(refunds.iter_mut()) {
                        *cell = if refunded(b) { b'1' } else { b'0' };
                    }
                }
            } else {
                let scratched: Vec<u8> = runners
                    .iter()
                    .filter(|r| r.scratched)
                    .map(|r| r.horse)
                    .collect();
                refunds[0] = if scratched.is_empty() { b'0' } else { b'1' };
                for (k, cell) in refunds[1..11].chunks_mut(2).enumerate() {
                    let horse = scratched.get(k).copied().unwrap_or(0);
                    cell.copy_from_slice(&text::digits(u64::from(horse), 2));
                }
            }
        }
    }
    // The totals the cartridge checks.
    let (mut combinations, mut amounts, mut refunds) = (0, 0, 0);
    for race in 0..12 {
        let group = &body[10 + race * layout.group..10 + (race + 1) * layout.group];
        for item_at in (3..refunds_at).step_by(item) {
            combinations += digits_value(&group[item_at..item_at + layout.combination]);
            amounts += digits_value(&group[item_at + layout.combination..item_at + item]);
        }
        let field = &group[refunds_at..];
        refunds += if layout.kind == BetType::Bracket {
            field.iter().map(|&b| digits_value(&[b])).sum::<u64>()
        } else {
            field[1..11].chunks(2).map(digits_value).sum()
        };
    }
    for ((at, width), total) in layout.totals.iter().zip([combinations, amounts, refunds]) {
        write(body, *at, &text::digits(total, *width));
    }
}

/// The meeting an information form asks for by course, year, meeting and day: the last one so
/// far.
fn meeting_asked(
    centre: &Centre,
    now: Moment,
    course: u8,
    (year, kai, day): (u8, u8, u8),
) -> Option<Meeting> {
    let mut dates: Vec<Date> = centre
        .db
        .races
        .iter()
        .filter(|r| {
            r.course == course && r.date <= now.date && r.date.year % 100 == u16::from(year)
        })
        .map(|r| r.date)
        .collect();
    dates.sort_by_key(|d| std::cmp::Reverse(d.days()));
    dates.dedup();
    dates
        .into_iter()
        .filter_map(|date| meeting_of(centre, date, course))
        .find(|m| m.kai % 10 == kai && m.day % 10 == day)
}

/// The text of a winning combination as the payouts and results pages want it.
fn combination(kind: BetType, first: u8, second: u8) -> String {
    match kind {
        BetType::Win | BetType::Place => format!("{first:02}"),
        BetType::Bracket => format!("{first}-{second}"),
        BetType::Quinella => format!("{first:02}-{second:02}"),
    }
}

/// A race's state in a payouts reply, its winning combinations written in `items`.
fn race_payouts(
    centre: &Centre,
    now: Moment,
    layout: &PayoutLayout,
    race: &Race,
    items: &mut [u8],
) -> u8 {
    let known = Moment {
        date: race.date,
        minute: race.post + RESULTS,
    } <= now;
    let all = centre.db.payouts_of(race.date, race.course, race.number);
    if !known || all.is_empty() {
        return NOT_FINAL;
    }
    let bit = 1 << (layout.kind.digit() - 1);
    if race.bet_types & bit == 0 {
        return NO_SALES;
    }
    let mut won: Vec<_> = all.iter().filter(|p| p.kind == layout.kind).collect();
    if won.is_empty() {
        return VOID;
    }
    won.sort_by_key(|p| (p.first, p.second));
    let item = layout.combination + 8;
    for (p, cell) in won.iter().zip(items.chunks_mut(item)) {
        let line = format!(
            "{:>w$}{:>8}",
            combination(layout.kind, p.first, p.second),
            p.yen.min(99_999_999),
            w = layout.combination
        );
        cell.copy_from_slice(line.as_bytes());
    }
    PAID
}

/// The refunds of a race in its results (`45`): 509 a flag and five 2-digit horses scratched,
/// 520-527 a digit per bracket whose every horse was scratched (blank when none was).
fn result_refunds(runners: &[&Runner], body: &mut [u8]) {
    let scratched: Vec<u8> = runners
        .iter()
        .filter(|r| r.scratched)
        .map(|r| r.horse)
        .collect();
    body[509] = if scratched.is_empty() { b'0' } else { b'1' };
    for k in 0..5 {
        let horse = scratched.get(k).copied().unwrap_or(0);
        write(body, 510 + 2 * k, &text::digits(u64::from(horse), 2));
    }
    let refunded = |b: u8| {
        let in_bracket: Vec<_> = runners.iter().filter(|r| r.bracket == b).collect();
        !in_bracket.is_empty() && in_bracket.iter().all(|r| r.scratched)
    };
    if (1..=8).any(refunded) {
        for b in 1..=8u8 {
            body[519 + usize::from(b)] = if refunded(b) { b'1' } else { b'0' };
        }
    }
}

/// The results of a race (`45`): 0-5 year, 6 meeting, 7 day, 10-11 race, 12-15 weather, 16-19
/// turf, 20-23 dirt, 24-51 name; from 80 seven 39-digit rows of the first horses home (0
/// place, 1-2 horse, 3-11 name, 12-20 jockey, 21-38 three numbers not known yet); then the
/// payouts, each a state digit and its items: bracket quinella at 353 (3 of 3 + 8), win at
/// 387 (3 of 2 + 8), place at 418 (5 of 2 + 8), quinella at 469 (3 of 5 + 8); the horses
/// refunded at 509 (a flag, five 2-digit numbers), the brackets refunded at 520; and the
/// totals the cartridge checks (`$B817`, bank 3) at 528, 532 and 542.
fn results(
    centre: &Centre,
    now: Moment,
    course: u8,
    wanted: (u8, u8, u8),
    number: u8,
    body: &mut [u8],
) {
    const BLOCKS: [(BetType, usize, usize, usize); 4] = [
        (BetType::Bracket, 353, 3, 3),
        (BetType::Win, 387, 3, 2),
        (BetType::Place, 418, 5, 2),
        (BetType::Quinella, 469, 3, 5),
    ];
    write(body, 24, &[b' '; 56]);
    for k in 0..7 {
        write(body, 80 + 39 * k, &[b' '; 39]);
    }
    for &(_, at, items, width) in &BLOCKS {
        write(body, at + 1, &vec![b' '; items * (width + 8)]);
    }
    write(body, 520, &[b' '; 8]);
    let meeting = meeting_asked(centre, now, course, wanted);
    let race = meeting.as_ref().and_then(|m| {
        centre
            .db
            .races_at(m.date, course)
            .into_iter()
            .find(|r| r.number == number)
    });
    if let (Some(meeting), Some(race)) = (&meeting, race) {
        write(body, 0, &text::digits(u64::from(meeting.date.year), 6));
        write(body, 6, &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10]);
        write(body, 10, &text::digits(u64::from(race.number), 2));
        write(body, 12, &text::digits(u64::from(meeting.weather), 4));
        write(body, 16, &text::digits(u64::from(meeting.turf), 4));
        write(body, 20, &text::digits(u64::from(meeting.dirt), 4));
        write(body, 24, &text::field(&race.name, 28));
        let known = Moment {
            date: race.date,
            minute: race.post + RESULTS,
        } <= now;
        let runners = centre.db.runners_of(race.date, race.course, race.number);
        let all = centre.db.payouts_of(race.date, race.course, race.number);
        if known && !all.is_empty() {
            let mut home: Vec<_> = runners.iter().filter(|r| r.finish > 0).collect();
            home.sort_by_key(|r| r.finish);
            for (k, runner) in home.iter().take(7).enumerate() {
                let at = 80 + 39 * k;
                body[at] = b'0' + runner.finish % 10;
                write(body, at + 1, &text::digits(u64::from(runner.horse), 2));
                write(body, at + 3, &text::name(&runner.name, 9));
                write(body, at + 12, &text::name(&runner.jockey, 9));
            }
            for &(kind, at, items, width) in &BLOCKS {
                let bit = 1 << (kind.digit() - 1);
                let mut won: Vec<_> = all.iter().filter(|p| p.kind == kind).collect();
                won.sort_by_key(|p| (p.first, p.second));
                body[at] = if race.bet_types & bit == 0 {
                    NO_SALES
                } else if won.is_empty() {
                    VOID
                } else {
                    PAID
                };
                for (k, p) in won.iter().take(items).enumerate() {
                    let line = format!(
                        "{:>width$}{:>8}",
                        combination(kind, p.first, p.second),
                        p.yen.min(99_999_999)
                    );
                    write(body, at + 1 + k * (width + 8), line.as_bytes());
                }
            }
            result_refunds(&runners, body);
        }
    }
    let (mut combinations, mut amounts) = (0, 0);
    for &(_, at, items, width) in &BLOCKS {
        for k in 0..items {
            let item = at + 1 + k * (width + 8);
            combinations += digits_value(&body[item..item + width]);
            amounts += digits_value(&body[item + width..item + width + 8]);
        }
    }
    let refunds = body[510..520].chunks(2).map(digits_value).sum::<u64>()
        + body[520..528]
            .iter()
            .map(|&b| digits_value(&[b]))
            .sum::<u64>();
    write(body, 528, &text::digits(combinations, 4));
    write(body, 532, &text::digits(amounts, 10));
    write(body, 542, &text::digits(refunds, 4));
}

/// The changes of a meeting (`65`), its body as long as its list: 0-3 racecourse, 4 meeting, 5 day,
/// then from 15 one 35-character record per change, the message's end closing the list (bank
/// 2 `$A94B`, 30 records at most). A record: 0 kind (`0` scratched or excluded, `1` jockey or
/// weight carried), 1-2 race, 3-4 horse; a scratch then 5-13 the name; a jockey change 5 a
/// mark, 6 `1`, 7-15 the new jockey, 25-28 the weight carried. Only scratches are known here.
fn changes(centre: &Centre, now: Moment, course: u8, day: u8) -> Vec<u8> {
    let mut body = vec![b'0'; 15];
    // `2` asks for the day before.
    let date = if day == 2 {
        Date::from_days(now.date.days() - 1)
    } else {
        now.date
    };
    let Some(meeting) = meeting_of(centre, date, course) else {
        return body;
    };
    write(&mut body, 0, &course_name(meeting.course));
    write(
        &mut body,
        4,
        &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10],
    );
    for race in centre.db.races_at(date, course) {
        for runner in centre.db.runners_of(date, course, race.number) {
            if !runner.scratched || body.len() >= 15 + 30 * 35 {
                continue;
            }
            let mut record = vec![b' '; 35];
            record[0] = b'0';
            write(&mut record, 1, &text::digits(u64::from(race.number), 2));
            write(&mut record, 3, &text::digits(u64::from(runner.horse), 2));
            write(&mut record, 5, &text::name(&runner.name, 9));
            body.extend_from_slice(&record);
        }
    }
    body
}

/// The notices the centre gives: title, then the lines of the page (14 full-width characters
/// a line).
const NOTICES: [(&str, &[&str]); 3] = [
    (
        "情報センターのご案内",
        &[
            "この情報センターは",
            "Ｚａｘｎｅｓの中にあります。",
            "開催案内、オッズ、出馬表、",
            "払戻情報、競走成績などを",
            "照会できます。",
        ],
    ),
    (
        "時計について",
        &[
            "センターの時計は仮想です。",
            "開始の日時と速さは",
            "Ｚａｘｎｅｓの設定で",
            "変えられます。",
        ],
    ),
    (
        "レース情報について",
        &["レース情報は設定で選んだ", "データベースから作られます。"],
    ),
];

/// The notices (`55`). Asked with `0`, the titles: 0 `1`, 1-8 the titles' version, 9-16 the
/// key information's version (blank: none), 17-22 a flag per title (`1` there is one; all `0`
/// draws garbage), then five 28-byte titles from 23 (bank 3 `$A198`, shown from `$7418`).
/// Asked for one, its page: 0 `2`, 17 its number (`1`-`5`; `6` is the key information), the
/// cartridge checking both (`$A1F1`); 23-50 the title; the page shows 28-byte lines from 26,
/// the first one over the title's end: the title goes after three spaces, so that line is the
/// title, and the text follows from 54.
fn notices(fields: &[u8], body: &mut [u8]) {
    // The request: 0-7 the titles' version the cartridge holds, 8 `0` for the titles or the
    // notice's number.
    let asked = fields.get(8).copied().unwrap_or(b'0');
    if !(b'1'..=b'6').contains(&asked) {
        body[0] = b'1';
        for k in 0..6 {
            body[17 + k] = if k < NOTICES.len() { b'1' } else { b'0' };
        }
        for k in 0..5 {
            let title = NOTICES.get(k).map_or("", |n| n.0);
            write(body, 23 + 28 * k, &text::field(title, 28));
        }
        return;
    }
    body[0] = b'2';
    body[17] = asked;
    write(body, 18, &[b' '; 699 - 18]);
    let Some((title, lines)) = NOTICES.get(usize::from(asked - b'1')) else {
        return;
    };
    write(body, 23, &text::field(&format!("   {title}"), 28));
    for (k, line) in lines.iter().take(23).enumerate() {
        write(body, 54 + 28 * k, &text::field(line, 28));
    }
}

/// The meetings (`05`): 0-3 the time `hhmm`, then six 35-digit course records from 20,
/// today's three and the day before's three: 0-1 course, 4 meeting, 5 day, 22 weather (1
/// sunny, 2 cloudy, 3 rain), 23-26, 27-30, 31-34 four-digit values (weather, turf, dirt rows).
fn meetings(centre: &Centre, now: Moment, body: &mut [u8]) {
    write(body, 0, now.hhmm().as_bytes());
    let yesterday = Date::from_days(now.date.days() - 1);
    for (group, date) in [now.date, yesterday].into_iter().enumerate() {
        for (k, meeting) in centre.db.meetings_on(date).iter().enumerate() {
            let at = 20 + 35 * (3 * group + k);
            write(body, at, &text::digits(u64::from(meeting.course), 4));
            write(
                body,
                at + 4,
                &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10],
            );
            write(body, at + 22, &[b'0' + meeting.weather % 10]);
            write(body, at + 23, &text::digits(u64::from(meeting.weather), 4));
            write(body, at + 27, &text::digits(u64::from(meeting.turf), 4));
            write(body, at + 31, &text::digits(u64::from(meeting.dirt), 4));
        }
    }
}

/// The meeting of `course` on `date`, if it races then.
fn meeting_of(centre: &Centre, date: Date, course: u8) -> Option<Meeting> {
    centre
        .db
        .meetings_on(date)
        .into_iter()
        .find(|m| m.course == course)
}

/// The JRA racecourses by code, as the pages head them (two kanji, four bytes).
const COURSES: [&str; 10] = [
    "札幌", "函館", "福島", "新潟", "東京", "中山", "中京", "京都", "阪神", "小倉",
];

/// A racecourse's name, four bytes.
fn course_name(course: u8) -> Vec<u8> {
    let name = usize::from(course)
        .checked_sub(1)
        .and_then(|k| COURSES.get(k))
        .copied()
        .unwrap_or("");
    text::field(name, 4)
}

/// The header shared by the race pages: 0-3 the racecourse, 4 meeting, 5 day (the cartridge
/// draws them as `札幌3回6日`).
fn race_header(meeting: &Meeting, body: &mut [u8]) {
    write(body, 0, &course_name(meeting.course));
    write(body, 4, &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10]);
}

/// `hhmm` of minutes after midnight.
fn hhmm(minutes: u16) -> Vec<u8> {
    format!("{:02}{:02}", minutes / 60, minutes % 60).into_bytes()
}

/// The race card (`15`): 0-3 racecourse, 4 meeting, 5 day, 8-9 race, 10-11 runners, 12-15 the
/// surface (text), 16-19 distance, 21-24 post time, 26-53 race name; from 82 one 47-byte row
/// per runner: 0-1 bracket, 2-3 horse, 4 status (`9` scratched), 5-13 name, 23-26 weight
/// carried, 27 mark, 28 `1`, 29-37 jockey (half-width).
fn card(centre: &Centre, now: Moment, course: u8, race: u8, body: &mut [u8]) {
    let Some(meeting) = meeting_of(centre, now.date, course) else {
        return;
    };
    let Some(race) = centre
        .db
        .races_at(now.date, course)
        .into_iter()
        .find(|r| r.number == race.max(1))
    else {
        return;
    };
    let runners = centre.db.runners_of(race.date, race.course, race.number);
    race_header(&meeting, body);
    write(body, 8, &text::digits(u64::from(race.number), 2));
    write(body, 10, &text::digits(runners.len() as u64, 2));
    write(
        body,
        12,
        &text::field(if race.dirt { "ダ" } else { "芝" }, 4),
    );
    write(body, 16, &text::digits(u64::from(race.distance), 4));
    write(body, 21, &hhmm(race.post));
    write(body, 26, &text::field(&race.name, 28));
    for (k, runner) in runners.iter().take(22).enumerate() {
        let mut row = vec![b' '; 47];
        write(&mut row, 0, &text::digits(u64::from(runner.bracket), 2));
        write(&mut row, 2, &text::digits(u64::from(runner.horse), 2));
        row[4] = if runner.scratched { b'9' } else { b'1' };
        write(&mut row, 5, &text::name(&runner.name, 9));
        let carried = format!("{:>2}.{}", runner.carried / 10, runner.carried % 10);
        write(&mut row, 23, &text::field(&carried, 4));
        row[27] = b'0';
        row[28] = b'1';
        write(&mut row, 29, &text::name(&runner.jockey, 9));
        write(body, 82 + 47 * k, &row);
    }
}

/// The horse weights (`75`): 0-3 racecourse, 4 meeting, 5 day, 8-11 time, 12-13 race, 14-15
/// rows, 16-19 distance, 21-48 race name; from 76 one 9-digit row per runner: horse (2),
/// status (`1`, `9` scratched), weight (3), sign (`1` +, `2` -, `0` none; a guess for `2`), change (2).
fn weights(centre: &Centre, now: Moment, course: u8, race: u8, body: &mut [u8]) {
    let Some(meeting) = meeting_of(centre, now.date, course) else {
        return;
    };
    let Some(race) = centre
        .db
        .races_at(now.date, course)
        .into_iter()
        .find(|r| r.number == race.max(1))
    else {
        return;
    };
    let runners = centre.db.runners_of(race.date, race.course, race.number);
    race_header(&meeting, body);
    write(body, 8, &now.hhmm().into_bytes());
    write(body, 12, &text::digits(u64::from(race.number), 2));
    write(body, 14, &text::digits(runners.len() as u64, 2));
    write(body, 16, &text::digits(u64::from(race.distance), 4));
    write(body, 21, &text::field(&race.name, 28));
    for (k, runner) in runners.iter().take(18).enumerate() {
        let change = runner.body_weight_change;
        let row = format!(
            "{:02}{}{:03}{}{:02}",
            runner.horse,
            if runner.scratched { 9 } else { 1 },
            runner.body_weight % 1000,
            match change.signum() {
                1 => '1',
                -1 => '2',
                _ => '0',
            },
            change.unsigned_abs() % 100
        );
        write(body, 76 + 9 * k, row.as_bytes());
    }
}

/// The quinella odds of a race (`26`): the header as the odds (`25`) have it, then 141-142 the
/// number of horses `n` and from 143 a 6-character cell per pair of horses, `1-2`, `1-3` ...
/// `1-n`, `2-3` ... (bank 3 `$A990` spreads them into its 18 x 18 table; `n` must be right,
/// 0 sends it astray). The odds come from the win odds (Harville, a 25 % take).
fn quinella_odds(centre: &Centre, now: Moment, course: u8, race: u8, body: &mut [u8]) {
    let Some(meeting) = meeting_of(centre, now.date, course) else {
        write(body, 141, b"01");
        return;
    };
    let Some(race) = centre
        .db
        .races_at(now.date, course)
        .into_iter()
        .find(|r| r.number == race.max(1))
    else {
        write(body, 141, b"01");
        return;
    };
    let runners = centre.db.runners_of(race.date, race.course, race.number);
    let n = runners
        .iter()
        .map(|r| r.horse)
        .max()
        .unwrap_or(1)
        .clamp(1, 18);
    write(body, 16, &course_name(meeting.course));
    write(
        body,
        20,
        &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10],
    );
    write(body, 86, b"111");
    write(body, 24, &text::digits(u64::from(race.number), 2));
    write(body, 27, now.hhmm().as_bytes());
    write(body, 31, &text::field(&race.name, 28));
    write(body, 141, &text::digits(u64::from(n), 2));
    let chance = |horse: u8| {
        runners
            .iter()
            .find(|r| r.horse == horse && !r.scratched && r.win_odds >= 1.0)
            .map_or(0.0, |r| 0.8 / r.win_odds)
    };
    let mut at = 143;
    for first in 1..n {
        for second in first + 1..=n {
            let (p, q) = (chance(first), chance(second));
            let together = if p > 0.0 && q > 0.0 && p < 1.0 && q < 1.0 {
                p * q / (1.0 - p) + q * p / (1.0 - q)
            } else {
                0.0
            };
            let cell = if together > 0.0 {
                format!("{:>6.1}", (0.75 / together).clamp(1.0, 9999.9))
            } else {
                "      ".to_owned()
            };
            write(body, at, cell.as_bytes());
            at += 6;
        }
    }
}

/// Odds as the odds pages show them: five characters, one decimal (`  5.4`, `123.4`).
fn odds_text(odds: f32) -> Vec<u8> {
    let odds = odds.clamp(1.0, 999.9);
    format!("{odds:>5.1}").into_bytes()
}

/// The win, place and bracket quinella odds (`25`): 0-15 the versions, 16-19 racecourse, 20
/// meeting, 21 day, 24-25 race, 27-30 time, 86-88 `1` (place and bracket odds given),
/// 31-58 race name; from 156 the bracket quinella odds (1-1, 1-2 ... 8-8, five characters
/// each); from 336 one 17-digit record per horse: number (2), win, place low, place high (five
/// characters each). The runners' final win odds give the win odds; place and bracket odds are
/// worked out from them (the database keeps no other odds).
fn odds(centre: &Centre, now: Moment, course: u8, race: u8, body: &mut [u8]) {
    let Some(meeting) = meeting_of(centre, now.date, course) else {
        return;
    };
    let Some(race) = centre
        .db
        .races_at(now.date, course)
        .into_iter()
        .find(|r| r.number == race.max(1))
    else {
        return;
    };
    let runners: Vec<&Runner> = centre
        .db
        .runners_of(race.date, race.course, race.number)
        .into_iter()
        .filter(|r| !r.scratched && r.win_odds >= 1.0)
        .collect();
    write(body, 16, &course_name(meeting.course));
    write(
        body,
        20,
        &[b'0' + meeting.kai % 10, b'0' + meeting.day % 10],
    );
    write(body, 86, b"111");
    write(body, 24, &text::digits(u64::from(race.number), 2));
    write(body, 27, now.hhmm().as_bytes());
    write(body, 31, &text::field(&race.name, 28));
    // Blank cells for the horses and brackets without odds.
    for horse in 1..=18usize {
        let mut record = text::digits(horse as u64, 2);
        record.extend_from_slice(&[b' '; 15]);
        write(body, 336 + 17 * (horse - 1), &record);
    }
    write(body, 156, &[b' '; 180]);
    // Win probabilities from the odds (a 20 % take), for the derived odds.
    let chance = |r: &Runner| 0.8 / r.win_odds;
    for runner in &runners {
        if !(1..=18).contains(&runner.horse) {
            continue;
        }
        let place = (runner.win_odds / 3.0).max(1.0);
        let mut record = text::digits(u64::from(runner.horse), 2);
        record.extend(odds_text(runner.win_odds));
        record.extend(odds_text(place));
        record.extend(odds_text(place * 1.6));
        write(body, 336 + 17 * (usize::from(runner.horse) - 1), &record);
    }
    let mut cell = 0;
    for first in 1..=8u8 {
        for second in first..=8u8 {
            let bracket = |b: u8| {
                runners
                    .iter()
                    .filter(|r| r.bracket == b)
                    .map(|r| chance(r))
                    .sum::<f32>()
            };
            let (p, q) = (bracket(first), bracket(second));
            let together = if first == second { p * p } else { 2.0 * p * q };
            if together > 0.0 {
                write(body, 156 + 5 * cell, &odds_text(0.75 / together));
            }
            cell += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{JraPat, JraPatConfig};
    use super::*;

    /// Centres on a one-race database, the clock at `start`.
    fn centres(start: &str) -> (JraPat, std::path::PathBuf) {
        let folder = std::env::temp_dir().join(format!(
            "jrapat-replies-{}-{}",
            std::process::id(),
            start.replace([' ', ':'], "")
        ));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("races.csv"),
            "date,course,race,name,post,distance,surface\n1995-05-28,5,10,東京優駿,15:40,2400,turf\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("runners.csv"),
            "date,course,race,horse,bracket,name\n1995-05-28,5,10,3,2,タヤスツヨシ\n\
             1995-05-28,5,10,7,4,ジェニュイン\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("payouts.csv"),
            "date,course,race,type,combination,yen\n1995-05-28,5,10,win,3,450\n",
        )
        .unwrap();
        let config = JraPatConfig {
            database: Some(folder.clone()),
            start: start.into(),
            ..JraPatConfig::default()
        };
        (JraPat::new(&config), folder)
    }

    fn ask(pat: &JraPat, request: &str) -> String {
        let mut centre = pat.centre.lock().unwrap();
        centre.with_book(|centre, book| {
            settle(centre, book);
            betting(centre, book, "1234", request).unwrap()
        })
    }

    #[test]
    fn the_guidelines_carry_the_day() {
        let (pat, folder) = centres("1995-05-28 10:00");
        let reply = ask(&pat, "0100000000000000000000");
        assert_eq!(reply.len(), 38 + 114 + 580);
        let body = &reply[38..];
        assert_eq!(&body[..10], "9505281000");
        assert_eq!(&body[10..12], "01");
        assert_eq!(&body[82..90], "00100000");
        // Slot 1: Tokyo, '95, race 10 sells everything, horses 3 and 7, brackets 2 and 4.
        assert_eq!(&body[114..117], "105");
        assert_eq!(&body[121 + 18..121 + 20], "15");
        let race10 = &body[145 + 38 * 9..145 + 38 * 10];
        assert_eq!(&race10[..8], "00700070");
        assert_eq!(&race10[22..26], "0707");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_bet_is_bought_then_paid() {
        let (pat, folder) = centres("1995-05-28 15:00");
        ask(
            &pat,
            "11202013000000000000001234567800001234081970010100000",
        );
        // One win bet on horse 3 of Tokyo's 10th, 1,000 yen.
        let reply = ask(
            &pat,
            &format!("21{}1{}", "0".repeat(24), "0010510100030010"),
        );
        assert_eq!(&reply[2..6], "0000");
        assert_eq!(&reply[38 + 32..38 + 34], "01");
        {
            let centre = pat.centre.lock().unwrap();
            let account = &centre.memory.accounts["12345678"];
            assert_eq!(account.balance, 99_000);
            assert_eq!(account.bets[0].paid, None);
        }
        // Too late for the same race once it has closed.
        let mut late = JraPat::new(&JraPatConfig {
            database: Some(folder.clone()),
            start: "1995-05-28 15:39".into(),
            ..JraPatConfig::default()
        });
        let refused = ask(
            &late,
            &format!("21{}1{}", "0".repeat(24), "0010510100030010"),
        );
        assert_eq!(&refused[2..6], REFUSED);
        // The race run, the bet is paid 450 yen per 100.
        late = pat.clone();
        late.centre.lock().unwrap().clock =
            super::super::Clock::new(Moment::parse("1995-05-28 16:00").unwrap(), 1.0);
        ask(&late, "0100000000000000000000");
        let centre = late.centre.lock().unwrap();
        let account = &centre.memory.accounts["12345678"];
        assert_eq!(account.bets[0].paid, Some(4_500));
        assert_eq!(account.balance, 103_500);
        drop(centre);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
