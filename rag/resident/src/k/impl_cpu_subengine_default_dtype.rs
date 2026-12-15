use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type::DTypeD;

impl CpuSubengine {
    pub(crate) fn default_dtype(&self) -> DTypeD {
        DTypeD::F32
    }
}
