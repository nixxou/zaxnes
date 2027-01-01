//! The [`Board`] enum: one variant per mapper family, dispatching [`Mapper`] to it
//! (REQ-CORE-100). Created once at load time by the registry.

#[cfg(feature = "board-decode-boards")]
use super::mappers::DecodeBoard;
#[cfg(feature = "board-mmc5-exattr-split")]
use super::mappers::Mmc5Ext;
#[cfg(feature = "board-namcot108")]
use super::mappers::Namcot108;
#[cfg(feature = "board-small-boards")]
use super::mappers::SmallBoard;
use super::mappers::{
    Action52, Action53, AxRom, BandaiFcg, Caltron6In1, CnRom, Codemasters, ColorDreams, CpRom,
    CpuReadWindows, Daou306, Fme7, GxRom, IremG101, IrqBoard, JalecoJ87, JalecoSs88006, Mapper,
    Mapper015, Mapper034, Mapper078, McAcc, Mmc1, Mmc2, Mmc3, Mmc5, Multicart225, Namco163, Nrom,
    Rambo1, UnRom512, UxRom, Vrc2Vrc4, Vrc6, Vrc7,
};
use super::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};

/// The mapper of a cartridge, with its registers (REQ-CORE-100).
///
/// **A new board is appended, never inserted.** The variants up to `Action52` are in mapper-number
/// order because that is the order they were written in; from MF-3 on, a board added to this enum
/// goes at the **end**, whatever its number. Two reasons, both measured:
///
/// * `Mmc5` must stay at index 5. In `default`, `Board`'s largest variant is the MMC5 (its 1 KiB
///   of `ExRAM`), so rustc gives the enum a *niche-filling* layout whose tag lives inside that
///   variant, and every dispatch prologue is `movzbl 1355(%rcx); subb $2; movl $5; cmovael` — a
///   literal 5. Inserting a variant before it rewrites that prologue for all 27 arms (MF-2 step 0
///   is the story of what such a reshape costs).
///
///   **With `board-mmc5-exattr-split` there is no niche** and the prologue is one load:
///   [`Board::Mmc5Ext`] is the same 1.4 KiB plus ten bytes, so it overlaps the niche and rustc
///   falls back to a tagged layout (`size_of::<Board>()` 1376 → 1392). Lot MF-LEG-3 measured both
///   and that is **cheaper**, four instructions of prologue against one: PR-1's worst ROM goes
///   from +0.165 % with the niche kept (the variant boxed) to **+0.009 %** without it. Removing
///   the tag from the niche is not the reshape MF-2 warns about, which *moves* it.
/// * The discriminants of the existing boards are their slots in the jump table of every
///   dispatch below. Appending leaves them where they are, so LLVM lays the existing arms out in
///   the same order; inserting in the middle shuffles them. Checked on `Board::ppu_peek` for
///   MF-3's mapper 69: appended, the arms before it are instruction-identical and only the
///   function's shared bounds-check tail changes shape; inserted after `GxRom`, four arms move
///   and their operand offsets change with them.
// Created once at load time, so the size of the MMC5 variant (its ExRAM) costs nothing.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Board {
    /// Mapper 0.
    Nrom(Nrom),
    /// Mapper 1.
    Mmc1(Mmc1),
    /// Mapper 2.
    UxRom(UxRom),
    /// Mapper 3.
    CnRom(CnRom),
    /// Mapper 4.
    Mmc3(Mmc3),
    /// Mapper 5.
    Mmc5(Mmc5),
    /// Mapper 7.
    AxRom(AxRom),
    /// Mappers 9 and 10.
    Mmc2(Mmc2),
    /// Mapper 11.
    ColorDreams(ColorDreams),
    /// Mapper 13.
    CpRom(CpRom),
    /// Mapper 15.
    Mapper015(Mapper015),
    /// Mapper 16.
    BandaiFcg(BandaiFcg),
    /// Mapper 18.
    JalecoSs88006(JalecoSs88006),
    /// Mappers 21, 22, 23, 25 and 27.
    Vrc2Vrc4(Vrc2Vrc4),
    /// Mapper 28.
    Action53(Action53),
    /// Mapper 30.
    UnRom512(UnRom512),
    /// Mapper 32.
    IremG101(IremG101),
    /// Mapper 34.
    Mapper034(Mapper034),
    /// Mapper 41.
    Caltron6In1(Caltron6In1),
    /// Mapper 64.
    Rambo1(Rambo1),
    /// Mapper 66.
    GxRom(GxRom),
    /// Mapper 71.
    Codemasters(Codemasters),
    /// Mappers 87 and 101.
    JalecoJ87(JalecoJ87),
    /// Mapper 156.
    Daou306(Daou306),
    /// Mapper 225.
    Multicart225(Multicart225),
    /// Mapper 228.
    Action52(Action52),
    // Appended from MF-3 on, in the order the boards were added; see the note above.
    /// Mapper 69, Sunsoft FME-7 / 5A / 5B.
    Fme7(Fme7),
    /// Mapper 78, the Irem IF-12 and the Jaleco board of Uchuusen.
    Mapper078(Mapper078),
    /// Mapper 4 submapper 3, the Acclaim MC-ACC: the MMC3's code, with its ÷8 prescaler on A12's
    /// falling edges folded in at compile time (MR-4-3).
    McAcc(McAcc),
    /// Mappers 24 and 26, Konami VRC6.
    Vrc6(Vrc6),
    /// Mapper 19, the Namco 163, and mapper 210, the Namcot 175 and 340 cut from it.
    Namco163(Namco163),
    /// Mapper 85, Konami VRC7.
    Vrc7(Vrc7),
    /// Mapper 206, the Namco 108 / Namcot 109, 118, 119 and the Tengen MIMIC-1, with mappers
    /// 76, 88, 95 and 154 as its four parameters (MF-6a step 1).
    #[cfg(feature = "board-namcot108")]
    Namcot108(Namcot108),
    /// Mappers 33, 89, 93, 97, 140 and 184: the Taito TC0190, both Sunsoft-2 boards, the Irem
    /// TAM-S1, the Jaleco JF-11/14 and Sunsoft-1, **behind one discriminant** (MF-6a step 2).
    /// [`SmallBoard`]'s own note has the measurement that put them there: five variants cost
    /// `Ppu2C02::run_dots` 0.067 % to 0.131 % on eight of lot PR-1's thirteen ROMs in register
    /// pressure alone, and one costs nothing.
    #[cfg(feature = "board-small-boards")]
    SmallBoard(SmallBoard),
    /// The boards whose counter can pull /IRQ, **behind one discriminant**: mapper 73 (Konami
    /// VRC3, MF-6b step 1), mappers 65 and 67 (the Irem H3001 and the Sunsoft-3, MF-6b step 2).
    /// [`IrqBoard`]'s own note has the reasoning, which is
    /// [`SmallBoard`]'s read the other way round — every board in that enum answers *no* to
    /// [`Mapper::irq_asserted`] and therefore shares the empty arm; every board in this one
    /// answers *yes* and can only share the others'.
    /// MF-6a3 step 1 adds the TQROM (119) and the two MMC3 multicarts (47 and 37) to it, and
    /// **this enum has not grown a variant since**, which is the measurement that put them
    /// there: two more `Board` discriminants cost `mmc5` **+8 994 278 instructions over 300
    /// frames (+0.080 %)**, all of it one taken `jmp` per expansion-audio sample, because the
    /// jump table of `Board::expansion_audio_output` — which `NesBus::push_expansion_audio`
    /// inlines whole — grew by two entries and LLVM moved the fall-through off the MMC5's arm.
    /// See [`IrqBoard`]'s own note.
    IrqBoard(IrqBoard),
    /// The **second** enum of boards that are a register decode and nothing else, behind one
    /// discriminant: mapper 77, the Irem LROG017 (MF-6c step 6).
    ///
    /// It exists because [`SmallBoard`] and [`IrqBoard`] are both **full**, which MF-6c steps 2 to
    /// 5 measured four times: one more variant in either puts `Cartridge::default_cpu_read` into
    /// the dearer of its two layouts on `mmc5exram`, **+7 456 756 instructions over 300 frames,
    /// +0.066 %**, against the owner's tolerance of +0.02 % per ROM. R0's decision of 2026-11-06
    /// is to measure **one** new `Board` discriminant for all four of the lot's remaining boards
    /// instead, against MF-6a3 step 1's figure for **two** (`mmc5` +8 994 278, +0.080 %, one taken
    /// `jmp` per expansion-audio sample as the jump table of `Board::expansion_audio_output`
    /// grew); one entry alone had never been measured. This variant is that experiment, and
    /// `docs/progress/MF-6c.md` step 6 has what it cost.
    #[cfg(feature = "board-decode-boards")]
    DecodeBoard(DecodeBoard),
    /// Mapper 5 again: the MMC5 **with extended attribute mode or the vertical split armed**
    /// (lot MF-LEG-3, feature `board-mmc5-exattr-split`).
    ///
    /// A cartridge is created on [`Board::Mmc5`] and stays there until a CPU write arms one of
    /// the two modes, at which point [`Board::intercept_cpu_write`]'s MMC5 arm replaces the
    /// value with this one, every register and memory carried across (see
    /// [`Mmc5Ext::write_arms_substitution`]). **No write ever takes it back**; a reset does, which
    /// starts on the light variant as a power-on does, and so does a state whose block says
    /// neither mode is armed — see [`Board::load_registers`].
    ///
    /// **Unboxed, and not boxed, and that was measured** (`docs/progress/MF-LEG-3.md` step 4).
    /// `Board`'s largest variant is [`Board::Mmc5`] and the enum's tag lives in a niche inside it
    /// (the note above); this variant holds the same 1.4 KiB plus ten bytes, so it overlaps that
    /// niche and rustc gives the enum a **tagged** layout instead — which rewrites the prologue
    /// of every dispatch in this file. The boxed form keeps the niche, and the campaign measured
    /// both: boxed is `metroid` **+0.165 %**, `m1` +0.183 %, `mmc5` +0.634 %; unboxed is
    /// `metroid` **−0.004 %** and twelve of PR-1's thirteen inside ±0.008 %, because a tagged
    /// layout's prologue is **one load** where the niche's is four instructions. The reshape MF-2
    /// step 0 warns about is a reshape that *moves* the tag; removing it is cheaper than keeping
    /// it, on this enum at this size.
    ///
    /// What it costs is one more discriminant in every jump table — and `Mmc5Ext`'s first field
    /// being the light board at **offset 0** is what keeps that from costing anything: the
    /// thirty-three dispatches that forward bind that field, so the two MMC5 arms are one block.
    /// See [`Mmc5Ext::base`] and the two `dispatch!` forms below.
    #[cfg(feature = "board-mmc5-exattr-split")]
    Mmc5Ext(Mmc5Ext),
}

