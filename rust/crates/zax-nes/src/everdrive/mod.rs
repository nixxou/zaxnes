//! The `EverDrive` N8 Pro's I/O co-processor as the NES CPU sees it (lot EVERDRIVE).
//!
//! Krikzz's `edn8-pro-pub` (MIT) is the reference, read and not copied: `fpga/base_sv/base_io.sv`
//! for the three registers, `edio/everdrive.c` and `everdrive_asm.s` for the commands, their
//! arguments and replies, and the halt protocol a game uses while the MCU reaches the cart's
//! memory. The registers answer above whatever mapper is loaded (`everdrive.sv`: `bio_ce_cpu`
//! first in the CPU data mux):
//!
//! * `$40F0` the FIFOs: a write goes to the MCU, a read takes the MCU's next byte;
//! * `$40F1` FIFO status: D7 the MCU-to-CPU FIFO is empty, D6 the CPU-to-MCU one is, D0 set;
//! * `$40FF` mapper status: `A0 | strobe<<3 | fpga pending<<2 | MCU pending<<1 | unlock`, the strobe
//!   flipping after every read; a write sets the two pending bits from D2-D1.
//!
//! Every command starts with `'+'`, `'+' ^ FF`, the command and its complement, so a game that
//! never talks to the cart cannot arm this by chance ([`EverDriveMode::Auto`]). The MCU here
//! answers at once; the real one's timings, its error codes on edge cases and the format of
//! `registry.bin` beyond its first string are not published (`FIDELITY-LEADS.md`).

pub mod archive_card;
pub mod sd;
mod state;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use sd::{Entry, Fr, SdBackend, SdPath};

/// Whether the cart is emulated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EverDriveMode {
    /// Never.
    Off,
    /// From the first command the game sends, or its first FIFO poll after a write
    /// (the library's `ed_fifo_flush`). Before that the bus is unchanged.
    #[default]
    Auto,
    /// From power on.
    Always,
}

/// The cart's memory as the MCU reaches it over its PI bus (`everdrive.h`): PRG at `0`, CHR at
/// `0x80_0000`, battery RAM at `0x100_0000`. The configuration space at `0x180_0000` is the
/// MCU's own and never reaches this.
pub trait CartMemory {
    /// The byte at `address`.
    fn pi_read(&mut self, address: u32) -> u8;
    /// Writes `value` at `address`; `false` when that memory cannot be written here.
    fn pi_write(&mut self, address: u32, value: u8) -> bool;
    /// Whether the cart's own FPGA mapper takes the next file read off the FIFO (the MXM-1's
    /// transfers, `$5095-$509B`): the bytes go to it and the CPU sees none.
    fn takes_file_stream(&mut self) -> bool {
        false
    }
    /// The bytes of a file read the cart's mapper takes.
    fn file_stream(&mut self, _position: u64, _data: &[u8]) {}
}

/// Size of each FIFO (`SIZE_FIFO`).
pub const FIFO_SIZE: usize = 2048;

/// The PI bus regions (`everdrive.h`).
pub const ADDR_PRG: u32 = 0x000_0000;
pub const ADDR_CHR: u32 = 0x080_0000;
pub const ADDR_SRM: u32 = 0x100_0000;
pub const ADDR_CFG: u32 = 0x180_0000;

const CMD_STATUS: u8 = 0x10;
const CMD_GET_VDC: u8 = 0x13;
const CMD_RTC_GET: u8 = 0x14;
const CMD_RTC_SET: u8 = 0x15;
const CMD_FLA_RD: u8 = 0x16;
const CMD_FLA_WR_SDC: u8 = 0x18;
const CMD_MEM_RD: u8 = 0x19;
const CMD_MEM_WR: u8 = 0x1A;
const CMD_MEM_SET: u8 = 0x1B;
const CMD_MEM_TST: u8 = 0x1C;
const CMD_MEM_CRC: u8 = 0x1D;
const CMD_FPG_SDC: u8 = 0x1F;
const CMD_FPG_CFG: u8 = 0x21;
const CMD_USB_WR: u8 = 0x22;
const CMD_FIFO_WR: u8 = 0x23;
const CMD_UART_WR: u8 = 0x24;
const CMD_REINIT: u8 = 0x25;
const CMD_SYS_INF: u8 = 0x26;
const CMD_GAME_CTR: u8 = 0x27;
const CMD_UPD_EXEC: u8 = 0x28;
const CMD_SUB_STATUS: u8 = 0x2C;
const CMD_EFU_UNFILE: u8 = 0x32;
const CMD_DISK_INIT: u8 = 0xC0;
const CMD_F_DIR_LD: u8 = 0xC5;
const CMD_F_DIR_SIZE: u8 = 0xC6;
const CMD_F_DIR_GET: u8 = 0xC8;
const CMD_F_FOPN: u8 = 0xC9;
const CMD_F_FRD: u8 = 0xCA;
const CMD_F_FRD_MEM: u8 = 0xCB;
const CMD_F_FWR: u8 = 0xCC;
const CMD_F_FWR_MEM: u8 = 0xCD;
const CMD_F_FCLOSE: u8 = 0xCE;
const CMD_F_FPTR: u8 = 0xCF;
const CMD_F_FINFO: u8 = 0xD0;
const CMD_F_FCRC: u8 = 0xD1;
const CMD_F_DIR_MK: u8 = 0xD2;
const CMD_F_DEL: u8 = 0xD3;
const CMD_F_AVB: u8 = 0xD5;
const CMD_F_FCP: u8 = 0xD6;
const CMD_F_FMV: u8 = 0xD7;

/// File modes (`everdrive.h`, `FatFs`'s `FA_*`).
const FA_READ: u8 = 0x01;
const FA_WRITE: u8 = 0x02;
const FA_CREATE_NEW: u8 = 0x04;
const FA_CREATE_ALWAYS: u8 = 0x08;
const FA_OPEN_ALWAYS: u8 = 0x10;
const FA_OPEN_APPEND: u8 = 0x30;

const AT_DIR: u8 = 0x10;
const AT_ARC: u8 = 0x20;
const DIR_OPT_SORTED: u8 = 0x01;
const DIR_OPT_HIDESYS: u8 = 0x02;

/// `ERR_OUT_OF_DIR` (`errors.h`): a directory record past the end.
const ERR_OUT_OF_DIR: u8 = 0x81;

