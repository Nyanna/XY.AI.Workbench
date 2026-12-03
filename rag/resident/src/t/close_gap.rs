use crate::e::residency_backend::ResidencyBackend;
use crate::t::gpu_score_runner::GpuScoreRunner;

/// The gap work between two scorings: queued binds become visible, retired slots are hidden and
/// freed segments are reclaimed. Only while no kernel reads the mirror.
pub(crate) fn close_gap(runner: &GpuScoreRunner) {
    runner.memory.gpu.apply_updates();
    runner.memory.ops.run_gap();
}
