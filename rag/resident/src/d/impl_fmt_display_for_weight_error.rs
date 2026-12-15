use crate::a::access_error::AccessError;
use crate::a::arena_kind::ArenaKind;
use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use crate::c::weight_error::WeightError;
use std::fmt;
use crate::c::weight_error::WeightError::Access;
use crate::c::weight_error::WeightError::ArenaKindMismatch;
use crate::c::weight_error::WeightError::CapacityExceeded;
use crate::c::weight_error::WeightError::Dtype;
use crate::c::weight_error::WeightError::InvalidFormat;
use crate::c::weight_error::WeightError::Io;
use crate::c::weight_error::WeightError::NotFound;
use crate::c::weight_error::WeightError::TensorRef;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for WeightError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Io { path, reason } => {
                write!(f, "weight file I/O error at {}: {}", path.display(), reason)
            }
            InvalidFormat { path, reason } => {
                write!(f, "invalid safetensors file {}: {}", path.display(), reason)
            }
            Dtype(e) => write!(f, "unsupported weight dtype: {e:?}"),
            NotFound { name } => write!(f, "tensor not found: {name}"),
            ArenaKindMismatch { got } => {
                write!(f, "arena kind mismatch: expected Weights, got {got:?}")
            }
            CapacityExceeded {
                required_end,
                arena_capacity,
                region_len,
            } => {
                write!(
                    f,
                    "weights do not fit: required end {required_end}, arena capacity {arena_capacity}, region length {region_len}"
                )
            }
            Access(e) => write!(f, "region access failed: {e}"),
            TensorRef(e) => write!(f, "tensor reference failed: {e}"),
        }
    }
}
