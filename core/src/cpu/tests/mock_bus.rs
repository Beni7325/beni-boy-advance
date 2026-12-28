use crate::{bus::{Bus, BusAccessKind, BusAccessSize}, cpu::decode::WORD_ALIGN_MASK};
use super::fixture::Transaction;

pub struct MockBus {
    opcode: u32,
    base_addr: u32,
    pub fixture_transactions: Vec<Transaction>,
    pub bus_write_transactions: Vec<Transaction>
}

impl MockBus {
    pub fn new(opcode: u32, base_addr: u32, fixture_transactions: Vec<Transaction>) -> Self {
        Self {
            opcode,
            base_addr,
            fixture_transactions,
            bus_write_transactions: Vec::new()
        }
    }

    fn lookup_fixture_transaction(&self, addr: u32) -> Option<&Transaction> {
        self.fixture_transactions.iter().find(|txn| txn.addr == addr && txn.kind == BusAccessKind::DataRead)
    }
}

impl Bus for MockBus {
    fn read_word(&self, addr: u32, kind: BusAccessKind) -> u32 {
        if kind == BusAccessKind::DataRead {
            if let Some(txn) = self.lookup_fixture_transaction(addr) {
                // If address is unaligned the read data is rotated so that the addressed byte occupies bits 0 to 7
                return txn.data.rotate_right(8 * (addr & !WORD_ALIGN_MASK));
            }
        }
        if addr == self.base_addr {
            return self.opcode;
        }

        addr
    }

    fn write_word(&mut self, addr: u32, data: u32) {
        let txn = Transaction {
            kind: BusAccessKind::Write,
            size: BusAccessSize::Word,
            addr,
            data
        };

        self.bus_write_transactions.push(txn);
    }
}
