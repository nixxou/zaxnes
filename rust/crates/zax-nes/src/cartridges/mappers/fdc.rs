//! A PC floppy-disk controller of the 82077 family, as the Chinese home computers built on the
//! Famicom carry one (lot SB2000): Subor's SB-2000, and later Bung's Doctor PC Jr.
//!
//! NintendulatorNRS 2026-11-06 (`src-mappers/src/Hardware/simplefdc.cpp`, GPL-2, read, not
//! copied) is the reference. Its model, followed here:
//!
//! * the registers at offsets 0-7: SRA (D7 the IRQ), DOR (D0-D1 the drive, D2 not-reset, D4-D7
//!   the motors), D3 the IRQ again, MSR (D7 ready, D6 direction to the CPU, D5 no DMA, D4
//!   busy), the data register, the disk-change line (D7, cleared by the read), the data rate;
//! * a command phase collecting a command's bytes, an execution phase moving one byte a CPU
//!   cycle at most (none while the CPU has not taken the last), a result phase;
//! * Read Data, Write Data, Format Track, Read ID, Seek, Recalibrate, Sense Interrupt Status,
//!   Specify, Sense Drive Status, Configure; the others are invalid;
//! * raw sector images of 160 KiB to 2.88 MiB, 512-byte sectors, the data rate checked against
//!   the disk's; drive polling every 394 cycles until Configure turns it off.
//!
//! The DMA is not wired on the SB-2000 (`useDMA` stays off unless Specify asks); the transfers
//! there are programmed I/O. The BBK computers wire it ([`Fdc::with_dma`], NES20DB step 8): a
//! byte of a transfer waits for `receive_from_dma`/`send_to_dma` instead of the data register,
//! the terminal count ends the command, a drive mask and a reset pin come with it.
use crate::state::{InvalidState, StateReader, StateWriter};

const DOR_SELECT: u8 = 0x03;
const DOR_NOT_RESET: u8 = 0x04;
const MSR_READY: u8 = 0x80;
const MSR_DIRECTION: u8 = 0x40;
const MSR_NO_DMA: u8 = 0x20;
const MSR_BUSY: u8 = 0x10;
const ST0_ABNORMAL: u8 = 0x40;
const ST0_INVALID: u8 = 0x80;
const ST0_POLLING: u8 = 0xC0;
const ST0_SEEK_END: u8 = 0x20;
const ST1_END_OF_TRACK: u8 = 0x80;
const ST1_NO_DATA: u8 = 0x04;
const ST1_NOT_WRITABLE: u8 = 0x02;
const ST1_MISSING_MARK: u8 = 0x01;
const ST2_WRONG_CYLINDER: u8 = 0x10;
const SRA_IRQ: u8 = 0x80;
const CONFIG_NO_POLL: u8 = 0x10;
const MULTI_TRACK: u8 = 0x80;
const DATA_RATES: [u16; 4] = [500, 300, 250, 1000];
const SECTOR: usize = 512;

/// A disk in a drive: its bytes and geometry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloppyDisk {
    bytes: Vec<u8>,
    cylinders: u8,
    sides: u8,
    sectors: u8,
    rate: u16,
    write_protected: bool,
    modified: bool,
}

/// The size of a DiskDupe image's header (`.ddi`, the collection's Doctor PC Jr. DOS disk).
const DDI_HEADER: usize = 0x2400;

/// A raw sector image of `bytes`: a DiskDupe image (`IM` and a 9 KiB header, then the disk's
/// sectors in order, the empty tracks at the end left out) comes back with its sectors only,
/// padded to the size its boot sector gives; any other file as it is. NES20DB lot 10c: the
/// collection's DOS disk decodes to the 1.44 MB disk whose files match its unpacked copy.
#[must_use]
pub fn raw_floppy_image(bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() <= DDI_HEADER + SECTOR || !bytes.starts_with(b"IM\0\0") {
        return bytes;
    }
    let sectors = &bytes[DDI_HEADER..];
    let total = usize::from(u16::from_le_bytes([sectors[19], sectors[20]]));
    let sector_size = usize::from(u16::from_le_bytes([sectors[11], sectors[12]]));
    let size = total * sector_size;
    if sector_size != SECTOR || size < sectors.len() || size > 2880 * 1024 {
        return bytes;
    }
    let mut image = sectors.to_vec();
    image.resize(size, 0);
    image
}

