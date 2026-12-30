use std::marker::PhantomData;

use crate::bus::{Bus, BusAccessSize, WORD_ALIGN_MASK};
use crate::cpu::Arm7Tdmi;
use crate::cpu::arm7tdmi::PcUpdate;
use crate::cpu::alu::{self, AluOp, Cond, HiRegOp, ImmOp, ShiftOp};
use crate::cpu::decode::*;
use crate::cpu::registers::{IsaMode, OperationMode, Registers};
use crate::fill_dispatch;

const SIZE_THUMB_DISPATCH: usize = 1 << 10; // We use 10 bits to decode thumb instructions (15-6)

type ThumbHandler<B> = fn(&mut Arm7Tdmi, u16, &mut B) -> PcUpdate;

pub struct ThumbDispatch<B>(PhantomData<B>);

impl<B: Bus> ThumbDispatch<B> {
    pub const TABLE: [ThumbHandler<B>; SIZE_THUMB_DISPATCH] = fill_dispatch!(
        default: Arm7Tdmi::thumb_noop,
        "00011....." => Arm7Tdmi::thumb_add_subtract,                   // ADD, SUB
        "000......." => Arm7Tdmi::thumb_move_shifted_register,          // LSL, LSR, ASR
        "001......." => Arm7Tdmi::thumb_immediate_operations,           // MOV, CMP, ADD, SUB immediate
        "010000...." => Arm7Tdmi::thumb_alu_operations,                 // ALU operations
        "01000111.." => Arm7Tdmi::thumb_branch_exchange,                // BX
        "010001...." => Arm7Tdmi::thumb_hi_register_operations,         // ADD, CMP, MOV (high registers)
        "01001....." => Arm7Tdmi::thumb_pc_relative_load,               // LDR           (PC-relative)
        "0101.01..." => Arm7Tdmi::thumb_load_store_halfword_reg_offset, // LDRH, STRH    (register offset)
        "0101.11..." => Arm7Tdmi::thumb_load_sign_extended_reg_offset,  // LDRSH, LDRSB  (register offset)
        "0101.00..." => Arm7Tdmi::thumb_load_store_reg_offset,          // LDR, STR      (register offset)
        "0101.10..." => Arm7Tdmi::thumb_load_store_reg_offset,          // LDRB, STRB    (register offset)
        "0110......" => Arm7Tdmi::thumb_load_store_imm_offset,          // LDR, STR      (immediate offset)
        "0111......" => Arm7Tdmi::thumb_load_store_imm_offset,          // LDRB, STRB    (immediate offset)
        "1000......" => Arm7Tdmi::thumb_load_store_halfword_imm_offset, // LDRH, STRH    (immediate offset)
        "1001......" => Arm7Tdmi::thumb_sp_relative_load_store,         // LDR, STR      (SP-relative)
        "1010......" => Arm7Tdmi::thumb_load_address,                   // ADD (SP or PC)
        "10110000.." => Arm7Tdmi::thumb_add_offset_sp,                  // ADD, SUB (SP)
        "1011010..." => Arm7Tdmi::thumb_push_registers,                 // PUSH
        "1011110..." => Arm7Tdmi::thumb_pop_registers,                  // POP
        "11000....." => Arm7Tdmi::thumb_store_multiple,                 // STM
        "11001....." => Arm7Tdmi::thumb_load_multiple,                  // LDM
        "11011111.." => Arm7Tdmi::thumb_software_interrupt,             // SWI
        "11011110.." => Arm7Tdmi::thumb_undefined_cond_branch,          // Undefined instructions in Bcc range
        "1101......" => Arm7Tdmi::thumb_cond_branch,                    // Bcc
        "11100....." => Arm7Tdmi::thumb_uncond_branch,                  // B
        "11110....." => Arm7Tdmi::thumb_long_branch_link_prefix,        // BL prefix
        "11111....." => Arm7Tdmi::thumb_long_branch_link_suffix,        // BL suffix
    );
}

