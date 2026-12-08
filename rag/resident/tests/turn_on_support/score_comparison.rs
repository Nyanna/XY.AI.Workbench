use xy_ai_rag::SearchHit;

pub(crate) fn assert_same_rank_one(actual: &SearchHit, expected: &SearchHit) {
    assert_eq!(actual.path, expected.path);
    // Matches the mixed-precision GPU scorer comparison against the CPU reference.
    let tolerance = 2e-3;
    assert!(
        (actual.score - expected.score).abs() <= tolerance,
        "{}: device score {}, CPU score {}, tolerance {tolerance}",
        actual.path.display(),
        actual.score,
        expected.score,
    );
}
