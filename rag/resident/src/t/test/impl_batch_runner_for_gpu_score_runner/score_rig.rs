use crate::a::entry_id::EntryId;
use crate::p::gpu_subengine::GpuSubengine;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::index_store::IndexStore;
use std::path::PathBuf;
use std::sync::Arc;

/// A GPU score runner over an index store attached to GPU 0.
pub(crate) struct ScoreRig {
    pub(crate) runner: GpuScoreRunner,
    pub(crate) workspace: Arc<GpuWorkspace>,
    pub(crate) store: Arc<IndexStore>,
    pub(crate) sub: Arc<GpuSubengine>,
    /// The stored entries with their f32 vectors, in insertion order.
    pub(crate) entries: Vec<(EntryId, Vec<f32>)>,
    pub(crate) _manager: GpuDeviceManager,
    pub(crate) dir: PathBuf,
}
