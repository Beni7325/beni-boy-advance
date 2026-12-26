use crate::cpu::decode::extract_bits;
use crate::cpu::registers::{IsaMode, Registers};

pub enum PcUpdate {
    Advance,  // Normal Instruction. Move PC to the next one
    Branched  // The handler wrote to PC and reloaded the pipeline
}

#[derive(Default)]
pub struct Arm7Tdmi {
    pub registers: Registers
}

impl Arm7Tdmi {
    pub fn execute_thumb(&mut self, opcode: u16) {
        // We only look at bits 15-6 to decode THUMB instructions
        let important_bits = extract_bits(opcode as u32, 15, 10) as usize;
        match (Arm7Tdmi::THUMB_DISPATCH[important_bits & 0x3FF])(self, opcode) {
            PcUpdate::Advance => self.registers.increase_pc(2),
            PcUpdate::Branched => {}
        }
    }

    pub fn reload_pipeline(&mut self) {
        match self.registers.cpsr.t {
            IsaMode::Arm => {
                // TODO read ARM instr from memory into decode
                self.registers.increase_pc(4);
                // TODO read ARM instr from memory into fetch
                self.registers.increase_pc(4);
            },
            IsaMode::Thumb => {
                // TODO read THUMB instr from memory into decode
                self.registers.increase_pc(2);
                // TODO read THUMB instr from memory into fetch
                self.registers.increase_pc(2);
            }
        }
    }
}
