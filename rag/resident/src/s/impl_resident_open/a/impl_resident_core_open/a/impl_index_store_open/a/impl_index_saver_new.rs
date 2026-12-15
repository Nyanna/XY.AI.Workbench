use crate::f::index_saver::IndexSaver;
use crate::c::save_config::SaveConfig;
use crate::e::snapshot_source::SnapshotSource;
use std::sync::Arc;
use std::sync::Mutex;

impl IndexSaver {
    pub(crate) fn new(config: SaveConfig, source: Arc<dyn SnapshotSource>) -> IndexSaver {
        IndexSaver {
            config,
            source,
            lock: Mutex::new(()),
        }
    }
}