/// Expands `$body` once per variant with the board bound to `$b`, plus two hooks:
///
/// * `mmc5 $m => …` for the [`Board::Mmc5`] arm, which only [`Board::intercept_cpu_write`] uses,
///   that arm being where the run-time switch to [`Board::Mmc5Ext`] happens;
/// * `ext $pattern => …` for the [`Board::Mmc5Ext`] arm, which is the whole point of the two
///   `dispatch!` forms below.
///
/// One list of arms, expanded by all three callers, because a second copy of thirty-seven variant
/// names is a second copy to keep in step.
macro_rules! dispatch_arms {
    ($self:ident, $b:ident => $body:expr, $($mmc5arms:tt)*) => {
        match $self {
            Board::Nrom($b) => $body,
            Board::Mmc1($b) => $body,
            Board::UxRom($b) => $body,
            Board::CnRom($b) => $body,
            Board::Mmc3($b) => $body,
            $($mmc5arms)*
            Board::AxRom($b) => $body,
            Board::Mmc2($b) => $body,
            Board::ColorDreams($b) => $body,
            Board::CpRom($b) => $body,
            Board::Mapper015($b) => $body,
            Board::BandaiFcg($b) => $body,
            Board::JalecoSs88006($b) => $body,
            Board::Vrc2Vrc4($b) => $body,
            Board::Action53($b) => $body,
            Board::UnRom512($b) => $body,
            Board::IremG101($b) => $body,
            Board::Mapper034($b) => $body,
            Board::Caltron6In1($b) => $body,
            Board::Rambo1($b) => $body,
            Board::GxRom($b) => $body,
            Board::Codemasters($b) => $body,
            Board::JalecoJ87($b) => $body,
            Board::Daou306($b) => $body,
            Board::Multicart225($b) => $body,
            Board::Action52($b) => $body,
            Board::Fme7($b) => $body,
            Board::Mapper078($b) => $body,
            Board::McAcc($b) => $body,
            Board::Vrc6($b) => $body,
            Board::Namco163($b) => $body,
            Board::Vrc7($b) => $body,
            #[cfg(feature = "board-namcot108")]
            Board::Namcot108($b) => $body,
            #[cfg(feature = "board-small-boards")]
            Board::SmallBoard($b) => $body,
            Board::IrqBoard($b) => $body,
            #[cfg(feature = "board-decode-boards")]
            Board::DecodeBoard($b) => $body,
        }
    };
}

/// **The forwarding form, and the default: thirty-three of this file's methods.** The two MMC5
/// variants share **one arm**, an or-pattern that binds the light board out of either — directly
/// from [`Board::Mmc5`], and from [`Board::Mmc5Ext`]'s first field, which *is* that light board at
/// offset 0 (`Mmc5Ext::base`, with a `const` assertion on the offset). The full variant does not
/// implement these methods: it is the light board plus ten fields, and this is where that shows.
///
/// **One arm and not two, and the difference is the whole of lot MF-LEG-3's figure.** With two
/// arms the two jump-table entries are two blocks, and three of these dispatches are pinned
/// `#[inline(always)]` chains that cannot absorb that: `Mmc5::on_cpu_cycle` went **out of line**
/// (0 → 310 217 368 instructions over 300 frames of `mmc5exram`, against −301 285 604 in the
/// dispatch), `NesBus::push_expansion_audio` took **+8 934 160** as the expansion-audio table
/// grew, and `Cartridge::try_cpu_read` **+6 868 631** — **+0.218 % on an MMC5 that arms neither
/// mode**. With one arm all three go back to the base commit's figures and that ROM comes out
/// **−0.059 %**. `docs/progress/MF-LEG-3.md` step 4.3 has the four shapes.
///
/// The binding mode does the rest: matching `&Board` binds `$b` as `&Mmc5` and matching
/// `&mut Board` as `&mut Mmc5`, so one macro arm serves the `&self` and `&mut self` methods alike.
macro_rules! dispatch {
    ($self:ident, $b:ident => $body:expr) => {
        dispatch_arms!($self, $b => $body,
            #[cfg(feature = "board-mmc5-exattr-split")]
            Board::Mmc5($b) | Board::Mmc5Ext(Mmc5Ext { base: $b, .. }) => $body,
            #[cfg(not(feature = "board-mmc5-exattr-split"))]
            Board::Mmc5($b) => $body,
        )
    };
}

/// **The overriding form: the eight methods the two substituting modes change.** The full
/// variant's arm binds the whole board, so `$body` reaches `Mmc5Ext`'s own implementation.
///
/// Three of the eight are on the PPU's fetch path — `ppu_peek`, `ppu_read` and
/// `on_ppu_address_bus` — and a distinct arm there costs **nothing**, measured: with the feature
/// on, `Board::ppu_peek` and `Board::ppu_read` are the base commit's to the instruction on every
/// ROM of PR-1's set (64 496 640 and 22 674 330 on `m0`, both builds). That is the whole
/// difference between this lot and MF-LEG-2, where the MMC5's *existing* arm grew by one `bool`
/// test and cost every board one instruction per CHR fetch.
macro_rules! dispatch_ext {
    ($self:ident, $b:ident => $body:expr) => {
        dispatch_arms!($self, $b => $body,
            Board::Mmc5($b) => $body,
            #[cfg(feature = "board-mmc5-exattr-split")]
            Board::Mmc5Ext($b) => $body,
        )
    };
}

impl Mapper for Board {
    fn mapper_number(&self) -> i32 {
        dispatch!(self, b => b.mapper_number())
    }

    fn banks(&self) -> Option<&BankWindows> {
        dispatch!(self, b => b.banks())
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        dispatch!(self, b => b.banks_mut())
    }

    fn save_registers(&self, writer: &mut StateWriter) {
        dispatch_ext!(self, b => b.save_registers(writer));
    }

    /// **The second of the three places the MMC5's variant can change** (lot MF-LEG-3): a state
    /// written while a substituting mode was armed restores [`Board::Mmc5Ext`], whatever variant
    /// the cartridge was running when it was loaded.
    ///
    /// The light board has already parsed the block — the two variants write the **same bytes in
    /// the same order**, the split's three registers riding in the spare bits of `$5104`'s `i32`
    /// (`Mmc5Ext::packed_ex_ram_mode`) — so all that is left is to read that `i32` off the board
    /// and hand it the variant it belongs to. A state written by a build of **any** age therefore
    /// loads, packs' idle savestates included, which is what the owner's point 5 asks for.
    ///
    /// **Which way the variant can move here depends on which state path called.** A savestate
    /// load (`NesCore::restore_state`) builds a **new** cartridge from the ROM, so the board
    /// arrives light and the block alone decides — the variant is a pure function of the state,
    /// which is what makes rewind and run-ahead deterministic. A core-state restore
    /// (`NesCore::restore_core_state`, rewind's and run-ahead's own path, REQ-LOOP-067) loads
    /// into the cartridge already attached, so a light board is promoted here and a full board
    /// stays full — correctly, the full variant rendering a both-modes-off state exactly as the
    /// light one does.
    ///
    /// The test is **after** the dispatch and not inside the MMC5's arm, where
    /// [`Board::intercept_cpu_write`]'s is: this function runs once per state load — a rewind
    /// sample or a run-ahead frame — and one compare there is not a figure, where the write path
    /// is `NesBus::write_internal`'s own body.
    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let loaded = dispatch_ext!(self, b => b.load_registers(reader));
        #[cfg(feature = "board-mmc5-exattr-split")]
        if let Board::Mmc5(board) = self {
            if loaded.is_ok() && Mmc5Ext::state_arms_substitution(board) {
                *self = Board::Mmc5Ext(Mmc5Ext::armed_by_state(board));
            }
        }

