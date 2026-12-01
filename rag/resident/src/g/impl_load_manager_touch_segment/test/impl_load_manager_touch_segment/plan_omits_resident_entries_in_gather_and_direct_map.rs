use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::clone::Clone;

#[test]
fn plan_omits_resident_entries_in_gather_and_direct_map() {
    let (_, m) = manager_with(Mode::Ok);
    let s = setLoadStrategy(&[5, 15]);
    assert_eq!(
        m.plan(& s, Access::Regular), vec![LoadPlan::Gather { entries : vec![5, 15],
        bytes : 200 }]
    );
    assert_eq!(
        m.plan(& s, Access::Rare), vec![LoadPlan::DirectMap { entries : s.clone(), bytes
        : 200 }]
    );
    m.mark_segment_loaded(0, 1000);
    assert_eq!(
        m.plan(& s, Access::Regular), vec![LoadPlan::Gather { entries : vec![15], bytes :
        100 }]
    );
    assert_eq!(
        m.plan(& s, Access::Rare), vec![LoadPlan::DirectMap { entries : setLoadStrategy(& [15]),
        bytes : 100 }]
    );
    m.mark_segment_loaded(1, 1000);
    assert!(m.plan(& s, Access::Regular).is_empty());
    assert!(m.plan(& s, Access::Rare).is_empty());
}
