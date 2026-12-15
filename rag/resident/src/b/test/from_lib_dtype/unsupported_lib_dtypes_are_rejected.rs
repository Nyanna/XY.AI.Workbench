use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::b::from_lib_dtype::from_lib_dtype;
use std::convert::Into;
use std::result::Result::Err;

#[test]
fn unsupported_lib_dtypes_are_rejected() {
    assert_eq!(
        from_lib_dtype(candle_core::DType::F64),
        Err(AdapterError::UnsupportedLibDType("F64".into()))
    );
    assert!(
        matches!(from_lib_dtype(candle_core::DType::I16),
        Err(AdapterError::UnsupportedLibDType(_)))
    );
    assert!(
        matches!(from_lib_dtype(candle_core::DType::I32),
        Err(AdapterError::UnsupportedLibDType(_)))
    );
}
