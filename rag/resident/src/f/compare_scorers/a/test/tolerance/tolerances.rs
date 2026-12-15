use crate::a::d_type_d::DTypeD;
use crate::f::compare_scorers::a::tolerance::tolerance;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn tolerances() {
    assert_eq!(tolerance(DTypeD::F32), Some(1e-5));
    assert_eq!(tolerance(DTypeD::F16), Some(1e-3));
    assert_eq!(tolerance(DTypeD::BF16), None);
    assert_eq!(tolerance(DTypeD::U8), None);
}
