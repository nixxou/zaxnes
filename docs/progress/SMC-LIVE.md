# Lot SMC-LIVE: Super Mario Club, English and live

Owner request (2026-12-13): Super Mario Club's pages from nintendo.com (news, game information)
as an alternative to the offline site, and a built-in English translation of the cartridge, as
for JRA-PAT. Branch `feat/smc-live`, from `feat/famicom-modem` `ce4aebc3`.

## The cartridge

Owner dump (never committed): iNES 1.0, MMC1, 128 KiB PRG, CHR-RAM, CRC32 `FA6F1C3F`; with the
kanji ROM appended it is a NES 2.0 mapper 1 submapper 6 image, as JRA-PAT.

## Steps

1. [x] The cartridge against the `smc` service, end to end (`tests/fns_smc_tests.rs`, needs
   `ZAXNES_SMC` and `ZAXNES_FNS_KANJI`): member number 12345678, connection DDX-TP (網ID),
   dial `B1 63W0607814413%g%` (163 then the second dial tone), "COM", the welcome page, PIN 1234,
   the day's guide, the contents (B), the software calendar menus.
   Found on the way: the modem did not wait for "COM" (no cartridge writes `$85`), so the
   service's "COM" reached the cartridge as data and it showed error 4300 then hung up, in the
   app as in the test. Fixed: a `W` in the number waits for "COM" (FIDELITY-LEADS FN8).
2. [x] Built-in English translation: pack `supermarioclub-japan-english.zxpk` (zxpksources
   `smcen/`, private), catalogue entry `SMC_ENGLISH`, option `english` on by default; the game
   in the game database (extra_roms.csv). Text blocks behind `JSR $D787` (records
   `[column][row][length][text]`, 5-bit values), 83 of 99 blocks; the buttons are kanji ROM
   glyphs (no pack can change them) written as EXEC/QUIT/OK/DONE; the logo glyph, the kana
   keyboard and the shared stock-exchange screens stay. The server's pages were English
   already. The service recognises the English ROM build too (`for_cartridge` 971D1D61).
   Found: `portable_state_tests::every_pack_says_how_its_states_carry` fails on the JRA-PAT
   pack (no states section), already on `feat/famicom-modem`; the SMC pack declares both ways.
3. [x] Live pages (`zax-fns-server/src/services/smc/live.rs`): nintendo.com's store lists
   (coming soon, new releases: 40 games each, server-rendered) and What's new (30 articles),
   read from their `__NEXT_DATA__` JSON without running scripts; cached as JSON
   (`ServerConfig.smc_cache`, app: user data `fns/smc-live.json`), fetched again after 6 h or by
   the page's "Fetch now"; laid over the base site (built in or `smc_site`): calendar by month /
   hardware (Switch 2, Switch) / genre, new releases, news records (headline, then the excerpt
   over Start/Select panes), the day's guide, the menu; the questionnaire stays. Every page is
   rendered before a live site replaces the current one (a bad fetch keeps the last good site).
   Settings: `network.smc.live` (off by default), radio Built in / Live on the Super Mario Club
   page of Options > FNS server, with the cache's state. Standalone: `--smc-live [CACHE]`.
   Checked on the cartridge (English pack) with a real fetch (40 / 56 / 30).
   Pre-existing failures seen on `feat/famicom-modem` (not of this lot): app
   `desktop_options_golden_tests::ro_1_the_excluded_list_is_unchanged` (the list misses the
   FNS settings) and `options_window_tests::req_ui_202_the_tabs_are_the_nine...` (the FNS
   server tab).

### The 30 seconds before the welcome page (2026-12-14)

- Not the modem: in Zaxnes the call is up within a second of the dial (`$80` then "COM"), and
  the cartridge then sends no command for about 35 s. It is in bank 6 `$869C`, waiting for its
  "Connecting" animation (bank 1 `$A131`) to end (`$EE` = `$FF`). The animation's script
  (`$A120`: 01 02 03 04 05 85 FF) plays five fixed steps of Mario and Luigi, about 27 s, and
  waits for the call only after the fifth (`$85`: `$EE` bit 6 set, then state `$A127[x]` = 6
  and a 160-frame delay). On the real network the steps covered the dial (second dial tone,
  `g` waiting up to 32.5 s for the polarity reversal); with an instant connection the whole
  animation shows. Reproducing the polarity reversal would change nothing.
- The pack's second component, `fast_connect` (on by default): `$A120` = `$85` and `$A127` = 6,
  so state 0 leads to the last step once the call is up: the welcome page about 3 s after the
  dial (frame 2660 instead of 4340 in the test flow).

