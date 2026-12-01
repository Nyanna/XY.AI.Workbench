use crate::c::task_result::TaskResult;

#[test]
fn order_and_length_sensitive() {
    assert_ne!(TaskResult::Scores(vec![1.0, 2.0]), TaskResult::Scores(vec![2.0, 1.0]));
    assert_ne!(
        TaskResult::Embeddings(vec![vec![1.0], vec![2.0]]),
        TaskResult::Embeddings(vec![vec![1.0, 2.0]])
    );
    assert_ne!(
        TaskResult::Embeddings(vec![vec![1.0]]), TaskResult::Embeddings(vec![vec![1.0],
        vec![]])
    );
}
