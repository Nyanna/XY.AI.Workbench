use crate::a::access_method::AccessMethod;
use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::result::Result::Err;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Unsupported;

#[test]
fn unsupported_index_error_is_passed_through() {
    let (_, m) = manager_with(Unsupported);
    assert_eq!(
        m.load_summaries(& [NodeId(1)]),
        Err(IndexError::Unsupported(AccessMethod::Centroid))
    );
}
