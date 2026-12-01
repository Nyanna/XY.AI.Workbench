use crate::d::lazy_index_file::LazyIndexFile;
use std::path::Path;

impl LazyIndexFile {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}
