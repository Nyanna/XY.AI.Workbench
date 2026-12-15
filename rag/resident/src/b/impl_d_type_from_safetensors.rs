use crate::a::d_type::DType;
use crate::a::layout_error::LayoutError;
use std::borrow::ToOwned;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::layout_error::LayoutError::UnsupportedDType;

impl DType {
    pub(crate) fn from_safetensors(dtype: &str, source: &str) -> Result<DType, LayoutError> {
        match dtype {
            "F32" => Ok(DType::F32),
            "F16" => Ok(DType::F16),
            "BF16" => Ok(DType::BF16),
            "U8" => Ok(DType::U8),
            "U32" => Ok(DType::U32),
            "I64" => Ok(DType::I64),
            _ => Err(UnsupportedDType {
                dtype: dtype.to_owned(),
                source: source.to_owned(),
            }),
        }
    }
}
