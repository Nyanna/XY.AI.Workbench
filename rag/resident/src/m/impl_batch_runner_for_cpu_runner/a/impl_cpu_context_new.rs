use crate::k::cpu_context::CpuContext;
use crate::j::cpu_subengine::CpuSubengine;
use crate::e::lane::Lane;

impl<'a> CpuContext<'a> {
    pub(crate) fn new(sub: &'a CpuSubengine, lane: &'a Lane) -> Self {
        Self { sub, lane }
    }
}
