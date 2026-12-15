//! The cart driven as `edio/everdrive.c` drives it.

use super::sd::MemoryCard;
use super::*;

/// The cart's memory for the tests: 64 KiB of PRG, 8 KiB of CHR, 8 KiB of battery RAM.
struct Memory {
    prg: Vec<u8>,
    chr: Vec<u8>,
    srm: Vec<u8>,
}

impl Memory {
    fn new() -> Self {
        Self {
            prg: (0..0x1_0000u32).map(|i| (i % 251) as u8).collect(),
            chr: vec![0; 0x2000],
            srm: vec![0; 0x2000],
        }
    }
}

impl CartMemory for Memory {
    fn pi_read(&mut self, address: u32) -> u8 {
        let a = address as usize;
        match address {
            ADDR_PRG..ADDR_CHR => self.prg.get(a).copied().unwrap_or(0xFF),
            ADDR_CHR..ADDR_SRM => self.chr.get(a - ADDR_CHR as usize).copied().unwrap_or(0xFF),
            _ => self.srm.get(a - ADDR_SRM as usize).copied().unwrap_or(0xFF),
        }
    }
    fn pi_write(&mut self, address: u32, value: u8) -> bool {
        let a = address as usize;
        let slot = match address {
            ADDR_PRG..ADDR_CHR => return false,
            ADDR_CHR..ADDR_SRM => self.chr.get_mut(a - ADDR_CHR as usize),
            _ => self.srm.get_mut(a - ADDR_SRM as usize),
        };
        slot.map(|byte| *byte = value).is_some()
    }
}

/// A game using the library, one step of `everdrive.c` per method.
struct Game {
    cart: EverDrive,
    memory: Memory,
}

impl Game {
    fn new(card: MemoryCard) -> Self {
        Self {
            cart: EverDrive::new(
                EverDriveMode::Auto,
                Box::new(card),
                "/games/mine.nes",
                1_767_225_600,
            ),
            memory: Memory::new(),
        }
    }
    fn w(&mut self, address: u16, value: u8) {
        self.cart.write(address, value, 0, &mut self.memory);
    }
    fn r(&mut self, address: u16) -> u8 {
        self.cart
            .read(address, 0, &mut self.memory)
            .expect("the cart answers")
    }
    fn tx(&mut self, data: &[u8]) {
        for &byte in data {
            self.w(0x40F0, byte);
        }
    }
    fn cmd(&mut self, command: u8) {
        self.tx(&[b'+', b'+' ^ 0xFF, command, !command]);
    }
    fn string(&mut self, text: &str) {
        self.tx(&u16::try_from(text.len()).unwrap().to_le_bytes());
        self.tx(text.as_bytes());
    }
    /// `ed_fifo_read`: waits while `$40F1` D7 says empty (here never more than a few polls).
    fn rx(&mut self, count: usize) -> Vec<u8> {
        (0..count)
            .map(|_| {
                for _ in 0..4 {
                    if self.r(0x40F1) & 0x80 == 0 {
                        return self.r(0x40F0);
                    }
                }
                panic!("the FIFO stays empty");
            })
            .collect()
    }
    fn status(&mut self) -> u8 {
        self.cmd(CMD_STATUS);
        let reply = self.rx(2);
        assert_eq!(reply[1], 0xA5, "the status's high byte");
        reply[0]
    }
    /// `ed_halt`: the `$40FF` write, the byte to `$40F0`, then `wait_status`.
    fn halt(&mut self, bits: u8) {
        self.w(0x40FF, bits);
        self.w(0x40F0, 0);
        let first = self.r(0x40FF);
        let second = self.r(0x40FF);
        assert_eq!(first ^ 0x08, second, "the strobe flips");
        assert_eq!(second & 0xF0, 0xA0);
        assert_eq!(second & bits & 0x06, 0, "the pending bits cleared");
    }
    fn open(&mut self, path: &str, mode: u8) -> u8 {
        self.cmd(CMD_F_FOPN);
        self.tx(&[mode]);
        self.string(path);
        self.status()
    }
    fn read_file(&mut self, length: usize) -> Result<Vec<u8>, u8> {
        let mut out = Vec::new();
        let mut left = length;
        while left > 0 {
            let block = left.min(512);
            self.cmd(CMD_F_FRD);
            self.tx(&u32::try_from(block).unwrap().to_le_bytes());
            let resp = self.rx(1)[0];
            if resp != 0 {
                return Err(resp);
            }
            out.extend(self.rx(block));
            left -= block;
        }
        Ok(out)
    }
    fn write_file(&mut self, data: &[u8]) -> u8 {
        self.cmd(CMD_F_FWR);
        self.tx(&u32::try_from(data.len()).unwrap().to_le_bytes());
        for block in data.chunks(1024) {
            let resp = self.rx(1)[0];
            if resp != 0 {
                return resp;
            }
            self.tx(block);
        }
        self.status()
    }
}

