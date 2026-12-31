use super::run_fixture_test;

#[test]
fn test_branch_exchange() {
    run_fixture_test("tests/single-step-tests/arm_bx.json");
}

#[test]
fn test_branch_link() {
    run_fixture_test("tests/single-step-tests/arm_b_bl.json");
}
