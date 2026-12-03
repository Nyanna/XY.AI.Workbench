use crate::d::scope::Scope;
use crate::e::residency_backend::ResidencyBackend;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::close_gap::close_gap;
use std::sync::atomic::Ordering;
/// Makes the entries of the index resident and published before they are scored. While no
/// scoring is in flight (`idle`) the mirror is also brought up to date with the RAM index and
/// the queued binds are applied; otherwise it is left as it is, because a running kernel reads it.
/// The change signal of the index only exists once a reconciliation ran, so the first one is
/// unconditional.
pub(crate) fn prepare_mirror(runner: &GpuScoreRunner, idle: bool) -> Result<(), String> {
    let ops = &runner.memory.ops;
    if idle && (!runner.watching.load(Ordering::SeqCst) || ops.pending()) {
        let outcome = ops.reconcile().map_err(|e| format!("reconcile: {e}"))?;
        if outcome.is_none() {
            return Err(format!("index {} no longer exists", runner.store.id));
        }
        runner.watching.store(true, Ordering::SeqCst);
    }
    ops.ensure(&Scope::All).map_err(|e| format!("residency: {e}"))?;
    if idle {
        close_gap(runner);
    }
    Ok(())
}