impl FloppyDisk {
    /// A raw sector image; `None` for a size no PC disk has.
    #[must_use]
    pub fn new(bytes: Vec<u8>, write_protected: bool) -> Option<Self> {
        let (cylinders, sides, sectors, rate) = match bytes.len() / 1024 {
            160 => (40, 1, 8, 250),
            180 => (40, 1, 9, 250),
            320 => (40, 2, 8, 250),
            360 => (40, 2, 9, 250),
            720 => (80, 2, 9, 250),
            1200 => (80, 2, 15, 500),
            1440 => (80, 2, 18, 500),
            2880 => (80, 2, 36, 1000),
            _ => return None,
        };
        (bytes.len() % 1024 == 0).then_some(Self {
            bytes,
            cylinders,
            sides,
            sectors,
            rate,
            write_protected,
            modified: false,
        })
    }

    /// The image's bytes, as the machine left them.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Whether the machine wrote to the disk since it was inserted or saved.
    #[must_use]
    pub const fn modified(&self) -> bool {
        self.modified
    }

    /// The disk was saved: its writes are no longer pending.
    pub fn mark_saved(&mut self) {
        self.modified = false;
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Drive {
    disk: Option<FloppyDisk>,
    running: bool,
    cylinder: u8,
    changed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Command,
    Execute,
    Result,
}

/// The controller and its four drives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fdc {
    drives: [Drive; 4],
    selected: usize,
    dor: u8,
    msr: u8,
    st0: u8,
    st1: u8,
    st2: u8,
    sra: u8,
    config: u8,
    latch: u8,
    cylinder: u8,
    head: u8,
    sector: u8,
    sector_size: usize,
    /// Where the transfer stands in the drive's image; `None` before its first sector.
    position: Option<usize>,
    bytes_left: usize,
    rate: u16,
    use_dma: bool,
    phase: Phase,
    command: Vec<u8>,
    result: Vec<u8>,
    poll_timer: u16,
    poll_drive: usize,
    previously_ready: [bool; 4],
    /// Whether a board wires the DMA lines (BBK); the fields below are saved only then.
    dma_wired: bool,
    dma_request: bool,
    dma_terminate: bool,
    reset_pin: bool,
    /// `setDriveMask`: the drives that exist (and are ready).
    exists: [bool; 4],
}

impl Default for Fdc {
    fn default() -> Self {
        Self::new()
    }
}

impl Fdc {
    /// A controller after power-on, its drives empty.
    #[must_use]
    pub fn new() -> Self {
        let mut fdc = Self {
            drives: Default::default(),
            selected: 0,
            dor: 0,
            msr: 0,
            st0: 0,
            st1: 0,
            st2: 0,
            sra: 0,
            config: 0,
            latch: 0,
            cylinder: 0,
            head: 0,
            sector: 0,
            sector_size: SECTOR,
            position: None,
            bytes_left: 0,
            rate: DATA_RATES[0],
            use_dma: false,
            phase: Phase::Command,
            command: Vec::new(),
            result: Vec::new(),
            poll_timer: 0,
            poll_drive: 0,
            previously_ready: [false; 4],
            dma_wired: false,
            dma_request: false,
            dma_terminate: false,
            reset_pin: false,
            exists: [true; 4],
        };
        fdc.reset();
        fdc
    }

    /// A controller whose DMA lines a board wires (BBK, `mapper171.cpp`).
    #[must_use]
    pub fn with_dma() -> Self {
        Self {
            dma_wired: true,
            ..Self::new()
        }
    }

    /// `haveDMARequest`.
    #[must_use]
    pub const fn dma_request(&self) -> bool {
        self.dma_request
    }

    /// `setTerminalCount`.
    pub fn set_terminal_count(&mut self) {
        self.dma_terminate = true;
    }

    /// `sendToDMA`: a byte for a write transfer.
    pub fn send_to_dma(&mut self, value: u8) {
        self.latch = value;
        self.dma_request = false;
    }

