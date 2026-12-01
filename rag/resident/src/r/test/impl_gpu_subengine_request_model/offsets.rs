use crate::e::loaded_weights::LoadedWeights;
use crate::d::tensor_ref::TensorRef;
use crate::i::weight_set::WeightSet;
use std::clone::Clone;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn offsets(set: &WeightSet) -> Vec<(String, usize)> {
    set.tensors()
        .tensors
        .iter()
        .map(|(name, t)| (name.clone(), t.offset_bytes()))
        .collect()
}
