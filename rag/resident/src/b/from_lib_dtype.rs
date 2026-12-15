use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::adapter_error::AdapterError::UnsupportedLibDType;

pub(crate) fn from_lib_dtype(d: candle_core::DType) -> Result<DTypeD, AdapterError> {
    match d {
        candle_core::DType::F32 => Ok(DTypeD::F32),
        candle_core::DType::F16 => Ok(DTypeD::F16),
        candle_core::DType::BF16 => Ok(DTypeD::BF16),
        candle_core::DType::U8 => Ok(DTypeD::U8),
        candle_core::DType::U32 => Ok(DTypeD::U32),
        candle_core::DType::I64 => Ok(DTypeD::I64),
        other => Err(UnsupportedLibDType(format!("{other:?}"))),
    }
}

#[cfg(test)]
#[path = "test/from_lib_dtype.rs"]
mod tests;
