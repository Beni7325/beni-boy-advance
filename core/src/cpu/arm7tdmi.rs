use crate::bus::Bus;
use crate::cpu::decode::thumb_bits;
use crate::cpu::registers::{IsaMode, Registers};
use crate::cpu::thumb::ThumbDispatch;

#[must_use]
pub enum PcUpdate {
    Advance,  // Normal Instruction. Move PC to the next one
    Branched  // The handler wrote to PC and reloaded the pipeline
}

#[derive(Default)]
pub struct Arm7Tdmi {
    pub registers: Registers
}

impl Arm7Tdmi {
    pub fn execute_thumb<B: Bus>(&mut self, opcode: u16, bus: &mut B) {
        // We only look at bits 15-6 to decode THUMB instructions
        let important_bits = thumb_bits::<15, 10>(opcode) as usize;
        match (ThumbDispatch::<B>::TABLE[important_bits & 0x3FF])(self, opcode, bus) {
            PcUpdate::Advance => self.registers.offset_pc(2),
            PcUpdate::Branched => {}
        }
    }

    fn reload_pipeline(&mut self) {
        match self.registers.cpsr.t {
            IsaMode::Arm => {
                // TODO read ARM instr from memory into decode
                self.registers.offset_pc(4);
                // TODO read ARM instr from memory into fetch
                self.registers.offset_pc(4);
            },
            IsaMode::Thumb => {
                // TODO read THUMB instr from memory into decode
                self.registers.offset_pc(2);
                // TODO read THUMB instr from memory into fetch
                self.registers.offset_pc(2);
            }
        }
    }

    pub fn branch_to(&mut self, address: u32) -> PcUpdate {
        self.registers.write_register(Registers::PC_IDX, address);
        self.reload_pipeline();

        PcUpdate::Branched
    }

    pub fn branch_relative(&mut self, offset: i32) -> PcUpdate {
        let pc = self.registers.read_register(Registers::PC_IDX);

        self.branch_to(pc.wrapping_add_signed(offset))
    }
}