        loaded
    }

    /// **The third place the MMC5's variant can change** (lot MF-LEG-3), and the only one that
    /// takes it back unconditionally: a reset starts on the light variant exactly as a power-on
    /// does, so a game that had armed a mode has to arm it again — as it has to write every other
    /// register again.
    fn reset(&mut self, memory: &mut CartridgeMemory) {
        dispatch_ext!(self, b => b.reset(memory));
        #[cfg(feature = "board-mmc5-exattr-split")]
        if let Board::Mmc5Ext(board) = self {
            *self = Board::Mmc5(board.to_light());
        }
    }

    /// A press on the console's RESET button, which **no** cartridge connector pin carries: see
    /// [`Mapper::soft_reset`]. The variant is deliberately *not* taken back here as `reset`
    /// takes it back above — a mapper that cannot see the reset cannot forget a mode the game
    /// armed, so the MMC5's armed variant survives a reset exactly as its registers do.
    fn soft_reset(&mut self, memory: &mut CartridgeMemory) {
        dispatch_ext!(self, b => b.soft_reset(memory));
    }

    /// **`#[inline(always)]`, and it has to stay: this is the last link of the per-CPU-cycle
    /// /IRQ sample, and the only one MF-5b left to the cost model.** `<NesBus as CpuBus>::`
    /// and `Cartridge::irq_asserted` above it carry the attribute; this dispatch did not, so
    /// when the thirty-second variant pushed it past the inliner's budget LLVM gave it a symbol
    /// and twenty-five call sites inside `Cpu6502::step`. MF-5b measured that as a gain — it is
    /// what let `Cpu6502::execute_without_operand` fold into `step` — and on lot PR-1's set, 300
    /// frames with no 3D pack, it is: all thirteen ROMs went down.
    ///
    /// With a pack loaded it is a loss. R0's level-2 run (five commercial games, their packs,
    /// 600 frames, inputs pressed) priced the `callq` at **+56 834 892 instructions on Zelda II
    /// and +97 104 372 on Super Mario Bros.** against the 45.1 M of this dispatch that left
    /// `step`, and both games ended above the baseline. Pinned, with
    /// [`WideExtension::zone_offset`](crate::wide::WideExtension::zone_offset) and
    /// `execute_without_operand`, the five games are 0.123 % to 0.663 % *below* it
    /// (`docs/progress/MF-5b-fix.md`, step 3).
    ///
    /// **Pinning it is not the same as shortening it.** An eleven-arm form with the twenty-one
    /// boards that cannot assert /IRQ folded into one arm is inlined by the cost model on its own,
    /// and LLVM then compiles it to a bit mask plus a table of field offsets rather than a jump
    /// table: cheaper for a board that cannot assert, **+0.698 % on `m4`, +0.464 % on `smb3` and
    /// +0.278 % on `mmc5`** for the ones that can. Measured as variant 7 of the same step; the
    /// thirty-two-arm `dispatch!` is what the boards with an IRQ want.
    #[allow(clippy::inline_always)] // Measured: MF-5b-fix step 3, +56.8 M on Zelda II's pack.
    #[inline(always)]
    fn irq_asserted(&self) -> bool {
        dispatch!(self, b => b.irq_asserted())
    }

    /// **`#[inline(always)]` since MF-6a step 2, and it has to stay.** `NesBus::tick` asks this
    /// of the cartridge once per CPU cycle on a board with expansion audio, through
    /// `Cartridge::expansion_audio_output` and the `expansion_audio` latch; the MMC5 is the one
    /// board of REQ-CORE-075 this build must sound, and `mmc5exram` is in lot PR-1's set.
    ///
    /// The thirty-seventh `Board` variant pushed this dispatch past the inliner's budget and
    /// LLVM gave it a symbol: **0 → 116 144 093 instructions over 300 frames of `mmc5exram`**,
    /// with `NesBus::push_expansion_audio` dropping 44 670 800 as its body left — a net
    /// **+75 937 647, +0.672 % on that ROM**, on a board this lot does not touch. It is the same
    /// story MF-5b step 1 tells about `irq_asserted` one dispatch along, and the same fix: the
    /// chain is pinned rather than shortened, because shortening a dispatch and pinning it have
    /// opposite beneficiaries (PERFORMANCE-HISTORY §5.10).
    #[allow(clippy::inline_always)] // Measured: MF-6a step 2, +75.9 M on an MMC5.
    #[inline(always)]
    fn expansion_audio_output(&self) -> Option<i32> {
        dispatch!(self, b => b.expansion_audio_output())
    }

    fn boot_program(&self, memory: &CartridgeMemory) -> Option<super::mappers::BootProgram> {
        dispatch!(self, b => b.boot_program(memory))
    }

    fn display_phase(&self) -> Option<bool> {
        dispatch!(self, b => b.display_phase())
    }

    fn export_save_area(&self) -> Option<Vec<u8>> {
        dispatch!(self, b => b.export_save_area())
    }

    fn disk_sides(&self) -> usize {
        dispatch!(self, b => b.disk_sides())
    }

    fn disk_side(&self) -> Option<usize> {
        dispatch!(self, b => b.disk_side())
    }

    fn insert_disk(&mut self, side: usize) {
        dispatch!(self, b => b.insert_disk(side));
    }

    fn eject_disk(&mut self) {
        dispatch!(self, b => b.eject_disk());
    }

    fn reads_barcodes(&self) -> bool {
        dispatch!(self, b => b.reads_barcodes())
    }

    fn swipe_barcode(&mut self, digits: &[u8], cycle: i64) -> bool {
        dispatch!(self, b => b.swipe_barcode(digits, cycle))
    }

    fn set_disk_auto_insert(&mut self, enabled: bool) {
        dispatch!(self, b => b.set_disk_auto_insert(enabled));
    }

    fn disk_wanted(&self) -> bool {
        dispatch!(self, b => b.disk_wanted())
    }

    #[cfg(feature = "board-fns")]
    fn fns_modem(&mut self) -> Option<&mut super::mappers::FnsModem> {
        dispatch!(self, b => b.fns_modem())
    }

    fn disk_end_frame(&mut self, header: Option<[u8; 10]>) {
        dispatch!(self, b => b.disk_end_frame(header));
    }

    fn import_save_area(&mut self, data: &[u8]) -> bool {
        dispatch!(self, b => b.import_save_area(data))
    }

    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn snoop_apu_write(&mut self, address: u16, value: u8) -> u8 {
        dispatch!(self, b => b.snoop_apu_write(address, value))
    }

    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_input_write(&mut self, value: u8) {
        dispatch!(self, b => b.vt_input_write(value));
    }

    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_input_read(&self, port: u8, value: u8) -> u8 {
        dispatch!(self, b => b.vt_input_read(port, value))
    }

    fn set_coin(&mut self, held: bool) {
        dispatch!(self, b => b.set_coin(held));
    }

    fn pulse_coin(&mut self, memory: &CartridgeMemory) {
        dispatch!(self, b => b.pulse_coin(memory));
    }

    #[cfg(feature = "board-cpu-ram")]
    fn answers_cpu_ram(&self, memory: &CartridgeMemory) -> bool {
        dispatch!(self, b => b.answers_cpu_ram(memory))
    }

    #[cfg(feature = "board-cpu-ram")]
    fn cpu_ram_read(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        dispatch!(self, b => b.cpu_ram_read(memory, address))
    }

    #[cfg(feature = "board-cpu-ram")]
    fn cpu_ram_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) -> bool {
        dispatch!(self, b => b.cpu_ram_write(memory, address, value))
    }

    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn apu_status(&self, status: u8) -> u8 {
        dispatch!(self, b => b.apu_status(status))
    }

    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn unscramble_opcode(&self, opcode: u8) -> u8 {
        dispatch!(self, b => b.unscramble_opcode(opcode))
    }

    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn take_dac_write(&mut self) -> Option<u8> {
        dispatch!(self, b => b.take_dac_write())
    }

    fn ppu_irq_horizon(&self) -> Option<i64> {
        dispatch!(self, b => b.ppu_irq_horizon())
    }

    fn prg_ram_enabled(&self) -> bool {
        dispatch!(self, b => b.prg_ram_enabled())
    }

    fn prg_ram_writable(&self) -> bool {
        dispatch!(self, b => b.prg_ram_writable())
    }

    /// Not on any read path since lot MF-CART: `Cartridge` asks this once per CPU write and
    /// caches the answer, where its predecessor `prg_ram_offset` was a dispatch inside
    /// `Cartridge::default_cpu_read`.
    fn prg_ram_window(&self, memory: &CartridgeMemory) -> (usize, usize) {
        dispatch!(self, b => b.prg_ram_window(memory))
    }

    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        dispatch!(self, b => b.rom_windows(memory))
    }

    /// The **one** dispatch `Cartridge::refresh_rom_windows` makes, and the reason
    /// [`Mapper::cpu_read_windows`] exists: inside an arm, `rom_windows`, `prg_ram_window` and
    /// `prg_ram_enabled` are that board's own monomorphised bodies and not three more jump
    /// tables (lot MF-CART step 4, which measured the three-dispatch shape at `mm2/core`
    /// +0.005 %).
    fn cpu_read_windows(&self, memory: &CartridgeMemory) -> CpuReadWindows {
        dispatch!(self, b => b.cpu_read_windows(memory))
    }

    /// `#[inline(always)]`, and it has to stay, for the reason [`Mapper::cpu_read_override`]
    /// carries one method below: this dispatch is on **every CPU read of an MMC5 game**, that
    /// board being the one that maps PRG-RAM into $8000-$DFFF so that
    /// `Cartridge::read_rom_window` cannot answer.
    ///
    /// Lot MF-5b step 1 is what pinned it. Adding a thirty-second `Board` variant pushed this
    /// dispatch past the inliner's budget: it left `Cartridge::default_cpu_read` (which went to
    /// **0** exclusive instructions, its body having moved here) and became a call from
    /// `Cartridge::try_cpu_read`, at **+216 245 924 instructions over 300 frames of
    /// `mmc5exram`** against +133 M in its caller and −283 M in `default_cpu_read` — a net
    /// +66 M, 0.58 % of that ROM, on a board the lot does not touch.
    #[allow(clippy::inline_always)] // Measured: MF-5b step 1, +66 M on an MMC5.
    #[inline(always)]
    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        dispatch!(self, b => b.try_read_prg(memory, address))
    }

    /// `#[inline(always)]`, and it has to stay: the MMC5 maps PRG-**RAM** into `$8000`-`$DFFF`,
    /// so `Cartridge::read_rom_window` cannot answer and **every** CPU read of an MMC5 game
    /// reaches this dispatch — about one call per read cycle, where an MMC1 reaches it a few
    /// thousand times in 8.8 million reads. Letting it go out of line turns lot PR-1's −0.73 %
    /// on an MMC5 into **+0.59 %** and is the only thing that made the lot's arrangement lose on
    /// any ROM of its set (`docs/progress/PR-1.md`, step 3). No other board is affected either
    /// way; MF-3b rule 3's "the arm that matters is the empty one" does not apply here, because
    /// what is being priced is the call, not an arm.
    #[allow(clippy::inline_always)] // Measured: lot PR-1 step 3.
    #[inline(always)]
    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        dispatch!(self, b => b.cpu_read_override(memory, address))
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        dispatch!(self, b => b.cpu_peek_override(memory, address))
    }

    /// **Where the MMC5's two substituting modes are armed** (lot MF-LEG-3). The cartridge runs
    /// [`Board::Mmc5`] — `04731c86`'s board, to the instruction — until a write arms one of them,
    /// and that write is the one chance to notice: a game cannot reach either mode without
    /// writing `$5104` with mode %01 or `$5200` with bit 7 set, and both go through this board.
    ///
    /// **The test is inside the MMC5's own arm, and nowhere else.** This function is inlined into
    /// `Cartridge::cpu_write` and `NesBus::write_internal`, which are one body as far as every
    /// measurement of this project is concerned, so a test before or after the dispatch would be
    /// a test on every board's write path — and MF-LEG-2 step 4 priced a single `bool` on the
    /// cartridge's common write path at **+610 864 instructions on `smb3`**. No other arm of the
    /// thirty-seven changes, and with the feature off the `cfg` takes the whole thing out.
    ///
    /// The `Board` value is replaced in place and every register, memory, counter and flag goes
    /// with it ([`Mmc5Ext::armed_by_write`]). `Cartridge::cpu_write` then calls
    /// `refresh_rom_windows` on the write this returns `true` for, which refreshes the cached
    /// nametable pages of a board whose tables vary — mapper 5 is in that list — so the new
    /// variant's `SERVED_BY_CARTRIDGE` answers reach the PPU on the very next fetch.
    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        dispatch_arms!(self, b => b.intercept_cpu_write(memory, address, value),
        Board::Mmc5(board) => {
            let handled = board.intercept_cpu_write(memory, address, value);
            #[cfg(feature = "board-mmc5-exattr-split")]
            if Mmc5Ext::write_arms_substitution(address, value) {
                // `board`'s borrow of `*self` ends above; the construction of the full board
                // is `inline(never)`, so none of its 1.4 KiB lands in this frame.
                if let Board::Mmc5(light) = &*self {
                    *self = Board::Mmc5Ext(Mmc5Ext::armed_by_write(light, address, value));
                }
            }

            handled
        },
        #[cfg(feature = "board-mmc5-exattr-split")]
        Board::Mmc5Ext(b) => b.intercept_cpu_write(memory, address, value),
        )
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        dispatch!(self, b => b.write_register(memory, address, value));
    }

    fn ppu_read(&mut self, memory: &mut CartridgeMemory, address: u16, fetch: ChrFetch) -> u8 {
        dispatch_ext!(self, b => b.ppu_read(memory, address, fetch))
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, fetch: ChrFetch) -> u8 {
        dispatch_ext!(self, b => b.ppu_peek(memory, address, fetch))
    }

    fn chr_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        dispatch!(self, b => b.chr_view(memory))
    }

    fn chr_peek_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        dispatch!(self, b => b.chr_peek_view(memory))
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        dispatch_ext!(self, b => b.ppu_write(memory, address, value));
    }

    fn chr_latch_state(&self) -> i32 {
        dispatch!(self, b => b.chr_latch_state())
    }

    fn set_chr_latch_state(&mut self, state: i32) {
        dispatch!(self, b => b.set_chr_latch_state(state));
    }

    fn advance_chr_latch(&mut self, pattern_table: i32, tile: i32) {
        dispatch!(self, b => b.advance_chr_latch(pattern_table, tile));
    }

    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, clock: i64) {
        dispatch_ext!(self, b => b.on_ppu_address_bus(memory, address, clock));
    }

    fn after_state_load(&mut self, last_nametable_read: Option<u16>) {
        dispatch_ext!(self, b => b.after_state_load(last_nametable_read));
    }

    fn on_ppu_control(&mut self, control: u8) {
        dispatch!(self, b => b.on_ppu_control(control));
    }

    fn on_ppu_scanline(&mut self, memory: &mut CartridgeMemory, scanline: i32, rendering: bool) {
        dispatch!(self, b => b.on_ppu_scanline(memory, scanline, rendering));
    }

    fn nametable_page(&self, table: i32) -> i32 {
        dispatch_ext!(self, b => b.nametable_page(table))
    }

    /// **Exactly two boards may override [`Mapper::read_nametable`], and a third costs every
    /// game.** Lot MF-5a measured it: this dispatch is folded into
    /// `Ppu2C02::read_nametable_inner` behind its `page == SERVED_BY_CARTRIDGE` test, and with
    /// two distinct arm bodies — the MMC5's `ExRAM`/fill and the UNROM 512's four-screen
    /// CHR-RAM — LLVM answers "not me" with a bitset: `movl $imm, %r9d`, `btl %ecx, %r9d`,
    /// `jae`.
    ///
    /// Giving the VRC6 an arm of its own for the `N`-set CHR-ROM nametables made that a **jump
    /// table**, and the extra register pressure grew `read_nametable_inner`'s prologue from
    /// `pushq %rsi / subq $32` to `pushq %rsi / pushq %rbx / subq $40` — two instructions and
    /// 8 bytes of stack **on every nametable fetch of every board**. `#[inline(always)]` here
    /// and on `Cartridge::read_nametable` does not help; it only moves the boundary (132
    /// instructions → 83, then 80, then 116, never back to 132). Shrinking the new arm to one
    /// indexed load, the shape the UNROM 512's already has, does not help either: the trigger is
    /// the third distinct body, not its size.
    ///
    /// So the VRC6 does not override it, and `$B003`'s `N` is left as **Q-123**. A board that
    /// needs its own nametables from here on has to reuse one of the two existing arms, or the
    /// `SERVED_BY_CARTRIDGE` path needs redesigning so that the data source is a cached slice on
    /// `Cartridge` rather than an arm of this enum — which the MMC5's fill mode, being computed
    /// and not a slice, is what makes awkward.
    fn read_nametable(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        dispatch!(self, b => b.read_nametable(memory, address))
    }

    /// **Not a `dispatch!`, deliberately** (lot MF-LEG-2). The paragraph above is the reason:
    /// `read_nametable`'s dispatch holds exactly two distinct arm bodies and a third makes it a
    /// jump table whose register pressure costs *every* board two instructions per nametable
    /// fetch. So this one tests for the single board that overrides the method — the MMC5 with a
    /// substituting mode armed, i.e. [`Board::Mmc5Ext`] — and hands everything else to
    /// `read_nametable` unchanged, which keeps that function and its bitset exactly as they are.
    ///
    /// **The test is for the full variant and not for the MMC5** (lot MF-LEG-3), which is what
    /// makes these six methods free for a game that arms neither mode: that game is
    /// [`Board::Mmc5`], and [`Board::Mmc5`] takes the same `_` arm as an NROM.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn read_nametable_from_vram(&self, memory: &CartridgeMemory, address: u16, vram: &[u8]) -> u8 {
        match self {
            Board::Mmc5Ext(board) => board.read_nametable_from_vram(memory, address, vram),
            // MAPPERS-N: one arm, out of line, for every `IrqBoard` that serves its own tables
            // (284, 682), so that this dispatch keeps a single extra body whatever their number.
            #[cfg(any(feature = "board-284", feature = "board-682", feature = "board-mxm"))]
            Board::IrqBoard(board) => board.served_nametable(memory, address, vram),
            _ => self.read_nametable(memory, address),
        }
    }

    /// The same shape and the same reason as [`Board::read_nametable_from_vram`]: one test for
    /// the full MMC5 variant, `None` for every other board — the light MMC5 included, which
    /// keeps the byte itself (`ExRAM`) or drops it (fill mode) exactly as it did before.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn nametable_write_offset(&self, address: u16) -> Option<usize> {
        match self {
            Board::Mmc5Ext(board) => board.nametable_write_offset(address),
            #[cfg(feature = "board-284")]
            Board::IrqBoard(IrqBoard::Drip(board)) => board.nametable_write_offset(address),
            #[cfg(feature = "board-682")]
            Board::IrqBoard(IrqBoard::Rainbow(board)) => board.nametable_write_offset(address),
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm(board)) => board.nametable_write_offset(address),
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm128(board)) => board.nametable_write_offset(address),
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm0(board)) => board.nametable_write_offset(address),
            _ => None,
        }
    }

    /// One `Board` test rather than a `dispatch!`, for [`Board::read_nametable_from_vram`]'s
    /// reason — and these three are on the **tile capture**'s path, which
    /// `Ppu2C02::read_pattern_planes` sits on: the function lot MF-2 built
    /// `read_nametable_inner`'s `#[inline(never)]` shield for.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn substitutes_background_tiles(&self) -> bool {
        match self {
            Board::Mmc5Ext(board) => board.substitutes_background_tiles(),
            #[cfg(feature = "board-284")]
            Board::IrqBoard(IrqBoard::Drip(board)) => board.substitutes_background_tiles(),
            #[cfg(feature = "board-682")]
            Board::IrqBoard(IrqBoard::Rainbow(board)) => board.substitutes_background_tiles(),
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm(board)) => board.substitutes_background_tiles(),
            _ => false,
        }
    }

    /// The MXM-1 alone (lot WAG-FORMERDAWN): whether it gives this row's background rows.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn gives_background_rows(&self) -> bool {
        match self {
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm(board)) => board.gives_background_rows(),
            _ => false,
        }
    }

    /// The MXM-1 alone (lot WAG-FORMERDAWN): its background rows as its substitution draws them.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn captured_background_rows(
        &self,
        memory: &CartridgeMemory,
        address: u16,
        tile: u8,
        lap: i32,
        pattern_table: u16,
    ) -> Option<[[u8; 3]; 8]> {
        match self {
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm(board)) => {
                board.captured_background_rows(memory, address, tile, lap, pattern_table)
            }
            _ => {
                let _ = (memory, address, tile, lap, pattern_table);
                None
            }
        }
    }

    #[cfg(feature = "board-mmc5-exattr-split")]
    fn background_capture_state(&self) -> u64 {
        match self {
            Board::Mmc5Ext(board) => board.background_capture_state(),
            #[cfg(feature = "board-284")]
            Board::IrqBoard(IrqBoard::Drip(board)) => board.background_capture_state(),
            #[cfg(feature = "board-682")]
            Board::IrqBoard(IrqBoard::Rainbow(board)) => board.background_capture_state(),
            _ => 0,
        }
    }

    #[cfg(feature = "board-mmc5-exattr-split")]
    fn set_background_capture_state(&mut self, state: u64) {
        match self {
            Board::Mmc5Ext(board) => board.set_background_capture_state(state),
            #[cfg(feature = "board-284")]
            Board::IrqBoard(IrqBoard::Drip(board)) => board.set_background_capture_state(state),
            #[cfg(feature = "board-682")]
            Board::IrqBoard(IrqBoard::Rainbow(board)) => board.set_background_capture_state(state),
            _ => {}
        }
    }

    #[cfg(feature = "board-mmc5-exattr-split")]
    fn position_captured_background_tile(&mut self, address: u16, column: i32, line: i32) {
        match self {
            Board::Mmc5Ext(board) => board.position_captured_background_tile(address, column, line),
            #[cfg(feature = "board-284")]
            Board::IrqBoard(IrqBoard::Drip(board)) => {
                board.position_captured_background_tile(address, column, line);
            }
            #[cfg(feature = "board-682")]
            Board::IrqBoard(IrqBoard::Rainbow(board)) => {
                board.position_captured_background_tile(address, column, line);
            }
            _ => {}
        }
    }

    fn write_nametable(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        dispatch!(self, b => b.write_nametable(memory, address, value));
    }

    /// One arm, the Rainbow's: no other board snoops the console's bus.
    #[cfg(any(feature = "board-682", feature = "board-mxm"))]
    fn snoop_cpu_bus_write(&mut self, address: u16, value: u8) {
        match self {
            #[cfg(feature = "board-682")]
            Board::IrqBoard(IrqBoard::Rainbow(board)) => board.snoop_cpu_bus_write(address, value),
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm(board)) => board.snoop_cpu_bus_write(address, value),
            #[cfg(feature = "board-mxm")]
            Board::IrqBoard(IrqBoard::Mxm0(board)) => board.snoop_cpu_bus_write(address, value),
            _ => {}
        }
    }

    #[cfg(feature = "board-682")]
    fn set_network_enabled(&mut self, enabled: bool) {
        if let Board::IrqBoard(IrqBoard::Rainbow(board)) = self {
            board.set_network_enabled(enabled);
        }
    }

    #[cfg(feature = "board-682")]
    fn snoop_cpu_bus_read(&mut self, address: u16) -> Option<u8> {
        match self {
            Board::IrqBoard(IrqBoard::Rainbow(board)) => board.snoop_cpu_bus_read(address),
            _ => None,
        }
    }

    fn on_cpu_cycle(&mut self, memory: &mut CartridgeMemory) {
        dispatch!(self, b => b.on_cpu_cycle(memory));
    }

    /// The `MXM-1` alone; cold (one call per `EverDrive` file read).
    fn takes_file_stream(&self) -> bool {
        #[cfg(feature = "board-mxm")]
        match self {
            Board::IrqBoard(IrqBoard::Mxm(board)) => return board.takes_file_stream(),
            Board::IrqBoard(IrqBoard::Mxm128(board)) => return board.takes_file_stream(),
            _ => {}
        }
        false
    }

    fn file_stream(&mut self, memory: &mut CartridgeMemory, position: u64, data: &[u8]) {
        #[cfg(feature = "board-mxm")]
        match self {
            Board::IrqBoard(IrqBoard::Mxm(board)) => return board.file_stream(memory, position, data),
            Board::IrqBoard(IrqBoard::Mxm128(board)) => return board.file_stream(memory, position, data),
            _ => {}
        }
        let _ = (memory, position, data);
    }

    #[cfg(feature = "board-365")]
    fn keyboard_row(&self) -> Option<u8> {
        dispatch!(self, b => b.keyboard_row())
    }

    #[cfg(feature = "board-bbk")]
    fn see_ppu_register_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        dispatch!(self, b => b.see_ppu_register_write(memory, address, value));
    }

    #[cfg(feature = "board-drpcjr")]
    fn see_ppu_data_write(&mut self, v: u16, value: u8) {
        dispatch!(self, b => b.see_ppu_data_write(v, value));
    }

    #[cfg(feature = "board-bbk")]
    fn sync_ppu_position(&mut self, line: i32, dot: i32, lines: i32, pal: bool) {
        dispatch!(self, b => b.sync_ppu_position(line, dot, lines, pal));
    }

    fn set_input_word(&mut self, word: u16) {
        dispatch!(self, b => b.set_input_word(word));
    }

    fn set_microphone(&mut self, heard: bool) {
        dispatch!(self, b => b.set_microphone(heard));
    }
}

