//! The subscribers of the emulated JRA-PAT: their number, password, money and bets, kept in
//! one JSON file with the virtual clock's last time. The first registration (or the first
//! login of a number not known) opens the account, with the configured opening balance.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// One bet a subscriber bought.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bet {
    /// The receipt number of the purchase it was part of.
    pub receipt: u16,
    /// Virtual `yyyy-mm-dd hh:mm` it was bought at.
    pub bought: String,
    /// Race day `yyyy-mm-dd`.
    pub date: String,
    pub course: u8,
    pub race: u8,
    /// 1 win, 2 place, 3 bracket quinella, 4 quinella (the cartridge's digit).
    pub kind: u8,
    pub first: u8,
    /// The second horse or bracket, 0 for win and place.
    pub second: u8,
    /// Yen staked.
    pub yen: u64,
    /// Yen paid back once the race is settled, `None` before.
    #[serde(default)]
    pub paid: Option<u64>,
}

/// One subscriber.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub password: String,
    /// `yyyymmdd`, as registered.
    #[serde(default)]
    pub birth: String,
    /// Money in the bank account bets are taken from, in yen.
    pub balance: u64,
    /// The most a day's bets may total, in yen.
    pub limit: u64,
    #[serde(default)]
    pub bets: Vec<Bet>,
    /// The last receipt number given.
    #[serde(default)]
    pub receipt: u16,
}

impl Account {
    /// A new account with `balance` yen and the same bet limit.
    #[must_use]
    pub fn new(password: &str, birth: &str, balance: u64) -> Self {
        Self {
            password: password.to_owned(),
            birth: birth.to_owned(),
            balance,
            limit: balance,
            bets: Vec::new(),
            receipt: 0,
        }
    }

    /// Yen staked on the race day `date`.
    #[must_use]
    pub fn staked_on(&self, date: &str) -> u64 {
        self.bets
            .iter()
            .filter(|b| b.date == date)
            .map(|b| b.yen)
            .sum()
    }

    /// The betting calls of `date`: its distinct receipts.
    #[must_use]
    pub fn receipts_on(&self, date: &str) -> u64 {
        let mut receipts: Vec<u16> = self
            .bets
            .iter()
            .filter(|b| b.date == date)
            .map(|b| b.receipt)
            .collect();
        receipts.sort_unstable();
        receipts.dedup();
        receipts.len() as u64
    }

    /// Yen paid back for the bets of `date`.
    #[must_use]
    pub fn paid_on(&self, date: &str) -> u64 {
        self.bets
            .iter()
            .filter(|b| b.date == date)
            .filter_map(|b| b.paid)
            .sum()
    }

    /// The next receipt number (1-9999, then round again).
    pub fn next_receipt(&mut self) -> u16 {
        self.receipt = self.receipt % 9999 + 1;
        self.receipt
    }
}

/// Every account and the clock's last virtual time, as saved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    /// Subscriber number (8 digits) -> account.
    pub accounts: BTreeMap<String, Account>,
    /// The caller's line (its own number, empty when it did not say) -> the subscriber who
    /// registered from it.
    pub lines: BTreeMap<String, String>,
    /// The configured start the clock ran from when last saved (`yyyy-mm-dd hh:mm`).
    pub start: String,
    /// The virtual time last reached, so a restarted server goes on from there.
    pub now: String,
}

/// Why an account was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    WrongPassword,
}

impl Book {
    /// The book in `path`; an empty one when the file does not exist yet.
    ///
    /// # Errors
    ///
    /// The file exists but is not a book.
    pub fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Writes the book (through a temporary file, so a crash never leaves half of it).
    ///
    /// # Errors
    ///
    /// The file cannot be written.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        let temporary = PathBuf::from(format!("{}.tmp", path.display()));
        std::fs::write(&temporary, text).map_err(|e| format!("{}: {e}", temporary.display()))?;
        std::fs::rename(&temporary, path).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The account `number` with `password`, opened with `balance` yen if it does not exist.
    ///
    /// # Errors
    ///
    /// The account exists with another password.
    pub fn open(
        &mut self,
        number: &str,
        password: &str,
        birth: &str,
        balance: u64,
    ) -> Result<&mut Account, Refusal> {
        let account = self
            .accounts
            .entry(number.to_owned())
            .or_insert_with(|| Account::new(password, birth, balance));
        if account.password == password {
            Ok(account)
        } else {
            Err(Refusal::WrongPassword)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_login_opens_the_account() {
        let mut book = Book::default();
        assert_eq!(
            book.open("12345678", "1111", "", 100_000).unwrap().balance,
            100_000
        );
        book.accounts.get_mut("12345678").unwrap().balance = 5;
        assert_eq!(
            book.open("12345678", "1111", "", 100_000).unwrap().balance,
            5
        );
        assert_eq!(
            book.open("12345678", "2222", "", 100_000).unwrap_err(),
            Refusal::WrongPassword
        );
    }

    #[test]
    fn book_round_trips() {
        let folder = std::env::temp_dir().join(format!("jrapat-book-{}", std::process::id()));
        let path = folder.join("book.json");
        let mut book = Book::default();
        let account = book.open("1", "p", "19700101", 300).unwrap();
        let receipt = account.next_receipt();
        account.bets.push(Bet {
            receipt,
            bought: "2022-10-05 10:00".into(),
            date: "2022-10-05".into(),
            course: 5,
            race: 11,
            kind: 4,
            first: 3,
            second: 7,
            yen: 200,
            paid: None,
        });
        book.save(&path).unwrap();
        assert_eq!(Book::load(&path).unwrap(), book);
        let _ = std::fs::remove_dir_all(folder);
    }
}
