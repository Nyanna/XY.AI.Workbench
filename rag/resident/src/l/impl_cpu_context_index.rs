use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use std::result::Result;
use std::sync::Arc;

impl<'a> CpuContext<'a> {
    pub(crate) fn index(&self, index: &IndexId) -> Result<Arc<dyn Index>, CpuError> {
        self.sub.manager.index(index)
    }
}
