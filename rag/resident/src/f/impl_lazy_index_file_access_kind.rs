use crate::a::access_kind::AccessKind;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use std::result::Result;

impl LazyIndexFile {
    pub(crate) fn access_kind(&self) -> Result<AccessKind, OpenError> {
        self.loaded().map(|l| l.access)
    }
}