/// The system file whose first string is the running ROM's path (`edio/main.c` `romPath`).
const REGISTRY: &str = "EDN8/sysdata/registry.bin";
/// How long the synthesised `registry.bin` is; only its first string is known.
const REGISTRY_SIZE: usize = 4096;
/// The block a `CMD_F_FWR` acknowledges (`ACK_BLOCK_SIZE`).
const ACK_BLOCK: u32 = 1024;
/// The most a `CMD_MEM_WR` may carry, and a `CMD_MEM_RD`/`CMD_FLA_RD` return.
const MAX_MEM_TRANSFER: u32 = 0x80_0000;
/// The most bytes the USB/UART log keeps.
const MAX_USB_LOG: usize = 64 * 1024;
/// The most bytes waiting for a command to complete (a game cannot grow this without bound).
const MAX_INBOX: usize = 64 * 1024;
/// The most entries of the trace.
const MAX_TRACE: usize = 512;
/// The OS version reported (`SysInfoIO::sw_ver`); Former Dawn needs OS v2.15 or later.
const OS_VERSION: u16 = 0x0215;
/// CPU cycles per second for the clock (NTSC; the clock does not need more).
const CPU_HZ: u64 = 1_789_773;

/// Why the cart woke up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmReason {
    /// [`EverDriveMode::Always`].
    Always,
    /// The command handshake on `$40F0`.
    Handshake,
    /// A FIFO or status read after a `$40F0` write.
    Poll,
}

/// The file the MCU holds open (it holds one).
#[derive(Debug, Clone)]
struct OpenFile {
    path: SdPath,
    position: u64,
    read: bool,
    write: bool,
    /// The synthesised `registry.bin`, served from memory.
    virtual_data: Option<Vec<u8>>,
}

/// What the MCU is doing between bytes.
#[derive(Debug, Clone)]
enum Job {
    /// Sending `remaining` bytes of the open file (`CMD_F_FRD`).
    FileOut { remaining: u64 },
    /// Sending `remaining` bytes of memory from `address` (`CMD_MEM_RD`).
    MemOut { address: u32, remaining: u32 },
    /// Sending `remaining` bytes of `0xFF` (`CMD_FLA_RD`: there is no flash).
    FlashOut { remaining: u32 },
    /// Taking `remaining` bytes for the open file (`CMD_F_FWR`), `block` of the current
    /// acknowledged block already in `buffer`.
    FileIn {
        remaining: u64,
        buffer: Vec<u8>,
        error: Option<Fr>,
    },
    /// Taking `remaining` bytes for memory at `address` (`CMD_MEM_WR`), then waiting for the
    /// halt byte when `dma`.
    MemIn {
        address: u32,
        remaining: u32,
        data: Vec<u8>,
        dma: bool,
    },
    /// Taking `remaining` bytes for the USB or UART link.
    LinkIn { remaining: u32 },
}

/// Work the MCU does when the game halts (`ed_run_dma`: the `$40FF` write, then a byte to
/// `$40F0`, then the wait for the pending bit to clear).
#[derive(Debug, Clone)]
enum Deferred {
    /// `CMD_F_FRD`, to the FIFO or to the cart's mapper.
    FileRead { length: u32 },
    FileToMem {
        address: u32,
        length: u32,
    },
    MemToFile {
        address: u32,
        length: u32,
    },
    MemSet {
        address: u32,
        length: u32,
        value: u8,
    },
    MemTest {
        address: u32,
        length: u32,
        value: u8,
    },
    MemCrc {
        address: u32,
        length: u32,
        crc: u32,
    },
    MemOut {
        address: u32,
        length: u32,
    },
    MemIn {
        address: u32,
        data: Vec<u8>,
    },
}

/// The SD card, shared by every copy of the cart (the run-ahead's copies included: their writes go
/// to explicit offsets, so running a frame again writes the same bytes again).
#[derive(Clone)]
struct Card(Arc<Mutex<Box<dyn SdBackend>>>);

impl SdBackend for Card {
    fn stat(&mut self, path: &SdPath) -> Result<Option<Entry>, Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .stat(path)
    }
    fn list(&mut self, path: &SdPath) -> Result<Vec<Entry>, Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .list(path)
    }
    fn read(&mut self, path: &SdPath, offset: u64, buf: &mut [u8]) -> Result<usize, Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .read(path, offset, buf)
    }
    fn write(&mut self, path: &SdPath, offset: u64, data: &[u8]) -> Result<(), Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(path, offset, data)
    }
    fn create(&mut self, path: &SdPath, truncate: bool) -> Result<(), Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .create(path, truncate)
    }
    fn mkdir(&mut self, path: &SdPath) -> Result<(), Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mkdir(path)
    }
    fn remove(&mut self, path: &SdPath) -> Result<(), Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(path)
    }
    fn rename(&mut self, from: &SdPath, to: &SdPath) -> Result<(), Fr> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .rename(from, to)
    }
    fn free(&mut self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).free()
    }
}

/// The cart.
#[derive(Clone)]
#[allow(clippy::struct_excessive_bools)] // Each flag is one of the cart's own status bits.
pub struct EverDrive {
    mode: EverDriveMode,
    armed: Option<ArmReason>,
    /// A `$40F0` write was seen: from then on the reads are watched for a poll.
    probing: bool,
    /// The last four bytes written to `$40F0` before arming.
    recent: [u8; 4],
    recent_len: usize,
    to_cpu: VecDeque<u8>,
    last_out: u8,
    inbox: VecDeque<u8>,
    mcu_pending: bool,
    fpga_pending: bool,
    strobe: bool,
    status: u8,
    job: Option<Job>,
    deferred: Option<Deferred>,
    card: Card,
    file: Option<OpenFile>,
    dir: Vec<Entry>,
    rom_path: String,
    /// Seconds since 1970 at power on, and what `CMD_RTC_SET` moved the clock by.
    clock_base: u64,
    clock_shift: i64,
    config: [u8; 64],
    usb_log: Vec<u8>,
    trace: Vec<String>,
    fpga_requests: u32,
}

impl std::fmt::Debug for EverDrive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EverDrive")
            .field("mode", &self.mode)
            .field("armed", &self.armed)
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

/// A little-endian reader over the bytes waiting for a command.
struct Args<'a> {
    bytes: &'a VecDeque<u8>,
    at: usize,
}

