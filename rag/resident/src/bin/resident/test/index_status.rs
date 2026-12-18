use super::estimate_seconds;
use xy_ai_resident::IndexProgress;
#[test]
fn estimates_remaining_bytes_from_the_cumulative_rate() {
    let progress = IndexProgress {
        bytes_total: Some(1_000),
        bytes_processed: 400,
        ..IndexProgress::default()
    };
    assert_eq!(estimate_seconds(progress, 10.0), Some(15.0));
    assert_eq!(estimate_seconds(progress, 20.0), Some(30.0));
    assert_eq!(estimate_seconds(progress, 0.0), None);
}
#[test]
fn waits_for_discovery_and_the_first_processed_bytes() {
    let mut progress = IndexProgress::default();
    assert_eq!(estimate_seconds(progress, 5.0), None);
    progress.bytes_total = Some(100);
    assert_eq!(estimate_seconds(progress, 5.0), None);
}
#[test]
fn reports_zero_when_no_bytes_remain() {
    let mut progress = IndexProgress {
        bytes_total: Some(0),
        ..IndexProgress::default()
    };
    assert_eq!(estimate_seconds(progress, 0.0), Some(0.0));
    progress.bytes_total = Some(100);
    progress.bytes_processed = 100;
    assert_eq!(estimate_seconds(progress, 5.0), Some(0.0));
}