    /// `receiveFromDMA`: the byte a read transfer holds.
    pub fn receive_from_dma(&mut self) -> u8 {
        self.dma_request = false;
        self.latch
    }

    /// `setDriveMask`: which drives exist (D0 drive A...).
    pub fn set_drive_mask(&mut self, mask: u8) {
        for (index, exists) in self.exists.iter_mut().enumerate() {
            *exists = mask & (1 << index) != 0;
        }
    }

    /// `setResetPin`: a rise resets the controller, which then waits while the pin is high.
    pub fn set_reset_pin(&mut self, pin: bool) {
        if !self.reset_pin && pin {
            self.reset();
        }
        self.reset_pin = pin;
    }

    /// The reset the DOR's D2 or the board's pin applies: the phases and the status, not the
    /// position on the disk (Subor's BIOS resets between sectors).
    pub fn reset(&mut self) {
        self.phase = Phase::Command;
        self.msr = MSR_READY;
        self.sra = 0;
        self.st0 = 0;
        self.st1 = 0;
        self.st2 = 0;
        self.bytes_left = 0;
        self.position = None;
        self.command.clear();
        self.result.clear();
        self.poll_timer = 0;
        self.poll_drive = 0;
        self.previously_ready = [false; 4];
        self.dma_request = false;
        self.dma_terminate = false;
    }

    /// Puts `disk` in `drive` (0-3); the disk already there comes out first, and is returned.
    pub fn insert(&mut self, drive: usize, disk: FloppyDisk) -> Option<FloppyDisk> {
        let old = self.eject(drive);
        self.drives[drive & 3].disk = Some(disk);
        old
    }

    /// Takes the disk out of `drive`, raising the disk-change line.
    pub fn eject(&mut self, drive: usize) -> Option<FloppyDisk> {
        let slot = &mut self.drives[drive & 3];
        let old = slot.disk.take();
        if old.is_some() {
            slot.changed = true;
        }
        old
    }

    /// The disk in `drive`.
    #[must_use]
    pub fn disk(&self, drive: usize) -> Option<&FloppyDisk> {
        self.drives[drive & 3].disk.as_ref()
    }

    /// The disk in `drive`, to mark it saved.
    pub fn disk_mut(&mut self, drive: usize) -> Option<&mut FloppyDisk> {
        self.drives[drive & 3].disk.as_mut()
    }

    /// Whether the controller asks for an interrupt.
    #[must_use]
    pub const fn irq(&self) -> bool {
        self.sra & SRA_IRQ != 0
    }

    /// One CPU cycle.
    pub fn cycle(&mut self) {
        if self.dor & DOR_NOT_RESET == 0 || self.reset_pin {
            return;
        }
        match self.phase {
            Phase::Command => self.command_phase(),
            Phase::Execute => self.execute(),
            Phase::Result => self.result_phase(),
        }
    }

    fn command_length(number: u8) -> usize {
        match number & 0x1F {
            0x03 | 0x0F => 3,
            0x04 | 0x07 | 0x0A | 0x12 => 2,
            0x05 | 0x06 | 0x02 | 0x09 | 0x0C | 0x11 | 0x16 | 0x19 | 0x1D => 9,
            0x0D => 6,
            0x13 => 4,
            _ => 1,
        }
    }

    fn command_phase(&mut self) {
        self.poll_drives();
        if self.msr & MSR_READY != 0 {
            return;
        }
        self.msr |= MSR_BUSY;
        self.command.push(self.latch);
        if self.command.len() == Self::command_length(self.command[0]) {
            self.phase = Phase::Execute;
            self.position = None;
            self.bytes_left = 0;
            if self.command[0] & 0x1F != 0x08 {
                self.st0 = self.command.get(1).copied().unwrap_or(0) & 7;
                self.st1 = 0;
                self.st2 = 0;
            }
        } else {
            self.msr |= MSR_READY;
        }
    }

