use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn evict_frees_segments_in_lru_order() {
    let (_, m) = manager_with(Ok);
    m.mark_segment_loaded(1, 100);
    m.mark_segment_loaded(2, 200);
    m.mark_segment_loaded(3, 300);
    m.touch_segment(1);
    assert_eq!(m.evict(150), 200);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(2)), TierLoadStrategy::NotLoaded);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(3)), TierLoadStrategy::Vector);
    assert_eq!(m.evict(1), 300);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(1)), TierLoadStrategy::Vector);
    assert_eq!(m.resident_bytes(), 100);
}
