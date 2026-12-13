# JRA-PAT: the race database

The `jrapat` service of the FNS server answers the cartridge from a race database the player
supplies: a folder of four CSV files. Nothing is shipped with Zaxnes. Use historical results
you collected yourself, or write a few races by hand.

The server serves the races as they were on a **virtual date**. You set a start date and time,
and the clock runs from there. On a race day the cartridge sees that day's meetings, cards,
odds and weights. Once a race's post time has passed, it also sees the payouts and results,
and bets placed on that race are settled. One account per subscriber number holds the money
and the bets; the first registration or login of a number opens it.

## Files

UTF-8 (a BOM is allowed), one header line naming the columns, in any order. Lines starting
with `#` are skipped. Fields may be quoted (`"Tokyo Yushun, the Derby"`). A missing file is an
empty table.

Dates are `yyyy-mm-dd` (`yyyy/mm/dd` and `yyyymmdd` also work). Times are `hh:mm`. Courses use
JRA's numbers: 1 Sapporo, 2 Hakodate, 3 Fukushima, 4 Niigata, 5 Tokyo, 6 Nakayama, 7 Chukyo,
8 Kyoto, 9 Hanshin, 10 Kokura. The cartridge shows at most three courses a day.

### `meetings.csv`: one row per course and day (optional)

| Column | Meaning |
|---|---|
| `date` | the race day |
| `course` | 1-10 |
| `kai` | the meeting of the year at this course (回) |
| `day` | the day of the meeting (日) |
| `weather` | 1 sunny, 2 cloudy, 3 rain, 0 unknown |
| `turf`, `dirt` | going: 1 firm (良), 2 good (稍重), 3 yielding (重), 4 soft (不良), 0 none |

A day that has races but no row here gets meeting 1, day 1, weather unknown.

### `races.csv`

| Column | Meaning |
|---|---|
| `date`, `course` | |
| `race` | 1-12 |
| `name` | the race name (shown on the card; 28 characters at most) |
| `post` | post time `hh:mm` |
| `distance` | metres |
| `surface` | `turf` or `dirt` (`芝`, `ダート`) |
| `bet_types` | the bet types on sale, added up: 1 win, 2 place, 4 bracket quinella, 8 quinella (0 or empty = all, 15) |

### `runners.csv`

| Column | Meaning |
|---|---|
| `date`, `course`, `race` | |
| `horse` | horse number 1-18 |
| `bracket` | bracket (枠) 1-8 |
| `name` | horse name; the card shows 9 half-width characters (katakana, or ASCII on the English ROM) |
| `jockey` | jockey name, 8 characters shown |
| `carried` | weight carried in kilograms (`57`, `55.5`) |
| `body_weight` | body weight in kilograms, 0 or empty unknown |
| `body_weight_change` | change from the last race, signed (`-4`, `+6`) |
| `win_odds` | final win odds (`5.4`); the odds screens are built from these |
| `finish` | finishing position, 0 when the horse did not finish |
| `scratched` | `1` / `yes` / `取消` / `除外` when the horse did not run |

### `payouts.csv`

| Column | Meaning |
|---|---|
| `date`, `course`, `race` | |
| `type` | `win`, `place`, `bracket`, `quinella` (or 1-4, 単勝 複勝 枠連 馬連) |
| `combination` | the horse (`7`), or the brackets/horses (`3-7`, either order) |
| `yen` | the payout for 100 yen |

## Accounts and clock

The server keeps its accounts and the clock's last virtual time in one JSON file (the "book").
Each account has a subscriber number (8 digits), a password, the bank balance bets are paid
from, a daily bet limit, and every bet bought (receipt, race, type, horses, yen, yen paid
back). A new account opens with the configured balance. In Zaxnes the JRA-PAT tab lists the
accounts and can credit, reset or delete them. With the standalone server, edit the file
while the server is stopped.

The clock starts at the configured start (`yyyy-mm-dd hh:mm`) and runs at the configured
speed (1 = real time). When the server restarts with the same start, it continues from the
virtual time it had reached.