    fn result_phase(&mut self) {
        if self.msr & MSR_READY != 0 {
            return;
        }
        if self.result.is_empty() {
            self.msr &= !(MSR_DIRECTION | MSR_BUSY);
            self.command.clear();
            self.phase = Phase::Command;
            self.dma_request = false;
        } else {
            self.msr |= MSR_DIRECTION;
            self.latch = self.result.remove(0);
        }
        self.msr |= MSR_READY;
    }

    fn end(&mut self, irq: bool, result: &[u8]) {
        self.result.clear();
        self.result.extend_from_slice(result);
        self.phase = Phase::Result;
        if irq {
            self.sra |= SRA_IRQ;
        }
        self.msr &= !MSR_NO_DMA;
    }

    fn end_transfer(&mut self) {
        let size = self.command.get(5).copied().unwrap_or(2);
        let result = [
            self.st0,
            self.st1,
            self.st2,
            self.cylinder,
            self.head,
            self.sector,
            size,
        ];
        self.end(true, &result);
    }

    fn execute(&mut self) {
        match self.command[0] & 0x1F {
            0x03 => {
                self.use_dma = self.command[2] & 1 == 0;
                self.end(false, &[]);
            }
            0x04 => {
                let drive = &self.drives[self.selected];
                let status = (self.dor & DOR_SELECT)
                    | (self.head << 2)
                    | if drive.cylinder == 0 { 0x10 } else { 0 }
                    | if drive.disk.as_ref().is_some_and(|d| d.write_protected) {
                        0x40
                    } else {
                        0
                    }
                    | if drive.disk.is_some() { 0x20 } else { 0 }
                    | 0x28;
                self.end(false, &[status]);
            }
            0x05 => self.write_data(),
            0x06 => self.read_data(),
            0x07 | 0x0F => {
                let target = if self.command[0] & 0x1F == 0x0F {
                    self.command[2]
                } else {
                    0
                };
                let drive = &mut self.drives[self.selected];
                if drive.cylinder != target {
                    drive.changed = false;
                }
                drive.cylinder = target;
                self.st0 |= ST0_SEEK_END;
                if !self.exists[self.selected] {
                    self.st0 |= ST0_ABNORMAL;
                }
                self.end(true, &[]);
            }
            0x08 => {
                self.sra &= !SRA_IRQ;
                let result = [self.st0, self.drives[self.selected].cylinder];
                self.end(false, &result);
            }
            0x0A => self.read_id(),
            0x0D => self.format_track(),
            0x13 => {
                self.config = self.command[2];
                self.end(false, &[]);
            }
            _ => {
                self.st0 |= ST0_INVALID;
                let result = [self.st0];
                self.end(false, &result);
            }
        }
    }

    /// Whether the selected drive can transfer: a disk, the head inside it, the motor on, the
    /// right data rate.
    fn drive_ready(&self) -> bool {
        let drive = &self.drives[self.selected];
        drive.disk.as_ref().is_some_and(|disk| {
            self.cylinder < disk.cylinders
                && self.head < disk.sides
                && drive.running
                && self.rate == disk.rate
        })
    }

    /// Moves to the next sector of a transfer (`nextSector`); false when the command ended.
    fn next_sector(&mut self) -> bool {
        if self.position.is_none() {
            self.cylinder = self.command[2];
            self.head = self.command[3];
            self.sector = self.command[4];
            self.sector_size = (128usize << self.command[5].min(6)).min(8192);
        } else if self.sector == self.command[6] {
            if self.command[0] & MULTI_TRACK != 0 && self.head == 0 {
                self.head = 1;
                self.command[3] ^= 1;
                self.sector = 1;
            } else if self.use_dma && self.dma_terminate {
                self.cylinder = self.cylinder.wrapping_add(1);
                self.head ^= 1;
                self.sector = 1;
            } else {
                self.st0 |= ST0_ABNORMAL;
                self.st1 |= ST1_END_OF_TRACK;
                self.end_transfer();
                return false;
            }
        } else {
            self.sector = self.sector.wrapping_add(1);
        }
        if self.use_dma && self.dma_terminate {
            self.end_transfer();
            self.dma_terminate = false;
            return false;
        }
        let drive_cylinder = self.drives[self.selected].cylinder;
        let sectors = self.drives[self.selected]
            .disk
            .as_ref()
            .map_or(0, |disk| disk.sectors);
        if !self.drive_ready() {
            self.st1 |= ST1_MISSING_MARK;
            self.st0 |= ST0_ABNORMAL;
        } else if self.cylinder != drive_cylinder {
            self.st1 |= ST1_NO_DATA;
            self.st2 |= ST2_WRONG_CYLINDER;
            self.st0 |= ST0_ABNORMAL;
        } else if self.sector < 1 || self.sector > sectors || self.sector_size != SECTOR {
            self.st1 |= ST1_NO_DATA;
            self.st0 |= ST0_ABNORMAL;
        }
        if self.st0 & ST0_ABNORMAL != 0 {
            self.end_transfer();
            return false;
        }
        let sides = self.drives[self.selected]
            .disk
            .as_ref()
            .map_or(1, |disk| disk.sides);
        let lba = (usize::from(self.cylinder) * usize::from(sides) + usize::from(self.head))
            * usize::from(sectors)
            + usize::from(self.sector)
            - 1;
        self.position = Some(lba * SECTOR);
        self.bytes_left = SECTOR;
        true
    }

