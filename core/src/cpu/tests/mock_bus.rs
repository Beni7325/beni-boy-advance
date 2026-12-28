use std::cell::RefCell;

use crate::bus::{Bus, BusAccessKind, BusAccessSize, HALFWORD_ALIGN_MASK, WORD_ALIGN_MASK};
use super::fixture::Transaction;

pub struct MockBus {
    opcode: u32,
    base_addr: u32,
    pub fixture_transactions: Vec<Transaction>,
    pub bus_transactions: RefCell<Vec<Transaction>>
}

impl MockBus {
    pub fn new(opcode: u32, base_addr: u32, fixture_transactions: Vec<Transaction>) -> Self {
        Self {
            opcode,
            base_addr,
            fixture_transactions,
            bus_transactions: RefCell::default()
        }
    }

    fn read(&self, addr: u32, size: BusAccessSize, kind: BusAccessKind) -> u32 {
        let data = match kind {
            BusAccessKind::DataRead => self.find_data_read(addr, size).data,
            _ if addr == self.base_addr => self.opcode,
            _ => match size {
                BusAccessSize::Byte => addr & 0xFF,
                BusAccessSize::Halfword => addr & 0xFFFF,
                BusAccessSize::Word => addr
            }
        };
        self.bus_transactions.borrow_mut().push(Transaction { kind, size, addr, data });

        data
    }

    fn find_data_read(&self, addr: u32, size: BusAccessSize) -> &Transaction {
        self.fixture_transactions
            .iter()
            .find(|txn| txn.addr == addr && txn.size == size && txn.kind == BusAccessKind::DataRead)
            .unwrap_or_else(|| panic!(
                "Unexpected {size:?} data read at {addr:#010x} (opcode {:#06x})", self.opcode
            ))
    }
}

impl Bus for MockBus {
    fn read_word(&self, addr: u32, kind: BusAccessKind) -> u32 {
        let data = self.read(addr, BusAccessSize::Word, kind);
        if kind == BusAccessKind::DataRead {
            // If address is unaligned the read data is rotated so that the addressed byte occupies bits 0 to 7
            return data.rotate_right(8 * (addr & !WORD_ALIGN_MASK));
        }

        data
    }

    fn read_halfword(&self, addr: u32, kind: BusAccessKind) -> u16 {
        let data = self.read(addr, BusAccessSize::Halfword, kind) as u16;
        if kind == BusAccessKind::DataRead {
            // If address is unaligned the read data is rotated so that the addressed byte occupies bits 0 to 7
            return data.rotate_right(8 * (addr & !HALFWORD_ALIGN_MASK));
        }

        data
    }

    fn read_byte(&self, addr: u32, kind: BusAccessKind) -> u8 {
        let data = self.read(addr, BusAccessSize::Byte, kind) as u8;
        if kind == BusAccessKind::DataRead {
            return data;
        }

        data
    }

    fn write_word(&mut self, addr: u32, data: u32) {
        let txn = Transaction {
            kind: BusAccessKind::Write,
            size: BusAccessSize::Word,
            addr,
            data
        };

        self.bus_transactions.get_mut().push(txn);
    }

    fn write_byte(&mut self, addr: u32, data: u8) {
        let txn = Transaction {
            kind: BusAccessKind::Write,
            size: BusAccessSize::Byte,
            addr,
            data: data as u32
        };

        self.bus_transactions.get_mut().push(txn);
    }
}
