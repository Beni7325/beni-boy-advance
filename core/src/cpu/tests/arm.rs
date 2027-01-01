use super::{run_fixture_test, run_fixture_test_multiply};

#[test]
fn test_branch_exchange() {
    run_fixture_test("tests/single-step-tests/v1/arm_bx.json.bin");
}

#[test]
fn test_branch_link() {
    run_fixture_test("tests/single-step-tests/v1/arm_b_bl.json.bin");
}

#[test]
fn test_multiply() {
    run_fixture_test_multiply("tests/single-step-tests/v1/arm_mul_mla.json.bin");
}

#[test]
fn test_multiply_long() {
    run_fixture_test_multiply("tests/single-step-tests/v1/arm_mull_mlal.json.bin");
}

#[test]
fn test_mrs() {
    run_fixture_test("tests/single-step-tests/v1/arm_mrs.json.bin");
}

#[test]
fn test_single_data_swap() {
    run_fixture_test("tests/single-step-tests/v1/arm_swp.json.bin");
}

#[test]
fn test_software_interrupt() {
    run_fixture_test("tests/single-step-tests/v1/arm_swi.json.bin");
}
