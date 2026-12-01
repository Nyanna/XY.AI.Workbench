use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
#[cfg(test)]
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use std::default::Default;

#[test]
fn empty_set_yields_no_plans() {
    let p = LoadPolicy::default();
    assert!(plan_loads(& EntrySet::empty(), Access::Regular, & geo(), & p).is_empty());
    assert!(plan_loads(& EntrySet::empty(), Access::Rare, & geo(), & p).is_empty());
}
