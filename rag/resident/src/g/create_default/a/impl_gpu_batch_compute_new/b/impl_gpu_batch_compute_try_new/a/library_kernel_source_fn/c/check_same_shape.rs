use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::b::check_pair::check_pair;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn check_same_shape(
    name: &str,
    a: &LibTensor,
    b: &LibTensor,
) -> Result<(), AdapterError> {
    check_pair(name, a, b)?;
    if a.tensor.dims() != b.tensor.dims() {
        return Err(
            AdapterError::Mismatch(
                format!("{name}: shape {:?} vs {:?}", a.tensor.dims(), b.tensor.dims()),
            ),
        );
    }
    Ok(())
}