    fn byte_ready_for_cpu(&mut self, to_cpu: bool) {
        // Specify's DMA mode counts only where a board wires the lines: the SB-2000 and the
        // Yuxing computers keep their programmed I/O whatever their BIOS asks.
        if self.dma_wired && self.use_dma {
            self.dma_request = true;
        } else {
            self.pio_ready(to_cpu);
        }
    }

    /// A byte for the CPU, or from it, through the data register (Format Track's IDs always).
    fn pio_ready(&mut self, to_cpu: bool) {
        self.msr |= MSR_READY | MSR_NO_DMA;
        if to_cpu {
            self.msr |= MSR_DIRECTION;
        } else {
            self.msr &= !MSR_DIRECTION;
        }
        self.sra |= SRA_IRQ;
    }

    fn read_data(&mut self) {
        if self.msr & MSR_READY != 0 || self.dma_request {
            return;
        }
        if self.bytes_left == 0 && !self.next_sector() {
            return;
        }
        if self.bytes_left != 0 {
            let at = self.position.unwrap_or(0);
            self.latch = self.drives[self.selected]
                .disk
                .as_ref()
                .and_then(|disk| disk.bytes.get(at).copied())
                .unwrap_or(0);
            self.position = Some(at + 1);
            self.bytes_left -= 1;
            self.byte_ready_for_cpu(true);
        }
    }

    fn write_data(&mut self) {
        if self.drives[self.selected]
            .disk
            .as_ref()
            .is_some_and(|disk| disk.write_protected)
        {
            self.st0 |= ST0_ABNORMAL;
            self.st1 |= ST1_NOT_WRITABLE;
            self.end_transfer();
            return;
        }
        if self.msr & MSR_READY != 0 || self.dma_request {
            return;
        }
        if self.bytes_left == 0 {
            if !self.next_sector() {
                return;
            }
        } else {
            let at = self.position.unwrap_or(0);
            let latch = self.latch;
            if let Some(disk) = self.drives[self.selected].disk.as_mut() {
                if let Some(byte) = disk.bytes.get_mut(at) {
                    *byte = latch;
                    disk.modified = true;
                }
            }
            self.position = Some(at + 1);
            self.bytes_left -= 1;
        }
        if self.bytes_left != 0 {
            self.byte_ready_for_cpu(false);
        }
    }

