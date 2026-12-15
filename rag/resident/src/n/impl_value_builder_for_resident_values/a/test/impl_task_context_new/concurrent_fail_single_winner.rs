use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn concurrent_fail_single_winner() {
    let c = TaskContext::<usize>::new(TaskId(1), 0, 1);
    let handles: Vec<_> = (0..16)
        .map(|i| {
            let c = Arc::clone(&c);
            spawn(move || c.fail(i))
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|b| *b).count();
    assert_eq!(wins, 1);
    assert!(c.is_cancelled());
    assert!(c.first_error().is_some());
}
