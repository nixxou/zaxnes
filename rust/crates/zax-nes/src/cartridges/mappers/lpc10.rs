//! The LPC-10 speech decoder of the educational and karaoke boards (NES20DB lot 8): mappers
//! 177 submapper 1, 178 submapper 2, 241 submappers 1-2, 176 submapper 4, 518 and 602.
//!
//! NintendulatorNRS `Hardware/Sound/s_LPC10.cpp` (read, not copied) is the reference: a
//! TMS5110-style synthesizer fed bit by bit through a 128-bit FIFO, decoding 10-pole LPC frames
//! (energy, repeat, pitch, K1-K10) with interpolation, a chirp excitation for voiced frames and
//! a 13-bit LFSR for unvoiced ones, 200 samples a frame at an eightieth of its clock. The codec
//! is LPC-D6 (the TSP manual's appendix B) or LPC-PE (as MAME's `tms5110r.hxx` gives it, with
//! the D6 chirp), chosen by the board's variant and, on some, by an identifier at the head of
//! each message; the tables are the chips' quantisation constants. The output goes through the
//! reference's one-pole low-pass at 42.5 % of the sample rate.
use std::collections::VecDeque;

use crate::state::{InvalidState, StateReader, StateWriter};

const D6_ENERGY: [i16; 16] = [
    0, 256, 512, 768, 1024, 1280, 1792, 2816, 4352, 6656, 10496, 16128,
    21760, 28672, 32512, 0,
];

const D6_PITCHPERIOD: [i16; 128] = [
    0, 256, 260, 264, 272, 276, 280, 284, 292, 296, 300, 308,
    312, 320, 324, 332, 336, 344, 348, 356, 364, 368, 376, 384,
    388, 396, 404, 412, 420, 428, 436, 444, 452, 460, 468, 476,
    484, 496, 504, 512, 524, 532, 540, 552, 560, 572, 584, 592,
    604, 616, 628, 640, 652, 664, 676, 688, 700, 712, 724, 740,
    752, 768, 780, 796, 808, 824, 840, 856, 872, 888, 904, 920,
    936, 956, 972, 988, 1008, 1028, 1044, 1064, 1084, 1104, 1124, 1144,
    1168, 1188, 1212, 1232, 1256, 1280, 1300, 1324, 1352, 1376, 1400, 1428,
    1452, 1480, 1508, 1536, 1564, 1592, 1620, 1652, 1680, 1712, 1744, 1776,
    1808, 1844, 1876, 1912, 1948, 1984, 2020, 2056, 2092, 2132, 2172, 2212,
    2252, 2296, 2336, 2380, 2424, 2468, 2512, 2560,
];

const D6_K1: [i16; 64] = [
    -32512, -32192, -31936, -31616, -31296, -30976, -30656, -30272, -29888, -29504, -29120, -28672,
    -28224, -27776, -27264, -26816, -26240, -25728, -25216, -24640, -24064, -23488, -22848, -22208,
    -21632, -20992, -20288, -19584, -18880, -18176, -17408, -16576, -15808, -14976, -14144, -13248,
    -12352, -11392, -10368, -9408, -8384, -7296, -6208, -5120, -4032, -2880, -1600, -320,
    1088, 2496, 3904, 5504, 7296, 9088, 10944, 12928, 14976, 17088, 19328, 21504,
    23616, 25856, 28160, 30848,
];

const D6_K2: [i16; 64] = [
    -30208, -26624, -23616, -21056, -19328, -17792, -16384, -15104, -13888, -12736, -11584, -10560,
    -9536, -8576, -7680, -6720, -5824, -4928, -4096, -3264, -2432, -1600, -768, 0,
    832, 1600, 2368, 3136, 3904, 4736, 5504, 6272, 7040, 7808, 8576, 9408,
    10176, 10944, 11712, 12480, 13312, 14080, 14912, 15616, 16384, 17152, 17920, 18688,
    19456, 20288, 21056, 21824, 22592, 23360, 24064, 24832, 25536, 26240, 26944, 27648,
    28416, 29184, 30272, 31744,
];

const D6_K3: [i16; 32] = [
    -29952, -26112, -24064, -22272, -20736, -19200, -17664, -16384, -15104, -13824, -12544, -11264,
    -9984, -8704, -7680, -6400, -5120, -3840, -2560, -1280, 256, 1792, 3328, 5120,
    6656, 8704, 10496, 12800, 15104, 17664, 21248, 27904,
];

