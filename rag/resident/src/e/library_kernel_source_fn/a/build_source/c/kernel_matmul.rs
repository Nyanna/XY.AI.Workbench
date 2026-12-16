use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::e::library_kernel_source_fn::a::build_source::b::check_pair::check_pair;
use crate::e::library_kernel_source_fn::a::build_source::a::is_float::is_float;
use crate::b::lib_err::lib_err;
use crate::a::adapter_error::AdapterError::Mismatch;
use std::cmp::PartialEq;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn kernel_matmul(args: &[LibTensor]) -> Result<LibTensor, AdapterError> {
    let (a, b) = (&args[0], &args[1]);
    check_pair("matmul", a, b)?;
    if !is_float(a.tensor.dtype()) {
        return Err(
            Mismatch(
                format!("matmul: unsupported dtype {:?}", a.tensor.dtype()),
            ),
        );
    }
    let (da, db) = (a.tensor.dims(), b.tensor.dims());
    let rank = da.len();
    if rank < 2 || db.len() != rank || da[..rank - 2] != db[..rank - 2]
        || da[rank - 1] != db[rank - 2]
    {
        return Err(Mismatch(format!("matmul: shapes {da:?} x {db:?}")));
    }
    a.tensor.matmul(&b.tensor).map(LibTensor::from_lib).map_err(lib_err)
}
