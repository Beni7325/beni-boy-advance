use crate::bus::{Bus, BusAccessKind, BusAccessSize, HALFWORD_ALIGN_MASK, WORD_ALIGN_MASK};
use crate::cpu::alu::TransferOp;
use crate::cpu::arm::ArmDispatch;
use crate::cpu::cond::Cond;
use crate::cpu::decode::{extract_bits, thumb_bits};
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

    pub fn execute_instruction<B: Bus>(&mut self, bus: &mut B) {
        let next_instr = self.step_pipeline(bus);

        match next_instr {
            Instruction::Arm(opcode) => {
                let cond: Cond = extract_bits::<31,4>(opcode).into();

                if cond.passes(&self.registers.cpsr) {
                    // We only look at bits 27-20 and 7-4 to decode ARM instructions
                    let important_bits_arm = (extract_bits::<27, 8>(opcode) << 4 | extract_bits::<7, 4>(opcode)) as usize;
                    match (ArmDispatch::<B>::TABLE[important_bits_arm & 0xFFF])(self, opcode, bus) {
                        PcUpdate::Advance => self.registers.offset_pc(BusAccessSize::Word as i32),
                        PcUpdate::Branched => {}
                    }
                } else {
                    self.registers.offset_pc(BusAccessSize::Word as i32);
                }
            },
            Instruction::Thumb(opcode) => {
                // We only look at bits 15-6 to decode THUMB instructions
                let important_bits_thumb = thumb_bits::<15, 10>(opcode) as usize;
                match (ThumbDispatch::<B>::TABLE[important_bits_thumb & 0x3FF])(self, opcode, bus) {
                    PcUpdate::Advance => self.registers.offset_pc(BusAccessSize::Halfword as i32),
                    PcUpdate::Branched => {}
                }
            },
            Instruction::Nop => unreachable!("empty pipeline: call branch_to before executing"),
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

    // Block loads (POP, LDM) do not rotate the word even if the address is unaligned
    pub fn load_word_raw<B: Bus>(&self, addr: u32, bus: &B) -> u32 {
        bus.read_word(addr, BusAccessKind::DataRead)
    }

    pub fn load_word<B: Bus>(&self, addr: u32, bus: &B) -> u32 {
        let word = self.load_word_raw(addr, bus);

        // An unaligned read is rotated so that the addressed byte ends up in bits 7-0
        word.rotate_right(8 * (addr & !WORD_ALIGN_MASK))
    }

    pub fn load_halfword<B: Bus>(&self, addr: u32, bus: &B) -> u32 {
        let halfword = bus.read_halfword(addr, BusAccessKind::DataRead) as u32;

        // An unaligned halfword read is rotated in 32 bits. The addressed byte ends up in bits 7-0 and the other byte in bits 31-24
        halfword.rotate_right(8 * (addr & !HALFWORD_ALIGN_MASK))
    }

    pub fn load_byte<B: Bus>(&self, addr: u32, bus: &B) -> u32 {
        bus.read_byte(addr, BusAccessKind::DataRead) as u32
    }

    pub fn load_store<B: Bus>(&mut self, addr: u32, bus: &mut B, reg: u32, op: TransferOp, width: BusAccessSize) {
        match op {
            TransferOp::Load => {
                let value = match width {
                    BusAccessSize::Byte => self.load_byte(addr, bus),
                    BusAccessSize::Halfword => self.load_halfword(addr, bus),
                    BusAccessSize::Word => self.load_word(addr, bus),
                };
                self.registers.write_register(reg, value);
            }
            TransferOp::Store => {
                let value = self.registers.read_register(reg);
                match width {
                    BusAccessSize::Byte => bus.write_byte(addr, value as u8),
                    BusAccessSize::Halfword => bus.write_halfword(addr, value as u16),
                    BusAccessSize::Word => bus.write_word(addr, value),
                };
            }
        }
    }
}