const D6_K4: [i16; 32] = [
    -27648, -20480, -15872, -13568, -11520, -9984, -8448, -6912, -5632, -4352, -3072, -1792,
    -512, 768, 1792, 3072, 4352, 5376, 6656, 7936, 9216, 10496, 11776, 13056,
    14336, 15872, 17408, 19200, 21248, 23040, 25600, 29696,
];

const D6_K5: [i16; 16] = [
    -23808, -15104, -11264, -8192, -5632, -3328, -1024, 1024, 3072, 5376, 7680, 9984,
    12544, 15616, 19456, 26112,
];

const D6_K6: [i16; 16] = [
    -22016, -10496, -6400, -3584, -1024, 1280, 3328, 5120, 7168, 9216, 11520, 13824,
    16384, 18944, 21760, 27136,
];

const D6_K7: [i16; 16] = [
    -23808, -14336, -10496, -7424, -4864, -2816, -768, 1280, 3328, 5120, 7424, 9728,
    12544, 15360, 19200, 26368,
];

const D6_K8: [i16; 8] = [
    -15104, -7168, -2560, 1280, 5120, 9984, 15872, 22528,
];

const D6_K9: [i16; 8] = [
    -18176, -9216, -5120, -1792, 1024, 4096, 7936, 17664,
];

const D6_K10: [i16; 8] = [
    -15616, -6656, -3328, -768, 1536, 4352, 7680, 17152,
];

const D6_EXCITATIONFUNCTION: [i16; 160] = [
    162, 175, 186, 194, 199, 201, 202, 198, 194, 188, 181, 173,
    165, 158, 154, 149, 149, 152, 159, 168, 184, 202, 227, 254,
    287, 321, 361, 401, 445, 488, 534, 576, 620, 658, 697, 729,
    760, 783, 805, 818, 831, 835, 839, 837, 837, 831, 829, 826,
    829, 833, 846, 863, 891, 928, 978, 1037, 1111, 1197, 1297, 1410,
    1536, 1674, 1823, 1981, 2148, 2321, 2497, 2676, 2854, 3029, 3199, 3360,
    3511, 3648, 3771, 3876, 3962, 4028, 4073, 4095, 4095, 4073, 4028, 3962,
    3876, 3771, 3648, 3511, 3360, 3199, 3029, 2854, 2676, 2497, 2321, 2148,
    1981, 1823, 1674, 1536, 1410, 1297, 1197, 1111, 1037, 978, 928, 891,
    863, 846, 833, 829, 826, 829, 831, 837, 837, 839, 835, 831,
    818, 805, 783, 760, 729, 697, 658, 620, 576, 534, 488, 445,
    401, 361, 321, 287, 254, 227, 202, 184, 168, 159, 152, 149,
    149, 154, 158, 165, 173, 181, 188, 194, 198, 202, 201, 199,
    194, 186, 175, 162,
];

const PE_ENERGY: [i16; 16] = [
    0, 256, 512, 768, 1024, 1536, 2048, 2816, 4096, 5888, 8448, 12032,
    16128, 21760, 29184, 0,
];

const PE_PITCHPERIOD: [i16; 64] = [
    0, 240, 256, 272, 288, 304, 320, 336, 352, 368, 384, 400,
    416, 432, 448, 464, 480, 496, 512, 528, 544, 560, 576, 592,
    608, 624, 640, 656, 672, 704, 736, 768, 800, 832, 848, 896,
    928, 960, 992, 1040, 1088, 1120, 1152, 1216, 1248, 1280, 1344, 1376,
    1456, 1504, 1568, 1616, 1680, 1744, 1824, 1888, 1952, 2032, 2112, 2192,
    2272, 2368, 2448, 2544,
];

const PE_K1: [i16; 32] = [
    -32064, -31872, -31808, -31680, -31552, -31424, -31232, -30848, -30592, -30336, -30016, -29696,
    -29376, -28928, -28480, -27968, -26368, -24320, -21696, -18432, -14528, -10112, -5184, -64,
    5120, 10048, 14464, 18368, 21568, 24256, 26304, 27904,
];

