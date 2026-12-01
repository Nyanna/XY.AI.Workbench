use crate::b::arena_capacities::ArenaCapacities;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
#[cfg(test)]
use crate::k::impl_cpu_backend_write::tests::caps_cpu::capsCpu;

pub(crate) fn backendCpu() -> CpuBackend {
    CpuBackend::new(capsCpu(), 4).unwrap()
}