impl Args<'_> {
    fn u8(&mut self) -> Option<u8> {
        let value = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(value)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from(self.u8()?) | (u16::from(self.u8()?) << 8))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from(self.u16()?) | (u32::from(self.u16()?) << 16))
    }
    /// A length-prefixed string (`ed_tx_string`); `Some(Err)` when it is longer than a path may be.
    fn string(&mut self) -> Option<Result<Vec<u8>, ()>> {
        let length = usize::from(self.u16()?);
        if length > sd::MAX_PATH {
            return Some(Err(()));
        }
        if self.bytes.len() < self.at + length {
            return None;
        }
        let text = self
            .bytes
            .range(self.at..self.at + length)
            .copied()
            .collect();
        self.at += length;
        Some(Ok(text))
    }
}

impl EverDrive {
    /// A cart in `mode` whose SD card is `card`, running the ROM at `rom_path` on the card,
    /// with its clock at `now` (seconds since 1970).
    #[must_use]
    pub fn new(mode: EverDriveMode, card: Box<dyn SdBackend>, rom_path: &str, now: u64) -> Self {
        Self {
            mode,
            armed: (mode == EverDriveMode::Always).then_some(ArmReason::Always),
            probing: false,
            recent: [0; 4],
            recent_len: 0,
            to_cpu: VecDeque::new(),
            last_out: 0,
            inbox: VecDeque::new(),
            mcu_pending: false,
            fpga_pending: false,
            strobe: false,
            status: 0,
            job: None,
            deferred: None,
            card: Card(Arc::new(Mutex::new(card))),
            file: None,
            dir: Vec::new(),
            rom_path: rom_path.to_owned(),
            clock_base: now,
            clock_shift: 0,
            config: [0; 64],
            usb_log: Vec::new(),
            trace: Vec::new(),
            fpga_requests: 0,
        }
    }

    /// The mode.
    #[must_use]
    pub const fn mode(&self) -> EverDriveMode {
        self.mode
    }

    /// Why the cart woke up, `None` while it has not.
    #[must_use]
    pub const fn armed(&self) -> Option<ArmReason> {
        self.armed
    }

    /// Whether the bus must offer this cart its reads of `$40F0`, `$40F1` and `$40FF`.
    #[must_use]
    pub const fn watches_reads(&self) -> bool {
        self.armed.is_some() || self.probing
    }

    /// What the game sent to the USB and UART links.
    #[must_use]
    pub fn usb_log(&self) -> &[u8] {
        &self.usb_log
    }

    /// One line per command executed, for diagnostics.
    #[must_use]
    pub fn trace(&self) -> &[String] {
        &self.trace
    }

    /// How many times the game asked for an FPGA configuration this cart cannot load.
    #[must_use]
    pub const fn fpga_requests(&self) -> u32 {
        self.fpga_requests
    }

    fn note(&mut self, line: String) {
        if self.trace.len() < MAX_TRACE {
            self.trace.push(line);
        }
    }

    fn arm(&mut self, reason: ArmReason) {
        self.armed = Some(reason);
        self.note(format!("armed: {reason:?}"));
        // The bytes written before arming were the MCU's: the handshake, or the flush's zeros.
        let recent = self.recent;
        for &byte in &recent[..self.recent_len] {
            self.inbox.push_back(byte);
        }
        self.recent_len = 0;
    }

    /// A CPU write. Returns nothing: the write also reaches the mapper, as on the cart.
    pub fn write(&mut self, address: u16, value: u8, cycles: i64, memory: &mut dyn CartMemory) {
        match address {
            0x40F0 => {
                if self.armed.is_none() {
                    if self.mode == EverDriveMode::Off {
                        return;
                    }
                    self.probing = true;
                    if self.recent_len == 4 {
                        self.recent.copy_within(1.., 0);
                        self.recent_len = 3;
                    }
                    self.recent[self.recent_len] = value;
                    self.recent_len += 1;
                    let [a, b, c, d] = self.recent;
                    if self.recent_len == 4 && a == b'+' && b == b'+' ^ 0xFF && c == !d {
                        self.arm(ArmReason::Handshake);
                        self.pump(cycles, memory);
                    }
                    return;
                }
                if self.inbox.len() >= MAX_INBOX {
                    self.inbox.pop_front();
                }
                self.inbox.push_back(value);
                self.pump(cycles, memory);
            }
            0x40FF if self.armed.is_some() => {
                self.fpga_pending = value & 0x04 != 0;
                self.mcu_pending = value & 0x02 != 0;
            }
            _ => {}
        }
    }

    /// A CPU read: `Some` when the cart answers it, above the mapper.
    pub fn read(&mut self, address: u16, cycles: i64, memory: &mut dyn CartMemory) -> Option<u8> {
        if !matches!(address, 0x40F0 | 0x40F1 | 0x40FF) {
            return None;
        }
        if self.armed.is_none() {
            if !self.probing || address == 0x40F0 {
                return None;
            }
            self.arm(ArmReason::Poll);
            self.pump(cycles, memory);
        }
        self.refill(cycles, memory);
        Some(match address {
            0x40F0 => {
                if let Some(byte) = self.to_cpu.pop_front() {
                    self.last_out = byte;
                    if self.to_cpu.is_empty() {
                        self.refill(cycles, memory);
                    }
                }
                self.last_out
            }
            0x40F1 => (u8::from(self.to_cpu.is_empty()) << 7) | 0x40 | 0x01,
            _ => {
                let value = 0xA0
                    | (u8::from(self.strobe) << 3)
                    | (u8::from(self.fpga_pending) << 2)
                    | (u8::from(self.mcu_pending) << 1)
                    | 1;
                self.strobe = !self.strobe;
                value
            }
        })
    }

    /// A read without side effects (debuggers).
    #[must_use]
    pub fn peek(&self, address: u16) -> Option<u8> {
        self.armed?;
        match address {
            0x40F0 => Some(self.to_cpu.front().copied().unwrap_or(self.last_out)),
            0x40F1 => Some((u8::from(self.to_cpu.is_empty()) << 7) | 0x41),
            0x40FF => Some(
                0xA0 | (u8::from(self.strobe) << 3)
                    | (u8::from(self.fpga_pending) << 2)
                    | (u8::from(self.mcu_pending) << 1)
                    | 1,
            ),
            _ => None,
        }
    }

    fn push(&mut self, bytes: &[u8]) {
        self.to_cpu.extend(bytes);
    }

    fn push_status(&mut self, result: Result<(), Fr>) {
        self.status = match result {
            Ok(()) => 0,
            Err(error) => error as u8,
        };
    }

