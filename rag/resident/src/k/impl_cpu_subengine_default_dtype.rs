use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type::DType;

impl CpuSubengine {
    pub(crate) fn default_dtype(&self) -> DType {
        DType::F32
    }
}
