use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;
use std::iter::Iterator;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn regular_never_direct_maps() {
    let p = LoadPolicy::default();
    let plans = plan_loads(&setLoadStrategy(&[1]), Regular, &geo(), &p);
    assert!(plans.iter().all(| p | ! matches!(p, LoadPlan::DirectMap { .. })));
}
