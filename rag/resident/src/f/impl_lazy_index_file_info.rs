use crate::a::file_info::FileInfo;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use std::result::Result;

impl LazyIndexFile {
    fn info(&self) -> Result<&FileInfo, OpenError> {
        self.loaded().map(|l| &l.info)
    }
}
