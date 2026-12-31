use std::marker::PhantomData;

use crate::cpu::Arm7Tdmi;
use crate::cpu::arm7tdmi::PcUpdate;
use crate::bus::Bus;
use crate::cpu::decode::{LSB, extract_bits, extract_signed_bits, match_opcode_pattern};
use crate::cpu::registers::{IsaMode, Registers};
use crate::fill_dispatch;

const SIZE_ARM_DISPATCH: usize = 1 << 12; // We use 12 bits to decode ARM instructions (27-20 and 7-4)

type ArmHandler<B> = fn(&mut Arm7Tdmi, u32, &mut B) -> PcUpdate;

pub struct ArmDispatch<B>(PhantomData<B>);

impl<B: Bus> ArmDispatch<B> {
    pub const TABLE: [ArmHandler<B>; SIZE_ARM_DISPATCH] = fill_dispatch!(
        default: Arm7Tdmi::arm_noop,
        "000100100001" => Arm7Tdmi::arm_branch_exchange, // BX
        "101........." => Arm7Tdmi::arm_branch_link,     // B, BL
    );
}

impl Arm7Tdmi {
    fn arm_noop<B: Bus>(&mut self, instr: u32, _bus: &mut B) -> PcUpdate {
        println!("[NOOP]: ARM instruction 0x{:08X} not implemented or illegal", instr);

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
}
