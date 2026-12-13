//! Lot FNS-MODEM: the Famicom Network System's communication controller, the "CPU2" (Ricoh
//! RF5A18, a 65C02 at 2.4576 MHz running an 8 KiB internal ROM, with an Oki MSM6827L modem
//! behind it), emulated at the level of its command protocol.
//!
//! Its ROM is dumped but not published, so what is modelled is what the Famicom can see of it,
//! after the nesdev wiki ("Family Computer Network System", 2026-04-20), the forum thread
//! t=18530, Ben Boldt's annotated disassembly (labels and comments only) and the CPU2 driver of
//! ThroatyMumbo's FCNS-Messenger (MIT), which talks to a real CPU2:
//!
//! * the **mailbox**: `$40D0-$40D2` three data bytes each way (separate registers: what the
//!   Famicom writes is not what it reads), `$40D3` bits 7-5 a handshake value each way. A
//!   message is `[command][count][ignored][count bytes]`, moved three bytes at a time;
//! * the **commands** and the **modes** (0 idle, 1 dialing, 2 connected, 3 closing, 4 waiting
//!   for a call, 5 tone reception) each command is allowed in, refused with `$E1`;
//! * the **responses**, queued up to 13 like CPU2's ring: `$80`/`$82` the call's outcome,
//!   `$81` the hang-up, `$83` revision and status, `$90-$92`, `$C0` received data framed on
//!   the terminator byte `$8A` and the length cap `$8F` of the `$69` block, `$E0` line lost,
//!   `$F0` a memory read;
//! * the **line**: no audio is modelled. A dial asks the host for a connection
//!   ([`LineRequest`]), the host reports what became of it ([`LineEvent`]), and the bytes
//!   cross it at the modem's 1200 bit/s (10 bits a byte).
//!
//! Nothing here does I/O: the host drains [`FnsModem::take_requests`] and
//! [`FnsModem::take_tx`] and feeds [`FnsModem::line_event`] once a frame.

use std::collections::VecDeque;

use crate::state::{InvalidState, StateReader, StateWriter};

/// Famicom CPU cycles per byte on the line: 1 789 773 Hz / (1200 bit/s / 10 bits).
const CYCLES_PER_BYTE: u32 = 14_915;
/// CPU2's boot after its reset is released (its ROM checksum, about 40 ms), in Famicom cycles.
const BOOT_CYCLES: u32 = 70_000;
/// CPU2's response ring (`NUM_FC_TX_MSGS_QUEUED`, initialised to 13).
const RESPONSE_SLOTS: usize = 13;
/// One second of Famicom cycles, for the waits counted in seconds.
const SECOND: u32 = 1_789_773;
/// How long a connected call waits for the far end's "COM" before giving up (status `$0D`).
const COM_WAIT: u32 = 30 * SECOND;
/// How long a dial waits for the host's answer before giving up (status `$0D`).
const DIAL_WAIT: u32 = 60 * SECOND;
/// The longest command message (`$8F` = `$FC` caps the data).
const MAX_MESSAGE: usize = 3 + 255;

/// `$40D3` as CPU2 leaves it when it waits for the Famicom: bits 7 and 6 set.
const ACK_IDLE: u8 = 0xE0;
/// `$40D3` while CPU2 is in reset or booting.
const BUSY: u8 = 0xA0;
/// `$40D3` when CPU2 holds a response for the Famicom: bits 7 and 6 clear.
const ACK_PENDING: u8 = 0x20;

/// What the modem asks of the line; the host answers with [`LineEvent`]s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineRequest {
    /// Place a call to this number (the dialed digits, `0-9`, `*`, `#`, `A-C`).
    Dial(String),
    /// Wait for a call. The host keeps waiting until it reports a connection or the modem asks
    /// [`LineRequest::HangUp`].
    Answer,
    /// Hang up, or stop waiting.
    HangUp,
}

/// What became of the line, as the host reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineEvent {
    /// The far end answered (a dial), or a call came in and was answered (an answer).
    Connected,
    /// The call could not be made; the value is CPU2's connection status (`$01` no dial tone,
    /// `$08`/`$09` busy, `$0D` no answer, `$0E` line or server problem).
    Failed(u8),
    /// The far end hung up, or the connection dropped.
    Closed,
}

