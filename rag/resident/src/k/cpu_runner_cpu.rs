use crate::j::cpu_subengine::CpuSubengine;
use std::marker::PhantomData;
use std::sync::Arc;

pub(crate) struct CpuRunnerCpu<P> {
    pub(crate) sub: Arc<CpuSubengine>,
    pub(crate) _payload: PhantomData<fn() -> P>,
}
