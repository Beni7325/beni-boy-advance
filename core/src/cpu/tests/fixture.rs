use serde::Deserialize;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use crate::bus::{BusAccessKind, BusAccessSize};
use crate::cpu::Arm7Tdmi;
use crate::cpu::arm7tdmi::{Instruction, InstructionPipeline};
use crate::cpu::registers::{IsaMode, Registers};

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct CpuState {
    #[serde(rename = "R")]     pub r:     [u32; 16],
    #[serde(rename = "R_fiq")] pub r_fiq: [u32; 7],
    #[serde(rename = "R_svc")] pub r_svc: [u32; 2],
    #[serde(rename = "R_abt")] pub r_abt: [u32; 2],
    #[serde(rename = "R_irq")] pub r_irq: [u32; 2],
    #[serde(rename = "R_und")] pub r_und: [u32; 2],
    #[serde(rename = "CPSR")]  pub cpsr:  u32,
    #[serde(rename = "SPSR")]  pub spsr:  [u32; 5],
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

#[derive(Debug, Deserialize, PartialEq)]
pub struct Transaction {
    pub kind:   BusAccessKind,
    pub size:   BusAccessSize,
    pub addr:   u32,
    pub data:   u32,
//    pub cycle:  u32,
//    pub access: u8,
}

#[derive(Debug, Deserialize)]
pub struct TestFixture {
    pub initial:      CpuState,
    #[serde(rename = "final")]
    pub final_state:  CpuState,
    pub transactions: Vec<Transaction>,
    pub opcode:       u32,
    pub base_addr:    u32,
}

pub fn load_test_fixtures<P: AsRef<Path>>(relative_path: P) -> Vec<TestFixture> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    let file = File::open(&path)
        .unwrap_or_else(|_| panic!("Fixture file not found at {path:?}"));
    serde_json::from_reader(BufReader::new(file))
        .unwrap_or_else(|_| panic!("Failed to parse JSON fixture at {path:?}"))
}
