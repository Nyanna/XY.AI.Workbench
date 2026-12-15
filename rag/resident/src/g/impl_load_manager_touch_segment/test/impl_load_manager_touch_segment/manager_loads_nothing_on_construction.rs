use crate::e::load_manager::LoadManager;
use crate::a::load_policy::LoadPolicy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::b::summary_index::SummaryIndex;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use std::default::Default;
use std::option::Option::None;
use std::sync::atomic::Ordering;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn manager_loads_nothing_on_construction() {
    let (index, m) = manager_with(Ok);
    assert_eq!(index.calls.load(Ordering::SeqCst), 0);
    assert_eq!(m.resident_bytes(), 0);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(1))), TierLoadStrategy::NotLoaded);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(0)), TierLoadStrategy::NotLoaded);
    assert_eq!(m.summary(NodeId(1)), None);
    assert_eq!(m.policy(), LoadPolicy::default());
}
