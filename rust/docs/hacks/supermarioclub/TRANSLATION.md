# Super Mario Club (Japan): English translation

A Zaxnes hack pack (`supermarioclub-japan-english.zxpk`) that puts Super Mario Club's own text in
English, and can skip its connection animation. Super Mario Club is Nintendo's 1991 service for shops and publishers on the Famicom
Network System (release calendars, sales charts, reviews), PRG CRC32 `28AF8896`. It plays
against the `smc` service of Zaxnes' FNS server, whose pages are in English already.

## What it is

One component, **English translation** (option `english`, on by default). Its hooks are the
PRG-ROM bytes the translation changes, each checked against the original cartridge: text blocks
rewritten in place, or moved to free space with their calls re-pointed. No code is added.
Turning the option off puts the Japanese bytes back while the game runs.

A second component, **Fast connection** (option `fast_connect`, on by default), changes two
bytes of the "Connecting" animation's script (bank 1 `$A120` and `$A127`). The cartridge plays
five fixed steps of Mario and Luigi, about 27 seconds, sized for the real network's connection
(DDX-TP's second dial tone, the exchange's polarity reversal), and waits for the call only at the
fifth. Zaxnes connects at once, so the whole animation showed before the welcome page. With the
option, the first step leads straight to the last once the call is up: the welcome page comes
about 3 seconds after the dial.

The pack takes the cartridge by its signatures, so it also applies once Zaxnes has packaged the
dump with the network adapter's kanji ROM (`LH5323M1.bin` in the Systems folder).

## On screen

EXEC is the 実行 key (A on the network controller), MENU the 目次 key (B), END CALL the 通信終了
key. The buttons 実行, 中止, 確認 and 終了 read EXEC, QUIT, OK and DONE.

## Not translated

- The buttons' and the logo's pictures are glyphs of the kanji ROM, which no pack changes: the
  buttons are written as text instead, the "スーパーマリオクラブ" logo stays.
- The kana keyboard of the input screen (its katakana are the input itself).
- The stock exchange screens of the network system's shared code, not reached in this
  cartridge.

A `.bps` of the same translation, for other emulators, is built from the same sources.