/// The mailbox's side of a transfer in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mailbox {
    /// Nothing moving; CPU2 shows [`ACK_IDLE`], or [`ACK_PENDING`] with a response queued.
    #[default]
    Idle,
    /// The Famicom asked to send (`$3F`); CPU2 waits for the header (`$40D3` bit 7 set).
    SendStart,
    /// The header is in; CPU2 takes a chunk each time the Famicom flips bit 7.
    SendData,
    /// The Famicom took the header of a response (`$7F`) and acknowledges chunks by flipping
    /// bit 7.
    ReceiveData,
    /// The last chunk is taken; the Famicom's next write releases the mailbox.
    ReceiveEnd,
}

/// The call, as CPU2's mode byte (`$0051`) and its sub-state see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Call {
    #[default]
    Idle,
    /// Mode 1: dialed, waiting for the host's answer.
    Dialing,
    /// Mode 1, connected: waiting for the far end's "COM" (`$85` bit 7 clear).
    WaitCom,
    /// Mode 2: data both ways.
    Connected,
    /// Mode 4: waiting for a call, for `ticks` more cycles.
    Answering,
    /// Mode 5: tone reception (`$67`).
    Tones,
}

/// The communication controller. Owned by the Famicom Network System's board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnsModem {
    /// CPU2 runs (`$40B1` bit 3 clear).
    running: bool,
    /// Cycles left of CPU2's boot; the mailbox reads busy meanwhile.
    booting: u32,
    /// `$40D0-$40D2` as the Famicom wrote them (CPU2's `$4123-$4125`).
    host_data: [u8; 3],
    /// `$40D3` as the Famicom wrote it (CPU2's `$4122`).
    host_ack: u8,
    /// `$40D0-$40D2` as the Famicom reads them.
    cpu_data: [u8; 3],
    /// `$40D3` bits 7-5 as the Famicom reads them.
    cpu_ack: u8,
    mailbox: Mailbox,
    /// The message being received from the Famicom: command, count, ignored byte, data.
    incoming: Vec<u8>,
    /// The responses waiting for the Famicom, each `[command, count, parameter, data...]`.
    responses: VecDeque<Vec<u8>>,
    /// Bytes of the front response already moved (the header counts 3).
    outgoing_pos: usize,
    call: Call,
    /// Cycles left of the current wait (answer timeout, COM wait).
    wait: u32,
    /// `$60`'s six bytes, at CPU2 RAM `$84`.
    config: [u8; 6],
    /// `$69`'s ten bytes, at CPU2 RAM `$8A`: `$8A` the receive terminator (`$00` none),
    /// `$8E` the inter-character flush, `$8F` the receive cap.
    coefficients: [u8; 10],
    /// The last value written to `$4127` (hook, audio, LEDs), reported by `$83`.
    port_4127: u8,
    /// Bytes waiting to leave on the line, and those already out of the UART for the host.
    tx_queue: VecDeque<u8>,
    tx_line: Vec<u8>,
    /// Bytes arrived from the line, waiting for the UART's pace.
    rx_queue: VecDeque<u8>,
    /// The `$C0` block being gathered.
    rx_block: Vec<u8>,
    /// Bytes of the line seen since the connection, for the "COM" search.
    com_seen: Vec<u8>,
    /// Whether the number being dialled waits for the second dial tone (`W`): a call through
    /// the DDX-TP packet network, whose PAD announces the connection with "COM" (X.28), so
    /// CPU2 searches for it whatever `$85` says. Not saved: a state loaded mid-call drops it.
    via_pad: bool,
    /// Cycles to the next byte time.
    pace: u32,
    /// Byte times since the last received byte (the `$8E` flush).
    rx_idle: u32,
    /// Requests for the host.
    requests: Vec<LineRequest>,
    /// A small model of CPU2's RAM for `$7C`/`$7D`.
    ram: Vec<u8>,
}

impl Default for FnsModem {
    fn default() -> Self {
        Self::new()
    }
}

impl FnsModem {
    /// CPU2's own `$69` block before a cartridge sends one: `$03` terminator, `$FC` cap.
    const DEFAULT_COEFFICIENTS: [u8; 10] =
        [0x03, 0x04, 0x14, 0x0E, 0x00, 0xFC, 0x00, 0x30, 0x26, 0x21];

