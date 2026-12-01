#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::lcg_float::LcgFloat;
use crate::a::f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;
#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::ref_bf16::ref_bf16;

#[test]
fn bf16_matches_reference_on_random_inputs() {
    let mut rng = LcgFloat(11);
    for _ in 0..500_000 {
        let x = f32::from_bits(rng.next());
        assert_eq!(f32_to_bf16_bitsFloat(x), ref_bf16(x), "{:#010x}", x.to_bits());
    }
    for upper in 0..=0xFFFFu32 {
        for lower in [0u32, 0x7FFF, 0x8000, 0x8001, 0xFFFF] {
            let x = f32::from_bits((upper << 16) | lower);
            assert_eq!(f32_to_bf16_bitsFloat(x), ref_bf16(x), "{:#010x}", x.to_bits());
        }
    }
}
