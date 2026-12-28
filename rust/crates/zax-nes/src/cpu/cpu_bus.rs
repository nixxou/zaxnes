/// The bus the CPU is wired to. Every [`CpuBus::read`] and [`CpuBus::write`] is one CPU
/// cycle: the implementation advances the rest of the machine (PPU, APU, cycle-counted
/// mapper logic) inside the call, which is what makes the cycle counts of REQ-CORE-015 and
/// the interleaving of REQ-CORE-110 come out right.
pub trait CpuBus {
    /// Reads a byte, consuming one CPU cycle. Side effects of the read apply.
    fn read(&mut self, address: u16) -> u8;

    /// Reads a byte of the instruction stream, consuming one CPU cycle: an opcode, an operand,
    /// or one of the 6502's dummy reads of the program counter (single-byte instructions,
    /// `BRK`/`RTS`/`RTI`, a taken branch and its page fix-up, the return address of `RTS`, an
    /// interrupt's entry). The same as [`CpuBus::read`] unless the bus shows code somewhere to
    /// instruction fetches only (the widescreen extension's execution zone).
    fn read_code(&mut self, address: u16) -> u8 {
        self.read(address)
    }

    /// `RTS`'s last cycle, its dummy read of the return address: [`CpuBus::read_code`], but part
    /// of the `RTS` itself, not of the instruction it returns to (the widescreen extension's zone
    /// holds the machine for its own instructions whole, `$5007` bit 6).
    fn read_return_address(&mut self, address: u16) -> u8 {
        self.read_code(address)
    }

    /// One of the two dummy reads of the program counter `pc` an NMI's or an IRQ's entry makes
    /// (not `BRK`'s): [`CpuBus::read_code`], but the entry is the game's time, never a hold of the
    /// widescreen extension's zone (`$5007` bit 6), even taken while the program counter is in
    /// the zone.
    fn read_interrupt_dummy(&mut self, pc: u16) -> u8 {
        self.read_code(pc)
    }

    /// The opcode the CPU decodes from the byte `opcode` it fetched: the byte itself, unless
    /// the cartridge's famiclone CPU scrambles its opcode fetches (NES20DB step 7). No cycle.
    #[allow(clippy::inline_always)]
    #[inline(always)]
    fn decode_opcode(&self, opcode: u8) -> u8 {
        opcode
    }

    /// Writes a byte, consuming one CPU cycle.
    fn write(&mut self, address: u16, value: u8);

    /// Reads a byte without consuming a cycle and without any side effect, for the host
    /// memory accessor and the tracer (REQ-CORE-080, REQ-CORE-081).
    fn peek(&self, address: u16) -> u8;

    /// Whether the /NMI line is currently pulled low. The CPU detects its falling edge.
    fn nmi_asserted(&self) -> bool;

    /// Whether any IRQ source (APU frame counter, DMC, mapper) is holding /IRQ low. This
    /// is a level, not an edge.
    fn irq_asserted(&self) -> bool;

    /// Master CPU cycle count since power-on. It includes the cycles the CPU is halted
    /// for, such as OAM DMA (REQ-CORE-110, `CYC` column of `nestest.log`).
    fn cycle_count(&self) -> i64;

    /// The cycle on which a DMA unit last gave the CPU back a read it had halted, or
    /// [`i64::MIN`] when no DMA has ever run.
    ///
    /// The CPU needs it for one thing only: the five `SH*` stores drop the AND with the address
    /// high byte when the RDY line went low on the dummy read cycle before the write (nesdev,
    /// "Programming with unofficial opcodes"; `AccuracyCoin`'s `SH*` error codes 7 to C). Asking
    /// the bus afterwards costs nothing on the cycle itself, which is what matters: `read` is
    /// pasted into about a hundred places inside `Cpu6502::step`.
    fn dma_gave_back_at(&self) -> i64 {
        i64::MIN
    }

    /// Asked at an instruction boundary whose poll set an interrupt, before the CPU takes it, the
    /// program counter at `pc`: an IRQ with `irq` (its decision then also needing `enabled`, the
    /// `I` flag clear), an NMI otherwise. True: take it (the 6502's own rule). The widescreen
    /// extension's timeless zone may say no, or say for an IRQ what the poll of the game's
    /// instruction its charges stand for would have seen: the hack's code holds the machine, so
    /// its own boundaries are no time of the game's (lot WAG-CORE2). Never asked on a boundary
    /// whose poll set nothing: the cost is on the interrupts alone.
    fn allows_interrupt(&mut self, pc: u16, irq: bool, enabled: bool) -> bool {
        let _ = (pc, irq, enabled);
        true
    }

    /// An `RTI` returned to `pc` (the widescreen extension's zone: the boundary after it is the
    /// game's own, see [`CpuBus::allows_interrupt`]).
    fn returned_from_interrupt(&mut self, pc: u16) {
        let _ = pc;
    }
}
