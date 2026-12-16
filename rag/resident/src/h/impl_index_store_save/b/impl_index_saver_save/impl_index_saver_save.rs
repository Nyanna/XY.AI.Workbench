use crate::f::index_saver::IndexSaver;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use std::fs::File;
use std::io::Result as IoResult;
use std::path::Path;
use std::result::Result;

impl IndexSaver {
    /// Blocking. Concurrent calls are serialized.
    pub(crate) fn save(&self) -> Result<SaveOutcome, SaveError> {
        self.save_with(&sync_directory)
    }
}

pub(crate) fn sync_directory(dir: &Path) -> IoResult<()> {
    File::open(dir)?.sync_all()
}
