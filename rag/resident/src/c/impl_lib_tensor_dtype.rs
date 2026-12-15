use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::lib_tensor::LibTensor;
use crate::b::from_lib_dtype::from_lib_dtype;
use std::result::Result;

impl LibTensor {
    pub(crate) fn dtype(&self) -> Result<DTypeD, AdapterError> {
        from_lib_dtype(self.tensor.dtype())
    }
}
