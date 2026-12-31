mod arm;
mod fixture;
mod mock_bus;
mod thumb;

use pretty_assertions::assert_eq;
use crate::cpu::Arm7Tdmi;
use crate::cpu::decode::extract_bits;
use crate::cpu::registers::IsaMode;
use fixture::{CpuState, load_test_fixtures, TestFixture};
use mock_bus::MockBus;

fn run_fixture_test_with(fixture_path: &str, adjust: impl Fn(&mut TestFixture)) {

    for (i, mut fixture) in load_test_fixtures(fixture_path).into_iter().enumerate() {
        adjust(&mut fixture);

        let mut bus = MockBus::new(fixture.opcode, fixture.base_addr, fixture.transactions);

        let mut cpu = Arm7Tdmi::from(fixture.initial_state);
        cpu.execute_instruction(&mut bus);
        cpu.registers.save_banked_regs();

        if cpu.registers.cpsr.t == IsaMode::Thumb {
            fixture.final_state.truncate_thumb_pipeline();
        }

        assert_eq!(
            fixture.final_state,
            CpuState::from(cpu),
            "Test case {i} failed: CPU state",
        );

        assert_eq!(
            bus.fixture_transactions,
            *bus.bus_transactions.borrow(),
            "Test case {i} failed: Transactions",
        );
    }
}

fn run_fixture_test(fixture_path: &str) {
    run_fixture_test_with(fixture_path, |_| {});
}

fn ignore_mul_carry(fixture: &mut TestFixture) {
    // The carry flag is meaningless after a MUL, so expect the initial value
    let carry_mask = 1 << 29;
    fixture.final_state.cpsr = (fixture.final_state.cpsr & !carry_mask) | (fixture.initial_state.cpsr & carry_mask);
}

fn align_pc(fixture: &mut TestFixture) {
    // The fixtures can keep bit 0 of PC, but according to the spec this bit is always zero
    fixture.final_state.r[15] &= !1;
}

fn run_fixture_test_no_mul_carry<const HIGH: u32, const N: u32>(fixture_path: &str, mul_opcode: u32) {
    run_fixture_test_with(fixture_path, |fixture| {
        if extract_bits::<HIGH, N>(fixture.opcode) == mul_opcode {
            ignore_mul_carry(fixture);
        }
    });
}

fn run_fixture_test_aligned_pc(fixture_path: &str) {
    run_fixture_test_with(fixture_path, align_pc);
}

fn run_fixture_test_multiply(fixture_path: &str) {
    run_fixture_test_with(fixture_path, |fixture| {
        ignore_mul_carry(fixture);
        align_pc(fixture);
    });
}