    /// Fills the MCU-to-CPU FIFO from the job sending something, then goes on with the commands
    /// waiting behind it.
    fn refill(&mut self, cycles: i64, memory: &mut dyn CartMemory) {
        let mut finished = false;
        match self.job.as_mut() {
            Some(Job::FileOut { remaining }) => {
                while *remaining > 0 && self.to_cpu.len() < FIFO_SIZE {
                    let take = (*remaining)
                        .min(512)
                        .min((FIFO_SIZE - self.to_cpu.len()) as u64);
                    let mut buffer = vec![0u8; usize::try_from(take).unwrap_or(512)];
                    if let Some(file) = self.file.as_mut() {
                        let got = match &file.virtual_data {
                            Some(data) => {
                                let start = usize::try_from(file.position).unwrap_or(usize::MAX);
                                let start = start.min(data.len());
                                let count = buffer.len().min(data.len() - start);
                                buffer[..count].copy_from_slice(&data[start..start + count]);
                                count
                            }
                            None => self
                                .card
                                .read(&file.path, file.position, &mut buffer)
                                .unwrap_or(0),
                        };
                        file.position += got as u64;
                        // Past the end the bytes are zeros: the game reads the count it asked for.
                        buffer[got..].fill(0);
                    }
                    self.to_cpu.extend(&buffer);
                    *remaining -= take;
                }
                finished = *remaining == 0;
            }
            Some(Job::MemOut { address, remaining }) => {
                while *remaining > 0 && self.to_cpu.len() < FIFO_SIZE {
                    self.to_cpu.push_back(memory.pi_read(*address));
                    *address = address.wrapping_add(1);
                    *remaining -= 1;
                }
                finished = *remaining == 0;
            }
            Some(Job::FlashOut { remaining }) => {
                while *remaining > 0 && self.to_cpu.len() < FIFO_SIZE {
                    self.to_cpu.push_back(0xFF);
                    *remaining -= 1;
                }
                finished = *remaining == 0;
            }
            _ => {}
        }
        if finished {
            self.job = None;
            self.pump(cycles, memory);
        }
    }

    /// Runs whatever the bytes waiting allow.
    #[allow(clippy::too_many_lines)]
    fn pump(&mut self, cycles: i64, memory: &mut dyn CartMemory) {
        loop {
            match self.job.take() {
                Some(Job::FileIn {
                    mut remaining,
                    mut buffer,
                    mut error,
                }) => {
                    while remaining > 0 && buffer.len() < ACK_BLOCK as usize {
                        let Some(byte) = self.inbox.pop_front() else {
                            break;
                        };
                        buffer.push(byte);
                        remaining -= 1;
                    }
                    let block_done = buffer.len() == ACK_BLOCK as usize || remaining == 0;
                    if !block_done {
                        self.job = Some(Job::FileIn {
                            remaining,
                            buffer,
                            error,
                        });
                        return;
                    }
                    if error.is_none() {
                        if let Err(failure) = self.write_open_file(&buffer) {
                            error = Some(failure);
                        }
                    }
                    buffer.clear();
                    if remaining == 0 {
                        self.push_status(error.map_or(Ok(()), Err));
                        continue;
                    }
                    // The next block's acknowledgement; on an error the game stops sending.
                    if let Some(failure) = error {
                        self.push(&[failure as u8]);
                        self.push_status(Err(failure));
                    } else {
                        self.push(&[0]);
                        self.job = Some(Job::FileIn {
                            remaining,
                            buffer,
                            error,
                        });
                    }
                    continue;
                }
                Some(Job::MemIn {
                    address,
                    mut remaining,
                    mut data,
                    dma,
                }) => {
                    while remaining > 0 {
                        let Some(byte) = self.inbox.pop_front() else {
                            break;
                        };
                        data.push(byte);
                        remaining -= 1;
                    }
                    if remaining > 0 {
                        self.job = Some(Job::MemIn {
                            address,
                            remaining,
                            data,
                            dma,
                        });
                        return;
                    }
                    if dma {
                        self.deferred = Some(Deferred::MemIn { address, data });
                    } else {
                        self.write_memory(address, &data, memory);
                    }
                    continue;
                }
                Some(Job::LinkIn { mut remaining }) => {
                    while remaining > 0 {
                        let Some(byte) = self.inbox.pop_front() else {
                            break;
                        };
                        if self.usb_log.len() < MAX_USB_LOG {
                            self.usb_log.push(byte);
                        }
                        remaining -= 1;
                    }
                    if remaining > 0 {
                        self.job = Some(Job::LinkIn { remaining });
                        return;
                    }
                    continue;
                }
                Some(sending) => {
                    // A job sending something: the MCU takes no command until it is done.
                    self.job = Some(sending);
                    return;
                }
                None => {}
            }
            if let Some(Deferred::FileRead { length }) = self.deferred {
                // No halt for a file read: it only waits for the cart's memory, here.
                self.deferred = None;
                self.run_deferred(Deferred::FileRead { length }, memory);
                continue;
            }
            if let Some(work) = self.deferred.take() {
                // The halt byte (`ed_halt_exec` writes 0 to `$40F0`) starts the deferred work.
                if self.inbox.pop_front().is_none() {
                    self.deferred = Some(work);
                    return;
                }
                self.run_deferred(work, memory);
                self.mcu_pending = false;
                self.fpga_pending = false;
                continue;
            }
            // A halt with nothing deferred (a reboot request, `ed_halt_usb`): the byte ends it.
            if (self.mcu_pending || self.fpga_pending) && self.inbox.front() == Some(&0) {
                self.inbox.pop_front();
                self.mcu_pending = false;
                self.fpga_pending = false;
                continue;
            }
            // Find the next command header.
            while self.inbox.len() >= 4 {
                let head = [self.inbox[0], self.inbox[1], self.inbox[2], self.inbox[3]];
                if head[0] == b'+' && head[1] == b'+' ^ 0xFF && head[2] == !head[3] {
                    break;
                }
                self.inbox.pop_front();
            }
            if self.inbox.len() < 4 {
                return;
            }
            let command = self.inbox[2];
            match self.command(command, cycles) {
                Some(used) => {
                    self.inbox.drain(..used);
                    let status = self.status;
                    self.note(format!(
                        "command {command:#04X} ({used} bytes), status {status}"
                    ));
                }
                None => return,
            }
        }
    }

