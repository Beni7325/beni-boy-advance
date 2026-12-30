use std::marker::PhantomData;

use crate::cpu::Arm7Tdmi;
use crate::cpu::arm7tdmi::PcUpdate;
use crate::bus::Bus;
use crate::fill_dispatch;

const SIZE_ARM_DISPATCH: usize = 1 << 12; // We use 12 bits to decode ARM instructions (27-20 and 7-4)

pub struct ArmDispatch<B>(PhantomData<B>);

impl<B: Bus> ArmDispatch<B> {
    pub const TABLE: [fn(&mut Arm7Tdmi, u32, &mut B) -> PcUpdate; SIZE_ARM_DISPATCH] = fill_dispatch!(
        size: SIZE_ARM_DISPATCH,
        default: Arm7Tdmi::arm_noop,
    );
}

impl Arm7Tdmi {
    fn arm_noop<B: Bus>(&mut self, instr: u32, _bus: &mut B) -> PcUpdate {
        println!("[NOOP]: ARM instruction 0x{:08X} not implemented or illegal", instr);

        PcUpdate::Advance
    }
}
