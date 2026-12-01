use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::result::Result::Err;
use std::sync::atomic::Ordering;

#[test]
fn load_summaries_error_keeps_earlier_loads() {
    let (index, m) = manager_with(Mode::FailOn(3));
    let result = m.load_summaries(&[NodeId(1), NodeId(2), NodeId(3), NodeId(4)]);
    assert_eq!(result, Err(IndexError::NotFound));
    assert_eq!(index.calls.load(Ordering::SeqCst), 3);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(1))), TierLoadStrategy::Summary);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(2))), TierLoadStrategy::Summary);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(3))), TierLoadStrategy::NotLoaded);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(4))), TierLoadStrategy::NotLoaded);
}
