use crate::i::weight_set::WeightSet;

impl WeightSet {
    /// Reserved extent length.
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }
}
