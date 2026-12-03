use crate::a::lib_tensor::LibTensor;
use std::ops::Range;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

/// View of the rows `rows` of a `[n, dim]` tensor; shares the storage.
pub(crate) fn narrow_rows(tensor: &LibTensor, rows: Range<usize>) -> Result<LibTensor, String> {
    let view = tensor
        .tensor
        .narrow(0, rows.start, rows.end - rows.start)
        .map_err(|e| e.to_string())?;
    Ok(LibTensor { tensor: view, borrowed: tensor.borrowed })
}