    fn format_track(&mut self) {
        if self.drives[self.selected]
            .disk
            .as_ref()
            .is_some_and(|disk| disk.write_protected)
        {
            self.st0 |= ST0_ABNORMAL;
            self.st1 |= ST1_NOT_WRITABLE;
            self.end_transfer();
            return;
        }
        if self.msr & MSR_READY != 0 {
            return;
        }
        if self.bytes_left == 0 {
            if self.position.is_none() {
                self.cylinder = self.drives[self.selected].cylinder;
                self.head = self.command[1] >> 2;
                self.sector = 1;
            } else {
                self.sector = self.sector.wrapping_add(1);
                if self.sector > self.command[3] {
                    self.end_transfer();
                    return;
                }
            }
            let (sides, sectors) = self.drives[self.selected]
                .disk
                .as_ref()
                .map_or((1, 0), |disk| (disk.sides, disk.sectors));
            let lba = (usize::from(self.cylinder) * usize::from(sides) + usize::from(self.head))
                * usize::from(sectors)
                + usize::from(self.sector)
                - 1;
            self.position = Some(lba * SECTOR);
            self.bytes_left = SECTOR;
        } else {
            let at = self.position.unwrap_or(0);
            let fill = self.command[5];
            if let Some(disk) = self.drives[self.selected].disk.as_mut() {
                if let Some(byte) = disk.bytes.get_mut(at) {
                    *byte = fill;
                    disk.modified = true;
                }
            }
            self.position = Some(at + 1);
            self.bytes_left -= 1;
        }
        // The sector's ID is asked for while its first four bytes are filled.
        if self.bytes_left > SECTOR - 4 {
            self.pio_ready(false);
        }
    }

    fn read_id(&mut self) {
        if self.drive_ready() {
            self.cylinder = self.drives[self.selected].cylinder;
            self.head = self.command[1] >> 2;
            self.sector_size = SECTOR;
            let sectors = self.drives[self.selected]
                .disk
                .as_ref()
                .map_or(0, |disk| disk.sectors);
            if self.sector == 0 || self.sector >= sectors {
                self.sector = 1;
            }
        } else {
            self.st1 |= ST1_MISSING_MARK;
            self.st0 |= ST0_ABNORMAL;
        }
        self.end_transfer();
    }

    fn poll_drives(&mut self) {
        if self.config & CONFIG_NO_POLL != 0 {
            return;
        }
        if self.poll_timer != 0 {
            self.poll_timer -= 1;
            return;
        }
        self.poll_timer = 394;
        // A drive's change of readiness is reported once (every drive is ready unless a board's
        // mask says it does not exist).
        if self.previously_ready[self.poll_drive] != self.exists[self.poll_drive] {
            self.previously_ready[self.poll_drive] = self.exists[self.poll_drive];
            #[allow(clippy::cast_possible_truncation)] // 0-3.
            let drive = self.poll_drive as u8;
            self.st0 = (self.st0 & !ST0_SEEK_END) | ST0_POLLING | drive;
            self.sra |= SRA_IRQ;
        }
        self.poll_drive = (self.poll_drive + 1) & 3;
    }

    /// A CPU read of register `offset` (0-7).
    pub fn read(&mut self, offset: u16) -> u8 {
        match offset & 7 {
            0 => self.sra,
            2 => self.dor,
            3 => {
                if self.sra & SRA_IRQ != 0 {
                    0x40
                } else {
                    0
                }
            }
            4 => self.msr,
            5 => {
                if self.msr & MSR_READY != 0 && self.msr & MSR_DIRECTION != 0 {
                    self.msr &= !MSR_READY;
                    self.sra &= !SRA_IRQ;
                    self.latch
                } else {
                    0xFF
                }
            }
            7 => {
                let drive = &mut self.drives[self.selected];
                let changed = drive.changed;
                drive.changed = false;
                if changed {
                    0x80
                } else {
                    0
                }
            }
            _ => 0xFF,
        }
    }

    /// A read without its side effects.
    #[must_use]
    pub fn peek(&self, offset: u16) -> u8 {
        match offset & 7 {
            0 => self.sra,
            2 => self.dor,
            4 => self.msr,
            5 if self.msr & MSR_READY != 0 && self.msr & MSR_DIRECTION != 0 => self.latch,
            _ => 0xFF,
        }
    }

    /// A CPU write of register `offset` (0-7).
    pub fn write(&mut self, offset: u16, value: u8) {
        match offset & 7 {
            2 => {
                if self.dor & DOR_NOT_RESET != 0 && value & DOR_NOT_RESET == 0 {
                    self.reset();
                }
                self.dor = value;
                self.selected = usize::from(value & DOR_SELECT);
                for (index, drive) in self.drives.iter_mut().enumerate() {
                    drive.running = value & (0x10 << index) != 0 && self.exists[index];
                }
            }
            3 => self.sra &= !SRA_IRQ,
            5 => {
                if self.msr & MSR_READY != 0 && self.msr & MSR_DIRECTION == 0 {
                    self.msr &= !MSR_READY;
                    self.sra &= !SRA_IRQ;
                    self.latch = value;
                }
            }
            7 => self.rate = DATA_RATES[usize::from(value & 3)],
            _ => {}
        }
    }

