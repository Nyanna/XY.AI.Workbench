use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;
use std::thread::scope as thread_scope;
use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn concurrent_loading_creates_no_double_state() {
    let (_, m) = manager_with(Ok);
    let nodes: Vec<NodeId> = (1..=10).map(NodeId).collect();
    let loaded: usize = thread_scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| m.load_summaries(&nodes).unwrap()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });
    assert_eq!(loaded, 10);
    let expected: u64 = (1..=10u64).map(|n| n + 24).sum();
    assert_eq!(m.resident_bytes(), expected);
}
