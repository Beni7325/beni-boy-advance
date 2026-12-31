use crate::cpu::decode::{LSB, extract_bits};

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OperationMode {
    Usr = 0b10000,
    Fiq = 0b10001,
    Irq = 0b10010,
    Svc = 0b10011,
    Abt = 0b10111,
    Und = 0b11011,
    Sys = 0b11111
}

impl From<u32> for OperationMode {
    fn from(value: u32) -> Self {
        match value {
            0b10000 => OperationMode::Usr,
            0b10001 => OperationMode::Fiq,
            0b10010 => OperationMode::Irq,
            0b10011 => OperationMode::Svc,
            0b10111 => OperationMode::Abt,
            0b11011 => OperationMode::Und,
            0b11111 => OperationMode::Sys,
            _ => panic!("Invalid operation mode")
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsaMode {
    Arm,
    Thumb
}

impl IsaMode {
    /// Instruction size in bytes
    pub const fn instr_size(self) -> i32 {
        match self {
            IsaMode::Arm   => 4,
            IsaMode::Thumb => 2,
        }
    }
}

impl From<bool> for IsaMode {
    fn from(value: bool) -> Self {
        match value {
            false => IsaMode::Arm,
            true => IsaMode::Thumb,
        }
    }
}

impl From<IsaMode> for bool {
    fn from(mode: IsaMode) -> bool {
        match mode {
            IsaMode::Arm => false,
            IsaMode::Thumb => true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Cpsr {
    pub n: bool,
    pub z: bool,
    pub c: bool,
    pub v: bool,
    pub i: bool,
    pub f: bool,
    pub t: IsaMode,
    pub mode: OperationMode
}

impl From<u32> for Cpsr {
    fn from(value: u32) -> Self {
        Cpsr {
            n: extract_bits::<31, 1>(value) == 1,
            z: extract_bits::<30, 1>(value) == 1,
            c: extract_bits::<29, 1>(value) == 1,
            v: extract_bits::<28, 1>(value) == 1,
            i: extract_bits::<7, 1>(value) == 1,
            f: extract_bits::<6, 1>(value) == 1,
            t: (extract_bits::<5, 1>(value) == 1).into(),
            mode: extract_bits::<4, 5>(value).into()
        }
    }
}

impl From<Cpsr> for u32 {
    fn from(cpsr: Cpsr) -> u32 {
        let operation_mode = cpsr.mode as u32;
        let cpu_mode = bool::from(cpsr.t) as u32;
        (cpsr.n as u32) << 31
            | (cpsr.z as u32) << 30
            | (cpsr.c as u32) << 29
            | (cpsr.v as u32) << 28
            | (cpsr.i as u32) << 7
            | (cpsr.f as u32) << 6
            | cpu_mode << 5
            | operation_mode
    }
}

impl Default for Cpsr {
    fn default() -> Self {
        Cpsr {
            n: false,
            z: false,
            c: false,
            v: false,
            i: true,
            f: true,
            t: IsaMode::Arm,
            mode: OperationMode::Sys,
        }
    }
}

#[derive(Default)]
pub struct Registers {
    // R0-R12, SP (R13), LR (R14), PC (R15). R0-R7 and PC shared across all modes
    pub gp_regs: [u32; 16],

    // R8-R12 bank for FIQ
    pub r8_r12_fiq: [u32; 5],
    // R8-R12 bank shared by USR/SYS and all non-FIQ modes
    pub r8_r12_usr: [u32; 5],
    
    // Banked SP (R13) and LR (R14) pairs
    pub sp_lr_usr: [u32; 2],
    pub sp_lr_fiq: [u32; 2],
    pub sp_lr_svc: [u32; 2],
    pub sp_lr_abt: [u32; 2],
    pub sp_lr_irq: [u32; 2],
    pub sp_lr_und: [u32; 2],

    // Current Status Register
    pub cpsr: Cpsr,

    // Saved Status Registers
    pub spsr_svc: Cpsr,
    pub spsr_irq: Cpsr,
    pub spsr_fiq: Cpsr,
    pub spsr_und: Cpsr,
    pub spsr_abt: Cpsr
}

impl Registers {

    pub const SP_IDX: u32 = 13;
    pub const LR_IDX: u32 = 14;
    pub const PC_IDX: u32 = 15;

    /// Returns the register value. During a handler, PC is the instruction address
    /// plus the prefetch offset: 8 (ARM) or 4 (THUMB)
    pub fn read_register(&self, reg: u32) -> u32 {
        self.gp_regs[(reg & 0xF) as usize]
    }

    /// Same as `read_register`, but PC is one instruction size ahead:
    /// the instruction address plus 12 (ARM) or 6 (THUMB)
    pub fn read_register_pc_advanced(&self, reg: u32) -> u32 {
        if reg == Self::PC_IDX {
            self.gp_regs[Self::PC_IDX as usize].wrapping_add_signed(self.cpsr.t.instr_size())
        } else {
            self.gp_regs[(reg & 0xF) as usize]
        }
    }

    pub fn write_register(&mut self, reg: u32, val: u32) {
        if reg == Self::PC_IDX {
            self.gp_regs[Self::PC_IDX as usize] = val & !LSB
        } else {
            self.gp_regs[(reg & 0xF) as usize] = val
        }
    }

    pub fn offset_pc(&mut self, offset: i32) {
        self.gp_regs[Self::PC_IDX as usize] = self.gp_regs[Self::PC_IDX as usize].wrapping_add_signed(offset);
    }

    pub fn change_mode(&mut self, new_mode: OperationMode) {

        let current_mode = self.cpsr.mode;

        if current_mode == new_mode {
            return;
        }

        self.save_banked_regs();
        self.load_banked_regs(new_mode);

        self.cpsr.mode = new_mode;
    }

    pub fn save_banked_regs (&mut self) {

        let current_mode = self.cpsr.mode;

        if current_mode == OperationMode::Fiq {
            self.r8_r12_fiq.copy_from_slice(&self.gp_regs[8..13]);
        } else {
            self.r8_r12_usr.copy_from_slice(&self.gp_regs[8..13]);
        }

        let banked_sp_lr = match current_mode {
            OperationMode::Usr | OperationMode::Sys => &mut self.sp_lr_usr,
            OperationMode::Fiq                      => &mut self.sp_lr_fiq,
            OperationMode::Irq                      => &mut self.sp_lr_irq,
            OperationMode::Svc                      => &mut self.sp_lr_svc,
            OperationMode::Abt                      => &mut self.sp_lr_abt,
            OperationMode::Und                      => &mut self.sp_lr_und
        };

        banked_sp_lr.copy_from_slice(&self.gp_regs[13..15]);
    }

    pub fn load_banked_regs(&mut self, mode: OperationMode) {

        if mode == OperationMode::Fiq {
            self.gp_regs[8..13].copy_from_slice(&self.r8_r12_fiq);
        } else {
            self.gp_regs[8..13].copy_from_slice(&self.r8_r12_usr);
        }
        
        let new_sp_lr  = match mode {
            OperationMode::Usr | OperationMode::Sys => &self.sp_lr_usr,
            OperationMode::Fiq                      => &self.sp_lr_fiq,
            OperationMode::Irq                      => &self.sp_lr_irq,
            OperationMode::Svc                      => &self.sp_lr_svc,
            OperationMode::Abt                      => &self.sp_lr_abt,
            OperationMode::Und                      => &self.sp_lr_und
        };

        self.gp_regs[13..15].copy_from_slice(new_sp_lr );
    }

    pub fn get_spsr(&self) -> Cpsr {
        match self.cpsr.mode {
            // Usr and Sys dont have an SPSR, but the fixtures say reading it returns the CPSR
            OperationMode::Usr | OperationMode::Sys => self.cpsr,
            OperationMode::Fiq                      => self.spsr_fiq,
            OperationMode::Irq                      => self.spsr_irq,
            OperationMode::Svc                      => self.spsr_svc,
            OperationMode::Abt                      => self.spsr_abt,
            OperationMode::Und                      => self.spsr_und
        }
    }

    pub fn get_negative_flag(&self) -> bool {
        self.cpsr.n
    }

    pub fn get_zero_flag(&self) -> bool {
        self.cpsr.z
    }

    pub fn get_carry_flag(&self) -> bool {
        self.cpsr.c
    }

    pub fn get_overflow_flag(&self) -> bool {
        self.cpsr.v
    }

    pub fn set_negative_flag(&mut self, flag: bool) {
        self.cpsr.n = flag
    }

    pub fn set_zero_flag(&mut self, flag: bool) {
        self.cpsr.z = flag
    }

    pub fn set_carry_flag(&mut self, flag: bool) {
        self.cpsr.c = flag
    }

    pub fn set_overflow_flag(&mut self, flag: bool) {
        self.cpsr.v = flag
    }

}