    /// The controller's state, not the disks (they are the host's, like a cartridge's save).
    pub fn save(&self, writer: &mut StateWriter) {
        for drive in &self.drives {
            writer.write_bool(drive.running);
            writer.write_u8(drive.cylinder);
            writer.write_bool(drive.changed);
        }
        #[allow(clippy::cast_possible_truncation)] // 0-3.
        writer.write_u8(self.selected as u8);
        for byte in [
            self.dor,
            self.msr,
            self.st0,
            self.st1,
            self.st2,
            self.sra,
            self.config,
            self.latch,
            self.cylinder,
            self.head,
            self.sector,
        ] {
            writer.write_u8(byte);
        }
        writer.write_usize(self.sector_size);
        writer.write_i64(
            self.position
                .map_or(-1, |at| i64::try_from(at).unwrap_or(-1)),
        );
        writer.write_usize(self.bytes_left);
        writer.write_u16(self.rate);
        writer.write_bool(self.use_dma);
        writer.write_u8(match self.phase {
            Phase::Command => 0,
            Phase::Execute => 1,
            Phase::Result => 2,
        });
        writer.write_blob(&self.command);
        writer.write_blob(&self.result);
        writer.write_u16(self.poll_timer);
        #[allow(clippy::cast_possible_truncation)] // 0-3.
        writer.write_u8(self.poll_drive as u8);
        for ready in self.previously_ready {
            writer.write_bool(ready);
        }
        if self.dma_wired {
            for flag in [self.dma_request, self.dma_terminate, self.reset_pin] {
                writer.write_bool(flag);
            }
            for exists in self.exists {
                writer.write_bool(exists);
            }
        }
    }

