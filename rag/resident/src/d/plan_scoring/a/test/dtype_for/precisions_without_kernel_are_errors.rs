use crate::a::d_type::DType;
use crate::a::precision::Precision;
use crate::a::precision_error::PrecisionError;
use crate::d::plan_scoring::a::dtype_for::dtype_for;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn precisions_without_kernel_are_errors() {
    assert_eq!(dtype_for(Precision::Int8), Err(PrecisionError("Int8")));
    assert_eq!(dtype_for(Precision::Bf16), Err(PrecisionError("Bf16")));
    assert_eq!(
        PrecisionError("Bf16").to_string(),
        "precision Bf16 has no scoring kernel"
    );
}
