use std::path::{Path, PathBuf};
use crate::bus::{BusAccessKind, BusAccessSize};
use crate::cpu::Arm7Tdmi;
use crate::cpu::arm7tdmi::{Instruction, InstructionPipeline};
use crate::cpu::registers::{IsaMode, Registers};

#[derive(Debug, Clone, PartialEq)]
pub struct CpuState {
    pub r:     [u32; 16],
    pub r_fiq: [u32; 7],
    pub r_svc: [u32; 2],
    pub r_abt: [u32; 2],
    pub r_irq: [u32; 2],
    pub r_und: [u32; 2],
    pub cpsr:  u32,
    pub spsr:  [u32; 5],
    pub pipeline: [u32; 2], // [decode, fetch]
}

impl CpuState {
    // The fixtures fill the initial fetch with a 32 bit value even in THUMB state
    pub fn truncate_thumb_pipeline(&mut self) {
        self.pipeline = self.pipeline.map(|opcode| opcode & 0xFFFF);
    }
}

impl From<CpuState> for Arm7Tdmi {
    fn from(state: CpuState) -> Self {
        let [decode, fetch] = state.pipeline;
        let registers = Registers::from(state);
        let to_instruction = |opcode: u32| match registers.cpsr.t {
            IsaMode::Arm   => Instruction::Arm(opcode),
            IsaMode::Thumb => Instruction::Thumb(opcode as u16)
        };
        let pipeline = InstructionPipeline { fetch: to_instruction(fetch), decode: to_instruction(decode) };

        Arm7Tdmi { registers, pipeline }
    }
}

impl From<Instruction> for u32 {
    fn from(instruction: Instruction) -> Self {
        match instruction {
            Instruction::Nop           => 0,
            Instruction::Arm(opcode)   => opcode,
            Instruction::Thumb(opcode) => opcode.into()
        }
    }
}

impl From<CpuState> for Registers {
    fn from(state: CpuState) -> Self {
        let mut regs = Registers::default();

        regs.gp_regs[0..8].copy_from_slice(&state.r[0..8]);
        regs.gp_regs[15] = state.r[15];

        regs.r8_r12_usr.copy_from_slice(&state.r[8..13]);
        regs.r8_r12_fiq.copy_from_slice(&state.r_fiq[0..5]);

        regs.sp_lr_usr.copy_from_slice(&state.r[13..15]);
        regs.sp_lr_fiq.copy_from_slice(&state.r_fiq[5..7]);
        regs.sp_lr_svc = state.r_svc;
        regs.sp_lr_abt = state.r_abt;
        regs.sp_lr_irq = state.r_irq;
        regs.sp_lr_und = state.r_und;

        regs.cpsr = state.cpsr.into();

        regs.spsr_fiq = state.spsr[0].into();
        regs.spsr_svc = state.spsr[1].into();
        regs.spsr_abt = state.spsr[2].into();
        regs.spsr_irq = state.spsr[3].into();
        regs.spsr_und = state.spsr[4].into();


        regs.load_banked_regs(regs.cpsr.mode);

        regs
    }
}

