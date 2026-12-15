use crate::e::load_manager::LoadManager;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::g::impl_load_manager_tier::a::resident_load_strategy::ResidentLoadStrategy;
use crate::g::impl_load_manager_tier::a::tier_load_strategy::TierLoadStrategy;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn evict_zero_and_empty_free_nothing() {
    let (_, m) = manager_with(Ok);
    assert_eq!(m.evict(100), 0);
    m.mark_segment_loaded(1, 100);
    assert_eq!(m.evict(0), 0);
    assert_eq!(m.tier(ResidentLoadStrategy::Segment(1)), TierLoadStrategy::Vector);
}