    /// Runs `command` if all its arguments are there; how many bytes it used, header included.
    #[allow(clippy::too_many_lines)]
    fn command(&mut self, command: u8, cycles: i64) -> Option<usize> {
        let inbox = std::mem::take(&mut self.inbox);
        let mut args = Args {
            bytes: &inbox,
            at: 4,
        };
        let result = self.parse_and_run(command, &mut args, cycles);
        let used = args.at;
        self.inbox = inbox;
        result.map(|()| used)
    }

    #[allow(clippy::too_many_lines)]
    fn parse_and_run(&mut self, command: u8, args: &mut Args<'_>, cycles: i64) -> Option<()> {
        match command {
            CMD_STATUS => {
                let status = self.status;
                self.push(&[status, 0xA5]);
            }
            CMD_GET_VDC => {
                // Millivolts of the 5 V, 2.5 V and 1.2 V rails and the battery: nominal values.
                let mut reply = Vec::new();
                for value in [5000u16, 2500, 1200, 3000] {
                    reply.extend(value.to_le_bytes());
                }
                self.push(&reply);
            }
            CMD_RTC_GET => {
                let reply = self.rtc(cycles);
                self.push(&reply);
            }
            CMD_RTC_SET => {
                let mut time = [0u8; 6];
                for byte in &mut time {
                    *byte = args.u8()?;
                }
                self.set_rtc(time, cycles);
            }
            CMD_FLA_RD => {
                let _address = args.u32()?;
                let length = args.u32()?.min(MAX_MEM_TRANSFER);
                self.job = Some(Job::FlashOut { remaining: length });
            }
            CMD_FLA_WR_SDC => {
                args.u32()?;
                args.u32()?;
                self.push_status(Err(Fr::Denied));
                self.note("flash write refused".to_owned());
            }
            CMD_MEM_RD => {
                let address = args.u32()?;
                let length = args.u32()?.min(MAX_MEM_TRANSFER);
                // Below the configuration space the game halts for the DMA; above it, it sends
                // an acknowledgement byte. Either way one byte comes before the data.
                self.deferred = Some(Deferred::MemOut { address, length });
                self.note(format!("mem read {address:#X} +{length:#X}"));
            }
            CMD_MEM_WR => {
                let address = args.u32()?;
                let length = args.u32()?;
                let ack = args.u8()?;
                let length = length.min(MAX_MEM_TRANSFER);
                self.job = Some(Job::MemIn {
                    address,
                    remaining: length,
                    data: Vec::new(),
                    dma: ack == 0xAA,
                });
                self.note(format!("mem write {address:#X} +{length:#X}"));
            }
            CMD_MEM_SET | CMD_MEM_TST => {
                let address = args.u32()?;
                let length = args.u32()?.min(MAX_MEM_TRANSFER);
                let value = args.u8()?;
                self.deferred = Some(if command == CMD_MEM_SET {
                    Deferred::MemSet {
                        address,
                        length,
                        value,
                    }
                } else {
                    Deferred::MemTest {
                        address,
                        length,
                        value,
                    }
                });
            }
            CMD_MEM_CRC => {
                let address = args.u32()?;
                let length = args.u32()?.min(MAX_MEM_TRANSFER);
                let crc = args.u32()?;
                self.deferred = Some(Deferred::MemCrc {
                    address,
                    length,
                    crc,
                });
            }
            CMD_FPG_SDC => {
                let size = args.u32()?;
                self.fpga_requests += 1;
                self.note(format!(
                    "FPGA configuration from the open file ({size} bytes) not loaded"
                ));
            }
            CMD_FPG_CFG => {
                for _ in 0..40 {
                    args.u8()?;
                }
            }
            CMD_USB_WR | CMD_UART_WR => {
                let length = args.u16()?;
                self.job = Some(Job::LinkIn {
                    remaining: u32::from(length),
                });
            }
            CMD_FIFO_WR => {
                let length = usize::from(args.u16()?);
                if args.bytes.len() < args.at + length {
                    return None;
                }
                let data: Vec<u8> = args
                    .bytes
                    .range(args.at..args.at + length)
                    .copied()
                    .collect();
                args.at += length;
                self.push(&data);
            }
            CMD_REINIT | CMD_GAME_CTR => {
                self.note(format!("command {command:#04X} (no effect here)"));
            }
            CMD_UPD_EXEC => {
                args.u32()?;
                args.u32()?;
                self.note("firmware update refused".to_owned());
            }
            CMD_SYS_INF => {
                let info = Self::sys_info();
                self.push(&info);
            }
            CMD_SUB_STATUS => {
                args.u8()?;
                self.push(&[0]);
            }
            CMD_EFU_UNFILE => {
                let _path = args.string()?;
                self.push_status(Err(Fr::Denied));
            }
            CMD_DISK_INIT => {
                self.push_status(Ok(()));
            }
            CMD_F_DIR_LD => {
                let options = args.u8()?;
                let path = args.string()?;
                let result = self.dir_load(path, options);
                self.push_status(result);
            }
            CMD_F_DIR_SIZE => {
                let count = u16::try_from(self.dir.len()).unwrap_or(u16::MAX);
                self.push(&count.to_le_bytes());
            }
            CMD_F_DIR_GET => {
                let start = usize::from(args.u16()?);
                let amount = usize::from(args.u16()?);
                let max_name = usize::from(args.u16()?);
                let mut reply = Vec::new();
                for index in start..start + amount {
                    match self.dir.get(index) {
                        Some(entry) => {
                            reply.push(0);
                            file_info(&mut reply, entry, max_name);
                        }
                        None => reply.push(ERR_OUT_OF_DIR),
                    }
                }
                self.push(&reply);
            }
            CMD_F_FOPN => {
                let mode = args.u8()?;
                let path = args.string()?;
                let result = self.open(path, mode);
                self.push_status(result);
            }
            CMD_F_FRD => {
                let length = args.u32()?;
                if self.file.as_ref().is_some_and(|file| file.read) {
                    // Decided once the cart's memory is at hand: the mapper may take it.
                    self.deferred = Some(Deferred::FileRead { length });
                    return Some(());
                }
                let error = if self.file.is_some() {
                    Fr::Denied
                } else {
                    Fr::InvalidObject
                };
                self.push(&[error as u8]);
            }
            CMD_F_FWR => {
                let length = args.u32()?;
                if self.file.as_ref().is_some_and(|file| file.write) {
                    if length == 0 {
                        self.push_status(Ok(()));
                    } else {
                        self.push(&[0]);
                        self.job = Some(Job::FileIn {
                            remaining: u64::from(length),
                            buffer: Vec::new(),
                            error: None,
                        });
                    }
                } else {
                    let error = if self.file.is_some() {
                        Fr::Denied
                    } else {
                        Fr::InvalidObject
                    };
                    self.push(&[error as u8]);
                    self.push_status(Err(error));
                }
            }
            CMD_F_FRD_MEM | CMD_F_FWR_MEM => {
                let address = args.u32()?;
                let length = args.u32()?.min(MAX_MEM_TRANSFER);
                self.deferred = Some(if command == CMD_F_FRD_MEM {
                    Deferred::FileToMem { address, length }
                } else {
                    Deferred::MemToFile { address, length }
                });
            }
            CMD_F_FCLOSE => {
                let result = if self.file.take().is_some() {
                    Ok(())
                } else {
                    Err(Fr::InvalidObject)
                };
                self.push_status(result);
            }
            CMD_F_FPTR => {
                let position = u64::from(args.u32()?);
                let result = match self.file.as_mut() {
                    Some(file) => {
                        // `FatFs` clips a seek past the end of a file opened only for reading.
                        file.position = if file.write {
                            position
                        } else {
                            position.min(file_size(file, &mut self.card))
                        };
                        Ok(())
                    }
                    None => Err(Fr::InvalidObject),
                };
                self.push_status(result);
            }
            CMD_F_FINFO => {
                let path = args.string()?;
                let mut reply = Vec::new();
                match self.info(path) {
                    Ok(entry) => {
                        reply.push(0);
                        file_info(&mut reply, &entry, sd::MAX_PATH);
                    }
                    Err(error) => reply.push(error as u8),
                }
                self.push(&reply);
            }
            CMD_F_FCRC => {
                let length = args.u32()?;
                let crc = args.u32()?;
                let mut reply = Vec::new();
                match self.file_crc(length, crc) {
                    Ok(value) => {
                        reply.push(0);
                        reply.extend(value.to_le_bytes());
                    }
                    Err(error) => reply.push(error as u8),
                }
                self.push(&reply);
            }
            CMD_F_DIR_MK => {
                let path = args.string()?;
                let result = self.mkdir(path);
                self.push_status(result);
            }
            CMD_F_DEL => {
                let path = args.string()?;
                let result = self.delete(path);
                self.push_status(result);
            }
            CMD_F_AVB => {
                let available = self.file.as_ref().map_or(0, |file| {
                    file_size(file, &mut self.card).saturating_sub(file.position)
                });
                self.push(&available.to_le_bytes());
            }
            CMD_F_FCP | CMD_F_FMV => {
                let mode = args.u8()?;
                let source = args.string()?;
                let target = args.string()?;
                let result = self.copy_or_move(source, target, mode, command == CMD_F_FMV);
                self.push_status(result);
            }
            other => {
                // A command whose arguments are not published: its bytes are skipped until the
                // next header, the status left as it was.
                self.note(format!("unknown command {other:#04X}"));
            }
        }
        Some(())
    }

