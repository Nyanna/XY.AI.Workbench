use std::sync::atomic::Ordering::SeqCst;
use crate::k::impl_cpu_subengine_worker_load::a::cpu_load::CpuLoad;
use crate::j::cpu_subengine::CpuSubengine;

impl CpuSubengine {
    pub(crate) fn worker_load(&self) -> CpuLoad {
        CpuLoad {
            active_workers: self.active_workers.load(SeqCst),
            cores: self.cores,
        }
    }
}
