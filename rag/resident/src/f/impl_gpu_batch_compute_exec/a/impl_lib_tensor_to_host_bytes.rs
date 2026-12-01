use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::b::lib_err::lib_err;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl LibTensor {
    pub(crate) fn to_host_bytes(&self) -> Result<Vec<u8>, AdapterError> {
        if self.tensor.elem_count() == 0 {
            return Ok(Vec::new());
        }
        let flat = self.tensor.flatten_all().map_err(lib_err)?;
        macro_rules! bytes_of {
            ($t:ty) => {
                flat.to_vec1::<$t > ().map_err(lib_err) ? .into_iter().flat_map(| x | x
                .to_ne_bytes()).collect()
            };
        }
        let bytes: Vec<u8> = match self.tensor.dtype() {
            candle_core::DType::U8 => flat.to_vec1::<u8>().map_err(lib_err)?,
            candle_core::DType::U32 => bytes_of!(u32),
            candle_core::DType::I64 => bytes_of!(i64),
            candle_core::DType::F32 => bytes_of!(f32),
            candle_core::DType::F16 => bytes_of!(half::f16),
            candle_core::DType::BF16 => bytes_of!(half::bf16),
            other => return Err(AdapterError::UnsupportedLibDType(format!("{other:?}"))),
        };
        Ok(bytes)
    }
}

#[cfg(test)]
#[path = "test/impl_lib_tensor_to_host_bytes.rs"]
mod tests;
