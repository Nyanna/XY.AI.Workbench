use crate::a::adapter_error::AdapterError;
use crate::b::lib_err::lib_err;
use candle_core::Tensor;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn copy_into(dst: &Tensor, src: &Tensor) -> Result<(), AdapterError> {
    if dst.elem_count() == 0 {
        return Ok(());
    }
    let d = dst.flatten_all().map_err(lib_err)?;
    let s = src.flatten_all().map_err(lib_err)?;
    d.slice_set(&s, 0, 0).map_err(lib_err)
}
