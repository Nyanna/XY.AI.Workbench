use crate::a::write_state::WriteState;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::thread::scope as thread_scope;
use std::vec::Vec;

#[test]
fn only_one_caller_wins_the_log_slot() {
    let state = WriteState::new(77);
    let wins: usize = thread_scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| (0..100).filter(|_| state.log_once(1, Some(2))).count())
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    assert_eq!(wins, 1);
}
