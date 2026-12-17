use xy_ai_rag::IndexProgress;

pub(super) fn estimate_seconds(progress: IndexProgress, chunks_per_second: f64) -> Option<f64> {
    let files_left = progress.files_total?.saturating_sub(progress.files_prepared);
    let queued = progress.chunks_prepared.saturating_sub(progress.chunks_written) as f64;
    if files_left == 0 && queued == 0.0 {
        return Some(0.0);
    }
    if chunks_per_second <= 0.0 || (files_left != 0 && progress.files_prepared == 0) {
        return None;
    }
    let undiscovered = if files_left == 0 {
        0.0
    } else {
        files_left as f64 * progress.chunks_prepared as f64 / progress.files_prepared as f64
    };
    Some((queued + undiscovered) / chunks_per_second)
}

#[cfg(test)]
#[path = "test/index_status.rs"]
mod tests;
