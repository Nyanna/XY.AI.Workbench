use crate::a::mask_value::MASK_VALUE;
use crate::a::f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn bf16_matches_reference() {
    assert_eq!(f32_to_bf16_bitsFloat(1.0), 0x3f80);
    assert_eq!(
        f32_to_bf16_bitsFloat(MASK_VALUE), half::bf16::from_f32(MASK_VALUE).to_bits()
    );
    let nan = f32_to_bf16_bitsFloat(f32::NAN);
    assert_eq!(nan & 0x7f80, 0x7f80);
    assert_ne!(nan & 0x007f, 0);
    assert_ne!(f32_to_bf16_bitsFloat(f32::from_bits(0x7f80_0001)) & 0x007f, 0);
    assert_eq!(f32_to_bf16_bitsFloat(f32::MAX), 0x7f80);
    let mut bits: u32 = 0;
    loop {
        let v = f32::from_bits(bits);
        let got = f32_to_bf16_bitsFloat(v);
        if v.is_nan() {
            assert_eq!(got & 0x7f80, 0x7f80);
            assert_ne!(got & 0x007f, 0);
        } else {
            assert_eq!(got, half::bf16::from_f32(v).to_bits(), "bits {bits:#010x}");
        }
        match bits.checked_add(4099) {
            Some(n) => bits = n,
            None => break,
        }
    }
}
