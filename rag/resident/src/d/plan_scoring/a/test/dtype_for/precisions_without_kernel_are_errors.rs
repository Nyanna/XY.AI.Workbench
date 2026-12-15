use crate::a::d_type_d::DTypeD;
use crate::a::precision_error::PrecisionError;
use crate::d::plan_scoring::a::dtype_for::dtype_for;
use std::result::Result::Err;
use std::string::ToString;

#[test]
fn precisions_without_kernel_are_errors() {
    assert_eq!(dtype_for(DTypeD::I64), Err(PrecisionError("I64")));
    assert_eq!(dtype_for(DTypeD::BF16), Err(PrecisionError("BF16")));
    assert_eq!(
        PrecisionError("BF16").to_string(), "precision BF16 has no scoring kernel"
    );
}
