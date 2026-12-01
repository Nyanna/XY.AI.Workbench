use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::result::Result::Ok;
use std::sync::Arc;

#[test]
fn lock_is_not_held_during_index_calls() {
    let (index, m) = manager_with(Mode::Ok);
    index.manager.set(Arc::downgrade(&m)).unwrap();
    assert_eq!(m.load_summaries(& [NodeId(1), NodeId(2)]), Ok(2));
}
