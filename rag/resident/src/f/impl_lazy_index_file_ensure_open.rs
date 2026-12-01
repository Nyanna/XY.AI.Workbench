use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use std::result::Result;

impl LazyIndexFile {
    pub(crate) fn ensure_open(&self) -> Result<(), OpenError> {
        self.loaded().map(|_| ())
    }
}
