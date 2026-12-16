use crate::a::d_type_d::DTypeD;
use crate::a::layout_error::LayoutError;
use crate::a::layout_error::LayoutError::UnsupportedDType;
use std::borrow::ToOwned;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl DTypeD {
    pub(crate) fn from_safetensors(dtype: &str, source: &str) -> Result<DTypeD, LayoutError> {
        match dtype {
            "F32" => Ok(DTypeD::F32),
            "F16" => Ok(DTypeD::F16),
            "BF16" => Ok(DTypeD::BF16),
            "U8" => Ok(DTypeD::U8),
            "U32" => Ok(DTypeD::U32),
            "I64" => Ok(DTypeD::I64),
            _ => Err(UnsupportedDType {
                dtype: dtype.to_owned(),
                source: source.to_owned(),
            }),
        }
    }
}
