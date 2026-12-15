use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn remarking_moves_segment_to_newest_position() {
    let (_, m) = manager_with(Ok);
    m.mark_segment_loaded(1, 10);
    m.mark_segment_loaded(2, 10);
    m.mark_segment_loaded(1, 10);
    assert_eq!(m.evict(1), 10);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(2)), TierLoadStrategy::NotLoaded);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(1)), TierLoadStrategy::Vector);
}
