use crate::a::d_type::DType;
use crate::t::decode_vector::decode_vector;
use crate::t::encode_vector::encode_vector;
use proptest::collection::vec;
use proptest::prelude::proptest;

proptest! {
    #[test]
    fn f32_round_trips_exactly(values in vec(-1.0e6f32..1.0e6, 0..64)) {
        let bytes = encode_vector(DType::F32, &values).unwrap();
        assert_eq!(bytes.len(), values.len() * 4);
        assert_eq!(decode_vector(DType::F32, &bytes).unwrap(), values);
    }

    #[test]
    fn f16_round_trips_within_half_precision(values in vec(-1.0f32..1.0, 0..64)) {
        let bytes = encode_vector(DType::F16, &values).unwrap();
        assert_eq!(bytes.len(), values.len() * 2);
        let back = decode_vector(DType::F16, &bytes).unwrap();
        assert_eq!(back.len(), values.len());
        for (a, b) in values.iter().zip(&back) {
            assert!((a - b).abs() <= a.abs() * 2.0f32.powi(-11) + 2.0f32.powi(-24), "{a} vs {b}");
        }
    }

    #[test]
    fn bf16_round_trips_within_bfloat_precision(values in vec(-1.0f32..1.0, 0..64)) {
        let bytes = encode_vector(DType::BF16, &values).unwrap();
        let back = decode_vector(DType::BF16, &bytes).unwrap();
        for (a, b) in values.iter().zip(&back) {
            assert!((a - b).abs() <= a.abs() * 2.0f32.powi(-8) + 1.0e-38, "{a} vs {b}");
        }
    }
}

#[test]
fn f16_is_little_endian_half() {
    assert_eq!(encode_vector(DType::F16, &[1.0, -2.0]).unwrap(), vec![0x00, 0x3c, 0x00, 0xc0]);
}