#[test]
fn nothing_changes_before_the_game_talks_to_the_cart() {
    let mut game = Game::new(MemoryCard::new(1 << 20));
    for address in [0x40F0, 0x40F1, 0x40FF] {
        assert_eq!(game.cart.read(address, 0, &mut game.memory), None);
    }
    game.w(0x40FF, 0x06);
    assert_eq!(game.cart.armed(), None);
    // A lone `$40F0` read after a write still does not arm (a board's RAM there).
    game.w(0x40F0, 0x12);
    assert_eq!(game.cart.read(0x40F0, 0, &mut game.memory), None);
    assert_eq!(game.cart.armed(), None);
}

#[test]
fn off_never_answers() {
    let mut cart = EverDrive::new(
        EverDriveMode::Off,
        Box::new(MemoryCard::new(0)),
        "/x.nes",
        0,
    );
    let mut memory = Memory::new();
    for byte in [b'+', b'+' ^ 0xFF, CMD_STATUS, !CMD_STATUS] {
        cart.write(0x40F0, byte, 0, &mut memory);
    }
    assert_eq!(cart.read(0x40F1, 0, &mut memory), None);
    assert_eq!(cart.armed(), None);
}

#[test]
fn the_handshake_arms_and_the_status_answers() {
    let mut game = Game::new(MemoryCard::new(1 << 20));
    assert_eq!(game.status(), 0);
    assert_eq!(game.cart.armed(), Some(ArmReason::Handshake));
}

#[test]
fn the_library_flush_arms_on_its_poll() {
    let mut game = Game::new(MemoryCard::new(1 << 20));
    // `ed_fifo_flush`: two zeros, then reads until `$40F1` D7.
    game.w(0x40F0, 0);
    game.w(0x40F0, 0);
    assert_eq!(game.r(0x40F1) & 0x80, 0x80);
    assert_eq!(game.cart.armed(), Some(ArmReason::Poll));
    assert_eq!(game.status(), 0);
}

#[test]
fn registry_holds_the_rom_path() {
    // `edio/main.c` `romPath`, and Former Dawn's 100-byte read.
    let mut game = Game::new(MemoryCard::new(1 << 20));
    assert_eq!(game.open("EDN8/sysdata/registry.bin", FA_READ), 0);
    let data = game.read_file(100).unwrap();
    assert!(data.starts_with(b"/games/mine.nes\0"));
    // Never written over.
    assert_eq!(
        game.open("edn8/SYSDATA/registry.bin", FA_WRITE | FA_OPEN_ALWAYS),
        Fr::Denied as u8
    );
}

#[test]
fn a_length_that_counts_the_terminating_zero_is_a_c_string() {
    // Former Dawn sends `EDN8/sysdata/registry.bin` with a length of 26, its zero included.
    let mut game = Game::new(MemoryCard::new(1 << 20));
    game.cmd(CMD_F_FOPN);
    game.tx(&[FA_READ]);
    game.tx(&26u16.to_le_bytes());
    game.tx(b"EDN8/sysdata/registry.bin\0");
    assert_eq!(game.status(), 0);
    // Bytes after the zero are not part of the path, whatever they are.
    game.cmd(CMD_F_FOPN);
    game.tx(&[FA_WRITE | FA_CREATE_ALWAYS]);
    game.tx(&8u16.to_le_bytes());
    game.tx(b"ok\0../..");
    assert_eq!(game.status(), 0);
    assert!(game
        .cart
        .trace()
        .iter()
        .any(|line| line == "open /ok mode 0x0A"));
}

#[test]
fn files_are_written_read_and_listed() {
    let mut card = MemoryCard::new(1 << 20);
    card.insert("EDN8/nesos.nes", b"NES\x1A0123456789");
    let mut game = Game::new(card);
    // `fileRead`.
    assert_eq!(game.open("edn8/nesos.nes", FA_READ), 0);
    game.cmd(CMD_F_AVB);
    assert_eq!(u64::from_le_bytes(game.rx(8).try_into().unwrap()), 14);
    assert_eq!(game.read_file(10).unwrap(), b"NES\x1A012345");
    game.cmd(CMD_F_FCLOSE);
    assert_eq!(game.status(), 0);
    // `fileWrite`, more than one acknowledged block.
    let text: Vec<u8> = (0..3000u32).map(|i| (i % 26) as u8 + b'a').collect();
    assert_eq!(game.open("test_file.txt", FA_WRITE | FA_CREATE_ALWAYS), 0);
    assert_eq!(game.write_file(&text), 0);
    game.cmd(CMD_F_FCLOSE);
    assert_eq!(game.status(), 0);
    assert_eq!(game.open("TEST_FILE.TXT", FA_READ), 0);
    assert_eq!(game.read_file(3000).unwrap(), text);
    // Seek, then CRC of the rest.
    game.cmd(CMD_F_FPTR);
    game.tx(&2990u32.to_le_bytes());
    assert_eq!(game.status(), 0);
    game.cmd(CMD_F_FCRC);
    game.tx(&10u32.to_le_bytes());
    game.tx(&0u32.to_le_bytes());
    let reply = game.rx(5);
    assert_eq!(reply[0], 0);
    assert_eq!(
        u32::from_le_bytes(reply[1..].try_into().unwrap()),
        crc32_update(0, &text[2990..])
    );
    // `folderList`, sorted with the folders first.
    game.cmd(CMD_F_DIR_MK);
    game.string("zdir");
    assert_eq!(game.status(), 0);
    game.cmd(CMD_F_DIR_LD);
    game.tx(&[DIR_OPT_SORTED | DIR_OPT_HIDESYS]);
    game.string("/");
    assert_eq!(game.status(), 0);
    game.cmd(CMD_F_DIR_SIZE);
    assert_eq!(game.rx(2), [2, 0]);
    game.cmd(CMD_F_DIR_GET);
    game.tx(&[0, 0, 3, 0, 16, 0]);
    let first = game.rx(1 + 9 + 2 + 4);
    assert_eq!(first[0], 0);
    assert_eq!(first[9], AT_DIR);
    assert_eq!(&first[12..], b"zdir");
    let second = game.rx(1 + 9 + 2 + 13);
    assert_eq!(&second[12..], b"test_file.txt");
    assert_eq!(game.rx(1), [ERR_OUT_OF_DIR]);
}

