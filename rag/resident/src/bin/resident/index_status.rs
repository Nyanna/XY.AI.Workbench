use xy_ai_resident::IndexProgress;
pub(super) fn estimate_seconds(
    progress: IndexProgress,
    elapsed_seconds: f64,
) -> Option<f64> {
    let remaining = progress.bytes_total?.saturating_sub(progress.bytes_processed);
    if remaining == 0 {
        return Some(0.0);
    }
    if progress.bytes_processed == 0 || elapsed_seconds <= 0.0 {
        return None;
    }
    Some(elapsed_seconds * remaining as f64 / progress.bytes_processed as f64)
}
#[cfg(test)]
#[path = "test/index_status.rs"]
mod tests;
