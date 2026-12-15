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
fn evict_prefers_vectors_then_summaries() {
    let (_, m) = manager_with(Ok);
    m.load_summaries(&[NodeId(1), NodeId(2), NodeId(3)]).unwrap();
    m.mark_segment_loaded(7, 500);
    assert_eq!(m.evict(10), 500);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(7)), TierLoadStrategy::NotLoaded);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(1))), TierLoadStrategy::Summary);
    assert_eq!(m.evict(1), 25);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(1))), TierLoadStrategy::NotLoaded);
    assert_eq!(m.tier(ResidentLoadStrategy::Summary(NodeId(2))), TierLoadStrategy::Summary);
    m.mark_segment_loaded(8, 5);
    assert_eq!(m.evict(u64::MAX), 5 + 26 + 27);
    assert_eq!(m.resident_bytes(), 0);
}
