use std::marker::PhantomData;

use crate::cpu::{Arm7Tdmi, alu};
use crate::cpu::arm7tdmi::PcUpdate;
use crate::bus::Bus;
use crate::cpu::decode::{LSB, extract_bits, extract_signed_bits, parse_opcode_pattern};
use crate::cpu::registers::{IsaMode, OperationMode, Registers};
use crate::fill_dispatch;

const SIZE_ARM_DISPATCH: usize = 1 << 12; // We use 12 bits to decode ARM instructions (27-20 and 7-4)

type ArmHandler<B> = fn(&mut Arm7Tdmi, u32, &mut B) -> PcUpdate;

pub struct ArmDispatch<B>(PhantomData<B>);

impl<B: Bus> ArmDispatch<B> {
    pub const TABLE: [ArmHandler<B>; SIZE_ARM_DISPATCH] = fill_dispatch!(
        default: Arm7Tdmi::arm_noop,
        // Pattern layout: 27-25 (instruction group) ' 24-20 space 7-4
        "000'000.. 1001" => Arm7Tdmi::arm_multiply,           // MUL, MLA
        "000'01... 1001" => Arm7Tdmi::arm_multiply_long,      // MULL, MLAL
        "000'10.00 1001" => Arm7Tdmi::arm_single_data_swap,   // SWP, SWPB
        "000'10.00 0000" => Arm7Tdmi::arm_mrs,                // MRS
        "000'10010 0001" => Arm7Tdmi::arm_branch_exchange,    // BX
        "101'..... ...." => Arm7Tdmi::arm_branch_link,        // B, BL
        "111'1.... ...." => Arm7Tdmi::arm_software_interrupt, // SWI
    );
}

impl Arm7Tdmi {
    fn arm_noop<B: Bus>(&mut self, instr: u32, _bus: &mut B) -> PcUpdate {
        println!("[NOOP]: ARM instruction 0x{:08X} not implemented or illegal", instr);

        PcUpdate::Advance
    }

    fn arm_multiply<B: Bus>(&mut self, instr: u32, bus: &mut B) -> PcUpdate {
        let accumulate = extract_bits::<21, 1>(instr) != 0;
        let set_cond_codes = extract_bits::<20, 1>(instr) != 0;
        let rd_idx = extract_bits::<19, 4>(instr);
        let rn_idx = extract_bits::<15, 4>(instr);
        let rs_idx = extract_bits::<11, 4>(instr);
        let rm_idx = extract_bits::<3, 4>(instr);

        let rm = self.registers.read_register_pc_advanced(rm_idx);
        let rs = self.registers.read_register_pc_advanced(rs_idx);

        let mut result = alu::mul(rm, rs);
        if accumulate {
            let rn = self.registers.read_register_pc_advanced(rn_idx);
            (result, _, _) = alu::add(result, rn);
        }

        if set_cond_codes {
            self.registers.set_negative_flag((result as i32).is_negative());
            self.registers.set_zero_flag(result == 0);
        }

        if rd_idx == Registers::PC_IDX {
            return self.branch_to(result, bus)
        }

        self.registers.write_register(rd_idx, result);

        PcUpdate::Advance
    }