impl Arm7Tdmi {
    fn thumb_noop<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        println!("[NOOP]: Thumb instruction 0x{:04X} not implemented or illegal", instr);

        PcUpdate::Advance
    }

    fn thumb_add_subtract<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let use_immediate = thumb_bits::<10, 1>(instr) != 0;
        let subtract = thumb_bits::<9, 1>(instr) != 0;
        let rs_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let operand = {
            let raw = thumb_bits::<8, 3>(instr);
            if use_immediate { raw } else { self.registers.read_register(raw) }
        };

        let rs = self.registers.read_register(rs_idx);

        let (result, carry, overflow) = if subtract {
            alu::sub(rs, operand)
        } else {
            alu::add(rs, operand)
        };

        self.registers.write_register(rd_idx, result);

        self.registers.set_negative_flag((result as i32).is_negative());
        self.registers.set_zero_flag(result == 0);
        self.registers.set_carry_flag(carry);
        self.registers.set_overflow_flag(overflow);

        PcUpdate::Advance
    }

    fn thumb_move_shifted_register<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let shift_operation = thumb_bits::<12, 2>(instr).into();
        let shift = thumb_bits::<10, 5>(instr) as u8;
        let rs_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let rs = self.registers.read_register(rs_idx);

        let (result, carry): (u32, Option<bool>) = match shift_operation {
            ShiftOp::Lsl => alu::lsl(rs, shift),
            ShiftOp::Lsr => alu::lsr(rs, shift, true),
            ShiftOp::Asr => alu::asr(rs, shift, true),
            ShiftOp::Ror => unreachable!()
        };
        
        self.registers.write_register(rd_idx, result);

        if let Some(c) = carry {
            self.registers.set_carry_flag(c);
        }
        self.registers.set_negative_flag((result as i32).is_negative());
        self.registers.set_zero_flag(result == 0);

        PcUpdate::Advance
    }

    fn thumb_immediate_operations<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let op = thumb_bits::<12, 2>(instr).into();
        let rd_idx = thumb_bits::<10, 3>(instr);
        let imm = thumb_bits::<7, 8>(instr);

        let rd = self.registers.read_register(rd_idx);

        let with_carry_overflow = |(r, c, v)| (r, Some((c, v)));

        let (result, carry_overflow): (u32, Option<(bool, bool)>) = match op {
            ImmOp::Mov              => (imm, None),
            ImmOp::Cmp | ImmOp::Sub => with_carry_overflow(alu::sub(rd, imm)),
            ImmOp::Add              => with_carry_overflow(alu::add(rd, imm))
        };

        if !matches!(op, ImmOp::Cmp) {
            self.registers.write_register(rd_idx, result);
        }

        self.registers.set_negative_flag((result as i32).is_negative());
        self.registers.set_zero_flag(result == 0);
        if let Some((carry, overflow)) = carry_overflow {
            self.registers.set_carry_flag(carry);
            self.registers.set_overflow_flag(overflow);
        }

        PcUpdate::Advance
    }

    fn thumb_alu_operations<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let alu_op = thumb_bits::<9, 4>(instr).into();
        let rs_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let rs = self.registers.read_register(rs_idx);
        let rd = self.registers.read_register(rd_idx);

        let with_carry_overflow = |(r, c, v)| (r, Some(c), Some(v));
        let with_carry = |(r, c)| (r, c, None);

        let (result, carry, overflow): (u32, Option<bool>, Option<bool>) = match alu_op {
            // Logical
            AluOp::And => (rd &  rs, None, None),
            AluOp::Eor => (rd ^  rs, None, None),
            AluOp::Tst => (rd &  rs, None, None),
            AluOp::Orr => (rd |  rs, None, None),
            AluOp::Bic => (rd & !rs, None, None),
            AluOp::Mvn => (     !rs, None, None),

            // Shifts
            AluOp::Lsl => with_carry(alu::lsl(rd, rs as u8)),
            AluOp::Lsr => with_carry(alu::lsr(rd, rs as u8, false)),
            AluOp::Asr => with_carry(alu::asr(rd, rs as u8, false)),
            AluOp::Ror => with_carry(alu::ror(rd, rs as u8)),

            // Arithmetic
            AluOp::Adc => with_carry_overflow(alu::adc(rd, rs,  self.registers.get_carry_flag())),
            AluOp::Sbc => with_carry_overflow(alu::sbc(rd, rs, !self.registers.get_carry_flag())),
            AluOp::Neg => with_carry_overflow(alu::sub( 0, rs)),
            AluOp::Cmp => with_carry_overflow(alu::sub(rd, rs)),
            AluOp::Cmn => with_carry_overflow(alu::add(rd, rs)),
            AluOp::Mul => (alu::mul(rd, rs), None, None)
        };

        if !matches!(alu_op, AluOp::Tst | AluOp::Cmp | AluOp::Cmn) {
            self.registers.write_register(rd_idx, result);
        }

        if let Some(c) = carry {
            self.registers.set_carry_flag(c);
        }
        if let Some(v) = overflow {
            self.registers.set_overflow_flag(v);
        }
        self.registers.set_negative_flag((result as i32).is_negative());
        self.registers.set_zero_flag(result == 0);

        PcUpdate::Advance
    }

    fn thumb_branch_exchange<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let h2 = thumb_bits::<6, 1>(instr);
        let rs_hs_idx = thumb_bits::<5, 3>(instr);

        let src_idx = h2 << 3 | rs_hs_idx;
        let branch_addr = self.registers.read_register(src_idx);

        if branch_addr & LSB == 0 {  // Switch to ARM mode
            self.registers.cpsr.t = IsaMode::Arm;
        }

        self.branch_to(branch_addr, bus)
    }

    fn thumb_hi_register_operations<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let hi_reg_op: HiRegOp = thumb_bits::<9, 2>(instr).into();
        let h1 = thumb_bits::<7, 1>(instr);
        let h2 = thumb_bits::<6, 1>(instr);
        let rs_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let src_idx = h2 << 3 | rs_idx;
        let dst_idx = h1 << 3 | rd_idx;

        let src = self.registers.read_register(src_idx);
        let dst = self.registers.read_register(dst_idx);

        let result = match hi_reg_op {
            HiRegOp::Add => alu::add(dst, src).0,
            HiRegOp::Mov => src,
            HiRegOp::Cmp => {
                let (result, carry, overflow) = alu::sub(dst, src);

                self.registers.set_negative_flag((result as i32).is_negative());
                self.registers.set_zero_flag(result == 0);
                self.registers.set_carry_flag(carry);
                self.registers.set_overflow_flag(overflow);

                return PcUpdate::Advance;
            }
        };

        if dst_idx == Registers::PC_IDX {
            return self.branch_to(result, bus);
        }

        self.registers.write_register(dst_idx, result);

        PcUpdate::Advance
    }

    fn thumb_pc_relative_load<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let rd_idx = thumb_bits::<10, 3>(instr);
        let imm = thumb_bits::<7, 8>(instr) << 2;

        let pc = self.registers.read_register(Registers::PC_IDX) & WORD_ALIGN_MASK;

        let word = self.load_word(pc.wrapping_add(imm), bus);
        self.registers.write_register(rd_idx, word);

        PcUpdate::Advance
    }

    fn thumb_load_store_reg_offset<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let op = thumb_bits::<11, 1>(instr).into();
        let byte_transfer = thumb_bits::<10, 1>(instr) != 0;
        let ro_idx = thumb_bits::<8, 3>(instr);
        let rb_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let ro = self.registers.read_register(ro_idx);
        let rb = self.registers.read_register(rb_idx);
        let addr = rb.wrapping_add(ro);

        let width = match byte_transfer {
            true  => BusAccessSize::Byte,
            false => BusAccessSize::Word
        };
        self.load_store(addr, bus, rd_idx, op, width);
        
        PcUpdate::Advance
    }

    fn thumb_load_store_halfword_reg_offset<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let op = thumb_bits::<11, 1>(instr).into();
        let ro_idx = thumb_bits::<8, 3>(instr);
        let rb_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let ro = self.registers.read_register(ro_idx);
        let rb = self.registers.read_register(rb_idx);
        let addr = rb.wrapping_add(ro);

        self.load_store(addr, bus, rd_idx, op, BusAccessSize::Halfword);

        PcUpdate::Advance
    }

    fn thumb_load_sign_extended_reg_offset<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let halfword = thumb_bits::<11, 1>(instr) != 0;
        let ro_idx = thumb_bits::<8, 3>(instr);
        let rb_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let ro = self.registers.read_register(ro_idx);
        let rb = self.registers.read_register(rb_idx);
        let addr = rb.wrapping_add(ro);

        let value = if halfword {
            let value = self.load_halfword(addr, bus);
            if addr & LSB == 0 {
                value as i16 as u32
            } else {
                // An unaligned LDSH sign extends only the addressed byte after the rotation
                value as i8 as u32
            }
        } else {
            self.load_byte(addr, bus) as i8 as u32
        };

        self.registers.write_register(rd_idx, value);

        PcUpdate::Advance
    }

    fn thumb_load_store_imm_offset<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let byte_transfer = thumb_bits::<12, 1>(instr) != 0;
        let op = thumb_bits::<11, 1>(instr).into();
        let mut imm = thumb_bits::<10, 5>(instr);
        let rb_idx: u32 = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let rb = self.registers.read_register(rb_idx);
        if !byte_transfer {
            imm <<= 2;
        }
        let addr = rb.wrapping_add(imm);

        let width = match byte_transfer {
            true  => BusAccessSize::Byte,
            false => BusAccessSize::Word
        };
        self.load_store(addr, bus, rd_idx, op, width);

        PcUpdate::Advance
    }

    fn thumb_load_store_halfword_imm_offset<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let op = thumb_bits::<11, 1>(instr).into();
        let imm = thumb_bits::<10, 5>(instr) << 1;
        let rb_idx = thumb_bits::<5, 3>(instr);
        let rd_idx = thumb_bits::<2, 3>(instr);

        let rb = self.registers.read_register(rb_idx);
        let addr = rb.wrapping_add(imm);

        self.load_store(addr, bus, rd_idx, op, BusAccessSize::Halfword);
        
        PcUpdate::Advance
    }

    fn thumb_sp_relative_load_store<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let op = thumb_bits::<11, 1>(instr).into();
        let rd_idx = thumb_bits::<10, 3>(instr);
        let imm = thumb_bits::<7, 8>(instr) << 2;

        let sp = self.registers.read_register(Registers::SP_IDX);
        let addr = sp.wrapping_add(imm);

        self.load_store(addr, bus, rd_idx, op, BusAccessSize::Word);

        PcUpdate::Advance
    }

    fn thumb_load_address<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let use_sp = thumb_bits::<11, 1>(instr) != 0;
        let rd_idx = thumb_bits::<10, 3>(instr);
        let imm = thumb_bits::<7, 8>(instr) << 2;

        let src: u32 = if use_sp {
            self.registers.read_register(Registers::SP_IDX)
        } else {
            self.registers.read_register(Registers::PC_IDX) & WORD_ALIGN_MASK
        };

        self.registers.write_register(rd_idx, src.wrapping_add(imm));

        PcUpdate::Advance
    }

    fn thumb_add_offset_sp<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let negative_offset = thumb_bits::<7, 1>(instr) != 0;
        let offset = thumb_bits::<6, 7>(instr) << 2;

        let sp = self.registers.read_register(Registers::SP_IDX);

        let result = if negative_offset {
            sp.wrapping_sub(offset)
        } else {
            sp.wrapping_add(offset)
        };

        self.registers.write_register(Registers::SP_IDX, result);

        PcUpdate::Advance
    }

    fn thumb_push_registers<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let store_lr = thumb_bits::<8, 1>(instr);
        let rlist = store_lr << Registers::LR_IDX | thumb_bits::<7, 8>(instr);

        let sp = self.registers.read_register(Registers::SP_IDX);

        // Special case: If rlist is empty, sp reserves space for 16 regs but only writes pc
        let n_regs = if rlist == 0 { 16 } else { rlist.count_ones() };
        let mut addr = sp.wrapping_sub(4 * n_regs);
        self.registers.write_register(Registers::SP_IDX, addr);

        for reg in low_regs_in_list(rlist) {
            let value = self.registers.read_register(reg);
            bus.write_word(addr, value);
            addr = addr.wrapping_add(4);
        }
        if rlist == 0 {
            let pc = self.registers.read_register(Registers::PC_IDX);
            bus.write_word(addr, pc.wrapping_add(2));
        } else if store_lr != 0 {
            let lr = self.registers.read_register(Registers::LR_IDX);
            bus.write_word(addr, lr);
        }

        PcUpdate::Advance
    }

    fn thumb_pop_registers<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let load_pc = thumb_bits::<8, 1>(instr);
        let rlist = load_pc << Registers::PC_IDX | thumb_bits::<7, 8>(instr);

        let sp = self.registers.read_register(Registers::SP_IDX);

        // Special case: If rlist is empty, sp releases the space ofr 16 regs but only loads pc
        let n_regs = if rlist == 0 { 16 } else { rlist.count_ones() };
        let mut addr = sp;
        self.registers.write_register(Registers::SP_IDX, sp.wrapping_add(4 * n_regs));

        for reg in low_regs_in_list(rlist) {
            let value = self.load_word_raw(addr, bus);
            self.registers.write_register(reg, value);
            addr = addr.wrapping_add(4);
        }
        if load_pc != 0 || rlist == 0 {
            let new_pc = self.load_word_raw(addr, bus);

            return self.branch_to(new_pc, bus);
        }

        PcUpdate::Advance
    }

    fn thumb_store_multiple<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let rb_idx = thumb_bits::<10, 3>(instr);
        let rlist = thumb_bits::<7, 8>(instr);

        // Special case: If rlist is empty, rb advances by the space of 16 regs but only pc is stored
        let n_regs = if rlist == 0 { 16 } else { rlist.count_ones() };
        let mut addr = self.registers.read_register(rb_idx);
        let new_base = addr.wrapping_add(4 * n_regs);

        // The writeback occurs after the first store, so the unchanged rb is stored only if it is first in the list
        let rb_is_first = rlist.trailing_zeros() == rb_idx;

        for reg in low_regs_in_list(rlist) {
            let value = if reg == rb_idx && !rb_is_first {
                new_base
            } else {
                self.registers.read_register(reg)
            };
            bus.write_word(addr, value);
            addr = addr.wrapping_add(4);
        }
        if rlist == 0 {
            let pc = self.registers.read_register(Registers::PC_IDX);
            bus.write_word(addr, pc.wrapping_add(2));
        }

        self.registers.write_register(rb_idx, new_base);

        PcUpdate::Advance
    }

    fn thumb_load_multiple<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let rb_idx = thumb_bits::<10, 3>(instr);
        let rlist = thumb_bits::<7, 8>(instr);

        // Special case: If rlist is empty, rb advances by the space of 16 regs but only pc is loaded
        let n_regs = if rlist == 0 { 16 } else { rlist.count_ones() };
        let mut addr = self.registers.read_register(rb_idx);
        let new_base = addr.wrapping_add(4 * n_regs);
        self.registers.write_register(rb_idx, new_base);

        for reg in low_regs_in_list(rlist) {
            let value = self.load_word_raw(addr, bus);
            self.registers.write_register(reg, value);
            addr = addr.wrapping_add(4);
        }
        if rlist == 0 {
            let new_pc = self.load_word_raw(addr, bus);

            return self.branch_to(new_pc, bus);
        }

        PcUpdate::Advance
    }

    fn thumb_software_interrupt<B: Bus>(&mut self, _instr: u16, bus: &mut B) -> PcUpdate {
        let pc = self.registers.read_register(Registers::PC_IDX);
        let cpsr = self.registers.cpsr;

        self.registers.change_mode(OperationMode::Svc);
        self.registers.spsr_svc = cpsr;
        self.registers.cpsr.i = true;

        self.registers.write_register(Registers::LR_IDX, pc.wrapping_sub(2));

        self.registers.cpsr.t = IsaMode::Arm;
        self.branch_to(0x8, bus)
    }

    fn thumb_undefined_cond_branch<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let offset = thumb_signed_bits::<7, 8>(instr) << 1;

        self.branch_relative(offset, bus)
    }

    fn thumb_cond_branch<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let cond: Cond = thumb_bits::<11,4>(instr).into();
        let offset = thumb_signed_bits::<7, 8>(instr) << 1;

        let branch = match cond {
            Cond::Eq =>  self.registers.get_zero_flag(),
            Cond::Ne => !self.registers.get_zero_flag(),
            Cond::Cs =>  self.registers.get_carry_flag(),
            Cond::Cc => !self.registers.get_carry_flag(),
            Cond::Mi =>  self.registers.get_negative_flag(),
            Cond::Pl => !self.registers.get_negative_flag(),
            Cond::Vs =>  self.registers.get_overflow_flag(),
            Cond::Vc => !self.registers.get_overflow_flag(),
            Cond::Hi =>  self.registers.get_carry_flag() && !self.registers.get_zero_flag(),
            Cond::Ls => !self.registers.get_carry_flag() ||  self.registers.get_zero_flag(),
            Cond::Ge =>  self.registers.get_negative_flag() == self.registers.get_overflow_flag(),
            Cond::Lt =>  self.registers.get_negative_flag() != self.registers.get_overflow_flag(),
            Cond::Gt => !self.registers.get_zero_flag() && (self.registers.get_negative_flag() == self.registers.get_overflow_flag()),
            Cond::Le =>  self.registers.get_zero_flag() || (self.registers.get_negative_flag() != self.registers.get_overflow_flag()),
        };

        if branch {
            return self.branch_relative(offset, bus);
        }

        PcUpdate::Advance
    }

    fn thumb_uncond_branch<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let offset = thumb_signed_bits::<10, 11>(instr) << 1;

        self.branch_relative(offset, bus)
    }

    fn thumb_long_branch_link_prefix<B: Bus>(&mut self, instr: u16, _bus: &mut B) -> PcUpdate {
        let offset_high = thumb_signed_bits::<10, 11>(instr) << 12;

        let pc = self.registers.read_register(Registers::PC_IDX);
        self.registers.write_register(Registers::LR_IDX, pc.wrapping_add_signed(offset_high));

        PcUpdate::Advance
    }

    fn thumb_long_branch_link_suffix<B: Bus>(&mut self, instr: u16, bus: &mut B) -> PcUpdate {
        let offset_low = thumb_bits::<10, 11>(instr) << 1;

        let lr = self.registers.read_register(Registers::LR_IDX);
        let pc = self.registers.read_register(Registers::PC_IDX);

        self.registers.write_register(Registers::LR_IDX, pc.wrapping_sub(2) | LSB);

        self.branch_to(lr.wrapping_add(offset_low), bus)
    }
}
