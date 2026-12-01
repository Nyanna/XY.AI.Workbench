use crate::j::cpu_subengine::CpuSubengine;
use crate::e::lane::Lane;

/// Execution context of one lane thread. Cheap to create and holds no state.
pub(crate) struct CpuContext<'a> {
    pub(crate) sub: &'a CpuSubengine,
    pub(crate) lane: &'a Lane,
}
