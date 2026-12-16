use candle_core::DType;
use crate::a::adapter_error::AdapterError::UnsupportedLibDType;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn from_lib_dtype(d: DType) -> Result<DTypeD, AdapterError> {
    match d {
        DType::F32 => Ok(DTypeD::F32),
        DType::F16 => Ok(DTypeD::F16),
        DType::BF16 => Ok(DTypeD::BF16),
        DType::U8 => Ok(DTypeD::U8),
        DType::U32 => Ok(DTypeD::U32),
        DType::I64 => Ok(DTypeD::I64),
        other => Err(UnsupportedLibDType(format!("{other:?}"))),
    }
}

#[cfg(test)]
#[path = "test/from_lib_dtype.rs"]
mod tests;
