use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn mark_replaces_bytes_and_touch_ignores_unknown() {
    let (_, m) = manager_with(Ok);
    m.mark_segment_loaded(1, 100);
    m.mark_segment_loaded(1, 50);
    assert_eq!(m.resident_bytes(), 50);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(1)), TierLoadStrategy::Vector);
    m.touch_segment(99);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(99)), TierLoadStrategy::NotLoaded);
    assert_eq!(m.resident_bytes(), 50);
}
