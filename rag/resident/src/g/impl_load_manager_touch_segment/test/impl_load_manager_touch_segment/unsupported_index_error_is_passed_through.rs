use crate::a::access_method::AccessMethod;
use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::result::Result::Err;

#[test]
fn unsupported_index_error_is_passed_through() {
    let (_, m) = manager_with(Mode::Unsupported);
    assert_eq!(
        m.load_summaries(& [NodeId(1)]),
        Err(IndexError::Unsupported(AccessMethod::Centroid))
    );
}
