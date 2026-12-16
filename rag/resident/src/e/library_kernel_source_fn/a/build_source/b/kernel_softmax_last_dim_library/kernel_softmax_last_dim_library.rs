use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::e::library_kernel_source_fn::a::build_source::a::check_supported::check_supported;
use crate::e::library_kernel_source_fn::a::build_source::a::is_float::is_float;
use crate::b::lib_err::lib_err;
use crate::a::adapter_error::AdapterError::Mismatch;
use candle_nn::ops::softmax_last_dim;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn kernel_softmax_last_dimLibrary(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let x = &args[0];
    check_supported("softmax_last_dim", x)?;
    if !is_float(x.tensor.dtype()) || x.tensor.rank() == 0 {
        return Err(
            Mismatch(
                format!(
                    "softmax_last_dim: dtype {:?}, rank {}", x.tensor.dtype(), x.tensor
                    .rank()
                ),
            ),
        );
    }
    if x.tensor.elem_count() == 0 {
        return x.to_owned_copy();
    }
    let contiguous = x.tensor.contiguous().map_err(lib_err)?;
    softmax_last_dim(&contiguous)
        .map(LibTensor::from_lib)
        .map_err(lib_err)
}