const PE_K2: [i16; 32] = [
    -20992, -19392, -17536, -15616, -13504, -11200, -8832, -6336, -3776, -1152, 1536, 4096,
    6720, 9152, 11520, 13760, 15872, 17792, 19584, 21184, 22656, 23936, 25088, 26112,
    27008, 27840, 28480, 29120, 29632, 30080, 30464, 32384,
];

const PE_K3: [i16; 16] = [
    -28224, -24768, -21312, -17856, -14400, -10944, -7488, -4032, -576, 2880, 6272, 9728,
    13184, 16640, 20096, 23552,
];

const PE_K4: [i16; 16] = [
    -20992, -17472, -13888, -10304, -6784, -3200, 320, 3904, 7424, 11008, 14592, 18112,
    21696, 25216, 28800, 32384,
];

const PE_K5: [i16; 16] = [
    -20992, -18048, -15040, -12096, -9088, -6144, -3200, -192, 2752, 5760, 8704, 11648,
    14656, 17600, 20608, 23552,
];

const PE_K6: [i16; 16] = [
    -16384, -13568, -10752, -7872, -5056, -2240, 640, 3456, 6272, 9152, 11968, 14848,
    17664, 20480, 23360, 26176,
];

const PE_K7: [i16; 16] = [
    -19712, -16640, -13568, -10496, -7488, -4416, -1344, 1728, 4800, 7808, 10880, 13952,
    17024, 20096, 23104, 26176,
];

const PE_K8: [i16; 8] = [
    -16384, -10304, -4224, 1856, 7936, 14016, 20096, 26176,
];

const PE_K9: [i16; 8] = [
    -16384, -11264, -6144, -960, 4160, 9344, 14464, 19648,
];

const PE_K10: [i16; 8] = [
    -13120, -8448, -3776, 896, 5568, 10240, 14976, 19648,
];

/// A codec: its field widths and tables.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Codec {
    volume: i32,
    energy_bits: u32,
    pitch_bits: u32,
    k_bits: [u32; 10],
    pitch_max: i16,
    unvoiced_chirp: i16,
    energy: &'static [i16],
    pitch: &'static [i16],
    chirp: &'static [i16],
    k: [&'static [i16]; 10],
}

static LPC10_PE: Codec = Codec {
    volume: 8,
    energy_bits: 4,
    pitch_bits: 6,
    k_bits: [5, 5, 4, 4, 4, 4, 4, 3, 3, 3],
    pitch_max: 160,
    unvoiced_chirp: 1408,
    energy: &PE_ENERGY,
    pitch: &PE_PITCHPERIOD,
    chirp: &D6_EXCITATIONFUNCTION,
    k: [
        &PE_K1, &PE_K2, &PE_K3, &PE_K4, &PE_K5, &PE_K6, &PE_K7, &PE_K8, &PE_K9, &PE_K10,
    ],
};

static LPC10_D6: Codec = Codec {
    volume: 12,
    energy_bits: 4,
    pitch_bits: 7,
    k_bits: [6, 6, 5, 5, 4, 4, 4, 3, 3, 3],
    pitch_max: 160,
    unvoiced_chirp: 1408,
    energy: &D6_ENERGY,
    pitch: &D6_PITCHPERIOD,
    chirp: &D6_EXCITATIONFUNCTION,
    k: [
        &D6_K1, &D6_K2, &D6_K3, &D6_K4, &D6_K5, &D6_K6, &D6_K7, &D6_K8, &D6_K9, &D6_K10,
    ],
};

static SUBOR_CODECS: [(&[u8], &Codec); 2] = [(&[0x50], &LPC10_D6), (&[0xD0], &LPC10_PE)];
static BBK_CODECS: [(&[u8], &Codec); 1] = [(&[0x6B], &LPC10_D6)];
static ABM_CODECS: [(&[u8], &Codec); 1] = [(&[0x52, 0x0C, 0x3F], &LPC10_PE)];

/// The boards' wirings of the chip (`lpcGeneric`, `lpcSubor`, `lpcBBK`, `lpcABM`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Variant {
    Generic,
    Subor,
    /// The BBK computers' (mapper 171, not built yet).
    #[allow(dead_code)]
    Bbk,
    Abm,
}