    /// A controller held in reset, as at power-on.
    #[must_use]
    pub fn new() -> Self {
        Self {
            running: false,
            booting: 0,
            host_data: [0; 3],
            host_ack: 0xFF,
            cpu_data: [0; 3],
            // In reset and while booting: bit 7 set, bit 6 clear, neither idle nor holding a
            // response for the Famicom's drivers.
            cpu_ack: BUSY,
            mailbox: Mailbox::Idle,
            incoming: Vec::new(),
            responses: VecDeque::new(),
            outgoing_pos: 0,
            call: Call::Idle,
            wait: 0,
            config: [0x01, 0x80, 0, 0, 0, 0],
            coefficients: Self::DEFAULT_COEFFICIENTS,
            port_4127: 0xFE,
            tx_queue: VecDeque::new(),
            tx_line: Vec::new(),
            rx_queue: VecDeque::new(),
            rx_block: Vec::new(),
            com_seen: Vec::new(),
            via_pad: false,
            pace: 0,
            rx_idle: 0,
            requests: Vec::new(),
            ram: vec![0; 0x2000],
        }
    }

    // ---- the Famicom's side ------------------------------------------------------------------

    /// `$40B1` bit 3 (or `$40C0` bit 2 inverted on the first revisions): CPU2's reset line.
    pub fn set_reset(&mut self, held: bool) {
        if held {
            if self.running {
                if self.call != Call::Idle {
                    self.requests.push(LineRequest::HangUp);
                }
                let requests = std::mem::take(&mut self.requests);
                *self = Self::new();
                self.requests = requests;
            }
        } else if !self.running {
            self.running = true;
            self.booting = BOOT_CYCLES;
        }
    }

    /// A read of `$40D0-$40D3` (`index` 0-3).
    #[must_use]
    pub fn read(&self, index: u8) -> u8 {
        match index & 3 {
            3 => self.cpu_ack | 0x1F,
            i => self.cpu_data[usize::from(i)],
        }
    }

    /// A write to `$40D0-$40D3` (`index` 0-3).
    pub fn write(&mut self, index: u8, value: u8) {
        match index & 3 {
            3 => {
                self.host_ack = value;
                if self.running && self.booting == 0 {
                    self.handshake();
                }
            }
            i => self.host_data[usize::from(i)] = value,
        }
    }

    /// CPU2's answer to a write of `$40D3`, after its mailbox loops (`$FC0C`, `$FC26`, `$FC86`
    /// and the response sender): what the Famicom's drivers wait for.
    fn handshake(&mut self) {
        let bit7 = self.host_ack & 0x80 != 0;
        let bit6 = self.host_ack & 0x40 != 0;
        match self.mailbox {
            Mailbox::Idle => {
                if self.responses.is_empty() {
                    // `$3F` asks to send: CPU2 acknowledges with bit 7 clear.
                    if !bit7 && !bit6 {
                        self.mailbox = Mailbox::SendStart;
                        self.cpu_ack = 0x20;
                    }
                } else if !bit7 && bit6 {
                    // `$7F` asks for the response: its header, bit 7 set.
                    let front = &self.responses[0];
                    self.cpu_data = [front[0], front[1], front[2]];
                    self.outgoing_pos = 3;
                    self.mailbox = Mailbox::ReceiveData;
                    self.cpu_ack = 0x80 | 0x20;
                }
            }
            Mailbox::SendStart => {
                if bit7 && !bit6 {
                    self.incoming.clear();
                    self.incoming.extend_from_slice(&self.host_data);
                    self.mailbox = Mailbox::SendData;
                    self.cpu_ack = 0x80 | 0x20;
                } else if bit6 {
                    self.release_send();
                }
            }
            Mailbox::SendData => {
                if bit6 {
                    // `$FF`: the Famicom lets go. A complete message is executed.
                    let complete = self.incoming.len() >= 3 + usize::from(self.incoming[1]);
                    let message = std::mem::take(&mut self.incoming);
                    self.release_send();
                    if complete {
                        self.execute(&message[..3 + usize::from(message[1])]);
                    }
                } else if bit7 != (self.cpu_ack & 0x80 != 0) {
                    let wanted = 3 + usize::from(self.incoming[1]);
                    for byte in self.host_data {
                        if self.incoming.len() < wanted && self.incoming.len() < MAX_MESSAGE {
                            self.incoming.push(byte);
                        }
                    }
                    self.cpu_ack = (self.cpu_ack & 0x7F) | (self.host_ack & 0x80);
                }
            }
            Mailbox::ReceiveData => {
                let Some(front) = self.responses.front() else {
                    self.mailbox = Mailbox::Idle;
                    self.show_idle();
                    return;
                };
                let end = 3 + usize::from(front[1]);
                // The Famicom's write acknowledges what it has read; the next chunk is shown
                // with bit 7 the opposite of the Famicom's.
                if self.outgoing_pos >= end {
                    // Every chunk taken (or the header of an empty one): CPU2 waits idle.
                    self.responses.pop_front();
                    self.mailbox = Mailbox::ReceiveEnd;
                    self.cpu_ack = ACK_IDLE;
                    return;
                }
                let mut chunk = [0; 3];
                for slot in &mut chunk {
                    if self.outgoing_pos < end {
                        *slot = front[self.outgoing_pos];
                        self.outgoing_pos += 1;
                    }
                }
                self.cpu_data = chunk;
                self.cpu_ack = if bit7 { 0x20 } else { 0xA0 };
            }
            Mailbox::ReceiveEnd => {
                self.mailbox = Mailbox::Idle;
                self.show_idle();
            }
        }
    }

