use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode::Ok;

#[test]
fn plan_omits_resident_segments() {
    let (_, m) = manager_with(Ok);
    let s = EntrySet::from_ranges([0..20u64]);
    assert_eq!(
        m.plan(& s, Access::Regular), vec![LoadPlan::Segments { segments : vec![0, 1],
        bytes : 2000 }]
    );
    m.mark_segment_loaded(0, 1000);
    assert_eq!(
        m.plan(& s, Access::Regular), vec![LoadPlan::Segments { segments : vec![1], bytes
        : 1000 }]
    );
    m.mark_segment_loaded(1, 1000);
    assert!(m.plan(& s, Access::Regular).is_empty());
}
