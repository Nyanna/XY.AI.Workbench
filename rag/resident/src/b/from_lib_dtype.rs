use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DType;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::adapter_error::AdapterError::UnsupportedLibDType;

pub(crate) fn from_lib_dtype(d: candle_core::DType) -> Result<DType, AdapterError> {
    match d {
        candle_core::DType::F32 => Ok(DType::F32),
        candle_core::DType::F16 => Ok(DType::F16),
        candle_core::DType::BF16 => Ok(DType::BF16),
        candle_core::DType::U8 => Ok(DType::U8),
        candle_core::DType::U32 => Ok(DType::U32),
        candle_core::DType::I64 => Ok(DType::I64),
        other => Err(UnsupportedLibDType(format!("{other:?}"))),
    }
}

#[cfg(test)]
#[path = "test/from_lib_dtype.rs"]
mod tests;
