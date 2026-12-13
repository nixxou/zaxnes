# Famicom Network System server

The Famicom Network System (1988) connected the Famicom to Nintendo's and its partners' services
over the phone at 1200 bit/s. Zaxnes emulates the adapter's modem. Instead of a phone line, the
modem opens a TCP connection to a server, which answers the number the cartridge dials.

The server comes two ways:

- **inside Zaxnes**: Options, *FNS server* tab;
- **alone**: the `zaxnes-fns-server` program, for a machine online that other people's Zaxnes
  dial. It needs neither Zaxnes nor a ROM.

## What answers a number

| Number | Answered by |
| --- | --- |
| a number listed (`0000=echo`) | that service |
| a number a console waits on | that console: the two are joined byte for byte, as two adapters on one phone line (homebrews such as SMB-FCNS and FCNS-Messenger play this way) |
| any other number (`*=smc`) | the fallback service, Super Mario Club by default |

Services:

- `smc`: Super Mario Club, the service Nintendo ran for shops and publishers (release
  calendars, sales data, ratings). Rebuilt from the cartridge's own code by ThroatyMumbo
  (SMC-Server, MIT), ported to Rust; its content is invented (see
  `rust/crates/zax-fns-server/smc-site/`). Any member number and PIN are accepted.
- `jrapat`: JRA-PAT, the Japan Racing Association's betting service, rebuilt from the
  cartridge's own code (rev 6). So far: subscriber registration. JRA-PAT dials the centre
  number typed in its registration form, so give that number to `jrapat` in the numbers
  (`0312345678=jrapat`), or make `jrapat` the fallback.
- `echo`: sends back whatever it receives, to check a connection.

The other cartridges (the Famicom Trade brokers, the banks...) need their own services, each
rebuilt from its cartridge.

## Who may call

The server answers only the addresses it is told to; the others are hung up on at once and
logged. The list is words separated by commas:

| Word | Who |
| --- | --- |
| `local` | this machine only (127.0.0.0/8, ::1): the default |
| `lan` | this machine and the private networks (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16, fc00::/7, fe80::/10) |
| `*` | everyone |
| `203.0.113.7`, `203.0.113.0/24`, `2001:db8::/32` | that address or range |

A server open to other machines needs both a *Listen on* address they reach (`0.0.0.0:7451`)
and an allowed list that takes them in (`lan`, `*`, or their ranges).

## In Zaxnes

The server has its own tab in the options, *FNS server*, as it is an application of its own
(the standalone program runs the same). Its *General* page:

- **Run the Famicom Network System server** (on by default), **Only while a game using the
  modem is loaded** (on by default: nothing listens otherwise);
- **Any number leads to the service of the game loaded** (on by default): beside the game the
  server knows which service its cartridge calls (by its PRG's CRC; Super Mario Club for a
  cartridge none is rebuilt for), so the number the player types does not matter;
- **Take calls from the allowed addresses only** (on by default) and the **Allowed addresses**,
  `local` by default (see *Who may call*);
- *Listen on* `127.0.0.1:7451` (this machine only) or `0.0.0.0:7451` (other machines too);
  *Numbers* `number=service` separated by `;`; whether consoles may call each other.

Then a page per game it serves: *JRA-PAT* (race database, virtual date, accounts: see
`JRAPAT-DATA.md`) and *Super Mario Club* (a content folder instead of the built-in one). Each
page has the service's own **Number** (`0312345678` for JRA-PAT, none for Super Mario Club):
the one other programs calling this server dial for it. *Other numbers* on the General page
add more (`0000=echo` by default).

The modem and the network controller are accessories, in the Controls window:

- *Accessories*, *FNS modem* tab: the *Server to dial* (empty means this Zaxnes's own server;
  otherwise `address:port`, the port defaulting to 7451), *This console's number* (the one
  another console dials to reach this one, when the cartridge waits for a call), and the
  call's state.
- *Accessories*, *Other controllers*, *Network Controller*: the keys of the HVC-051's keypad.
  By default the digit keys, keypad `*` and `/` for `*` and `#`, the full stop, Backspace for
  `C`, End for 通信終了 (end of communication). Its cross, Select, Start, B and A are the first
  pad's.
- *Visualise*, *Console side*: the network controller drawn with what drives each key, the
  modem's state and a way to its tab.

The adapter's kanji ROM (`LH5323M1`, 256 KiB) goes in `systems/fns/bios/LH5323M1.bin`; without
it the cartridges' kanji are blank.

## In the libretro core

The frontend has no place for an address, so the environment gives it:
`ZAXNES_FNS_SERVER` (`host:port`, default `127.0.0.1:7451`) and `ZAXNES_FNS_NUMBER` (this
console's number, default `1234`). The keypad is on the frontend's keyboard, as in Zaxnes.

## Alone, online

```text
zaxnes-fns-server [--listen ADDRESS:PORT] [--allow RANGES] [--config FILE] [--site FOLDER]
                  [--print-config]
```

- With no options, it listens on every address, port 7451, with `0000=echo`, console calls
  allowed and Super Mario Club for any other number, and takes calls from this machine only.
- `--allow` (or `"allowed"`) says who may call (see *Who may call*): `--allow '*'` for an
  online server open to all.
- `--print-config` writes that configuration as JSON, to start a file for `--config` from:

```json
{
  "listen": "0.0.0.0:7451",
  "allowed": "local",
  "numbers": { "0000": "echo" },
  "console_calls": true,
  "fallback": "smc",
  "smc_site": null
}
```

- `--site FOLDER` (or `"smc_site"`) serves Super Mario Club from a folder laid out like
  `smc-site`, to change its content without rebuilding.

Build: `cargo build --release -p zax-fns-server` in `rust/`. The program is
`target/release/zaxnes-fns-server` (`.exe` on Windows). It needs only the standard library at
run time.

A systemd unit, for a Linux server:

```ini
[Unit]
Description=Zaxnes Famicom Network System server
After=network-online.target

[Service]
ExecStart=/usr/local/bin/zaxnes-fns-server --listen 0.0.0.0:7451 --allow *
Restart=on-failure
DynamicUser=yes

[Install]
WantedBy=multi-user.target
```

Open TCP port 7451 in the firewall. The protocol is plain text and raw bytes: it carries no
password, and the old services had nothing secret to begin with.

## One module per service

Each service is a module of `rust/crates/zax-fns-server/src/services/` (`echo.rs`,
`smc/`). A new one, for a cartridge:

1. `services/<id>/mod.rs`: a type implementing `Service` (its `id` is what the numbers name)
   that opens a `Session` per call. The session receives the bytes the cartridge's CPU2 sends
   and returns the replies, with a delay if the far end paced them.
2. One line in `services::built_in`.
3. A test that replays the cartridge's requests and checks the replies against what its code
   accepts.

The cartridge's own code is the specification: the frames it builds, the checks it makes on the
replies, and the error codes it shows otherwise.

## The link protocol

One TCP connection per call. The caller sends one line, the server answers one line, then the
connection carries the call's bytes both ways until either side closes it (the hang-up):

```text
caller:  ZFNS/1 DIAL <number>      or  ZFNS/1 ANSWER <number>
server:  CONNECT | BUSY | NO ANSWER     RING (when a call comes) | BUSY
```