    /// The parsed path of a string argument, the synthesised registry refused for changes.
    fn path_of(&mut self, raw: Result<Vec<u8>, ()>) -> Result<SdPath, Fr> {
        let parsed = match &raw {
            // FatFs reads the path as a C string: a length that counts the terminating zero
            // (Former Dawn's) ends at it.
            Ok(raw) => SdPath::parse(raw.split(|&byte| byte == 0).next().unwrap_or(&[])),
            Err(()) => Err(Fr::InvalidName),
        };
        if parsed.is_err() {
            let shown = raw.map_or_else(
                |()| "a path too long".to_owned(),
                |raw| String::from_utf8_lossy(&raw).escape_debug().to_string(),
            );
            self.note(format!("path refused: \"{shown}\""));
        }
        parsed
    }

    fn is_registry(path: &SdPath) -> bool {
        SdPath::parse(REGISTRY.as_bytes()).is_ok_and(|registry| registry.key() == path.key())
    }

    fn registry(&self) -> Vec<u8> {
        let mut data = vec![0u8; REGISTRY_SIZE];
        let path = self.rom_path.as_bytes();
        let length = path.len().min(REGISTRY_SIZE - 1);
        data[..length].copy_from_slice(&path[..length]);
        data
    }

    fn open(&mut self, raw: Result<Vec<u8>, ()>, mode: u8) -> Result<(), Fr> {
        self.file = None;
        let path = self.path_of(raw)?;
        self.note(format!("open {} mode {mode:#04X}", path.display()));
        if Self::is_registry(&path) {
            if mode & (FA_WRITE | FA_CREATE_NEW | FA_CREATE_ALWAYS) != 0 {
                return Err(Fr::Denied);
            }
            self.file = Some(OpenFile {
                path,
                position: 0,
                read: mode & FA_READ != 0,
                write: false,
                virtual_data: Some(self.registry()),
            });
            return Ok(());
        }
        let existing = self.card.stat(&path)?;
        if existing.as_ref().is_some_and(|entry| entry.is_dir) {
            return Err(Fr::NoFile);
        }
        match existing {
            Some(_) if mode & FA_CREATE_NEW != 0 && mode & FA_OPEN_ALWAYS == 0 => {
                return Err(Fr::Exist);
            }
            Some(_) if mode & FA_CREATE_ALWAYS != 0 => self.card.create(&path, true)?,
            None if mode & (FA_CREATE_NEW | FA_CREATE_ALWAYS | FA_OPEN_ALWAYS) != 0 => {
                self.card.create(&path, false)?;
            }
            None => return Err(Fr::NoFile),
            Some(_) => {}
        }
        let mut file = OpenFile {
            path,
            position: 0,
            read: mode & FA_READ != 0,
            write: mode & FA_WRITE != 0,
            virtual_data: None,
        };
        if mode & FA_OPEN_APPEND == FA_OPEN_APPEND {
            file.position = file_size(&file, &mut self.card);
        }
        self.file = Some(file);
        Ok(())
    }

    fn write_open_file(&mut self, data: &[u8]) -> Result<(), Fr> {
        let file = self.file.as_mut().ok_or(Fr::InvalidObject)?;
        self.card.write(&file.path, file.position, data)?;
        file.position += data.len() as u64;
        Ok(())
    }

    fn info(&mut self, raw: Result<Vec<u8>, ()>) -> Result<Entry, Fr> {
        let path = self.path_of(raw)?;
        if Self::is_registry(&path) {
            return Ok(Entry {
                name: "registry.bin".to_owned(),
                is_dir: false,
                size: REGISTRY_SIZE as u64,
                date: 0,
                time: 0,
            });
        }
        self.card.stat(&path)?.ok_or(Fr::NoFile)
    }

