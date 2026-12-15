use crate::e::lazy_index::LazyIndex;
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Barrier;
use std::thread;
use std::vec::Vec;
use std::thread::spawn;

#[test]
fn concurrent_first_callers_share_one_instance() {
    const N: usize = 8;
    let lazy = Arc::new(TestLazy::new(0, Some(Barrier::new(N))));
    let handles: Vec<_> = (0..N)
        .map(|_| {
            let lazy = Arc::clone(&lazy);
            spawn(move || lazy.get().unwrap())
        })
        .collect();
    let all: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    for other in &all[1..] {
        assert!(Arc::ptr_eq(& all[0], other));
    }
    assert!(Arc::ptr_eq(& all[0], & lazy.get().unwrap()));
}