    fn release_send(&mut self) {
        self.mailbox = Mailbox::Idle;
        self.show_idle();
    }

    /// `$40D3` while nothing moves: idle, or a response waiting.
    fn show_idle(&mut self) {
        if self.mailbox == Mailbox::Idle && self.running && self.booting == 0 {
            self.cpu_ack = if self.responses.is_empty() {
                ACK_IDLE
            } else {
                ACK_PENDING
            };
        }
    }

    fn respond(&mut self, command: u8, parameter: u8, data: &[u8]) {
        if self.responses.len() >= RESPONSE_SLOTS {
            return;
        }
        let count = u8::try_from(data.len()).unwrap_or(u8::MAX);
        let mut response = vec![command, count, parameter];
        response.extend_from_slice(&data[..usize::from(count)]);
        self.responses.push_back(response);
        self.show_idle();
    }

    // ---- the commands ------------------------------------------------------------------------

    /// CPU2's mode byte (`$0051`).
    fn mode(&self) -> u8 {
        match self.call {
            Call::Idle => 0,
            Call::Dialing | Call::WaitCom => 1,
            Call::Connected => 2,
            Call::Answering => 4,
            Call::Tones => 5,
        }
    }

    /// The command table (`$FB52`, `$FB6B`, `VALIDATE_BYTE_COUNT_RANGE`): the modes a command
    /// is allowed in (bit n = mode n) and its byte count range.
    const fn rule(command: u8) -> Option<(u8, u8, u8)> {
        const IDLE: u8 = 0b0000_0001;
        const CONNECTED: u8 = 0b0000_0100;
        const ANY: u8 = 0b0011_1111;
        /// Modes 0, 2 and 5: no call in progress, or a call up.
        const SETTLED: u8 = 0b0010_0101;
        Some(match command {
            0x00 => (IDLE, 0, 60),
            0x01 => (CONNECTED, 1, 1),
            0x02 => (IDLE, 2, 2),
            0x03 => (0b1111_1111, 0, 0),
            0x10 => (SETTLED, 40, 40),
            0x11 => (SETTLED, 127, 127),
            0x12 => (SETTLED, 3, 252),
            0x40 => (CONNECTED, 1, 252),
            0x41 => (0b0010_0000, 1, 100),
            0x60 => (IDLE, 6, 6),
            0x61 => (0b0001_1010, 0, 0),
            0x62 | 0x64 => (SETTLED, 1, 1),
            0x63 => (ANY, 0, 0),
            0x65 | 0x66 => (SETTLED, 2, 2),
            0x67 => (0b0010_0001, 2, 2),
            0x68 => (0b0010_0001, 1, 1),
            0x69 => (IDLE, 10, 10),
            0x6A => (SETTLED, 80, 80),
            0x7B => (ANY, 0, 255),
            0x7C | 0x7E | 0x7F => (ANY, 5, 5),
            0x7D => (ANY, 5, 255),
            _ => return None,
        })
    }

