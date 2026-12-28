use crate::bus::{Bus, BusAccessKind, BusAccessSize, WORD_ALIGN_MASK};
use crate::cpu::decode::thumb_bits;
use crate::cpu::registers::{IsaMode, Registers};
use crate::cpu::thumb::ThumbDispatch;

#[derive(Clone, Copy, Default)]
pub enum Instruction {
    #[default]
    Nop,
    Arm(u32),
    Thumb(u16)
}

#[derive(Default)]
pub struct InstructionPipeline {
    pub fetch: Instruction,
    pub decode: Instruction
}

impl InstructionPipeline {
    fn advance(&mut self, fetched_instr: Instruction) -> Instruction {
        let next_instr = self.decode;
        self.decode = self.fetch;
        self.fetch = fetched_instr;

        next_instr
    }
}

#[must_use]
pub enum PcUpdate {
    Advance,  // Normal Instruction. Move PC to the next one
    Branched  // The handler wrote to PC and reloaded the pipeline
}

#[derive(Default)]
pub struct Arm7Tdmi {
    pub registers: Registers,
    pub pipeline: InstructionPipeline
}

impl Arm7Tdmi {
    fn step_pipeline<B: Bus>(&mut self, bus: &B) -> Instruction {
        // Prefetch
        let pc = self.registers.read_register(Registers::PC_IDX);
        let fetched_instr = match self.registers.cpsr.t {
            IsaMode::Arm   => Instruction::Arm(bus.read_word(pc & WORD_ALIGN_MASK, BusAccessKind::InstrRead)),
            IsaMode::Thumb => Instruction::Thumb(bus.read_halfword(pc, BusAccessKind::InstrRead))
        };

        self.pipeline.advance(fetched_instr)
    }

    pub fn execute_thumb<B: Bus>(&mut self, bus: &mut B) {
        let Instruction::Thumb(opcode) = self.step_pipeline(bus) else { unreachable!() };

        // We only look at bits 15-6 to decode THUMB instructions
        let important_bits = thumb_bits::<15, 10>(opcode) as usize;
        match (ThumbDispatch::<B>::TABLE[important_bits & 0x3FF])(self, opcode, bus) {
            PcUpdate::Advance => self.registers.offset_pc(2),
            PcUpdate::Branched => {}
        }
    }

    fn reload_pipeline<B: Bus>(&mut self, bus: &B) {
        let instr_width = match self.registers.cpsr.t {
            IsaMode::Arm   => BusAccessSize::Word as i32,
            IsaMode::Thumb => BusAccessSize::Halfword as i32
        };

        self.step_pipeline(bus);
        self.registers.offset_pc(instr_width);
        self.step_pipeline(bus);
        self.registers.offset_pc(instr_width);
    }

    pub fn branch_to<B: Bus>(&mut self, address: u32, bus: &B) -> PcUpdate {
        self.registers.write_register(Registers::PC_IDX, address);
        self.reload_pipeline(bus);

        PcUpdate::Branched
    }

    pub fn branch_relative<B: Bus>(&mut self, offset: i32, bus: &B) -> PcUpdate {
        let pc = self.registers.read_register(Registers::PC_IDX);

        self.branch_to(pc.wrapping_add_signed(offset), bus)
    }
}
