use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;
use half::f16;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn f16_matches_reference_on_sampled_bits() {
    let mut bits: u32 = 0;
    loop {
        let v = f32::from_bits(bits);
        let got = f32_to_f16_bitsFloat(v);
        let want = f16::from_f32(v).to_bits();
        if v.is_nan() {
            assert_eq!(got & 0x7c00, 0x7c00);
            assert_ne!(got & 0x03ff, 0);
        } else {
            assert_eq!(got, want, "bits {bits:#010x}");
        }
        match bits.checked_add(4099) {
            Some(n) => bits = n,
            None => break,
        }
    }
    for exp in 90u32..145 {
        for man in [
            0u32, 1, 0x1000, 0x1fff, 0x2000, 0x3000, 0x7f_ffff, 0x7f_e000, 0x7f_f000,
        ] {
            for sign in [0u32, 0x8000_0000] {
                let v = f32::from_bits(sign | (exp << 23) | man);
                assert_eq!(
                    f32_to_f16_bitsFloat(v), half::f16::from_f32(v).to_bits(),
                    "bits {:#010x}", v.to_bits()
                );
            }
        }
    }
}