impl Variant {
    fn default_codec(self) -> &'static Codec {
        match self {
            Self::Generic | Self::Abm => &LPC10_PE,
            Self::Subor | Self::Bbk => &LPC10_D6,
        }
    }

    /// The identifiers that pick a codec, in the reference's order.
    fn selectable(self) -> &'static [(&'static [u8], &'static Codec)] {
        match self {
            Self::Generic => &[],
            Self::Subor => &SUBOR_CODECS,
            Self::Bbk => &BBK_CODECS,
            Self::Abm => &ABM_CODECS,
        }
    }

    /// The end-of-message command: its length and value, `None` when there is none.
    const fn end_command(self) -> Option<(u32, i16)> {
        match self {
            Self::Subor => Some((8, 0xF0)),
            Self::Abm => Some((8, 0xFF)),
            Self::Generic | Self::Bbk => None,
        }
    }
}

const FIFO_LENGTH: usize = 128;
const FRAC_BITS: i32 = 15;
const LIMIT: i32 = 27_500;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Frame {
    energy: i16,
    pitch: i16,
    k: [i16; 10],
}

/// Which frame a `getFrame` fills: the reference's two pointers, from `returnState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Prev,
    Next,
}

/// The decoder.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Lpc10 {
    variant: Variant,
    /// The codec in force, as its index in [`Variant::selectable`], or `None` for the default.
    codec: Option<u8>,
    prev: Frame,
    curr: Frame,
    next: Frame,
    need_interpolation: bool,
    random_seed: i16,
    current_pitch: i16,
    sample_index: i16,
    filter_x: [i16; 11],
    output: i16,
    fifo: VecDeque<bool>,
    chip_count: i32,
    wait_cycles: i32,
    state: i16,
    return_state: i16,
    got_bits: i16,
    repeat: i16,
    chip_clock: i32,
    host_clock: i32,
    /// The low-pass: its coefficient and memory.
    b1: f64,
    filtered: f64,
}

/// The low-pass memory is the one `f64`; it is never `NaN`.
impl Eq for Lpc10 {}

impl Lpc10 {
    pub(crate) fn new(variant: Variant, chip_clock: i32, host_clock: i32) -> Self {
        let fc = f64::from(chip_clock) / 80.0 * 0.425 / f64::from(host_clock);
        let mut chip = Self {
            variant,
            codec: None,
            prev: Frame::default(),
            curr: Frame::default(),
            next: Frame::default(),
            need_interpolation: false,
            random_seed: -1,
            current_pitch: 0,
            sample_index: 0,
            filter_x: [0; 11],
            output: 0,
            fifo: VecDeque::with_capacity(FIFO_LENGTH),
            chip_count: 0,
            wait_cycles: 0,
            state: 9999,
            return_state: 0,
            got_bits: 0,
            repeat: 0,
            chip_clock,
            host_clock,
            b1: (-2.0 * std::f64::consts::PI * fc).exp(),
            filtered: 0.0,
        };
        chip.reset();
        chip
    }

    pub(crate) fn reset(&mut self) {
        self.prev = Frame::default();
        self.curr = Frame::default();
        self.next = Frame::default();
        self.need_interpolation = false;
        self.random_seed = -1;
        self.current_pitch = 0;
        self.sample_index = 0;
        self.output = 0;
        self.chip_count = 0;
        self.return_state = 0;
        self.got_bits = 0;
        self.repeat = 0;
        self.filter_x = [0; 11];
        self.fifo.clear();
        self.state = 9999;
        self.wait_cycles = 16_000;
    }

