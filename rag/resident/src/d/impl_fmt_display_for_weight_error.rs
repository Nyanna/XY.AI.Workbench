use crate::a::access_error::AccessError;
use crate::a::arena_kind::ArenaKind;
use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use crate::c::weight_error::WeightError;
use std::fmt;

impl fmt::Display for WeightError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeightError::Io { path, reason } => {
                write!(f, "weight file I/O error at {}: {}", path.display(), reason)
            }
            WeightError::InvalidFormat { path, reason } => {
                write!(f, "invalid safetensors file {}: {}", path.display(), reason)
            }
            WeightError::Dtype(e) => write!(f, "unsupported weight dtype: {e:?}"),
            WeightError::NotFound { name } => write!(f, "tensor not found: {name}"),
            WeightError::ArenaKindMismatch { got } => {
                write!(f, "arena kind mismatch: expected Weights, got {got:?}")
            }
            WeightError::CapacityExceeded {
                required_end,
                arena_capacity,
                region_len,
            } => {
                write!(
                    f,
                    "weights do not fit: required end {required_end}, arena capacity {arena_capacity}, region length {region_len}"
                )
            }
            WeightError::Access(e) => write!(f, "region access failed: {e}"),
            WeightError::TensorRef(e) => write!(f, "tensor reference failed: {e}"),
        }
    }
}
