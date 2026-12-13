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
2. [ ] Built-in English translation (hack pack, zxpksources `smcen/`, component `english`).
   The server's pages are already in English (the SMC-Server site) and the cartridge draws them
   with its own half-width Latin glyphs; left in Japanese: the cartridge's own screens
   (registration, connection, PIN, waits, errors, the Execute/Cancel bar).
3. [ ] Live pages: news and game records from Nintendo's site, fetched in the background, cached,
   the offline site as fallback; option off by default (the server goes out to the internet).
