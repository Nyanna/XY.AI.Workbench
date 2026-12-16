use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use crate::b::tensor_ref_error::TensorRefError::Layout;
use std::convert::From;

impl From<LayoutError> for TensorRefError {
    fn from(e: LayoutError) -> Self {
        Layout(e)
    }
}
