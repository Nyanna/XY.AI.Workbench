use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::c::copy_into::copy_into;
use crate::b::lib_err::lib_err;
use candle_core::Tensor;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;

impl LibTensor {
    pub(crate) fn to_owned_copy(&self) -> Result<LibTensor, AdapterError> {
        let src = if self.tensor.is_contiguous() {
            self.tensor.clone()
        } else {
            self.tensor.contiguous().map_err(lib_err)?
        };
        let dst = Tensor::zeros(src.dims(), src.dtype(), src.device()).map_err(lib_err)?;
        copy_into(&dst, &src)?;
        Ok(LibTensor::from_lib(dst))
    }
}
