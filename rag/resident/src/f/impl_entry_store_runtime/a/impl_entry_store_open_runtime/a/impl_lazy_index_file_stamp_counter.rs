use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use crate::a::stamp_counter::StampCounter;
use std::clone::Clone;
use std::result::Result;
use std::sync::Arc;

impl LazyIndexFile {
    pub(crate) fn stamp_counter(&self) -> Result<Arc<StampCounter>, OpenError> {
        self.loaded().map(|l| Arc::clone(&l.counter))
    }
}
