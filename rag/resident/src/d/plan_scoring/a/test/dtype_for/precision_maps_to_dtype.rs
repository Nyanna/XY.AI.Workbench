use crate::a::d_type_d::DTypeD;
use crate::a::precision_error::PrecisionError;
use crate::d::plan_scoring::a::dtype_for::dtype_for;
use std::result::Result::Ok;

#[test]
fn precision_maps_to_dtype() {
    assert_eq!(dtype_for(DTypeD::F32), Ok(DTypeD::F32));
    assert_eq!(dtype_for(DTypeD::F16), Ok(DTypeD::F16));
}
