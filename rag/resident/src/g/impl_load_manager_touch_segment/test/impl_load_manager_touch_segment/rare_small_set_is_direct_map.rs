use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;
use crate::g::impl_load_manager_plan::a::access::Access::Rare;

#[test]
fn rare_small_set_is_direct_map() {
    let p = LoadPolicy::default().with_direct_map_max_bytes(300);
    let s = setLoadStrategy(&[0, 40, 90]);
    let plans = plan_loads(&s, Rare, &geo(), &p);
    assert_eq!(plans, vec![LoadPlan::DirectMap { entries : s, bytes : 300 }]);
}
