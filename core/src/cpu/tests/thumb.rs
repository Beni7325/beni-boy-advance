use super::{run_fixture_test, run_fixture_test_aligned_pc, run_fixture_test_no_mul_carry};

#[test]
fn test_add_subtract() {
    run_fixture_test("tests/single-step-tests/v1/thumb_add_sub.json.bin");
}

#[test]
fn test_move_shifted_register() {
    run_fixture_test("tests/single-step-tests/v1/thumb_lsl_lsr_asr.json.bin");
}

#[test]
fn test_immediate_operations() {
    run_fixture_test("tests/single-step-tests/v1/thumb_mov_cmp_add_sub.json.bin");
}

#[test]
fn test_alu_operations() {
    run_fixture_test_no_mul_carry::<9, 4>("tests/single-step-tests/v1/thumb_data_proc.json.bin", 0b1101);
}

#[test]
fn test_branch_exchange() {
    run_fixture_test("tests/single-step-tests/v1/thumb_bx.json.bin");
}

#[test]
fn test_hi_register_operations() {
    run_fixture_test("tests/single-step-tests/v1/thumb_add_cmp_mov_hi.json.bin");
}

#[test]
fn test_pc_relative_load() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldr_pc_rel.json.bin");
}

#[test]
fn test_load_store_reg_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldr_str_reg_offset.json.bin");
}

#[test]
fn test_load_store_byte_reg_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldrsb_strb_reg_offset.json.bin");
}

#[test]
fn test_load_store_halfword_reg_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldrh_strh_reg_offset.json.bin");
}

#[test]
fn test_load_sign_extended_reg_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldrsh_ldrsb_reg_offset.json.bin");
}

#[test]
fn test_load_store_imm_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldr_str_imm_offset.json.bin");
}

#[test]
fn test_load_store_byte_imm_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldrb_strb_imm_offset.json.bin");
}

#[test]
fn test_load_store_halfword_imm_offset() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldrh_strh_imm_offset.json.bin");
}

#[test]
fn test_sp_relative_load_store() {
    run_fixture_test("tests/single-step-tests/v1/thumb_ldr_str_sp_rel.json.bin");
}

#[test]
fn test_load_address() {
    run_fixture_test("tests/single-step-tests/v1/thumb_add_sp_or_pc.json.bin");
}

#[test]
fn test_add_offset_sp() {
    run_fixture_test("tests/single-step-tests/v1/thumb_add_sub_sp.json.bin");
}

#[test]
fn test_push_pop_registers() {
    run_fixture_test_aligned_pc("tests/single-step-tests/v1/thumb_push_pop.json.bin");
}

#[test]
fn test_load_store_multiple() {
    run_fixture_test_aligned_pc("tests/single-step-tests/v1/thumb_ldm_stm.json.bin");
}

#[test]
fn test_software_interrupt() {
    run_fixture_test("tests/single-step-tests/v1/thumb_swi.json.bin");
}

#[test]
fn test_undefined_cond_branch() {
    run_fixture_test("tests/single-step-tests/v1/thumb_undefined_bcc.json.bin");
}

#[test]
fn test_cond_branch() {
    run_fixture_test("tests/single-step-tests/v1/thumb_bcc.json.bin");
}

#[test]
fn test_uncond_branch() {
    run_fixture_test("tests/single-step-tests/v1/thumb_b.json.bin");
}

#[test]
fn test_long_branch_link_prefix() {
    run_fixture_test("tests/single-step-tests/v1/thumb_bl_blx_prefix.json.bin");
}

#[test]
fn test_long_branch_link_suffix() {
    run_fixture_test("tests/single-step-tests/v1/thumb_bl_suffix.json.bin");
}
