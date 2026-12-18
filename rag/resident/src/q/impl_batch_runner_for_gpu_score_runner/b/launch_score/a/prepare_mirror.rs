use crate::a::ensure_summary::EnsureSummary;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::n::index_operations::IndexOperations;
use crate::g::index_store::IndexStore;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::e::residency_backend::ResidencyBackend;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::close_gap::close_gap::close_gap;
use crate::d::scope::Scope::All;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering::SeqCst;
/// Makes the entries of the index resident and published before they are scored. While no
/// scoring is in flight (`idle`) the mirror is also brought up to date with the RAM index and
/// the queued binds are applied; otherwise it is left as it is, because a running kernel reads it.
/// The change signal of the index only exists once a reconciliation ran, so the first one is
/// unconditional.
pub(crate) fn prepare_mirror(runner: &GpuScoreRunner, idle: bool) -> Result<(), String> {
    let ops = &runner.memory.ops;
    if idle && (!runner.watching.load(SeqCst) || ops.pending()) {
        let outcome = ops.reconcile().map_err(|e| format!("reconcile: {e}"))?;
        if outcome.is_none() {
            return Err(format!("index {} no longer exists", runner.store.id()));
        }
        runner.watching.store(true, SeqCst);
    }
    ops.ensure(&All).map_err(|e| format!("residency: {e}"))?;
    if idle {
        close_gap(runner);
    }
    Ok(())
}
