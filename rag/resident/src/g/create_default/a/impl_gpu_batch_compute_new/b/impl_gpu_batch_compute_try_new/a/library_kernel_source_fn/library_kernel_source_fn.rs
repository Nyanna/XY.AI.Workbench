use crate::a::adapter_error::AdapterError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::b::lib_kernel_fn::LibKernelFn;
use crate::a::lib_tensor::LibTensor;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::b::check_pair::check_pair;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::c::check_same_shape::check_same_shape;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::a::check_supported::check_supported;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::library_kernel_source_fn::a::is_float::is_float;
use crate::b::lib_err::lib_err;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::Add;
use std::ops::Index;
use std::ops::Mul;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn library_kernel_source() -> LibraryKernelSource {
    static SOURCE: OnceLock<LibraryKernelSource> = OnceLock::new();
    SOURCE.get_or_init(build_source).clone()
}

pub(crate) fn build_source() -> LibraryKernelSource {
    fn entry(
        name: &'static str,
        arity: usize,
        f: fn(&[LibTensor]) -> Result<LibTensor, AdapterError>,
    ) -> LibKernelEntry {
        let run: LibKernelFn = Arc::new(move |args: &[LibTensor]| {
            if args.len() != arity {
                return Err(
                    AdapterError::Mismatch(
                        format!("{name}: expected {arity} operands, got {}", args.len()),
                    ),
                );
            }
            f(args).map(|t| vec![t])
        });
        LibKernelEntry { name, arity, run }
    }
    LibraryKernelSource {
        entries: vec![
            entry("matmul", 2, kernel_matmul), entry("add", 2, kernel_add), entry("mul",
            2, kernel_mul), entry("softmax_last_dim", 1, kernel_softmax_last_dimLibrary),
        ],
    }
}

pub(crate) fn kernel_add(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let (a, b) = (&args[0], &args[1]);
    check_same_shape("add", a, b)?;
    (&a.tensor + &b.tensor).map(LibTensor::from_lib).map_err(lib_err)
}

pub(crate) fn kernel_matmul(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let (a, b) = (&args[0], &args[1]);
    check_pair("matmul", a, b)?;
    if !is_float(a.tensor.dtype()) {
        return Err(
            AdapterError::Mismatch(
                format!("matmul: unsupported dtype {:?}", a.tensor.dtype()),
            ),
        );
    }
    let (da, db) = (a.tensor.dims(), b.tensor.dims());
    let rank = da.len();
    if rank < 2 || db.len() != rank || da[..rank - 2] != db[..rank - 2]
        || da[rank - 1] != db[rank - 2]
    {
        return Err(AdapterError::Mismatch(format!("matmul: shapes {da:?} x {db:?}")));
    }
    a.tensor.matmul(&b.tensor).map(LibTensor::from_lib).map_err(lib_err)
}

pub(crate) fn kernel_mul(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let (a, b) = (&args[0], &args[1]);
    check_same_shape("mul", a, b)?;
    (&a.tensor * &b.tensor).map(LibTensor::from_lib).map_err(lib_err)
}

pub(crate) fn kernel_softmax_last_dimLibrary(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let x = &args[0];
    check_supported("softmax_last_dim", x)?;
    if !is_float(x.tensor.dtype()) || x.tensor.rank() == 0 {
        return Err(
            AdapterError::Mismatch(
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
    candle_nn::ops::softmax_last_dim(&contiguous)
        .map(LibTensor::from_lib)
        .map_err(lib_err)
}

#[cfg(test)]
#[path = "test/library_kernel_source_fn.rs"]
mod tests;
