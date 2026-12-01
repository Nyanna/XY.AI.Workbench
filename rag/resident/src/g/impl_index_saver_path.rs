use crate::f::index_saver::IndexSaver;
use crate::c::save_config::SaveConfig;
use std::path::Path;

impl IndexSaver {
    pub(crate) fn path(&self) -> &Path {
        &self.config.path
    }
}
