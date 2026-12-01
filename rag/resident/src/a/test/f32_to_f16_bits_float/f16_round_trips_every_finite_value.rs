#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::f16_to_f32_float::f16_to_f32Float;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;

#[test]
fn f16_round_trips_every_finite_value() {
    for h in 0..=0xFFFFu16 {
        if (h & 0x7C00) == 0x7C00 && (h & 0x3FF) != 0 {
            continue;
        }
        assert_eq!(f32_to_f16_bitsFloat(f16_to_f32Float(h)), h, "{h:#06x}");
    }
}
