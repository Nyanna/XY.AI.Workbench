use crate::b::index_error::IndexError;
use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::node_id::NodeId;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn tiers_are_disjoint_between_summary_and_segment() {
    let (_, m) = manager_with(Ok);
    m.load_summaries(&[NodeId(4)]).unwrap();
    m.mark_segment_loaded(4, 10);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(4))), TierLoadStrategy::Summary);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(4)), TierLoadStrategy::Vector);
}
