use crate::m::gpu_manager::GpuManager;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::o::index_memory::IndexMemory;
use crate::n::index_operations::IndexOperations;
use crate::e::residency_backend::ResidencyBackend;

/// The gap work between two scorings: queued binds become visible, retired slots are hidden and
/// freed segments are reclaimed. Only while no kernel reads the mirror.
pub(crate) fn close_gap(runner: &GpuScoreRunner) {
    runner.memory.gpu.apply_updates();
    runner.memory.ops.run_gap();
}
