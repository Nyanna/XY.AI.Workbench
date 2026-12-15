use crate::a::d_type_d::DTypeD;
use crate::a::resident_error::ResidentError;
use crate::n::index_write_step::a::encode_vector::encode_vector;

#[test]
fn f16_is_little_endian_half() {
    assert_eq!(encode_vector(DTypeD::F16, &[1.0, -2.0]).unwrap(), vec![0x00, 0x3c, 0x00, 0xc0]);
}