/// How the hot path of a frame reaches the cartridge's board (lot CORE-2,
/// `docs/design/CORE-TIERS.md`, "D. One generic hot path, specialised per popular board").
///
/// [`AnyBoard`] is every board through the [`Board`] dispatch: the path every game took before
/// the lot, and still the one every board outside the specialised table takes. A specialised kind
/// names **one** concrete board, so that the CPU, PPU and bus code compiled for it calls that
/// board directly, with no dispatch and with the board's code inlined into the fetches. The
/// source of the CPU, the PPU, the bus and the boards is written once; the compiler makes the
/// copies.
///
/// **The one rule**: a frame runs through a specialised kind only while the board is that
/// variant ([`BoardKind::matches`], checked when the frame starts), and nothing in the hot path
/// reaches the board other than through this trait. A board that changes variant mid-frame (the
/// MMC5's light board arming its split) ends the specialised run at that instruction.
pub trait BoardKind {
    /// The board this kind reaches.
    type B: Mapper;

    /// Whether a CPU write can turn the board into another variant (the MMC5's light board arming
    /// its split or extended attributes): the frame's loop then checks [`Self::matches`] after
    /// every instruction and hands the rest of the frame back to `with_board_kind!`.
    const SWITCHES: bool = false;

    /// Whether this is the Fidélité+ copy of the path ([`Fid`], lot FIDPLUS-A): a constant, so
    /// the standard copies carry no test and no call of the Fidélité+ code.
    const FIDELITY_PLUS: bool = false;