    fn codec(&self) -> &'static Codec {
        self.codec
            .and_then(|index| self.variant.selectable().get(usize::from(index)))
            .map_or_else(|| self.variant.default_codec(), |(_, codec)| *codec)
    }

    fn frame_mut(&mut self, slot: Slot) -> &mut Frame {
        match slot {
            Slot::Prev => &mut self.prev,
            Slot::Next => &mut self.next,
        }
    }

    /// `getFrameDst`, from `returnState` (102 fills the first frame, the rest the next).
    const fn destination(&self) -> Slot {
        if self.return_state == 102 {
            Slot::Prev
        } else {
            Slot::Next
        }
    }

    fn have_bits(&mut self, bits: u32) -> bool {
        if self.fifo.len() < bits as usize {
            return false;
        }
        self.got_bits = 0;
        for _ in 0..bits {
            let bit = self.fifo.pop_front().unwrap_or(false);
            self.got_bits = (self.got_bits << 1) | i16::from(bit);
        }
        true
    }

    fn rng(&mut self) -> bool {
        let seed = self.random_seed.wrapping_shl(1);
        let r = ((seed >> 12) ^ (seed >> 13)) & 1;
        self.random_seed = seed | r;
        r != 0
    }

    fn reload_pitch(&mut self) {
        if self.need_interpolation {
            let ratio = (i32::from(self.sample_index) << FRAC_BITS) / 200;
            let lerp = |a: i16, b: i16| {
                i16::try_from(i32::from(a) + (((i32::from(b) - i32::from(a)) * ratio) >> FRAC_BITS))
                    .unwrap_or(0)
            };
            self.curr.energy = lerp(self.prev.energy, self.next.energy);
            self.curr.pitch = lerp(self.prev.pitch, self.next.pitch);
            for i in 0..10 {
                self.curr.k[i] = lerp(self.prev.k[i], self.next.k[i]);
            }
            self.current_pitch = self.current_pitch.wrapping_add(self.curr.pitch);
            if self.current_pitch > 0 {
                return;
            }
        }
        if self.curr.pitch != 0 {
            self.current_pitch = self.current_pitch.wrapping_add(self.curr.pitch);
            return;
        }
        self.current_pitch = 0x80;
    }

    #[allow(clippy::cast_possible_truncation)] // The reference's `short` arithmetic.
    fn filter(&mut self, sample: i32) -> i32 {
        let mut sample = sample;
        for i in 0..10 {
            let index = 9 - i;
            let k = i32::from(self.curr.k[index]);
            sample -= (k * i32::from(self.filter_x[index])) >> FRAC_BITS;
            sample = sample.clamp(-LIMIT, LIMIT);
            self.filter_x[index + 1] =
                (i32::from(self.filter_x[index]) + ((sample * k) >> FRAC_BITS)) as i16;
        }
        self.filter_x[0] = sample as i16;
        sample
    }

    /// One CPU cycle (`LPC10::run`), the low-pass included.
    #[allow(clippy::too_many_lines)] // The reference's state machine, one arm per state.
    pub(crate) fn run(&mut self) {
        self.filtered = f64::from(self.output) * (1.0 - self.b1) + self.filtered * self.b1;
        self.chip_count += self.chip_clock;
        if self.chip_count < self.host_clock {
            return;
        }
        self.chip_count -= self.host_clock;
        let mut previous = -1;
        while self.state != previous {
            if self.wait_cycles > 0 {
                self.wait_cycles -= 1;
                return;
            }
            previous = self.state;
            match self.state {
                0..=5 => {
                    let selectable = self.variant.selectable();
                    if selectable.is_empty() {
                        self.codec = None;
                        self.state = 101;
                    } else {
                        if !self.have_bits(8) {
                            break;
                        }
                        self.codec = Some(u8::MAX);
                        let mut found = false;
                        for (index, (identifier, _)) in selectable.iter().enumerate() {
                            let at = usize::try_from(self.state).unwrap_or(usize::MAX);
                            if at < identifier.len() && self.got_bits == i16::from(identifier[at]) {
                                self.state += 1;
                                found = true;
                                if usize::try_from(self.state).unwrap_or(0) == identifier.len() {
                                    self.codec = u8::try_from(index).ok();
                                    self.state = 101;
                                }
                            }
                        }
                        if !found {
                            self.state = 0;
                        }
                    }
                }
                101 => {
                    self.return_state = 102;
                    self.state = 1000;
                }
                102 => {
                    self.return_state = 103;
                    self.state = 1000;
                }
                103 => {
                    self.curr = self.prev;
                    self.state += 1;
                }
                104 => {
                    let (p, n) = (self.prev, self.next);
                    self.need_interpolation = !((p.pitch != 0 && n.pitch == 0)
                        || (p.pitch == 0 && n.pitch != 0)
                        || (p.energy == 0 && n.energy != 0)
                        || (p.pitch == 0 && n.energy == 0));
                    self.state = 200;
                }
                200..=399 => {
                    self.sample_index = self.state - 200;
                    self.current_pitch -= 16;
                    if self.current_pitch < 0 {
                        self.reload_pitch();
                    }
                    let codec = self.codec();
                    let chirp = if self.curr.pitch != 0 {
                        if self.current_pitch >= codec.pitch_max {
                            0
                        } else {
                            codec.chirp[usize::try_from(self.current_pitch).unwrap_or(0)]
                        }
                    } else if self.curr.energy != 0 {
                        if self.rng() {
                            codec.unvoiced_chirp
                        } else {
                            -codec.unvoiced_chirp
                        }
                    } else {
                        0
                    };
                    let excitation = (i32::from(chirp) * i32::from(self.curr.energy)) >> FRAC_BITS;
                    let sample = self.filter(codec.volume * excitation);
                    self.output = i16::try_from(sample).unwrap_or(0);
                    self.state += 1;
                    self.wait_cycles = 80;
                }
                400 => {
                    self.prev = self.next;
                    self.curr = self.next;
                    self.return_state = 104;
                    self.state = 1000;
                }
                500 => {
                    if let Some((bits, number)) = self.variant.end_command() {
                        if !self.have_bits(bits) || self.got_bits != number {
                            break;
                        }
                    }
                    self.state = 0;
                }
                1000 => {
                    let codec = self.codec();
                    if self.have_bits(codec.energy_bits) {
                        let dst = self.destination();
                        if self.got_bits == 0 {
                            *self.frame_mut(dst) = Frame::default();
                            self.state = self.return_state;
                        } else if self.got_bits == 15 {
                            while self.fifo.len() & 7 != 0 {
                                self.fifo.pop_front();
                            }
                            self.state = 500;
                        } else {
                            let energy = codec.energy[usize::try_from(self.got_bits).unwrap_or(0)];
                            self.frame_mut(dst).energy = energy;
                            self.state += 1;
                        }
                    }
                }
                1001 => {
                    if self.have_bits(1) {
                        self.repeat = self.got_bits;
                        self.state += 1;
                    }
                }
                1002 => {
                    let codec = self.codec();
                    if self.have_bits(codec.pitch_bits) {
                        let dst = self.destination();
                        let pitch = codec.pitch[usize::try_from(self.got_bits).unwrap_or(0)];
                        let source = self.prev.k;
                        let repeat = self.repeat != 0;
                        let frame = self.frame_mut(dst);
                        frame.pitch = pitch;
                        if repeat {
                            frame.k[..4].copy_from_slice(&source[..4]);
                            self.state += 5;
                        } else {
                            self.state += 1;
                        }
                    }
                }
                1003..=1006 | 1008..=1013 => {
                    let index = usize::try_from(if self.state < 1007 {
                        self.state - 1003
                    } else {
                        self.state - 1008 + 4
                    })
                    .unwrap_or(0);
                    let codec = self.codec();
                    if self.have_bits(codec.k_bits[index]) {
                        let dst = self.destination();
                        let value = codec.k[index][usize::try_from(self.got_bits).unwrap_or(0)];
                        self.frame_mut(dst).k[index] = value;
                        self.state += 1;
                    }
                }
                1007 => {
                    let dst = self.destination();
                    let source = self.prev.k;
                    let repeat = self.repeat != 0;
                    let frame = self.frame_mut(dst);
                    if repeat {
                        frame.k[4..].copy_from_slice(&source[4..]);
                        self.state += 7;
                    } else if frame.pitch == 0 {
                        frame.k[4..].fill(0);
                        self.state += 7;
                    } else {
                        self.state += 1;
                    }
                }
                1014 => self.state = self.return_state,
                9999 => self.state = 0,
                _ => {}
            }
        }
    }

    /// `writeBitsLSB`: `bits` bits of `value`, the lowest first.
    pub(crate) fn write_bits_lsb(&mut self, bits: u32, value: u8) {
        let mut value = value;
        for _ in 0..bits {
            if self.fifo.len() >= FIFO_LENGTH {
                return;
            }
            self.fifo.push_back(value & 1 != 0);
            value >>= 1;
        }
    }

    pub(crate) fn ready(&self) -> bool {
        self.fifo.len() < FIFO_LENGTH / 2 && self.state != 9999
    }

    #[cfg(test)]
    pub(crate) const fn playing(&self) -> bool {
        self.state >= 200 && self.state <= 400
    }

    pub(crate) const fn finished(&self) -> bool {
        self.state == 500
    }

    /// The low-passed output, in the reference's units.
    #[allow(clippy::cast_possible_truncation)] // Within the 16-bit range.
    pub(crate) fn audio(&self) -> i32 {
        self.filtered.round() as i32
    }

    #[allow(clippy::cast_sign_loss)] // Bit patterns, read back signed by `load`.
    pub(crate) fn save(&self, writer: &mut StateWriter) {
        for frame in [self.prev, self.curr, self.next] {
            writer.write_u16(frame.energy as u16);
            writer.write_u16(frame.pitch as u16);
            for k in frame.k {
                writer.write_u16(k as u16);
            }
        }
        writer.write_bool(self.need_interpolation);
        for value in [self.random_seed, self.current_pitch, self.sample_index, self.output] {
            writer.write_u16(value as u16);
        }
        for value in self.filter_x {
            writer.write_u16(value as u16);
        }
        writer.write_u32(self.chip_count as u32);
        writer.write_u32(self.wait_cycles as u32);
        for value in [self.state, self.return_state, self.got_bits, self.repeat] {
            writer.write_u16(value as u16);
        }
        writer.write_u8(self.codec.unwrap_or(0xFE));
        writer.write_u8(u8::try_from(self.fifo.len()).unwrap_or(0));
        for bit in &self.fifo {
            writer.write_bool(*bit);
        }
        writer.write_u64(self.filtered.to_bits());
    }

    #[allow(clippy::cast_possible_wrap)] // The bit patterns the save wrote.
    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut frames = [Frame::default(); 3];
        for frame in &mut frames {
            frame.energy = reader.read_u16()? as i16;
            frame.pitch = reader.read_u16()? as i16;
            for k in &mut frame.k {
                *k = reader.read_u16()? as i16;
            }
        }
        [self.prev, self.curr, self.next] = frames;
        self.need_interpolation = reader.read_bool()?;
        self.random_seed = reader.read_u16()? as i16;
        self.current_pitch = reader.read_u16()? as i16;
        self.sample_index = reader.read_u16()? as i16;
        self.output = reader.read_u16()? as i16;
        for value in &mut self.filter_x {
            *value = reader.read_u16()? as i16;
        }
        self.chip_count = reader.read_u32()? as i32;
        self.wait_cycles = reader.read_u32()? as i32;
        self.state = reader.read_u16()? as i16;
        self.return_state = reader.read_u16()? as i16;
        self.got_bits = reader.read_u16()? as i16;
        self.repeat = reader.read_u16()? as i16;
        let codec = reader.read_u8()?;
        self.codec = (codec != 0xFE).then_some(codec);
        let len = usize::from(reader.read_u8()?).min(FIFO_LENGTH);
        self.fifo.clear();
        for _ in 0..len {
            self.fifo.push_back(reader.read_bool()?);
        }
        self.filtered = f64::from_bits(reader.read_u64()?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Lpc10, Variant};

    /// A generic chip: after its power-on wait it decodes a voiced frame and plays it.
    #[test]
    fn a_frame_plays_and_a_stop_code_ends_it() {
        let mut chip = Lpc10::new(Variant::Generic, 800_000, 1_789_773);
        assert!(!chip.ready());
        for _ in 0..40_000 {
            chip.run();
        }
        assert!(chip.ready());
        // PE frame, MSB first per field, written LSB first: energy 8 (4 bits), no repeat, pitch 20
        // (6 bits), K1-K10 mid values, then a second frame, then the stop code 15.
        let mut bits: Vec<bool> = Vec::new();
        let mut field = |value: u32, width: u32| {
            for bit in (0..width).rev() {
                bits.push(value >> bit & 1 != 0);
            }
        };
        for _ in 0..2 {
            field(8, 4);
            field(0, 1);
            field(20, 6);
            for width in [5, 5, 4, 4, 4, 4, 4, 3, 3, 3] {
                field(1 << (width - 1), width);
            }
        }
        field(15, 4);
        for chunk in bits.chunks(8) {
            let byte = chunk
                .iter()
                .enumerate()
                .fold(0u8, |acc, (i, bit)| acc | (u8::from(*bit) << i));
            chip.write_bits_lsb(u32::try_from(chunk.len()).unwrap(), byte);
        }
        let mut played = false;
        let mut sound = false;
        for _ in 0..200_000 {
            chip.run();
            played |= chip.playing();
            sound |= chip.audio() != 0;
        }
        assert!(played && sound);
        assert!(!chip.playing());
    }
}
