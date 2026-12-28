mod fixture;
mod mock_bus;
mod thumb;

use pretty_assertions::assert_eq;
use crate::{bus::BusAccessKind, cpu::Arm7Tdmi};
use crate::cpu::decode::extract_bits;
use fixture::{CpuState, load_test_fixtures, TestFixture, Transaction};
use mock_bus::MockBus;

fn run_thumb_fixture_test_with(fixture_path: &str, adjust: impl Fn(&mut TestFixture)) {

    let mut cpu = Arm7Tdmi::default();

    for (i, mut fixture) in load_test_fixtures(fixture_path).into_iter().enumerate() {
        adjust(&mut fixture);

        let mut bus = MockBus::new(fixture.opcode, fixture.base_addr, fixture.transactions);

        cpu.registers = fixture.initial.into();
        cpu.execute_thumb(fixture.opcode as u16, &mut bus);
        cpu.registers.save_banked_regs();

        assert_eq!(
            fixture.final_state,
            CpuState::from(cpu.registers),
            "Test case {i} failed: Registers",
        );

        let fixture_writes: Vec<&Transaction> = bus.fixture_transactions.iter().filter(|txn| txn.kind == BusAccessKind::Write).collect();
        assert_eq!(
            fixture_writes,
            bus.bus_write_transactions.iter().collect::<Vec<_>>(),
            "Test case {i} failed: Write Transactions",
        );
    }
}

fn run_thumb_fixture_test(fixture_path: &str) {
    run_thumb_fixture_test_with(fixture_path, |_| {});
}

fn run_thumb_fixture_test_no_mul_carry<const HIGH: u32, const N: u32>(fixture_path: &str, mul_opcode: u32) {
    run_thumb_fixture_test_with(fixture_path, |fixture| {
        if extract_bits::<HIGH, N>(fixture.opcode) == mul_opcode {
            // The carry flag is meaningless after a MUL, so expect the initial value
            let carry_mask = 1 << 29;
            fixture.final_state.cpsr = (fixture.final_state.cpsr & !carry_mask) | (fixture.initial.cpsr & carry_mask);
        }
    });
}