    /// Whether this kind's board may answer [`Cartridge::SERVED_BY_CARTRIDGE`] for a nametable
    /// (lot MAPPERS-N). `false` for the six one-board kinds of `board_kind!` (NROM, MMC1, `UxROM`,
    /// `CNROM`, MMC3, `AxROM`): none of those boards serves its own tables, so
    /// `Ppu2C02::read_nametable_inner::<K>` holds **no code at all** for that branch on their
    /// paths. Callgrind of Mega Man 2 and Zelda II showed why it matters: even a cold call there
    /// gave the function a stack frame on every nametable fetch, +0.046 % `core`. A kind whose
    /// board may serve (the dispatch, the MMC5s) keeps the default `true`.
    ///
    /// [`Cartridge::SERVED_BY_CARTRIDGE`]: super::Cartridge::SERVED_BY_CARTRIDGE
    const SERVES_NAMETABLES: bool = true;

    /// Whether a VS. System image may run on this kind (lot MAPPERS-N): `true` for [`AnyBoard`]
    /// alone, because `NesCore` sends every VS image to the generic path whatever its board
    /// (`NesBus::is_vs_image`). The bus's VS quirks (`$2002` identifier, `$2000`/`$2001` swap,
    /// palette remap) are then compiled out of every specialised path: callgrind of Zelda II
    /// (MMC1) measured the one test left on `NesBus::read_cycle_as::<Mmc1Kind>` at +3.0 M
    /// instructions over 300 frames (+0.045 % `core`).
    const RUNS_VS: bool = false;

