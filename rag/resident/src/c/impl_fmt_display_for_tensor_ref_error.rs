use crate::b::tensor_ref_error::TensorRefError::ExceedsRegion;
use crate::b::tensor_ref_error::TensorRefError::Layout;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use std::fmt;

impl Display for TensorRefError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Layout(e) => write!(f, "invalid tensor layout: {e}"),
            ExceedsRegion { required_end, region_len } => {
                write!(
                    f,
                    "tensor exceeds region: required_end={required_end} region_len={region_len}"
                )
            }
        }
    }
}
