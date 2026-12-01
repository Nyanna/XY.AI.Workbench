use crate::c::save_config::SaveConfig;
use crate::e::snapshot_source::SnapshotSource;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct IndexSaver {
    pub(crate) config: SaveConfig,
    pub(crate) source: Arc<dyn SnapshotSource>,
    pub(crate) lock: Mutex<()>,
}
