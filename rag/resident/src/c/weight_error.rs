use crate::a::access_error::AccessError;
use crate::a::arena_kind::ArenaKind;
use crate::a::layout_error::LayoutError;
use crate::b::tensor_ref_error::TensorRefError;
use std::path::PathBuf;
use std::string::String;

#[derive(Debug)]
pub(crate) enum WeightError {
    Io { path: PathBuf, reason: String },
    InvalidFormat { path: PathBuf, reason: String },
    Dtype(LayoutError),
    NotFound { name: String },
    ArenaKindMismatch { got: ArenaKind },
    CapacityExceeded { required_end: u64, arena_capacity: u64, region_len: u64 },
    Access(AccessError),
    TensorRef(TensorRefError),
}

#[cfg(test)]
#[path = "test/weight_error.rs"]
mod tests;