    /// Reads what [`Self::save`] wrote.
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated or corrupt.
    pub fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        for drive in &mut self.drives {
            drive.running = reader.read_bool()?;
            drive.cylinder = reader.read_u8()?;
            drive.changed = reader.read_bool()?;
        }
        self.selected = usize::from(reader.read_u8()? & 3);
        for byte in [
            &mut self.dor,
            &mut self.msr,
            &mut self.st0,
            &mut self.st1,
            &mut self.st2,
            &mut self.sra,
            &mut self.config,
            &mut self.latch,
            &mut self.cylinder,
            &mut self.head,
            &mut self.sector,
        ] {
            *byte = reader.read_u8()?;
        }
        self.sector_size = reader.read_usize()?;
        let position = reader.read_i64()?;
        self.position = usize::try_from(position).ok();
        self.bytes_left = reader.read_usize()?.min(SECTOR);
        self.rate = reader.read_u16()?;
        self.use_dma = reader.read_bool()?;
        self.phase = match reader.read_u8()? {
            0 => Phase::Command,
            1 => Phase::Execute,
            2 => Phase::Result,
            other => {
                return Err(InvalidState::corrupt(format!(
                    "Corrupt savestate: floppy controller phase {other}."
                )))
            }
        };
        let count = reader.read_usize()?;
        self.command = reader.read_raw(count.min(16))?.to_vec();
        let count = reader.read_usize()?;
        self.result = reader.read_raw(count.min(16))?.to_vec();
        self.poll_timer = reader.read_u16()?;
        self.poll_drive = usize::from(reader.read_u8()? & 3);
        for ready in &mut self.previously_ready {
            *ready = reader.read_bool()?;
        }
        if self.dma_wired {
            self.dma_request = reader.read_bool()?;
            self.dma_terminate = reader.read_bool()?;
            self.reset_pin = reader.read_bool()?;
            for exists in &mut self.exists {
                *exists = reader.read_bool()?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_diskdupe_image_is_its_sectors_padded_to_the_boot_sector_size() {
        let mut image = vec![0u8; DDI_HEADER];
        image[..2].copy_from_slice(b"IM");
        let mut boot = vec![0u8; 18 * 512];
        boot[11..13].copy_from_slice(&512u16.to_le_bytes());
        boot[19..21].copy_from_slice(&2880u16.to_le_bytes());
        boot[510] = 0x55;
        image.extend_from_slice(&boot);
        let raw = raw_floppy_image(image);
        assert_eq!(raw.len(), 1_474_560);
        assert_eq!(raw[510], 0x55);
        assert!(FloppyDisk::new(raw, false).is_some());
        // A raw image is left as it is.
        assert_eq!(raw_floppy_image(vec![1; 737_280]).len(), 737_280);
    }
    use super::*;

    fn run(fdc: &mut Fdc, cycles: u32) {
        for _ in 0..cycles {
            fdc.cycle();
        }
    }

    fn send(fdc: &mut Fdc, bytes: &[u8]) {
        for &byte in bytes {
            run(fdc, 2);
            assert_ne!(0, fdc.read(4) & MSR_READY, "the controller takes a byte");
            fdc.write(5, byte);
            run(fdc, 2);
        }
    }

    #[test]
    fn a_sector_reads_back_with_its_result() {
        let mut image = vec![0u8; 1440 * 1024];
        // Cylinder 1, head 0, sector 3: LBA (1 * 2 + 0) * 18 + 2.
        let lba = 2 * 18 + 2;
        image[lba * SECTOR] = 0xAB;
        image[lba * SECTOR + 511] = 0xCD;
        let mut fdc = Fdc::new();
        fdc.insert(0, FloppyDisk::new(image, false).unwrap());
        fdc.write(2, 0x1C); // drive 0, out of reset, motor A
        fdc.write(7, 0); // 500 kbit/s
        send(&mut fdc, &[0x13, 0, 0x10, 0]); // Configure: no polling
        send(&mut fdc, &[0x0F, 0, 1]); // Seek to cylinder 1
        run(&mut fdc, 4);
        assert!(fdc.irq());
        send(&mut fdc, &[0x08]);
        run(&mut fdc, 4);
        let _ = (fdc.read(5), {
            run(&mut fdc, 2);
            fdc.read(5)
        });
        run(&mut fdc, 4);
        send(&mut fdc, &[0x06, 0, 1, 0, 3, 2, 3, 0x1B, 0xFF]); // Read sector 3 only
        let mut data = Vec::new();
        for _ in 0..512 {
            run(&mut fdc, 2);
            assert_eq!(
                MSR_READY | MSR_DIRECTION,
                fdc.read(4) & (MSR_READY | MSR_DIRECTION)
            );
            data.push(fdc.read(5));
        }
        assert_eq!((0xAB, 0xCD), (data[0], data[511]));
        // The end of track after the last sector, then seven result bytes.
        let mut result = Vec::new();
        for _ in 0..7 {
            run(&mut fdc, 3);
            result.push(fdc.read(5));
        }
        assert_eq!(ST1_END_OF_TRACK, result[1]);
        assert_eq!((1, 0, 3), (result[3], result[4], result[5]));
    }

    #[test]
    fn a_written_sector_marks_the_disk_modified() {
        let mut fdc = Fdc::new();
        fdc.insert(0, FloppyDisk::new(vec![0; 720 * 1024], false).unwrap());
        fdc.write(2, 0x1C);
        fdc.write(7, 2); // 250 kbit/s, the 720 KiB disk's
        send(&mut fdc, &[0x13, 0, 0x10, 0]);
        send(&mut fdc, &[0x05, 0, 0, 0, 1, 2, 1, 0x1B, 0xFF]);
        for byte in 0..512u16 {
            run(&mut fdc, 2);
            #[allow(clippy::cast_possible_truncation)]
            fdc.write(5, byte as u8);
        }
        run(&mut fdc, 4);
        let disk = fdc.disk(0).unwrap();
        assert!(disk.modified());
        assert_eq!(0x7F, disk.bytes()[0x7F]);
        assert_eq!(0xFF, disk.bytes()[0xFF]);
    }
}
