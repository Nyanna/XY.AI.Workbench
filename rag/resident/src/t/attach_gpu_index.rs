use crate::a::slot_class::SlotClass;
use crate::b::index_spec::IndexSpec;
use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::p::gpu_subengine::GpuSubengine;
use crate::t::index_store::IndexStore;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

/// Attaches `store` to `sub` with single-row slots of `dimension` values and VRAM segments of
/// `segment_rows` rows.
pub(crate) fn attach_gpu_index(
    sub: &GpuSubengine,
    store: &IndexStore,
    dimension: usize,
    segment_rows: u64,
) -> Result<(), String> {
    let fail = |reason: String| format!("index {}: {reason}", store.id);
    let index = store.index();
    let dtype = index.dtype();
    let manager = Arc::new(IndexManager::new(store.id.clone()));
    if !manager.attach(index) {
        return Err(fail("the index manager refused the index".into()));
    }
    let dim = u32::try_from(dimension).map_err(|_| fail(format!("dimension {dimension} is too large")))?;
    let class = SlotClass::custom(1).map_err(|e| fail(format!("{e:?}")))?;
    let row_bytes = dimension as u64 * dtype.size_in_bytes() as u64;
    let spec = IndexSpec {
        class,
        dim,
        dtype,
        segment_bytes: segment_rows.max(1) * row_bytes,
    };
    sub.attach_index(store.id.clone(), manager, spec).map_err(|e| fail(format!("{e:?}")))?;
    Ok(())
}
