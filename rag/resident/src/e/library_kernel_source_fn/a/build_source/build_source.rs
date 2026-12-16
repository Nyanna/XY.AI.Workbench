use crate::a::adapter_error::AdapterError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::b::lib_kernel_fn::LibKernelFn;
use crate::a::lib_tensor::LibTensor;
use crate::d::library_kernel_source::LibraryKernelSource;
use crate::e::library_kernel_source_fn::a::build_source::c::check_same_shape::check_same_shape;
use crate::e::library_kernel_source_fn::a::build_source::c::kernel_matmul::kernel_matmul;
use crate::e::library_kernel_source_fn::a::build_source::b::kernel_softmax_last_dim_library::kernel_softmax_last_dim_library::kernel_softmax_last_dimLibrary;
use crate::b::lib_err::lib_err;
use crate::a::adapter_error::AdapterError::Mismatch;
use std::ops::Add;
use std::ops::Mul;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;

pub(crate) fn build_source() -> LibraryKernelSource {
    fn entry(
        name: &'static str,
        arity: usize,
        f: fn(&[LibTensor]) -> Result<LibTensor, AdapterError>,
    ) -> LibKernelEntry {
        let run: LibKernelFn = Arc::new(move |args: &[LibTensor]| {
            if args.len() != arity {
                return Err(
                    Mismatch(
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

pub(crate) fn kernel_mul(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let (a, b) = (&args[0], &args[1]);
    check_same_shape("mul", a, b)?;
    (&a.tensor * &b.tensor).map(LibTensor::from_lib).map_err(lib_err)
}
