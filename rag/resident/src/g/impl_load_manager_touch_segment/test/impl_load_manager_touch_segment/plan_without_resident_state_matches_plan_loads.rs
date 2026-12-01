use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::e::load_manager::LoadManager;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mock_index_load::MockIndexLoad;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::mode::Mode;
use crate::a::uniform_geometry::UniformGeometry;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::manager_with::manager_with;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;

#[test]
fn plan_without_resident_state_matches_plan_loads() {
    let (_, m) = manager_with(Mode::Ok);
    let s = setLoadStrategy(&[0, 1, 15, 33]);
    assert_eq!(
        m.plan(& s, Access::Regular), plan_loads(& s, Access::Regular, & geo(), &
        LoadPolicy::default())
    );
}
