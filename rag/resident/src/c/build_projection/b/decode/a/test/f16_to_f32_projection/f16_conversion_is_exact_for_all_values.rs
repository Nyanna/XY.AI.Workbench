use crate::c::build_projection::b::decode::a::f16_to_f32_projection::f16_to_f32Projection;

#[test]
fn f16_conversion_is_exact_for_all_values() {
    for h in 0..=u16::MAX {
        let got = f16_to_f32Projection(h);
        let sign = if h & 0x8000 != 0 { -1.0f64 } else { 1.0 };
        let exp = ((h >> 10) & 0x1f) as i32;
        let man = (h & 0x3ff) as f64;
        if exp == 0x1f {
            if man == 0.0 {
                assert_eq!(got, sign as f32 * f32::INFINITY, "{h:#06x}");
            } else {
                assert!(got.is_nan(), "{h:#06x}");
                assert_eq!(got.is_sign_negative(), h & 0x8000 != 0);
            }
            continue;
        }
        let expected = if exp == 0 {
            sign * man * 2f64.powi(-24)
        } else {
            sign * (1024.0 + man) * 2f64.powi(exp - 25)
        };
        assert_eq!(got as f64, expected, "{h:#06x}");
        assert_eq!(got.is_sign_negative(), h & 0x8000 != 0, "{h:#06x}");
    }
}
