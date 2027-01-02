pub const MSB: u32 = 1 << (u32::BITS - 1);
pub const LSB: u32 = 1;

pub const fn extract_bits<const HIGH: u32, const N: u32>(data: u32) -> u32 {
    const {
        assert!(HIGH < 32, "HIGH out of range");
        assert!(N >= 1 && N <= HIGH + 1, "N out of range");
    }
    (data >> (HIGH + 1 - N)) & (u32::MAX >> (32 - N))
}

pub const fn extract_signed_bits<const HIGH: u32, const N: u32>(instr: u32) -> i32 {
    // Shift the fields sign bit up to bit 31, then shift back arithmetically to sign extend
    ((extract_bits::<HIGH, N>(instr) << (32 - N)) as i32) >> (32 - N)
}

pub const fn thumb_bits<const HIGH: u32, const N: u32>(instr: u16) -> u32 {
    const { assert!(HIGH < 16, "HIGH out of range for THUMB") }
    extract_bits::<HIGH, N>(instr as u32)
}

pub const fn thumb_signed_bits<const HIGH: u32, const N: u32>(instr: u16) -> i32 {
    // Shift the fields sign bit up to bit 31, then shift back arithmetically to sign extend
    ((thumb_bits::<HIGH, N>(instr) << (32 - N)) as i32) >> (32 - N)
}

pub fn low_regs_in_list(rlist: u32) -> impl Iterator<Item = u32> {
    (0..8).filter(move |reg| rlist & (LSB << reg) != 0)
}

pub const fn parse_opcode_pattern(pattern: &str) -> (u32, u32) {

    let mut mask = 0;
    let mut target = 0;

    let bytes = pattern.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'0' => {
                mask = (mask << 1) | 1;
                target = target << 1;
            },
            b'1' => {
                mask = (mask << 1) | 1;
                target = (target << 1) | 1;
            },
            b'.' => {
                mask = mask << 1;
                target = target << 1;
            },
            b' ' | b'\'' => {}, // Visual separators
            _ => panic!()
        }

        i += 1;
    }

    (mask, target)
}

#[macro_export]
macro_rules! fill_dispatch {
    (default: $default:expr, $($pattern:expr => $func:expr),* $(,)?) => {{
        let mut table = [$default as fn(&mut Arm7Tdmi, _, &mut _) -> _; _];
        let mut i = 0u32;
        while i < table.len() as u32 {
            $(
                let (mask, target) = const { parse_opcode_pattern($pattern) };
                if i & mask == target {
                    table[i as usize] = $func;
                    i += 1;
                    continue;
                }
            )*
            i += 1;
        }
        table
    }};
}
