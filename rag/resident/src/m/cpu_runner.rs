use crate::f::batch_runner::BatchRunner;
use crate::l::cpu_payload::CpuPayload;
use crate::k::cpu_runner_cpu::CpuRunnerCpu;
use crate::j::cpu_subengine::CpuSubengine;
use std::marker::PhantomData;
use std::sync::Arc;

pub(crate) fn cpu_runner<P: CpuPayload>(sub: Arc<CpuSubengine>) -> Arc<dyn BatchRunner<P>> {
    Arc::new(CpuRunnerCpu {
        sub,
        _payload: PhantomData,
    })
}
