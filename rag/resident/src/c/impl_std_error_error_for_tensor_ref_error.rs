use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for TensorRefError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TensorRefError::Layout(e) => Some(e),
            TensorRefError::ExceedsRegion { .. } => None,
        }
    }
}
