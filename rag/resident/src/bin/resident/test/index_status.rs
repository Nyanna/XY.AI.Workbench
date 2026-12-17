use super::estimate_seconds;
use xy_ai_rag::IndexProgress;

#[test]
fn estimates_unprepared_files_and_queued_chunks() {
    let progress = IndexProgress {
        files_total: Some(10),
        files_prepared: 4,
        chunks_prepared: 20,
        chunks_written: 12,
    };
    assert_eq!(estimate_seconds(progress, 2.0), Some(19.0));
}

#[test]
fn uses_exact_remaining_chunks_after_preparation() {
    let progress = IndexProgress {
        files_total: Some(4),
        files_prepared: 4,
        chunks_prepared: 20,
        chunks_written: 12,
    };
    assert_eq!(estimate_seconds(progress, 2.0), Some(4.0));
    assert_eq!(estimate_seconds(progress, 0.0), None);
}

#[test]
fn waits_for_a_sample_unless_the_tree_is_empty() {
    let mut progress = IndexProgress::default();
    assert_eq!(estimate_seconds(progress, 0.0), None);
    progress.files_total = Some(3);
    assert_eq!(estimate_seconds(progress, 0.0), None);
    progress.files_prepared = 1;
    assert_eq!(estimate_seconds(progress, 0.0), None);
    progress.files_total = Some(0);
    progress.files_prepared = 0;
    assert_eq!(estimate_seconds(progress, 0.0), Some(0.0));
}
