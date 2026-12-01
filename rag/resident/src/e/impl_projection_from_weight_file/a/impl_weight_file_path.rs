use crate::c::weight_file::WeightFile;
use std::path::Path;

impl WeightFile {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}
