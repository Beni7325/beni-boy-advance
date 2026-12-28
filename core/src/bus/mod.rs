pub const WORD_ALIGN_MASK: u32 = !0b11;
pub const HALFWORD_ALIGN_MASK: u32 = !0b01;

#[cfg_attr(test, derive(serde_repr::Deserialize_repr))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BusAccessKind {
    InstrRead = 0,
    DataRead = 1,
    Write = 2
}

#[cfg_attr(test, derive(serde_repr::Deserialize_repr))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BusAccessSize {
    Byte = 1,
    Halfword = 2,
    Word = 4
}

pub trait Bus {
    fn read_word(&self, addr: u32, kind: BusAccessKind) -> u32;
    fn read_halfword(&self, addr: u32, kind: BusAccessKind) -> u16;
    fn read_byte(&self, addr: u32, kind: BusAccessKind) -> u8;
    fn write_word(&mut self, addr: u32, data: u32);
    fn write_byte(&mut self, addr: u32, data: u8);
}
