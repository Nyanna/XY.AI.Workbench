use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;

impl WeightFile {
    /// All tensors in file order. `__metadata__` is not included.
    pub(crate) fn tensors(&self) -> &[WeightInfo] {
        &self.infos
    }
}