    fn execute(&mut self, message: &[u8]) {
        let (command, count) = (message[0], message[1]);
        let data = &message[3..];
        let first = data.first().copied().unwrap_or(0);
        let Some((modes, low, high)) = Self::rule(command) else {
            self.respond(0xE1, 0, &[0x00, command, first]);
            return;
        };
        if modes & (1 << self.mode()) == 0 {
            self.respond(0xE1, 0, &[0x00, command, first]);
            return;
        }
        if count < low || count > high {
            self.respond(0xE1, 0, &[0x01, command, first]);
            return;
        }
        match command {
            0x00 => self.dial(data),
            0x01 => {
                self.requests.push(LineRequest::HangUp);
                self.end_call();
                self.respond(0x81, 0, &[0x00]);
            }
            0x02 => {
                // Parameter 0: the wait in 20-second units (0 = forever); 1: the rings.
                self.call = Call::Answering;
                self.wait = u32::from(first) * 20 * SECOND;
                self.requests.push(LineRequest::Answer);
            }
            0x03 => {
                // Observed on hardware (Super Mario Club, CPU2 ROM revision 3):
                // 83 0A 00 03 0C AF A1 FB FE 00 0D 00 00.
                let free = u8::try_from(RESPONSE_SLOTS - self.responses.len()).unwrap_or(0);
                let status = [
                    0x03,
                    0x0C,
                    0xAF,
                    0xA1,
                    0xFB,
                    self.port_4127,
                    self.mode(),
                    free,
                    0,
                    0,
                ];
                self.respond(0x83, 0, &status);
            }
            0x10 | 0x11 => {
                // The `$4130-$4136` serial unit: its other end (encryption hardware, never
                // used by a known cartridge) is not modelled; it answers zeros.
                let size = if command == 0x10 { 40 } else { 41 };
                self.respond(command | 0x80, first, &vec![0; size]);
            }
            0x12 => {
                let crc = Self::crc12(data);
                self.respond(0x92, 0, &crc.to_be_bytes());
            }
            0x40 => {
                self.tx_queue.extend(data.iter().copied());
            }
            0x60 => self.config.copy_from_slice(&data[..6]),
            0x61 => {
                if self.call != Call::Idle {
                    self.requests.push(LineRequest::HangUp);
                }
                self.end_call();
            }
            // `$4127`, active low: `$64` the hook (bit 4), `$65` the audio (bit 6) and P4-19
            // (bit 7), `$66` the red (bit 1) and green (bit 2) LEDs. 0 leaves a pin, 1 sets
            // it low, anything else high.
            0x64 => self.pin(first, 0x10),
            0x65 => {
                self.pin(first, 0x40);
                self.pin(data.get(1).copied().unwrap_or(0), 0x80);
            }
            0x66 => {
                self.pin(first, 0x02);
                self.pin(data.get(1).copied().unwrap_or(0), 0x04);
            }
            0x67 => {
                if first == 0 {
                    self.end_call();
                } else {
                    self.call = Call::Tones;
                }
            }
            0x69 => {
                self.coefficients.copy_from_slice(&data[..10]);
                if self.coefficients[5] > 0xFC {
                    self.coefficients[5] = 0x01;
                }
            }
            0x7B => {
                if self.call != Call::Idle {
                    self.requests.push(LineRequest::HangUp);
                }
                let requests = std::mem::take(&mut self.requests);
                *self = Self::new();
                self.requests = requests;
                self.running = true;
                self.booting = BOOT_CYCLES;
            }
            0x7C | 0x7D => self.memory(command, data),
            // `$41`, `$62`, `$63`, `$68`, `$6A`, `$7E`, `$7F`: accepted, nothing the line or
            // the Famicom sees (tone reception, the MSM6827's pins, the P5 port).
            _ => {}
        }
    }

    /// `$7C` and `$7D`: CPU2's RAM, read and written by address (`[CRC 1][CRC 2][address
    /// high][address low]...`).
    fn memory(&mut self, command: u8, data: &[u8]) {
        match command {
            0x7C => {
                // [CRC 1][CRC 2][address high][address low][count]: a read of CPU2's RAM.
                let address = usize::from(u16::from_be_bytes([data[2], data[3]]));
                let length = usize::from(data[4]);
                if data[2] < 0x80 && length < 0x39 {
                    let bytes: Vec<u8> = (0..length)
                        .map(|i| self.ram.get((address + i) & 0x1FFF).copied().unwrap_or(0))
                        .collect();
                    self.respond(0xF0, 0, &bytes);
                }
            }
            0x7D => {
                // [CRC 1][CRC 2][address high][address low][bytes...]: cartridges patch CPU2's
                // RAM with code (Super Mario Club, JRA-PAT). The bytes are kept; the code they
                // carry has no ROM to run against here (FIDELITY-LEADS FN2).
                let address = usize::from(u16::from_be_bytes([data[2], data[3]]));
                for (i, &byte) in data[4..].iter().enumerate() {
                    if let Some(slot) = self.ram.get_mut((address + i) & 0x1FFF) {
                        *slot = byte;
                    }
                }
            }
            _ => {}
        }
    }

