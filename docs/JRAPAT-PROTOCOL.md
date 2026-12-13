# JRA-PAT: the centres' protocol, as the cartridge expects it

Reverse-engineered from the cartridge (rev 6, PRG CRC32 `E4F4FAFA`, bank 3 unless said
otherwise) for the `jrapat` service (`rust/crates/zax-fns-server/src/services/jrapat/`).
Offsets in a body count from 0 after the 38-digit header. Probe method: a reply filled with
each position's tens digit, then its units digit, read on screen.

## Lines

- **Betting centre** (投票センタ): digits only, two digits to a byte through the cartridge's
  table (`$B24F`); frame `$02`, block, `>`, the same block, `>`, `$0D`.
- **Information centre** (情報センタ): `$02`, the message as it is, `$03`, the negated 16-bit
  big-endian sum of message + `$03` as four hex digits, `$0D`.
- Requests start with a 38-digit header copied from the session template `$6082` (type in the
  first two digits). Replies: type (2), result code (4, `0000` = success, `$A6DD`), 32 more
  header digits, then the body. A reply must exceed 38 digits (`$A90E`).

## Betting centre

| Request | Reply | Body | What |
|---|---|---|---|
| `11` | `12` | 64 | Subscriber registration |
| `01` | `02` | 114 + 580 | Day's betting guidelines (one course slot per reply) |
| `21` | `22` | 806 | Bets (一括投票, odds bets) |
| `31` | `32` | 867 | ? (inquiry) |
| `37` | `38` | 843 | ? (inquiry) |
| `98` | - | - | sent, no reply checked |

### `11` registration request

`11 20 2013` + 14 zeros + subscriber (8) + password on 8 + `08` + birth date `yyyymmdd` +
`00000`. Reply body: 4 records of 15 digits (records 1 and 2 may not both start `00`, nor 3
and 4, `$9AAC`), then 4 digits summed into a check. Reply header kept at `$7261`.

### `02` guidelines

Body 0-9 time `yymmddhhmm`; 10-69 four 15-digit amounts (2 flag digits + 13): bank deposit,
purchased, payout, bet limit; then up to 114; then a 580-digit course slot whose first digit
picks the slot (1-3). Slots in RAM: today `$6B7E $6DC3 $7008`, advance sales `$6D65 $6FAA
$71EF` (487 digits into each).

Slot: 0 flag (not `0` = held), 1-2 course (01 Sapporo, 02 Hakodate, 03 Fukushima, 04 Niigata,
05 Tokyo, 06 Nakayama, 07 Chukyo, 08 Kyoto, 09 Hanshin, 10 Kokura), 3-4 year, 5 meeting (回),
6 day (日), 7-30 races 1-12: two digits each, the bet types on sale (1 win, 2 place, 4 bracket,
8 quinella; 0 = race not on sale), then from 31 one 38-digit record per race: 0-17 horses 1-18
(`7` = on sale), 22-29 brackets 1-8 (`7` = on sale), the rest not known yet.

### `21` bets

`21` + 24 digits + bet count (1) + per bet: index (3), course (2), race (2), type (1), horse(s)
(4), amount in hundreds of yen (4).

Reply `22` body: 0-2 bets left, 6-11 bet limit (x100 yen), 12-15 receipt number, 16-19 time
received `hhmm`, 32-33 must equal the bet count the cartridge keeps (`$6002`, `$937B`), 34-39
purchased (x100 yen). Header digit 12 must be `0` or `1`.

### `31` latest bet, `37` receipts

Inquiry menu (照会): "Latest bet" sends `31` + ... + `030000`; "Today's bets" and "Prior-day
bets" ask a receipt number first; "Balance & receipt nos." sends `37` ... `01`, "Prior-day
receipt nos." `37` ... `02`.

Reply `32` (867 = 67 + 50 x 16): 49-52 receipt number, 53-56 time, 57-64 an 8-digit value,
65-66 bet count, from 67 the bet lines in the request's 16-digit layout (index, course, race,
type, horses, amount); type digits 1 単 win, 2 複 place, 3 枠 bracket, 4 馬 quinella.

Reply `38` (843 = 51 + 198 x 4): 0-3 time, 49-50 count, from 51 the receipt numbers (4 digits).

## Information centre

| Request | Reply | Body |
|---|---|---|
| `01` | `05` | 231, meetings (開催案内) |
| `11` | `15` | 1117, race card (出馬表) |
| `21` | `25` | 711, odds win/place/bracket |
| `22` | `26` | 1063, odds quinella |
| `31` | `35` | 556, payouts (払戻情報) |
| `32` | `36` | 797 |
| `33` | `37` | 556 |
| `34` | `38` | 666 |
| `41` | `45` | 547, results (競走成績) |
| `51` | `55` | 192, notice titles (body digit 0 = `1`) |
| `61` | `65` | 1066, changes (変更情報) |
| `71` | `75` | 239, horse weights (馬体重) |

Requests: 38-digit header, then the item's own fields: course (2) and `1` today for meetings,
changes, odds, entries; course, year, meeting, day for payouts; + race for results; weights
course + race.

The header's digits 25-26 count the rows (`00` = all).

### `75` horse weights

0-3 year, 4 meeting, 5 day, 8-11 time `hhmm`, 12-13 race, 16-19 distance, 21-48 race name
(text, 28 bytes), then 18 rows of 9 from 76: horse (2), status (1 shown, 9 scratched), weight
(3), sign, change (2).

### `15` race card

1117 = 55 + 18 x 59. 0-3 year, 4 meeting, 5 day, 8-9 race, 10-11 horses, 12-15 ?, 16-19
distance, 21-24 post time, 26-53 race name (text).

### `05` meetings

0-3 time `hhmm`, 4-19 ?, six 35-digit course records (today's three, the day before's three):
0-3 shown at the top, 4 meeting, 5 day, 22 weather (1 sunny, 2 cloudy, 3 rain), 23-26, 27-30,
31-34 four-digit values (weather, turf, dirt rows).

## Controller

24 bits on `$4016` D1 into `$1B-$1D`: pad byte, keypad keys 0-7, keypad 8-15. Execute = pad A,
Left/Right switch menu groups; the game tests `*`, `.`, `C`, END. The amount field counts in
hundreds of yen; the bet total is typed again as a check.