impl From<Arm7Tdmi> for CpuState {
    fn from(cpu: Arm7Tdmi) -> Self {
        let Arm7Tdmi { registers: regs, pipeline } = cpu;

        let mut r = [0u32; 16];
        r[0..8].copy_from_slice(&regs.gp_regs[0..8]);
        r[8..13].copy_from_slice(&regs.r8_r12_usr[0..5]);
        r[13..15].copy_from_slice(&regs.sp_lr_usr);
        r[15] = regs.gp_regs[15];

        let mut r_fiq = [0u32; 7];
        r_fiq[0..5].copy_from_slice(&regs.r8_r12_fiq[0..5]);
        r_fiq[5..7].copy_from_slice(&regs.sp_lr_fiq);

        CpuState {
            r,
            r_fiq,
            r_svc: regs.sp_lr_svc,
            r_abt: regs.sp_lr_abt,
            r_irq: regs.sp_lr_irq,
            r_und: regs.sp_lr_und,
            cpsr:  regs.cpsr.into(),
            spsr: [
                regs.spsr_fiq.into(),
                 regs.spsr_svc.into(),
                 regs.spsr_abt.into(),
                 regs.spsr_irq.into(),
                 regs.spsr_und.into()
             ],
            pipeline: [pipeline.decode.into(), pipeline.fetch.into()],
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Transaction {
    pub kind:   BusAccessKind,
    pub size:   BusAccessSize,
    pub addr:   u32,
    pub data:   u32,
//    pub cycle:  u32,
//    pub access: u8,
}

#[derive(Debug)]
pub struct TestFixture {
    pub initial_state: CpuState,
    pub final_state:   CpuState,
    pub transactions:  Vec<Transaction>,
    pub opcode:        u32,
    pub base_addr:     u32,
}

// First word of every fixture file. It identifies the SingleStepTests binary format
const FIXTURE_MAGIC_NUMBER: u32 = 0xD33DBAE0;

impl From<u32> for BusAccessKind {
    fn from(value: u32) -> Self {
        match value {
            0 => BusAccessKind::InstrRead,
            1 => BusAccessKind::DataRead,
            2 => BusAccessKind::Write,
            _ => panic!("Invalid access kind in fixture: {value}")
        }
    }
}

impl From<u32> for BusAccessSize {
    fn from(value: u32) -> Self {
        match value {
            1 => BusAccessSize::Byte,
            2 => BusAccessSize::Halfword,
            4 => BusAccessSize::Word,
            _ => panic!("Invalid access size in fixture: {value}")
        }
    }
}

fn read_words<const N: usize>(words: &mut impl Iterator<Item = u32>) -> [u32; N] {
    std::array::from_fn(|_| words.next().expect("Fixture file ended too early"))
}

// Each part of a test (initial state, final state, transactions, opcodes) is a block.
// A block starts with its size in bytes and an id from 1 to 4, in that order
fn read_cpu_state(words: &mut impl Iterator<Item = u32>) -> CpuState {
    let [_block_size, _block_id] = read_words(words);

    // The fields are read in the order in which they are written here
    let state = CpuState {
        r:        read_words(words),
        r_fiq:    read_words(words),
        r_svc:    read_words(words),
        r_abt:    read_words(words),
        r_irq:    read_words(words),
        r_und:    read_words(words),
        cpsr:     read_words::<1>(words)[0],
        spsr:     read_words(words),
        pipeline: read_words(words),
    };
    let [_access] = read_words(words);

    state
}

fn read_fixture(words: &mut impl Iterator<Item = u32>) -> TestFixture {
    let [_test_size] = read_words(words);
    let initial_state = read_cpu_state(words);
    let final_state = read_cpu_state(words);

    let [_block_size, _block_id, num_transactions] = read_words(words);
    let transactions = (0..num_transactions).map(|_| {
        let [kind, size, addr, data, _cycle, _access] = read_words(words);
        Transaction { kind: kind.into(), size: size.into(), addr, data }
    }).collect();

    let [_block_size, _block_id, opcode, base_addr] = read_words(words);

    TestFixture { initial_state, final_state, transactions, opcode, base_addr }
}

pub fn load_test_fixtures<P: AsRef<Path>>(relative_path: P) -> Vec<TestFixture> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    let bytes = std::fs::read(&path)
        .unwrap_or_else(|_| panic!("Fixture file not found at {path:?}"));

    // The file is a sequence of little endian words
    let mut words = bytes.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word));

    let [magic_number, num_tests] = read_words(&mut words);
    assert_eq!(magic_number, FIXTURE_MAGIC_NUMBER, "Bad fixture file at {path:?}");

    (0..num_tests).map(|_| read_fixture(&mut words)).collect()
}
