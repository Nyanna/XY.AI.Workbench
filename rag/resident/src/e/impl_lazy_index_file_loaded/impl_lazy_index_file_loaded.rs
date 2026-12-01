use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl LazyIndexFile {
    pub(crate) fn loaded(&self) -> Result<&LoadedIndex, OpenError> {
        match self.state.get_or_init(|| self.open()) {
            Ok(loaded) => Ok(loaded),
            Err(err) => Err(err.clone()),
        }
    }
}
