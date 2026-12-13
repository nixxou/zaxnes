# FNS-MODEM: the Famicom Network System's modem, a server, and a standalone server

Owner request (2026-12-13): a complete implementation of the Famicom Network System's
communication controller ("modem"), a server the games can talk to, a settings category in
Zaxnes to configure that server, the server address in the modem accessory, and a standalone
server program that can be deployed online without Zaxnes.

Branch `feat/famicom-modem`, worktree `C:/zaxbuild/wt-modem`, from dev 1382a4ff.

## Sources

- nesdev forum thread t=18530 (225 posts, 2019-02 to 2026-12-08) and the nesdev wiki pages
  "Family Computer Network System" (2026-04-20), "Famicom Network Controller" (2026-06-27),
  "Family Computer Network Adapter" (2026-04-22): the adapter and CPU2 registers, the command
  table, the response formats, the connection status codes.
- Ben Boldt's SourceGen project of the RF5A18 internal ROM (labels and comments only, no ROM
  bytes; ROM CRC32 `b6521c65`): the command handler table, the mailbox waits, the RAM map.
- ThroatyMumbo's MIT projects (GitHub, 2026-09 to 11): `SMC-Server` (the Super Mario Club far
  end, reverse-engineered from the cartridge: framing, checksums, login, PIN, menus, pages),
  `FCNS-Messenger` and `SMB-FCNS` (homebrews with a complete CPU2 mailbox driver).
- Ben Boldt's `flash-fns` (MIT): the flash cartridge (MMC1 and MMC3 CPLD mappers).
- Cloned outside the repo in `C:/zaxbuild/fns-ext`; nothing copied verbatim, the Rust is ours.

## What CPU2 is, and how we emulate it

The adapter's second CPU (RF5A18, a 65C02 at 2.4576 MHz with an 8 KiB internal ROM) runs the
modem: dialing, answering, the 1200 bit/s UART, and a mailbox with the Famicom. Its ROM is
dumped but not published, so it is emulated at the level of its command protocol (HLE):

- the mailbox (`$40D0-$40D3` on the Famicom side), with the exact handshake the cartridges'
  drivers use (send: wait idle, `$7F`, `$3F`, header with `$BF`, 3-byte chunks toggling bit 7,
  release `$FF`; receive: `$7F`, header, `$FF`, chunks, wait idle);
- the commands ($00 dial, $01 hang up, $02 answer, $03 revision and status, $10-$12, $40 send,
  $41, $60 configuration, $61 abort, $62-$68, $69 coefficients, $6A, $7B reset, $7C-$7F
  CRC-protected memory access) with their modes 0-5, and the `$E1` refusal;
- the responses ($80/$81/$82 call status, $83, $90-$92, $C0 received data framed on the
  `$8A` terminator and the `$8F` cap, $C1, $E0 line lost, $F0), queued up to 13;
- the "COM" wait after the carrier when the configuration asks for it (`$85` bit 7 clear).

The line behind the modem is not emulated as audio: dialing a number opens a connection to a
server over TCP, and the bytes CPU2 sends and receives at 1200 bit/s go through it, paced at
the modem's rate.

## The link protocol (Zaxnes to server)

TCP, one connection per call. The client sends one text line, then the line carries raw bytes
both ways until either side closes it (= hang up):

- `ZFNS/1 DIAL <number>`: a call to `<number>`. The server answers `CONNECT`, `BUSY` or
  `NO ANSWER` (one line), then the data.
- `ZFNS/1 ANSWER <number>`: wait for a call to `<number>` (another Zaxnes dialing it); the
  server answers `RING` when one comes, then the data.

The server routes a number either to a built-in service (Super Mario Club, ...) or to a Zaxnes
waiting on it (console to console, as FCNS-Messenger and SMB-FCNS do on two real consoles).

## Steps

1. [x] CPU2 HLE in zax-nes (`fns_modem.rs`), 10 tests driving the mailbox like the homebrew driver.
2. [x] The keypad controller (HVC-051, 24 bits on `$4016` D1), plugged for every FNS cartridge, keys from the PC keyboard.
3. [x] `zax-fns-server` crate: the link protocol, the switchboard, the Super Mario Club service
       (Rust port of SMC-Server's frame codec, replies, site and its `site/` data, checked byte
       for byte against the Python original on a whole recorded session: 102 exchanges, 167
       blocks, `tests/smc_oracle.rs`), and the standalone binary. `*` in the numbers is any
       other number (after the consoles waiting for calls); default `0000=echo; *=smc`.
4. [x] Zaxnes: the modem transport, the "Network" settings tab (server + modem), the modem
       accessory's server address and phone number.
