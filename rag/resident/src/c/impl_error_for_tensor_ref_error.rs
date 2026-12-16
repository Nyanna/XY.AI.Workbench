use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use crate::b::tensor_ref_error::TensorRefError::ExceedsRegion;
use crate::b::tensor_ref_error::TensorRefError::Layout;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for TensorRefError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Layout(e) => Some(e),
            ExceedsRegion { .. } => None,
        }
    }
}