    /// Whether this kind's CPU reads of `$8000-$FFFF` go through the Game Genie's patches
    /// ([`PatchedBoard`], lot CHEATS): `true` for that kind alone, which the frame takes while a
    /// code is on, so every other path holds no test for them.
    const PATCHES_ROM: bool = false;

    /// Whether this kind's board may watch the PPU address bus (lot C3c-bus): `false` for the
    /// five one-board kinds whose board never does (NROM, MMC1, `UxROM`, `CNROM`, `AxROM`), so
    /// that the bus events added for the boards that do — the sprite phase's garbage nametable
    /// fetches, the idle dot's pattern address — are no code at all on their paths. Callgrind
    /// of Mega Man 2 put those calls, latch test included, at +29 M over 300 frames.
    const WATCHES_BUS: bool = true;

    /// Whether this kind's board looks at nothing on the bus but **A12's level** (the MMC3 and
    /// its family): an address that cannot change A12 — the second of two nametable fetches in
    /// a row — is then no event for it, and the PPU leaves the call out. Callgrind of Super Mario
    /// Bros. 3: the sprite phase's eight second garbage fetches a line were +18 M over 300
    /// frames of A12 watcher calls that never moved it.
    const A12_ONLY: bool = false;

    /// Whether this is the fast core's copy of the path ([`Fast`], lot FAST-1,
    /// `docs/design/FAST-CORE.md`): a constant, so the standard and Fidélité+ copies carry no
    /// test and no call of the fast code.
    const FAST: bool = false;

    /// Whether this kind's board is UMC's UM6578 (lot UM6578, `docs/progress/UM6578.md`): the
    /// chip's own PPU, 8 KiB of CPU RAM and DMA. A constant, `true` for [`Um6578Kind`] alone (and
    /// its [`Fid`] copy), so every UM6578 branch of the bus and the PPU is no code at all on every
    /// other path, the generic one included.
    const UM6578: bool = false;

    /// Whether a famiclone whose CPU fetches its opcodes scrambled (the `OneBus` 256 submappers
    /// 10-15, NES20DB step 7) may run on this kind: `true` for [`AnyBoard`] and [`PatchedBoard`],
    /// the only kinds such a board runs on, so the specialised paths hold no test for it.
    const SCRAMBLES_OPCODES: bool = false;

    /// Whether this kind's board is a V.R. Technology `OneBus` famiclone (256, 436, NES20DB step
    /// 7b): the VT PPU (4 bpp, the extended address bits, the 256-byte palette and its 12-bit
    /// colour). `true` for [`OneBusKind`] alone, so no other path holds its tests.
    const VT: bool = false;

    /// Whether this kind's board is the Bit-79 computer (NES20DB lot 10b): its own 8 KiB of CPU
    /// RAM, its `$3000-$3FFF` ports and its printer on `$4017`. `true` for [`Bit79Kind`] alone,
    /// so no other path holds a test for them.
    const BIT79: bool = false;

    /// Whether this kind's cartridge answers the console's RAM addresses (NES20DB lot 10h, the
    /// NES Test Station): `true` for [`CartRamKind`] alone (and its [`Fid`] copy), so the test
    /// in the RAM read and write is no code at all on every other path.
    const CART_RAM: bool = false;

    /// Whether the PPU is caught up before the CPU reads the cartridge's `$5000-$5FFF` and its
    /// NMI vector (lot MXM-FAST): `true` for [`MxmKind`] alone, whose board answers those reads
    /// from state its PPU fetches move (the scanline, the IRQ phase) and whose NMI vector read
    /// resets its fetch detector, so that the PPU may run behind the CPU on its path. No code on
    /// any other path.
    const SYNC_CART_READS: bool = false;

    /// Whether the APU may lag on this kind's path although the board has expansion audio (lot
    /// MXM-FAST): `true` for [`MxmKind`] alone, whose `M` only moves when its chip renders a
    /// sample, so the APU can run in batches as long as [`BoardKind::expansion_quiet`] holds. No
    /// code on any other path.
    const BATCHES_EXPANSION_AUDIO: bool = false;

    /// How many more cycles the APU may lag before it must be caught up because the board's `M`
    /// may move (lot MXM-FAST): the CPU cycles after the next one whose board step leaves `M`
    /// as it is. Read only where [`BoardKind::BATCHES_EXPANSION_AUDIO`] is set.
    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    #[must_use]
    fn expansion_quiet(_board: &Board) -> u32 {
        0
    }

    /// The Bit-79 board, on [`Bit79Kind`]'s path; `None` on every other (NES20DB lot 10b).
    #[cfg(feature = "board-bit79")]
    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn bit79(_board: &mut Board) -> Option<&mut crate::cartridges::mappers::Bit79> {
        None
    }

    /// The UM6578 board, on [`Um6578Kind`]'s path; `None` on every other (lot UM6578).
    #[cfg(feature = "board-405")]
    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn um6578(_board: &mut Board) -> Option<&mut crate::cartridges::mappers::Um6578> {
        None
    }

    /// Whether `board` is this kind's variant.
    fn matches(board: &Board) -> bool;

    /// The board, for a call that only reads it.
    fn board(board: &Board) -> &Self::B;

    /// The board, for a call that changes it.
    fn board_mut(board: &mut Board) -> &mut Self::B;
}

/// The Fidélité+ copy of the path of the board kind `K` (lot FIDPLUS-A,
/// `docs/design/HALF-CYCLE.md`): the same board, reached as `K` reaches it, with
/// [`BoardKind::FIDELITY_PLUS`] set. The Fidélité+ frame loop lends the CPU a bus of this kind,
/// and the compiler makes a copy of the bus and PPU code for it; the standard copies are what
/// they were before the lot, which `Ppu2C02::run_dots` showed is the only way to keep them so
/// (every runtime test or extra call site there cost 0.5 to 3.7 %, callgrind).
pub struct Fid<K>(std::marker::PhantomData<K>);

impl<K: BoardKind> BoardKind for Fid<K> {
    type B = K::B;
    const SWITCHES: bool = K::SWITCHES;
    const FIDELITY_PLUS: bool = true;
    const PATCHES_ROM: bool = K::PATCHES_ROM;
    // The VS quirks of the kind it copies: without it the Fidelite+ copy of the generic path
    // left them out (fix/vs-paths).
    const RUNS_VS: bool = K::RUNS_VS;
    const WATCHES_BUS: bool = K::WATCHES_BUS;
    const A12_ONLY: bool = K::A12_ONLY;
    // Lot UM6578: a UM6578 game under Fidelite+ still runs the chip's own PPU and bus.
    const UM6578: bool = K::UM6578;
    const SCRAMBLES_OPCODES: bool = K::SCRAMBLES_OPCODES;
    const VT: bool = K::VT;
    const BIT79: bool = K::BIT79;
    const CART_RAM: bool = K::CART_RAM;
    const SYNC_CART_READS: bool = K::SYNC_CART_READS;
    const BATCHES_EXPANSION_AUDIO: bool = K::BATCHES_EXPANSION_AUDIO;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn expansion_quiet(board: &Board) -> u32 {
        K::expansion_quiet(board)
    }

