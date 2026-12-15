use crate::h::attached_index::AttachedIndex;
use crate::c::cpu_error::CpuError;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use std::sync::Arc;

pub(crate) fn inject(sub: &CpuSubengine, id: &IndexId, index: Arc<dyn Index>) {
    let entry = sub.manager.entry(id).unwrap();
    assert!(entry.lazy.slot().set(index).is_ok());
}
