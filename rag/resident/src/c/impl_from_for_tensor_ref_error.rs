use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use std::convert::From;
use crate::b::tensor_ref_error::TensorRefError::Layout;

impl From<LayoutError> for TensorRefError {
    fn from(e: LayoutError) -> Self {
        Layout(e)
    }
}
