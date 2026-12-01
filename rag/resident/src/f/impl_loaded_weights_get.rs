use crate::e::loaded_weights::LoadedWeights;
use crate::d::tensor_ref::TensorRef;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option;

impl LoadedWeights {
    pub(crate) fn get(&self, name: &str) -> Option<&TensorRef> {
        self.tensors.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }
}
