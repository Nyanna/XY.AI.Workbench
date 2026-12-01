use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use std::fmt;

impl fmt::Display for TensorRefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TensorRefError::Layout(e) => write!(f, "invalid tensor layout: {e}"),
            TensorRefError::ExceedsRegion { required_end, region_len } => {
                write!(
                    f,
                    "tensor exceeds region: required_end={required_end} region_len={region_len}"
                )
            }
        }
    }
}
