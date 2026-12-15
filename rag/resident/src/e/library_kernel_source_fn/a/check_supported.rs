use crate::a::adapter_error::AdapterError;
use crate::a::d_type::DTypeD;
use crate::a::lib_tensor::LibTensor;
use crate::b::from_lib_dtype::from_lib_dtype;
use std::result::Result;
use crate::a::adapter_error::AdapterError::Mismatch;

pub(crate) fn check_supported(name: &str, t: &LibTensor) -> Result<(), AdapterError> {
    from_lib_dtype(t.tensor.dtype())
        .map(|_| ())
        .map_err(|e| Mismatch(format!("{name}: {e}")))
}