    fn arm_multiply_long<B: Bus>(&mut self, instr: u32, bus: &mut B) -> PcUpdate {
        let signed = extract_bits::<22, 1>(instr) != 0;
        let accumulate = extract_bits::<21, 1>(instr) != 0;
        let set_cond_codes = extract_bits::<20, 1>(instr) != 0;
        let rd_hi_idx = extract_bits::<19, 4>(instr);
        let rd_lo_idx = extract_bits::<15, 4>(instr);
        let rs_idx = extract_bits::<11, 4>(instr);
        let rm_idx = extract_bits::<3, 4>(instr);

        let rs = self.registers.read_register_pc_advanced(rs_idx);
        let rm = self.registers.read_register_pc_advanced(rm_idx);

        let (rs, rm) = if signed {
            (rs as i32 as u64, rm as i32 as u64)
        } else {
            (rs as u64, rm as u64)
        };

        let result = if accumulate {
            let acc_hi = self.registers.read_register_pc_advanced(rd_hi_idx) as u64;
            let acc_lo = self.registers.read_register_pc_advanced(rd_lo_idx) as u64;
            alu::mlal(rm, rs, (acc_hi << 32) | acc_lo)
        } else {
            alu::mull(rm, rs)
        };

        if set_cond_codes {
            self.registers.set_negative_flag((result as i64).is_negative());
            self.registers.set_zero_flag(result == 0);
        }

        let result_lo = result as u32;
        let result_hi = (result >> 32) as u32;

        // rd_hi is written after rd_lo: if both are the same register, the rd_hi value is kept
        self.registers.write_register(rd_lo_idx, result_lo);
        self.registers.write_register(rd_hi_idx, result_hi);

        if rd_hi_idx == Registers::PC_IDX || rd_lo_idx == Registers::PC_IDX {
            return self.branch_to(self.registers.read_register(Registers::PC_IDX), bus);
        }

        PcUpdate::Advance
    }

    fn arm_single_data_swap<B: Bus>(&mut self, instr: u32, bus: &mut B) -> PcUpdate {
        let byte_swap = extract_bits::<22, 1>(instr) != 0;
        let rn_idx = extract_bits::<19, 4>(instr);
        let rd_idx = extract_bits::<15, 4>(instr);
        let rm_idx = extract_bits::<3, 4>(instr);

        let base_addr = self.registers.read_register_pc_advanced(rn_idx);
        let rm = self.registers.read_register_pc_advanced(rm_idx);

        let read_mem = if byte_swap {
            let read_byte = self.load_byte(base_addr, bus);
            bus.write_byte(base_addr, rm as u8);
            read_byte
        } else {
            let read_word = self.load_word(base_addr, bus);
            bus.write_word(base_addr, rm);
            read_word
        };

        if rd_idx == Registers::PC_IDX {
            return self.branch_to(read_mem, bus);
        }

        self.registers.write_register(rd_idx, read_mem);

        PcUpdate::Advance
    }

    fn arm_mrs<B: Bus>(&mut self, instr: u32, _bus: &mut B) -> PcUpdate {
        let use_spsr = extract_bits::<22, 1>(instr) != 0;
        let rd_idx = extract_bits::<15, 4>(instr);

        let program_status_reg = if use_spsr {
            self.registers.get_spsr()
        } else {
            self.registers.cpsr
        };

        // The fixtures say it doesnt branch if PC is written to, so for now ill leave it like that so tests pass

        self.registers.write_register(rd_idx, program_status_reg.into());

        PcUpdate::Advance
    }

    fn arm_branch_exchange<B: Bus>(&mut self, instr: u32, bus: &mut B) -> PcUpdate {
        let rn_idx = extract_bits::<3, 4>(instr);

        let branch_addr = self.registers.read_register(rn_idx);
        if branch_addr & LSB != 0 {  // Switch to THUMB mode
            self.registers.cpsr.t = IsaMode::Thumb;
        }

        self.branch_to(branch_addr, bus)
    }

    fn arm_branch_link<B: Bus>(&mut self, instr: u32, bus: &mut B) -> PcUpdate {
        let link = extract_bits::<24, 1>(instr) != 0;
        let offset = extract_signed_bits::<23, 24>(instr) << 2;

        if link {
            let pc = self.registers.read_register(Registers::PC_IDX);
            self.registers.write_register(Registers::LR_IDX, pc.wrapping_sub(4));
        }

        self.branch_relative(offset, bus)
    }

    fn arm_software_interrupt<B: Bus>(&mut self, _instr: u32, bus: &mut B) -> PcUpdate {
        let pc = self.registers.read_register(Registers::PC_IDX);
        let cpsr = self.registers.cpsr;

        self.registers.change_mode(OperationMode::Svc);
        self.registers.spsr_svc = cpsr;
        self.registers.cpsr.i = true;

        self.registers.write_register(Registers::LR_IDX, pc.wrapping_sub(4));

        self.branch_to(0x8, bus)
    }
}
