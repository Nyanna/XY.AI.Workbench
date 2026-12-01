use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::c::copy_into::copy_into;
use std::cmp::PartialEq;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result;

impl LibTensor {
    pub(crate) fn write_from(&self, src: &LibTensor) -> Result<(), AdapterError> {
        if self.tensor.dtype() != src.tensor.dtype() {
            return Err(
                AdapterError::Mismatch(
                    format!(
                        "dtype {:?} vs {:?}", self.tensor.dtype(), src.tensor.dtype()
                    ),
                ),
            );
        }
        if self.tensor.dims() != src.tensor.dims() {
            return Err(
                AdapterError::Mismatch(
                    format!("shape {:?} vs {:?}", self.tensor.dims(), src.tensor.dims()),
                ),
            );
        }
        if !self.tensor.device().same_device(src.tensor.device()) {
            return Err(
                AdapterError::Mismatch("operands live on different devices".into()),
            );
        }
        if !self.tensor.is_contiguous() {
            return Err(AdapterError::Mismatch("destination is not contiguous".into()));
        }
        copy_into(&self.tensor, &src.tensor)
    }
}