    fn pin(&mut self, value: u8, bit: u8) {
        match value {
            0 => {}
            1 => self.port_4127 &= !bit,
            _ => self.port_4127 |= bit,
        }
    }

    /// `$12`: a reflected CRC-16 over the data. Message `[init][poly 1][poly 2][data...]`, the
    /// polynomial in reciprocal form (`$8005` is sent as `$40 $03`).
    fn crc12(data: &[u8]) -> u16 {
        let init = u16::from(data[0]);
        let reciprocal = u16::from_be_bytes([data[1], data[2]]);
        let reflected = (reciprocal >> 1) | 0x8000;
        let mut crc = init;
        for &byte in &data[3..] {
            crc ^= u16::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ reflected
                } else {
                    crc >> 1
                };
            }
        }
        crc
    }

    /// `$00`: the dial string. `$20` waits for the dial tone, `$21-$27` set the dialing
    /// mode, the hook and the audio, `$30-$3F` are digits, `$80-$FF` pauses; the letters are
    /// commands too (`B` starts JRA-PAT's and FCNS-Messenger's strings).
    fn dial(&mut self, data: &[u8]) {
        let mut number = String::new();
        for &byte in data {
            match byte {
                0x30..=0x39 => number.push(char::from(byte)),
                0x3A..=0x3C => number.push(char::from(b'A' + (byte - 0x3A))),
                0x3E => number.push('*'),
                0x3F => number.push('#'),
                // `B` and the other letters, `$20-$27`, `$80-$FF`: CPU2's own commands
                // (dial-tone waits, audio, pauses), not digits. JRA-PAT dials "0312345678" as
                // `B0 312345678$g%`.
                _ => {}
            }
        }
        self.via_pad = data.contains(&b'W');
        self.call = Call::Dialing;
        self.wait = DIAL_WAIT;
        self.port_4127 &= !0x10;
        self.requests.push(LineRequest::Dial(number));
    }

    fn end_call(&mut self) {
        self.call = Call::Idle;
        self.port_4127 |= 0x10;
        self.tx_queue.clear();
        self.rx_queue.clear();
        self.rx_block.clear();
        self.com_seen.clear();
    }

    // ---- the line ----------------------------------------------------------------------------

    /// What the modem asks of the line since the last call.
    pub fn take_requests(&mut self) -> Vec<LineRequest> {
        std::mem::take(&mut self.requests)
    }

    /// The bytes that left on the line since the last call.
    pub fn take_tx(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.tx_line)
    }

    /// Bytes arrived from the line; they reach CPU2 at the modem's pace.
    pub fn push_rx(&mut self, bytes: &[u8]) {
        if matches!(self.call, Call::Connected | Call::WaitCom) {
            self.rx_queue.extend(bytes.iter().copied());
        }
    }

    /// Whether a call is placed, up or awaited: the host keeps its connection open.
    #[must_use]
    pub fn in_call(&self) -> bool {
        !matches!(self.call, Call::Idle | Call::Tones)
    }

    /// What the host's connection did.
    pub fn line_event(&mut self, event: LineEvent) {
        match (event, self.call) {
            (LineEvent::Connected, Call::Dialing) => {
                // Lot SMC-LIVE: Super Mario Club dials `B1 63W0607814413%g%` (DDX-TP through
                // 163, then the second dial tone) and searches for "COM" on real hardware
                // (SMC-Server's traces) though it never clears `$85` bit 7; JRA-PAT dials its
                // centre directly and sends at once. The rule (a `W` in the number) is inferred
                // from those two cartridges, not read from CPU2's code.
                if self.config[1] & 0x80 == 0 || self.via_pad {
                    self.call = Call::WaitCom;
                    self.wait = COM_WAIT;
                    self.com_seen.clear();
                } else {
                    self.connected(0x80);
                }
            }
            (LineEvent::Connected, Call::Answering) => self.connected(0x82),
            (LineEvent::Failed(status), Call::Dialing | Call::WaitCom) => {
                self.end_call();
                self.respond(0x80, 0, &[status.max(1)]);
            }
            (LineEvent::Failed(status), Call::Answering) => {
                self.end_call();
                self.respond(0x82, 0, &[status.max(1)]);
            }
            (LineEvent::Closed, Call::Connected) => {
                self.flush_rx();
                self.end_call();
                self.respond(0xE0, 0, &[0x00]);
            }
            (LineEvent::Closed, Call::Dialing | Call::WaitCom) => {
                self.end_call();
                self.respond(0x80, 0, &[0x0D]);
            }
            (LineEvent::Closed, Call::Answering) => {
                self.end_call();
                self.respond(0x82, 0, &[0x0E]);
            }
            _ => {}
        }
    }

    fn connected(&mut self, response: u8) {
        self.call = Call::Connected;
        self.port_4127 &= !0x10;
        self.rx_block.clear();
        self.respond(response, 0, &[0x00]);
    }

    /// One Famicom CPU cycle.
    pub fn clock(&mut self) {
        if !self.running {
            return;
        }
        if self.booting > 0 {
            self.booting -= 1;
            if self.booting == 0 {
                self.show_idle();
            }
            return;
        }
        if self.call == Call::Idle {
            return;
        }
        if matches!(self.call, Call::Answering | Call::WaitCom | Call::Dialing) && self.wait > 0 {
            self.wait -= 1;
            if self.wait == 0 {
                let response = if self.call == Call::Answering {
                    0x82
                } else {
                    0x80
                };
                self.requests.push(LineRequest::HangUp);
                self.end_call();
                self.respond(response, 0, &[0x0D]);
                return;
            }
        }
        if self.pace > 0 {
            self.pace -= 1;
            return;
        }
        self.pace = CYCLES_PER_BYTE;
        self.byte_time();
    }

    /// One byte time of the UART: a byte out, a byte in.
    fn byte_time(&mut self) {
        if self.call == Call::Connected {
            if let Some(byte) = self.tx_queue.pop_front() {
                self.tx_line.push(byte);
            }
        }
        if self.responses.len() >= RESPONSE_SLOTS {
            return;
        }
        let Some(byte) = self.rx_queue.pop_front() else {
            self.rx_idle = self.rx_idle.saturating_add(1);
            // `$8E`: a gap of that many byte times ends a block (0: only the terminator does).
            let gap = u32::from(self.coefficients[4]);
            if gap != 0 && self.rx_idle >= gap && !self.rx_block.is_empty() {
                self.flush_rx();
            }
            return;
        };
        self.rx_idle = 0;
        if self.call == Call::WaitCom {
            self.com_seen.push(byte);
            // The search for "COM" starts at the second byte received (`$EED0` from `$0505`),
            // and the rest of that line is the far end's, not the session's.
            if let Some(at) = self
                .com_seen
                .get(1..)
                .and_then(|seen| seen.windows(3).position(|w| w == b"COM"))
            {
                if self.com_seen[at + 4..].contains(&b'\n') {
                    self.com_seen.clear();
                    self.connected(0x80);
                }
            }
            return;
        }
        if self.call != Call::Connected {
            return;
        }
        self.rx_block.push(byte);
        let cap = usize::from(self.coefficients[5]).max(1);
        // `$8A` = `$00` is no terminator at all: fixed-length records of `$8F` bytes
        // (SMB-FCNS frames its replay channel that way).
        let terminator = self.coefficients[0];
        if (terminator != 0 && byte == terminator) || self.rx_block.len() >= cap {
            self.flush_rx();
        }
    }

    fn flush_rx(&mut self) {
        if !self.rx_block.is_empty() {
            let block = std::mem::take(&mut self.rx_block);
            self.respond(0xC0, 0, &block);
        }
    }

    // ---- the state -----------------------------------------------------------------------------

    fn call_code(&self) -> u8 {
        match self.call {
            Call::Idle => 0,
            Call::Dialing => 1,
            Call::WaitCom => 2,
            Call::Connected => 3,
            Call::Answering => 4,
            Call::Tones => 5,
        }
    }

    fn mailbox_code(&self) -> u8 {
        match self.mailbox {
            Mailbox::Idle => 0,
            Mailbox::SendStart => 1,
            Mailbox::SendData => 2,
            Mailbox::ReceiveData => 3,
            Mailbox::ReceiveEnd => 4,
        }
    }

    /// The controller's state. A call in progress is saved as it stands; the host's connection
    /// is not, so a state loaded mid-call drops the line ([`FnsModem::line_event`] `Closed`).
    pub fn save(&self, writer: &mut StateWriter) {
        writer.write_bool(self.running);
        writer.write_u32(self.booting);
        writer.write_raw(&self.host_data);
        writer.write_u8(self.host_ack);
        writer.write_raw(&self.cpu_data);
        writer.write_raw(&[self.cpu_ack, self.mailbox_code(), self.call_code()]);
        writer.write_u32(self.wait);
        writer.write_raw(&self.config);
        writer.write_raw(&self.coefficients);
        writer.write_u8(self.port_4127);
        writer.write_u32(u32::try_from(self.outgoing_pos).unwrap_or(0));
        Self::save_bytes(writer, &self.incoming);
        writer.write_u32(u32::try_from(self.responses.len()).unwrap_or(0));
        for response in &self.responses {
            Self::save_bytes(writer, response);
        }
        Self::save_bytes(writer, &self.rx_block);
        writer.write_raw(&self.ram);
    }

    fn save_bytes(writer: &mut StateWriter, bytes: &[u8]) {
        writer.write_u32(u32::try_from(bytes.len()).unwrap_or(0));
        writer.write_raw(bytes);
    }

    fn load_bytes(reader: &mut StateReader, limit: usize) -> Result<Vec<u8>, InvalidState> {
        let length = usize::try_from(reader.read_u32()?).unwrap_or(usize::MAX);
        if length > limit {
            return Err(InvalidState::corrupt("FNS modem: a buffer is too long"));
        }
        let mut bytes = vec![0; length];
        reader.read_into(&mut bytes)?;
        Ok(bytes)
    }

    /// Loads [`FnsModem::save`].
    ///
    /// # Errors
    ///
    /// A truncated or inconsistent state.
    pub fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut fresh = Self::new();
        fresh.running = reader.read_bool()?;
        fresh.booting = reader.read_u32()?;
        reader.read_into(&mut fresh.host_data)?;
        fresh.host_ack = reader.read_u8()?;
        reader.read_into(&mut fresh.cpu_data)?;
        let mut three = [0; 3];
        reader.read_into(&mut three)?;
        fresh.cpu_ack = three[0];
        fresh.mailbox = match three[1] {
            0 => Mailbox::Idle,
            1 => Mailbox::SendStart,
            2 => Mailbox::SendData,
            3 => Mailbox::ReceiveData,
            4 => Mailbox::ReceiveEnd,
            _ => return Err(InvalidState::corrupt("FNS modem: mailbox state")),
        };
        fresh.call = match three[2] {
            0 => Call::Idle,
            1 => Call::Dialing,
            2 => Call::WaitCom,
            3 => Call::Connected,
            4 => Call::Answering,
            5 => Call::Tones,
            _ => return Err(InvalidState::corrupt("FNS modem: call state")),
        };
        fresh.wait = reader.read_u32()?;
        reader.read_into(&mut fresh.config)?;
        reader.read_into(&mut fresh.coefficients)?;
        fresh.port_4127 = reader.read_u8()?;
        fresh.outgoing_pos = usize::try_from(reader.read_u32()?).unwrap_or(0);
        fresh.incoming = Self::load_bytes(reader, MAX_MESSAGE)?;
        let count = usize::try_from(reader.read_u32()?).unwrap_or(usize::MAX);
        if count > RESPONSE_SLOTS {
            return Err(InvalidState::corrupt("FNS modem: too many responses"));
        }
        for _ in 0..count {
            let response = Self::load_bytes(reader, MAX_MESSAGE)?;
            if response.len() < 3 {
                return Err(InvalidState::corrupt("FNS modem: response"));
            }
            fresh.responses.push_back(response);
        }
        fresh.rx_block = Self::load_bytes(reader, 256)?;
        reader.read_into(&mut fresh.ram)?;
        *self = fresh;
        Ok(())
    }
}