#[test]
fn bad_paths_get_an_error_and_touch_nothing() {
    let mut game = Game::new(MemoryCard::new(1 << 20));
    for path in ["../escape.txt", "a/../../b", "C:/Windows/x", "con", "a?b"] {
        assert_eq!(
            game.open(path, FA_WRITE | FA_CREATE_ALWAYS),
            Fr::InvalidName as u8,
            "{path}"
        );
    }
    game.cmd(CMD_F_DIR_MK);
    game.string("..");
    assert_eq!(game.status(), Fr::InvalidName as u8);
    // A path longer than any path: refused, and the stream finds the next command.
    game.cmd(CMD_F_FOPN);
    game.tx(&[FA_READ]);
    game.tx(&2000u16.to_le_bytes());
    game.tx(&[b'a'; 40]);
    assert_eq!(game.status(), Fr::InvalidName as u8);
    assert_eq!(
        game.open("ok.txt", FA_WRITE | FA_CREATE_NEW),
        0,
        "the stream is in step again"
    );
}

#[test]
fn the_memory_commands_halt_and_reach_the_cart() {
    let mut game = Game::new(MemoryCard::new(1 << 20));
    // `romRead`: `ed_cmd_mem_rd`, below the configuration space.
    game.cmd(CMD_MEM_RD);
    game.tx(&(ADDR_PRG + 3).to_le_bytes());
    game.tx(&4u32.to_le_bytes());
    game.halt(0x02);
    assert_eq!(game.rx(4), [3, 4, 5, 6]);
    // `ed_cmd_mem_wr` to CHR, with the DMA acknowledgement.
    game.cmd(CMD_MEM_WR);
    game.tx(&(ADDR_CHR + 0x10).to_le_bytes());
    game.tx(&3u32.to_le_bytes());
    game.tx(&[0xAA, 7, 8, 9]);
    game.halt(0x02);
    assert_eq!(&game.memory.chr[0x10..0x13], &[7, 8, 9]);
    // `fileToRom` into CHR.
    let mut card = MemoryCard::new(1 << 20);
    card.insert("tiles.chr", &[0x55; 32]);
    let mut game = Game::new(card);
    assert_eq!(game.open("tiles.chr", FA_READ), 0);
    game.cmd(CMD_F_FRD_MEM);
    game.tx(&(ADDR_CHR + 0x100).to_le_bytes());
    game.tx(&32u32.to_le_bytes());
    game.halt(0x02);
    assert_eq!(game.status(), 0);
    assert_eq!(&game.memory.chr[0x100..0x120], &[0x55; 32]);
}

#[test]
fn the_links_and_the_clock() {
    let mut game = Game::new(MemoryCard::new(1 << 20));
    game.cmd(CMD_USB_WR);
    game.tx(&12u16.to_le_bytes());
    game.tx(b"test string\n");
    assert_eq!(game.cart.usb_log(), b"test string\n");
    // `ed_cmd_fifo_wr` loops back.
    game.cmd(CMD_FIFO_WR);
    game.tx(&2u16.to_le_bytes());
    game.tx(b"ok");
    assert_eq!(game.rx(2), b"ok");
    // 2026-01-01 00:00:00 UTC, BCD.
    game.cmd(CMD_RTC_GET);
    assert_eq!(game.rx(6), [0x26, 0x01, 0x01, 0x00, 0x00, 0x00]);
    game.cmd(CMD_RTC_SET);
    game.tx(&[0x30, 0x12, 0x31, 0x23, 0x59, 0x58]);
    game.cmd(CMD_RTC_GET);
    assert_eq!(game.rx(6), [0x30, 0x12, 0x31, 0x23, 0x59, 0x58]);
    game.cmd(CMD_SYS_INF);
    let info = game.rx(64);
    assert_eq!(u16::from_le_bytes([info[40], info[41]]), OS_VERSION);
}

#[test]
fn a_full_card_refuses_the_write() {
    let mut game = Game::new(MemoryCard::new(1500));
    assert_eq!(game.open("big.bin", FA_WRITE | FA_CREATE_ALWAYS), 0);
    assert_eq!(game.write_file(&[1; 3000]), Fr::Denied as u8);
}
