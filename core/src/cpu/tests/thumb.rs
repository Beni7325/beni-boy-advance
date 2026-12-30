use super::{run_fixture_test, run_fixture_test_aligned_pc, run_fixture_test_no_mul_carry};

#[test]
fn test_add_subtract() {
    run_fixture_test("tests/single-step-tests/thumb_add_sub.json");
}

#[test]
fn test_move_shifted_register() {
    run_fixture_test("tests/single-step-tests/thumb_lsl_lsr_asr.json");
}

#[test]
fn test_immediate_operations() {
    run_fixture_test("tests/single-step-tests/thumb_mov_cmp_add_sub.json");
}

#[test]
fn test_alu_operations() {
    run_fixture_test_no_mul_carry::<9, 4>("tests/single-step-tests/thumb_data_proc.json", 0b1101);
}

#[test]
fn test_branch_exchange() {
    run_fixture_test("tests/single-step-tests/thumb_bx.json");
}

#[test]
fn test_hi_register_operations() {
    run_fixture_test("tests/single-step-tests/thumb_add_cmp_mov_hi.json");
}

#[test]
fn test_pc_relative_load() {
    run_fixture_test("tests/single-step-tests/thumb_ldr_pc_rel.json");
}

#[test]
fn test_load_store_reg_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldr_str_reg_offset.json");
}

#[test]
fn test_load_store_byte_reg_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldrsb_strb_reg_offset.json");
}

#[test]
fn test_load_store_halfword_reg_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldrh_strh_reg_offset.json");
}

#[test]
fn test_load_sign_extended_reg_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldrsh_ldrsb_reg_offset.json");
}

#[test]
fn test_load_store_imm_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldr_str_imm_offset.json");
}

#[test]
fn test_load_store_byte_imm_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldrb_strb_imm_offset.json");
}

#[test]
fn test_load_store_halfword_imm_offset() {
    run_fixture_test("tests/single-step-tests/thumb_ldrh_strh_imm_offset.json");
}

#[test]
fn test_sp_relative_load_store() {
    run_fixture_test("tests/single-step-tests/thumb_ldr_str_sp_rel.json");
}

#[test]
fn test_load_address() {
    run_fixture_test("tests/single-step-tests/thumb_add_sp_or_pc.json");
}

#[test]
fn test_add_offset_sp() {
    run_fixture_test("tests/single-step-tests/thumb_add_sub_sp.json");
}

#[test]
fn test_push_pop_registers() {
    run_fixture_test_aligned_pc("tests/single-step-tests/thumb_push_pop.json");
}

#[test]
fn test_load_store_multiple() {
    run_fixture_test_aligned_pc("tests/single-step-tests/thumb_ldm_stm.json");
}

#[test]
fn test_software_interrupt() {
    run_fixture_test("tests/single-step-tests/thumb_swi.json");
}

#[test]
fn test_undefined_cond_branch() {
    run_fixture_test("tests/single-step-tests/thumb_undefined_bcc.json");
}

#[test]
fn test_cond_branch() {
    run_fixture_test("tests/single-step-tests/thumb_bcc.json");
}

#[test]
fn test_uncond_branch() {
    run_fixture_test("tests/single-step-tests/thumb_b.json");
}

#[test]
fn test_long_branch_link_prefix() {
    run_fixture_test("tests/single-step-tests/thumb_bl_blx_prefix.json");
}

#[test]
fn test_long_branch_link_suffix() {
    run_fixture_test("tests/single-step-tests/thumb_bl_suffix.json");
}
