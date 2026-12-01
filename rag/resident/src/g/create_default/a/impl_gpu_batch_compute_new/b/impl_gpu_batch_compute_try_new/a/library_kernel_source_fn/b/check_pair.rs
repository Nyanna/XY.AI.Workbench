use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::a::check_supported::check_supported;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn check_pair(name: &str, a: &LibTensor, b: &LibTensor) -> Result<(), AdapterError> {
    check_supported(name, a)?;
    if a.tensor.dtype() != b.tensor.dtype() {
        return Err(
            AdapterError::Mismatch(
                format!("{name}: dtype {:?} vs {:?}", a.tensor.dtype(), b.tensor.dtype()),
            ),
        );
    }
    if !a.tensor.device().same_device(b.tensor.device()) {
        return Err(
            AdapterError::Mismatch(format!("{name}: operands live on different devices")),
        );
    }
    Ok(())
}
