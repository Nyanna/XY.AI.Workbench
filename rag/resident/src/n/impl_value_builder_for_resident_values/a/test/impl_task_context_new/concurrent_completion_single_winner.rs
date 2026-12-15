use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn concurrent_completion_single_winner() {
    let n = 64;
    let c = TaskContext::<String>::new(TaskId(1), 0, n);
    let handles: Vec<_> = (0..n)
        .map(|_| {
            let c = Arc::clone(&c);
            spawn(move || c.complete_operation())
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|b| *b).count();
    assert_eq!(wins, 1);
}