    fn dir_load(&mut self, raw: Result<Vec<u8>, ()>, options: u8) -> Result<(), Fr> {
        self.dir.clear();
        let path = self.path_of(raw)?;
        self.note(format!("dir {}", path.display()));
        let mut entries = self.card.list(&path)?;
        if options & DIR_OPT_HIDESYS != 0 && path.is_root() {
            entries.retain(|entry| !entry.name.eq_ignore_ascii_case("EDN8"));
        }
        if options & DIR_OPT_SORTED != 0 {
            entries.sort_by(|a, b| {
                b.is_dir.cmp(&a.is_dir).then_with(|| {
                    a.name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase())
                })
            });
        }
        self.dir = entries;
        Ok(())
    }

    fn mkdir(&mut self, raw: Result<Vec<u8>, ()>) -> Result<(), Fr> {
        let path = self.path_of(raw)?;
        self.note(format!("mkdir {}", path.display()));
        self.card.mkdir(&path)
    }

    fn delete(&mut self, raw: Result<Vec<u8>, ()>) -> Result<(), Fr> {
        let path = self.path_of(raw)?;
        self.note(format!("delete {}", path.display()));
        if Self::is_registry(&path) {
            return Err(Fr::Denied);
        }
        if self
            .file
            .as_ref()
            .is_some_and(|file| file.path.key() == path.key())
        {
            self.file = None;
        }
        self.card.remove(&path)
    }

    fn copy_or_move(
        &mut self,
        source: Result<Vec<u8>, ()>,
        target: Result<Vec<u8>, ()>,
        mode: u8,
        moving: bool,
    ) -> Result<(), Fr> {
        let source = self.path_of(source)?;
        let target = self.path_of(target)?;
        self.note(format!(
            "{} {} -> {}",
            if moving { "move" } else { "copy" },
            source.display(),
            target.display()
        ));
        if Self::is_registry(&target) || (moving && Self::is_registry(&source)) {
            return Err(Fr::Denied);
        }
        let entry = self.card.stat(&source)?.ok_or(Fr::NoFile)?;
        if entry.is_dir {
            return Err(Fr::Denied);
        }
        if let Some(existing) = self.card.stat(&target)? {
            if mode & FA_CREATE_ALWAYS == 0 || existing.is_dir {
                return Err(Fr::Exist);
            }
            if moving {
                self.card.remove(&target)?;
            }
        }
        if moving {
            return self.card.rename(&source, &target);
        }
        if entry.size > self.card.free() {
            return Err(Fr::Denied);
        }
        self.card.create(&target, true)?;
        let mut offset = 0;
        let mut buffer = vec![0u8; 4096];
        while offset < entry.size {
            let got = self.card.read(&source, offset, &mut buffer)?;
            if got == 0 {
                break;
            }
            self.card.write(&target, offset, &buffer[..got])?;
            offset += got as u64;
        }
        Ok(())
    }

    fn file_crc(&mut self, length: u32, crc: u32) -> Result<u32, Fr> {
        let file = self.file.as_mut().ok_or(Fr::InvalidObject)?;
        let mut buffer = vec![0u8; usize::try_from(length.min(MAX_MEM_TRANSFER)).unwrap_or(0)];
        let got = match &file.virtual_data {
            Some(data) => {
                let start = usize::try_from(file.position)
                    .unwrap_or(usize::MAX)
                    .min(data.len());
                let count = buffer.len().min(data.len() - start);
                buffer[..count].copy_from_slice(&data[start..start + count]);
                count
            }
            None => self.card.read(&file.path, file.position, &mut buffer)?,
        };
        file.position += got as u64;
        Ok(crc32_update(crc, &buffer[..got]))
    }

    fn run_deferred(&mut self, work: Deferred, memory: &mut dyn CartMemory) {
        match work {
            Deferred::MemOut { address, length } => {
                self.job = Some(Job::MemOut {
                    address,
                    remaining: length,
                });
            }
            Deferred::MemIn { address, data } => self.write_memory(address, &data, memory),
            Deferred::MemSet {
                address,
                length,
                value,
            } => {
                for offset in 0..length {
                    self.write_byte(address.wrapping_add(offset), value, memory);
                }
            }
            Deferred::MemTest {
                address,
                length,
                value,
            } => {
                // The test's reply is not published: 0 when every byte holds `value`, else 1.
                let all = (0..length)
                    .all(|offset| self.read_byte(address.wrapping_add(offset), memory) == value);
                self.push(&[u8::from(!all)]);
            }
            Deferred::MemCrc {
                address,
                length,
                crc,
            } => {
                let data: Vec<u8> = (0..length)
                    .map(|offset| self.read_byte(address.wrapping_add(offset), memory))
                    .collect();
                let value = crc32_update(crc, &data);
                self.push(&value.to_le_bytes());
            }
            Deferred::FileRead { length } => {
                if memory.takes_file_stream() {
                    let position = self.file.as_ref().map_or(0, |file| file.position);
                    let data = self.read_open_file(length);
                    self.note(format!("file read of {length} bytes taken by the mapper"));
                    memory.file_stream(position, &data);
                } else {
                    self.push(&[0]);
                    self.job = Some(Job::FileOut {
                        remaining: u64::from(length),
                    });
                }
            }
            Deferred::FileToMem { address, length } => {
                let result = self.file_to_memory(address, length, memory);
                self.push_status(result);
            }
            Deferred::MemToFile { address, length } => {
                let data: Vec<u8> = (0..length)
                    .map(|offset| self.read_byte(address.wrapping_add(offset), memory))
                    .collect();
                let result = match self.file.as_ref() {
                    Some(file) if file.write => self.write_open_file(&data),
                    Some(_) => Err(Fr::Denied),
                    None => Err(Fr::InvalidObject),
                };
                self.push_status(result);
            }
        }
    }

    /// `length` bytes of the open file from its position, zeros past its end, the position moved.
    fn read_open_file(&mut self, length: u32) -> Vec<u8> {
        let mut buffer = vec![0u8; usize::try_from(length).unwrap_or(0).min(MAX_INBOX)];
        if let Some(file) = self.file.as_mut() {
            let got = match &file.virtual_data {
                Some(data) => {
                    let start = usize::try_from(file.position).unwrap_or(usize::MAX).min(data.len());
                    let count = buffer.len().min(data.len() - start);
                    buffer[..count].copy_from_slice(&data[start..start + count]);
                    count
                }
                None => self.card.read(&file.path, file.position, &mut buffer).unwrap_or(0),
            };
            file.position += got as u64;
        }
        buffer
    }

    fn file_to_memory(
        &mut self,
        address: u32,
        length: u32,
        memory: &mut dyn CartMemory,
    ) -> Result<(), Fr> {
        let file = self.file.as_mut().ok_or(Fr::InvalidObject)?;
        if !file.read {
            return Err(Fr::Denied);
        }
        let mut buffer = vec![0u8; usize::try_from(length).unwrap_or(0)];
        let got = match &file.virtual_data {
            Some(data) => {
                let start = usize::try_from(file.position)
                    .unwrap_or(usize::MAX)
                    .min(data.len());
                let count = buffer.len().min(data.len() - start);
                buffer[..count].copy_from_slice(&data[start..start + count]);
                count
            }
            None => self.card.read(&file.path, file.position, &mut buffer)?,
        };
        file.position += got as u64;
        self.note(format!("file to memory {address:#X} +{got:#X}"));
        self.write_memory(address, &buffer[..got], memory);
        Ok(())
    }

    fn read_byte(&self, address: u32, memory: &mut dyn CartMemory) -> u8 {
        if address >= ADDR_CFG {
            let offset = (address - ADDR_CFG) as usize;
            return self.config.get(offset).copied().unwrap_or(0xFF);
        }
        memory.pi_read(address)
    }

    fn write_byte(&mut self, address: u32, value: u8, memory: &mut dyn CartMemory) {
        if address >= ADDR_CFG {
            if let Some(byte) = self.config.get_mut((address - ADDR_CFG) as usize) {
                *byte = value;
            }
            return;
        }
        memory.pi_write(address, value);
    }

    fn write_memory(&mut self, address: u32, data: &[u8], memory: &mut dyn CartMemory) {
        let mut refused = false;
        for (offset, &value) in data.iter().enumerate() {
            let at = address.wrapping_add(u32::try_from(offset).unwrap_or(0));
            if at >= ADDR_CFG {
                self.write_byte(at, value, memory);
            } else if !memory.pi_write(at, value) {
                refused = true;
            }
        }
        if refused {
            self.note(format!("memory write at {address:#X} partly refused"));
        }
    }

    /// Seconds since 1970 the clock shows now.
    fn now(&self, cycles: i64) -> u64 {
        let elapsed = u64::try_from(cycles.max(0)).unwrap_or(0) / CPU_HZ;
        let now = i64::try_from(self.clock_base + elapsed).unwrap_or(i64::MAX);
        u64::try_from(now.saturating_add(self.clock_shift).max(0)).unwrap_or(0)
    }

    /// `RtcTime`: year since 2000, month, day, hour, minute, second, each in BCD (the
    /// encoding is not published; BCD is what the cart's RTC chip keeps, a lead).
    fn rtc(&self, cycles: i64) -> [u8; 6] {
        let (year, month, day, hour, minute, second) = sd::civil(self.now(cycles));
        let bcd = |value: u64| u8::try_from(((value / 10 % 10) << 4) | (value % 10)).unwrap_or(0);
        [
            bcd(year.saturating_sub(2000)),
            bcd(month),
            bcd(day),
            bcd(hour),
            bcd(minute),
            bcd(second),
        ]
    }

    fn set_rtc(&mut self, time: [u8; 6], cycles: i64) {
        let value = |bcd: u8| u64::from(bcd >> 4) * 10 + u64::from(bcd & 0x0F);
        let year = 2000 + value(time[0]);
        let wanted = days_from_civil(year, value(time[1]).max(1), value(time[2]).max(1)) * 86_400
            + value(time[3]) * 3600
            + value(time[4]) * 60
            + value(time[5]);
        let now = self.now(cycles);
        self.clock_shift += i64::try_from(wanted).unwrap_or(0) - i64::try_from(now).unwrap_or(0);
    }

    /// `SysInfoIO`, 64 bytes; the serials and counters are zeros.
    fn sys_info() -> Vec<u8> {
        let mut info = vec![0u8; 64];
        // `sw_ver`, after fla_id[8], cpu_id[12], four u32s, asm_date and asm_time.
        info[40..42].copy_from_slice(&OS_VERSION.to_le_bytes());
        // `hv_ver`, `boot_ver`.
        info[42..44].copy_from_slice(&0x0001u16.to_le_bytes());
        info[44..46].copy_from_slice(&0x0001u16.to_le_bytes());
        // `cart_form` 0, a NES cart; `disk_status` 0, the card ready.
        info
    }
}

