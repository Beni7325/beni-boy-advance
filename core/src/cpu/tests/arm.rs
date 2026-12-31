use super::{run_fixture_test, run_fixture_test_multiply};

#[test]
fn test_branch_exchange() {
    run_fixture_test("tests/single-step-tests/arm_bx.json");
}

#[test]
fn test_branch_link() {
    run_fixture_test("tests/single-step-tests/arm_b_bl.json");
}

#[test]
fn test_multiply() {
    run_fixture_test_multiply("tests/single-step-tests/arm_mul_mla.json");
}
