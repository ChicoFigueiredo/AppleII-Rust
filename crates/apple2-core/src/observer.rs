//! Optional bus-access observer (debugger memory/IO breakpoints, traces). Absent by default; the
//! only cost then is one `Option` test per CPU bus access. Not part of the save-state.

/// Direction of a CPU bus access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessKind {
    Read,
    Write,
}

/// One step of a card's DMA (not a CPU access): a chunk up to the end of its 256-byte page, or a
/// transfer refused because it touches I/O space (or ROM, when the destination).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DmaEvent {
    /// First address of the chunk, or the offending address.
    pub addr: u16,
    /// Bytes in the chunk; 0 if `refused`.
    pub len: u16,
    pub to_memory: bool,
    pub refused: bool,
    /// Paging at the transfer (`MF_*`) and the active RamWorks bank.
    pub memmode: u32,
    pub aux_bank: u16,
}

/// Called for every CPU read/write the [`crate::machine::Board`] services, including
/// `$C000-$CFFF` I/O and opcode/operand fetches (`value` is what the CPU read or wrote).
pub trait AccessObserver {
    fn access(&mut self, addr: u16, value: u8, kind: AccessKind);

    /// A card's DMA step, before the bytes move. True if a breakpoint matched it.
    fn dma(&mut self, _event: DmaEvent) -> bool {
        false
    }
}