/// `FileInfo` as `ed_rx_file_info` reads it: size, date, time, attributes, then the name
/// prefixed by its length and cut at `max_name`.
fn file_info(reply: &mut Vec<u8>, entry: &Entry, max_name: usize) {
    reply.extend(u32::try_from(entry.size).unwrap_or(u32::MAX).to_le_bytes());
    reply.extend(entry.date.to_le_bytes());
    reply.extend(entry.time.to_le_bytes());
    reply.push(if entry.is_dir { AT_DIR } else { AT_ARC });
    let name = &entry.name.as_bytes()[..entry.name.len().min(max_name)];
    reply.extend(u16::try_from(name.len()).unwrap_or(0).to_le_bytes());
    reply.extend(name);
}

fn file_size(file: &OpenFile, card: &mut dyn SdBackend) -> u64 {
    match &file.virtual_data {
        Some(data) => data.len() as u64,
        None => card
            .stat(&file.path)
            .ok()
            .flatten()
            .map_or(0, |entry| entry.size),
    }
}

/// zlib's CRC-32 carried on from `crc` (0 for a new one).
fn crc32_update(crc: u32, data: &[u8]) -> u32 {
    let mut value = !crc;
    for &byte in data {
        value ^= u32::from(byte);
        for _ in 0..8 {
            value = if value & 1 != 0 {
                (value >> 1) ^ 0xEDB8_8320
            } else {
                value >> 1
            };
        }
    }
    !value
}

/// Days from 1970-01-01 to `year-month-day` (Howard Hinnant's `days_from_civil`).
fn days_from_civil(year: u64, month: u64, day: u64) -> u64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year / 400;
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe).saturating_sub(719_468)
}

#[cfg(test)]
mod tests;
