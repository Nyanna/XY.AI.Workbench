use crate::f::index_saver::IndexSaver;
use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use std::fs::File;
use std::io;
use std::path::Path;
use std::result::Result;

impl IndexSaver {
    /// Blocking. Concurrent calls are serialized.
    pub(crate) fn save(&self) -> Result<SaveOutcome, SaveError> {
        self.save_with(&sync_directory)
    }
}

pub(crate) fn sync_directory(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}