    #[cfg(feature = "board-405")]
    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn um6578(board: &mut Board) -> Option<&mut crate::cartridges::mappers::Um6578> {
        K::um6578(board)
    }

    #[cfg(feature = "board-bit79")]
    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn bit79(board: &mut Board) -> Option<&mut crate::cartridges::mappers::Bit79> {
        K::bit79(board)
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        K::matches(board)
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &Self::B {
        K::board(board)
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut Self::B {
        K::board_mut(board)
    }
}

/// The fast core's copy of the path of the board kind `K` (lot FAST-1,
/// `docs/design/FAST-CORE.md`): the same board, reached as `K` reaches it, with
/// [`BoardKind::FAST`] set. Only the boards of [`with_fast_board_kind!`] get one.
pub struct Fast<K>(std::marker::PhantomData<K>);

impl<K: BoardKind> BoardKind for Fast<K> {
    type B = K::B;
    const SWITCHES: bool = K::SWITCHES;
    const SERVES_NAMETABLES: bool = K::SERVES_NAMETABLES;
    const WATCHES_BUS: bool = K::WATCHES_BUS;
    const A12_ONLY: bool = K::A12_ONLY;
    const FAST: bool = true;
    const SCRAMBLES_OPCODES: bool = K::SCRAMBLES_OPCODES;
    const VT: bool = K::VT;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        K::matches(board)
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &Self::B {
        K::board(board)
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut Self::B {
        K::board_mut(board)
    }
}

/// Every board, through the [`Board`] dispatch, with the Game Genie's patches on the CPU's reads
/// of `$8000-$FFFF` (lot CHEATS): the path of a frame while a code is on, whatever the board.
pub enum PatchedBoard {}

impl BoardKind for PatchedBoard {
    type B = Board;

    const RUNS_VS: bool = true;
    const PATCHES_ROM: bool = true;
    const SCRAMBLES_OPCODES: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(_: &Board) -> bool {
        true
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &Board {
        board
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut Board {
        board
    }
}

/// NES20DB lot 10h: every board through the [`Board`] dispatch, as [`AnyBoard`], with
/// [`BoardKind::CART_RAM`] set — the path of a cartridge that answers the console's RAM
/// addresses, chosen per frame by [`crate::cartridges::Cartridge::answers_cpu_ram`].
#[cfg(feature = "board-cpu-ram")]
pub enum CartRamKind {}

#[cfg(feature = "board-cpu-ram")]
impl BoardKind for CartRamKind {
    type B = Board;

    const CART_RAM: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(_: &Board) -> bool {
        true
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &Board {
        board
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut Board {
        board
    }
}

/// Every board, through the [`Board`] dispatch.
pub enum AnyBoard {}

impl BoardKind for AnyBoard {
    type B = Board;

    const RUNS_VS: bool = true;
    const SCRAMBLES_OPCODES: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(_: &Board) -> bool {
        true
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &Board {
        board
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut Board {
        board
    }
}

/// A specialised kind: one [`Board`] variant. The `unreachable!` arm costs a compare and a
/// never-taken branch where the dispatch paid an indirect jump; it cannot be reached as long as
/// the rule of [`BoardKind`] holds, and it panics rather than read the wrong board if it ever is.
macro_rules! board_kind {
    ($(#[$doc:meta])* $kind:ident, $board:ident) => {
        board_kind!($(#[$doc])* $kind, $board, false, false, false);
    };
    ($(#[$doc:meta])* $kind:ident, $board:ident, $serves:literal, $watches:literal) => {
        board_kind!($(#[$doc])* $kind, $board, $serves, $watches, false);
    };
    (
        $(#[$doc:meta])* $kind:ident, $board:ident, $serves:literal, $watches:literal,
        $a12_only:literal
    ) => {
        $(#[$doc])*
        pub enum $kind {}

        impl BoardKind for $kind {
            type B = $board;

            // See `BoardKind::SERVES_NAMETABLES`: `false` unless the invocation says otherwise
            // (the full MMC5, `Mmc5ExtKind`, serves all four tables).
            const SERVES_NAMETABLES: bool = $serves;

            // See `BoardKind::WATCHES_BUS`: `false` unless the invocation says otherwise (the
            // MMC3's A12 counter, the full MMC5's scanline detection).
            const WATCHES_BUS: bool = $watches;

            // See `BoardKind::A12_ONLY`: the MMC3's kind alone.
            const A12_ONLY: bool = $a12_only;

            #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
            #[inline(always)]
            fn matches(board: &Board) -> bool {
                matches!(board, Board::$board(_))
            }

            #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
            #[inline(always)]
            fn board(board: &Board) -> &$board {
                match board {
                    Board::$board(b) => b,
                    _ => unreachable!(concat!("the frame runs on ", stringify!($kind))),
                }
            }

            #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
            #[inline(always)]
            fn board_mut(board: &mut Board) -> &mut $board {
                match board {
                    Board::$board(b) => b,
                    _ => unreachable!(concat!("the frame runs on ", stringify!($kind))),
                }
            }
        }
    };
}

/// NES20DB step 7b: the `OneBus` famiclones (mappers 256 and 436), whose PPU is the VT's
/// (`BoardKind::VT`) and whose CPU may fetch scrambled opcodes.
#[cfg(any(feature = "board-256", feature = "board-436"))]
pub enum OneBusKind {}

#[cfg(any(feature = "board-256", feature = "board-436"))]
impl BoardKind for OneBusKind {
    type B = super::mappers::IrqP;

    const SCRAMBLES_OPCODES: bool = true;
    const VT: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        matches!(board, Board::IrqBoard(super::mappers::IrqBoard::IrqP(p)) if p.has_one_bus())
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &super::mappers::IrqP {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::IrqP(b)) => b,
            _ => unreachable!("the frame runs on OneBusKind"),
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut super::mappers::IrqP {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::IrqP(b)) => b,
            _ => unreachable!("the frame runs on OneBusKind"),
        }
    }
}

/// **The table of specialised boards** (lot CORE-2): the one place that says which boards get a
/// path of their own. The board is looked at first (its borrow ends there), then `$run` is
/// expanded once per entry with `$kind` naming that board's kind, and once more with
/// [`AnyBoard`] for every other board. A board joins the table only when its own measurement
/// shows a gain (`docs/design/CORE-TIERS.md`).
macro_rules! with_board_kind {
    ($board:expr, $kind:ident => $run:expr) => {{
        let entry: u8 =
            match $board {
                $crate::cartridges::Board::Nrom(_) => 1,
                $crate::cartridges::Board::Mmc3(_) => 2,
                $crate::cartridges::Board::Mmc1(_) => 3,
                $crate::cartridges::Board::UxRom(_) => 4,
                $crate::cartridges::Board::CnRom(_) => 5,
                $crate::cartridges::Board::AxRom(_) => 6,
                $crate::cartridges::Board::Mmc5(_) => 7,
                #[cfg(feature = "board-mmc5-exattr-split")]
                $crate::cartridges::Board::Mmc5Ext(_) => 8,
                #[cfg(feature = "board-405")]
                $crate::cartridges::Board::IrqBoard(
                    $crate::cartridges::mappers::IrqBoard::Um6578(_),
                ) => 9,
                #[cfg(any(feature = "board-256", feature = "board-436"))]
                $crate::cartridges::Board::IrqBoard(
                    $crate::cartridges::mappers::IrqBoard::IrqP(p),
                ) if p.has_one_bus() => 10,
                #[cfg(feature = "board-bit79")]
                $crate::cartridges::Board::IrqBoard(
                    $crate::cartridges::mappers::IrqBoard::Bit79(_),
                ) => 11,
                // Lot MXM-FAST: the MXM-1 only while `emu.mxm_fast` is on; off, it stays on the
                // generic path, which is the reference.
                #[cfg(feature = "board-mxm")]
                $crate::cartridges::Board::IrqBoard(
                    $crate::cartridges::mappers::IrqBoard::Mxm(b),
                ) if b.is_fast() => 12,
                _ => 0,
            };
        match entry {
            1 => {
                type $kind = $crate::cartridges::NromKind;
                $run
            }
            2 => {
                type $kind = $crate::cartridges::Mmc3Kind;
                $run
            }
            3 => {
                type $kind = $crate::cartridges::Mmc1Kind;
                $run
            }
            4 => {
                type $kind = $crate::cartridges::UxRomKind;
                $run
            }
            5 => {
                type $kind = $crate::cartridges::CnRomKind;
                $run
            }
            6 => {
                type $kind = $crate::cartridges::AxRomKind;
                $run
            }
            7 => {
                type $kind = $crate::cartridges::Mmc5Kind;
                $run
            }
            #[cfg(feature = "board-mmc5-exattr-split")]
            8 => {
                type $kind = $crate::cartridges::Mmc5ExtKind;
                $run
            }
            #[cfg(feature = "board-405")]
            9 => {
                type $kind = $crate::cartridges::Um6578Kind;
                $run
            }
            #[cfg(any(feature = "board-256", feature = "board-436"))]
            10 => {
                type $kind = $crate::cartridges::OneBusKind;
                $run
            }
            #[cfg(feature = "board-bit79")]
            11 => {
                type $kind = $crate::cartridges::Bit79Kind;
                $run
            }
            #[cfg(feature = "board-mxm")]
            12 => {
                type $kind = $crate::cartridges::MxmKind;
                $run
            }
            _ => {
                type $kind = $crate::cartridges::AnyBoard;
                $run
            }
        }
    }};
}
pub(crate) use with_board_kind;

/// **The table of the fast core's boards** (lot FAST-1, `docs/design/FAST-CORE.md`): `$run` is
/// expanded once per entry with `$kind` naming `Fast<that board's kind>`, and `$other` is the
/// value for every board without a fast path (the frame then runs the standard loop).
macro_rules! with_fast_board_kind {
    ($board:expr, $kind:ident => $run:expr, $other:expr) => {{
        let entry: u8 = match $board {
            $crate::cartridges::Board::Nrom(_) => 1,
            $crate::cartridges::Board::Mmc1(_) => 2,
            $crate::cartridges::Board::UxRom(_) => 3,
            $crate::cartridges::Board::CnRom(_) => 4,
            $crate::cartridges::Board::AxRom(_) => 5,
            $crate::cartridges::Board::Mmc3(_) => 6,
            _ => 0,
        };
        match entry {
            1 => {
                type $kind = $crate::cartridges::Fast<$crate::cartridges::NromKind>;
                $run
            }
            2 => {
                type $kind = $crate::cartridges::Fast<$crate::cartridges::Mmc1Kind>;
                $run
            }
            3 => {
                type $kind = $crate::cartridges::Fast<$crate::cartridges::UxRomKind>;
                $run
            }
            4 => {
                type $kind = $crate::cartridges::Fast<$crate::cartridges::CnRomKind>;
                $run
            }
            5 => {
                type $kind = $crate::cartridges::Fast<$crate::cartridges::AxRomKind>;
                $run
            }
            6 => {
                type $kind = $crate::cartridges::Fast<$crate::cartridges::Mmc3Kind>;
                $run
            }
            _ => $other,
        }
    }};
}
pub(crate) use with_fast_board_kind;

/// Whether `board` is in [`with_fast_board_kind!`]'s table (lot FAST-1).
pub(crate) const fn has_fast_path(board: &Board) -> bool {
    matches!(
        board,
        Board::Nrom(_)
            | Board::Mmc1(_)
            | Board::UxRom(_)
            | Board::CnRom(_)
            | Board::AxRom(_)
            | Board::Mmc3(_)
    )
}

board_kind!(
    /// Mapper 0.
    NromKind,
    Nrom
);
board_kind!(
    /// Mapper 4 (and the boards the registry builds on the MMC3).
    Mmc3Kind,
    Mmc3,
    false,
    true,
    true
);
board_kind!(
    /// Mapper 1.
    Mmc1Kind,
    Mmc1
);
board_kind!(
    /// Mapper 2.
    UxRomKind,
    UxRom
);
board_kind!(
    /// Mapper 3.
    CnRomKind,
    CnRom
);
board_kind!(
    /// Mapper 7.
    AxRomKind,
    AxRom
);

/// Mapper 5, the light board (lot MF-LEG-3): neither extended attributes nor the split armed.
///
/// The one kind whose board changes variant mid-frame. A CPU write that arms either mode replaces
/// [`Board::Mmc5`] with [`Board::Mmc5Ext`]; the frame's loop sees it after that instruction
/// ([`BoardKind::SWITCHES`]) and goes on under [`Mmc5ExtKind`]. For the cycles of the arming
/// instruction left after the write, this kind still reaches the light board, which is
/// [`Mmc5Ext`]'s first field (`Mmc5Ext::base`); the write itself goes to the full board.
pub enum Mmc5Kind {}

impl BoardKind for Mmc5Kind {
    type B = Mmc5;

    const SWITCHES: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        matches!(board, Board::Mmc5(_))
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &Mmc5 {
        match board {
            Board::Mmc5(b) => b,
            #[cfg(feature = "board-mmc5-exattr-split")]
            Board::Mmc5Ext(e) => &e.base,
            _ => unreachable!("the frame runs on Mmc5Kind"),
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut Mmc5 {
        match board {
            Board::Mmc5(b) => b,
            #[cfg(feature = "board-mmc5-exattr-split")]
            Board::Mmc5Ext(e) => &mut e.base,
            _ => unreachable!("the frame runs on Mmc5Kind"),
        }
    }
}

#[cfg(feature = "board-mmc5-exattr-split")]
board_kind!(
    /// Mapper 5 with extended attributes or the split armed; it stays so until a reset or a state.
    Mmc5ExtKind,
    Mmc5Ext,
    true,
    true
);

/// Mapper 405, UMC's UM6578 (lot UM6578, `docs/progress/UM6578.md`): the one kind with
/// [`BoardKind::UM6578`] set, whose frames run the chip's own PPU, CPU RAM and DMA. Its game
/// takes this path whatever the frame's other choices (the generic path, the Game Genie): the
/// chip is not a 2C02, and no other path carries its code.
#[cfg(feature = "board-405")]
pub enum Um6578Kind {}

#[cfg(feature = "board-405")]
impl BoardKind for Um6578Kind {
    type B = super::mappers::Um6578;

    const UM6578: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn um6578(board: &mut Board) -> Option<&mut super::mappers::Um6578> {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::Um6578(b)) => Some(b),
            _ => None,
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        matches!(board, Board::IrqBoard(super::mappers::IrqBoard::Um6578(_)))
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &super::mappers::Um6578 {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::Um6578(b)) => b,
            _ => unreachable!("the frame runs on Um6578Kind"),
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut super::mappers::Um6578 {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::Um6578(b)) => b,
            _ => unreachable!("the frame runs on Um6578Kind"),
        }
    }
}

/// The Bit-79 computer's path (NES20DB lot 10b): [`BoardKind::BIT79`] set, whose frames give the
/// CPU the machine's own RAM, ports and printer while its BIOS runs. Its image takes this path
/// whatever the frame's other choices, as the UM6578's does.
#[cfg(feature = "board-bit79")]
pub enum Bit79Kind {}

#[cfg(feature = "board-bit79")]
impl BoardKind for Bit79Kind {
    type B = super::mappers::Bit79;

    const BIT79: bool = true;
    // The machine has no IRQ source of its own and serves no nametable.
    const SERVES_NAMETABLES: bool = false;
    const WATCHES_BUS: bool = false;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn bit79(board: &mut Board) -> Option<&mut super::mappers::Bit79> {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::Bit79(b)) => Some(b),
            _ => None,
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        matches!(board, Board::IrqBoard(super::mappers::IrqBoard::Bit79(_)))
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &super::mappers::Bit79 {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::Bit79(b)) => b,
            _ => unreachable!("the frame runs on Bit79Kind"),
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut super::mappers::Bit79 {
        match board {
            Board::IrqBoard(super::mappers::IrqBoard::Bit79(b)) => b,
            _ => unreachable!("the frame runs on Bit79Kind"),
        }
    }
}

/// Lot MXM-FAST: the MXM-1's own path (mappers 800, 801), taken while `emu.mxm_fast` is on
/// ([`super::mappers::Mxm::is_fast`]): the CPU, the PPU and the bus reach the board with no
/// dispatch, its fetch hooks inlined. The board serves its nametables and watches the bus.
#[cfg(feature = "board-mxm")]
pub enum MxmKind {}

#[cfg(feature = "board-mxm")]
impl BoardKind for MxmKind {
    type B = super::mappers::Mxm;

    const SYNC_CART_READS: bool = true;
    const BATCHES_EXPANSION_AUDIO: bool = true;

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn expansion_quiet(board: &Board) -> u32 {
        Self::board(board).apu_quiet_cycles()
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn matches(board: &Board) -> bool {
        matches!(board, Board::IrqBoard(IrqBoard::Mxm(b)) if b.is_fast())
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board(board: &Board) -> &super::mappers::Mxm {
        match board {
            Board::IrqBoard(IrqBoard::Mxm(b)) => b,
            _ => unreachable!("the frame runs on MxmKind"),
        }
    }

    #[allow(clippy::inline_always)] // Lot CORE-2: the specialised paths rest on these being inlined.
    #[inline(always)]
    fn board_mut(board: &mut Board) -> &mut super::mappers::Mxm {
        match board {
            Board::IrqBoard(IrqBoard::Mxm(b)) => b,
            _ => unreachable!("the frame runs on MxmKind"),
        }
    }
}

/// Lot MXM: whether the board is the MXM-1, which snoops the console bus as the Rainbow does.
#[cfg(feature = "board-mxm")]
impl Board {
    pub(crate) fn is_mxm(&self) -> bool {
        matches!(
            self,
            Board::IrqBoard(IrqBoard::Mxm(_) | IrqBoard::Mxm0(_))
        )
    }
}

#[cfg(not(feature = "board-mxm"))]
impl Board {
    pub(crate) const fn is_mxm(&self) -> bool {
        false
    }
}
