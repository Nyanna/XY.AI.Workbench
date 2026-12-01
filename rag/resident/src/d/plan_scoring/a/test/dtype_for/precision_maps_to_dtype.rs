use crate::a::d_type::DType;
use crate::a::precision::Precision;
use crate::a::precision_error::PrecisionError;
use crate::d::plan_scoring::a::dtype_for::dtype_for;
use std::result::Result::Ok;

#[test]
fn precision_maps_to_dtype() {
    assert_eq!(dtype_for(Precision::F32), Ok(DType::F32));
    assert_eq!(dtype_for(Precision::F16), Ok(DType::F16));
}
