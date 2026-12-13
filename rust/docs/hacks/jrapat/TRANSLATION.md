# JRA-PAT (Japan): English translation

A Zaxnes hack pack (`jrapat-japan-english.zxpk`) that puts JRA-PAT's text in English. JRA-PAT is
the Japan Racing Association's betting cartridge for the Famicom Network System (rev 6, PRG
CRC32 `E4F4FAFA`). It plays against the `jrapat` service of Zaxnes' FNS server.

## What it is

One component, **English translation** (option `english`, on by default). Its hooks are the
PRG-ROM bytes the translation changes, each checked against the original cartridge: text blocks
rewritten in place, or moved to a bank's free space with their calls re-pointed, menu slots,
labels and lists. No code is added. Turning the option off puts the Japanese bytes back while
the game runs (a screen shows the other language once it is drawn again).

The pack takes the cartridge by its signatures, so it also applies once Zaxnes has packaged the
dump with the network adapter's kanji ROM (`LH5323M1.bin` in the Systems folder), whose data
CRC is another.

## On screen

Y year, M meeting (回), D day (日), R race, H horses, Wn win, Pl place, Br bracket quinella,
Qn quinella, ¥ yen after the amount. Racecourses in 3 letters: SAP Sapporo, HAK Hakodate, FUK
Fukushima, NII Niigata, TOK Tokyo, NAK Nakayama, CHU Chukyo, KYO Kyoto, HAN Hanshin, KOK Kokura.

## Not translated

- The menu footer buttons (投票, 情報表示, 情報取得, 投票履歴, 照会): drawn from tiles.
- A few single characters: 当 in the check lists, 円 in some bulk-bet lines.
- 9 of the 269 text blocks.

A `.bps` of the same translation, for other emulators, is built from the same sources.