5. [~] End-to-end checks: SMB-FCNS built locally (cc65 in WSL, the game's own ROM), two cores
       wired as the switchboard does reach the 2-player game and Mario moves on both screens
       (`tests/fns_link_smb_tests.rs`, `ZAXNES_SMBFCNS`). FCNS-Messenger needs llvm-mos (not
       installed). The same through the real server and sockets, as the host pumps the line
       (`two_consoles_play_smb_through_the_server`). Left: two Zaxnes windows, by hand.
6. [ ] Cartridge services: each one needs its dump to reverse its client (JRA-PAT, Famicom
       Trade, ...). No Famicom Network System dump is in the owner's collections (2026-12-13).
7. [x] libretro (ZAXNES_FNS_SERVER / ZAXNES_FNS_NUMBER), docs (FNS-SERVER.md, FIDELITY FN1-FN7), full tests green (app 90 targets; workspace minus zax-platform, which needs SDL2.lib). Perf: nothing on the hot path but one Option test per $4016 read.

## Since (2026-12-13)

- Server services one module each (`services/echo.rs`, `services/smc/`), how to add one in
  `docs/FNS-SERVER.md`; owner: one module per cartridge once the dumps are found.
- The modem's server and number also in the Controls window, "This game" section.
- The network controller's keypad in libretro (frontend keyboard).
- Owner idea for the race and stock cartridges: real historical data (races, prices) served at a
  virtual date the server starts on; data imported from CSV, not shipped (licences). Waits for
  the dumps.

## JRA-PAT (owner dump, archive.org jra_20221005, rev6, CRC E4F4FAFA; never committed)

- Boots with the kanji ROM. Registration form by keypad: subscriber (8 digits), password (4),
  date (8), centre number. Confirm = Left + A, then `$00` dial `B0 312345678$g%`: every digit
  counts, the letters and `$20-$27`/`$80+` are CPU2 commands (fix 7ab96bbc).
- No "COM" wait: sends right after CONNECT. Frame: `$02`, scrambled digits, `>` (`$3E`), in
  16-byte chunks (bank 3 $8977), then `$0D`. The block went twice in the probe (retry, no
  answer); the game hangs up after about 30 s.
- Scramble (bank 3 $B0C8 encode, $B17A decode): two ASCII digits -> one byte
  `T[10*hi + lo]`, T = 100 bytes at $B24F (file 0xF24F + 16); a lone last digit uses the 10
  bytes at $B2B3. Decode: 110 bytes searched, $B2BD gives the two ASCII chars. 0x00 -> $94.
- Login plaintext seen: `11202013` + 14 zeros + subscriber + `0000` + password + `08` + date +
  `00000` (to be named field by field).
- Reply parser at bank 3 $8AE0: waits for `$02`, stores into $6649 up to `>`, decodes to $6149.
  Next: the state machine ($B7 index, dispatcher $86FD) to know what each reply must hold.
- Each side sends its block twice: `$02`, block, `>`, block, `>`, `$0D`; the receiver compares
  the copies (a single copy leaves it waiting, receive state $B8 = 5).
- Registration (bank 3 $9759): request type `11`, reply must start `12` ($9805), `99`/`98`
  are server errors ($9A13). Then $9AAC: 15-digit records at digits 38, 53, 68, 83; records 1
  and 2 may not both start `00`, nor 3 and 4. Reply `12` + 118 zeros with digit 39 and 69 = `1`
  gives "加入者登録が完了しました" (registration complete). Error screen code = $05A5/6 + $60A8..
- Probe: `TRACE=from,to` logs every instruction (PC, bytes, bank signature) through
  `run_frame_slice`; helper scripts in C:/zaxbuild/tmp/dis6502 (dis.py, jra.py, run.sh).
- `jrapat` service (85f68e8b): codec + registration, end-to-end test `fns_jrapat_tests.rs`.
- After registration: title notice, login (subscriber + password, pad A confirms), then
  "betting guidelines not obtained" -> second call. It dials the number kept from the
  registration reply's header (all zeros -> dials "0"), request `01` + 20 zeros.
- Reply types the cartridge checks (bank 3): `02` $9580, `12` $9764, `22` $9319, `32` $944C,
  `38` $94E6 (through $9805); `05 15 25 26 35 36 37 38 45 55 65 75` through $A8C3 (also takes
  `FF`, a continuation). Every reply: 38-digit header (type, result code, 32 digits), then
  bodies copied by $9156 tables: `02` = 114 (-> $6B0C) + 580 (-> $6B7E/$6DC3/$7008, slot by
  digit 152, probably one per racecourse); `22` = 806 -> $6337; `32` = 867 -> $643C; `38` =
  843 -> $67B0; `12` = 64 -> $726F.
- dfe0b4f7: the information centre. Its frames are plain: `$02`, message, `$03`, the negated
  16-bit big-endian sum (message + `$03`) as 4 hex digits, `$0D` (`$AF40` sends, `$AFA2`
  checks). Requests copy their 38-digit header from the session template `$6082`. Types and
  body lengths (copy tables, `$A41D`): 01->05 231, 11->15 1117, 21->25 711, 22->26 1063,
  31->35 556, 32->36 797, 33->37 556, 34->38 666, 41->45 547, 51->55 -, 61->65 1066,
  71->75 239. Betting centre: 21->22 806, 31->32 867, 37->38 843 (98 sent, no reply check).
  All answered with zero bodies: no error screen. A reply must exceed 38 digits ($A90E).
- Controller: 24 bits on $4016 D1 into $1B-$1D (pad byte, keypad 0-7, keypad 8-15); the game
  tests `*`, `.`, `C`, END there; Execute = pad A; Left/Right switch the menu group (bet, info
  display, info fetch, ...).
- Meetings (05) body: 0-3 time hhmm, 4-19 ?, six 35-digit course records (3 today, 3 the day
  before): r0-3 shown at the top, r4 meeting, r5 day, r22 weather (1 sun 2 cloud 3 rain),
  r23/r27/r31 4-digit values (weather, turf, dirt rows). Guidelines page 2: the four 15-digit
  records are bank deposit, purchased, payout, bet limit.
- English romhack: zaxnes_zxpksources/jrapaten (private), see its README.

### JRA-PAT, 2026-12-13 evening

- Run-ahead reloaded a state every frame and the modem's load starts a fresh controller: the
  Dial the real frame placed was lost. FNS games now run without run-ahead, savestates or
  rollback.
- Guidelines (`02`): 70-72 betting calls left, 76-81 bet limit left in hundreds of yen
  (`$85CF` prints `$6B58`), 82/90/98 deposit/bought/paid, 106-113 added to the payout line
  (`$8665` sums 98 and 106). Bet reply (`22`): 0-2 calls left (copied over guidelines 70).
- Payouts (`31` -> `35`, 556 digits): the form is course, Today/Past, bet type (Win, Plce, Brkt,
  Quin), Finish; request fields `01 22 3 6` (course, year, meeting, day). Body 0-5 year
  (`000022`), 6 meeting, 7 day. Any other non-zero digit makes the cartridge reject the reply:
  `$B3D1` sets error `$13`/`$50`, `$A936` sends the `FF` request (`FF` + `202013`) and the
  screen shows Err 390100049999. The check is `$B505` with 10-byte tables (`$B48D`...) and a
  far call (`$F6B8`) into `$BBxx` of another bank: not mapped yet. Zeros pass (the page shows
  "Refunds", "High pay N races").
- Probe tooling (scratch, C:/zaxbuild/tmp/dis6502): `step.sh STATE "TOKENS"` replays from a
  saved menu state (zz_fns_probe `LOADST`/`SAVEST`), `VDUMP` dumps the PPU's memory.

### JRA-PAT, 2026-12-13 night: the information screens

- Payouts (`31`-`34` -> `35`-`38`, the request kind is the bet type): 0-5 year, 6 meeting, 7
  day, 8-9 must stay 0; a group per race from 10 (44, 64, 44, 53 digits): 0-1 race, 2 state
  (0 not final, 1 paid, 2 race off, 3 void, 4 special pay, 5 no sales), then 3/5/3/3 items of
  a combination (`05`, `05`, `1-2`, `01-02`) and an amount on 8 places right-aligned with
  spaces (a digit in its second place shows "High pay"); then the refunds (a flag and five
  2-digit horses; brackets: eight digits, blank = none). Blank items keep the list short.
- The cartridge sums fields before it accepts a reply (bank 3 `$B505`, 10-byte tables:
  digits, count, stride, gap, start, total digits, total address, flags: bit 7 one group,
  bit 0 right-aligned parse that skips non-digits; far call to bank 2 `$BB45` sums into
  `$0686` and compares with `$0690`). A wrong sum: error `$13`/`$50`, Err 390100049999.
  Totals: `35` 538/541/551, `36` 778/782/792, `37` 538/542/552, `38` 646/651/661.
- Results (`41` -> `45`, 547, checked by `$B817`, the four tables' sums chained through
  `$0672`): 10-11 race, 12-15/16-19/20-23 weather/turf/dirt, 24-51 name, seven 39-digit rows
  from 80 (0 place, 1-2 horse, 3-11 name, 12-20 hidden, 21-38 three numbers drawn with `+`,
  meaning unknown, blank for now), payouts blocks at 353 (bracket), 387 (win), 418 (place),
  469 (quinella), refunded horses 509-519, brackets 520-527, totals 528/532/542.
- The information forms check a race against the guidelines slot (bank 5 `$B892`: the bet
  types of race r at slot digits 7+2(r-1)): closed races keep their bet types now.
- Quinella odds (`22` -> `26`): 141-142 the number of horses (0 loops the cartridge), then a
  6-character cell per pair from 143 (`{:>6.1}`: the decimal shows when it fits 4 places).
- Changes (`61` -> `65`): a list, the message's end closing it; header 0-14 (0-3 year, 4
  meeting, 5 day), 35-character records from 15: `0` scratch (1-2 race, 3-4 horse, 5-13
  name), `1` jockey/weight (5 mark, 6 `1` new jockey, 7-15 name, 25-28 weight).
- Notices (`51` -> `55`): request field 8 `0` titles / `1`-`6` a notice. Titles: 0 `1`, 1-8
  and 9-16 versions, 17-22 a flag per title, titles 28 bytes from 23. A notice: 0 `2`, 17 its
  number, 23-50 title, 28-byte lines shown from 26.
- Information frames carry `$02`/`$0D` inside messages (bracket payouts): the server ends a
  frame on `>` (betting) or `$03` + checksum (information).
- The header's `回`/`日` are meeting and day: the English pack's "3M 6D" reads as a month.
