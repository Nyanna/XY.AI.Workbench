use crate::e::loaded_weights::LoadedWeights;
use crate::i::weight_set::WeightSet;

impl WeightSet {
    pub(crate) fn tensors(&self) -> &LoadedWeights {
        &self.weights
    }
}
