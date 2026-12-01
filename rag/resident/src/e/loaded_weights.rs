use crate::d::tensor_ref::TensorRef;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone)]
pub(crate) struct LoadedWeights {
    /// In file order; layout is contiguous; the offset is the placement position.
    pub(crate) tensors: Vec<(String, TensorRef)>,
    /// First free byte after the last tensor (no trailing alignment).
    pub(crate) end_offset: u64,
}

#[cfg(test)]
#[path = "test/loaded_weights.rs"]
mod tests;
