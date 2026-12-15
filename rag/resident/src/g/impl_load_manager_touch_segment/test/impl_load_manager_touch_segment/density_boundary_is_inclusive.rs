use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn density_boundary_is_inclusive() {
    let g = UniformGeometry::new(100, 10);
    let p = LoadPolicy::default().with_density(0.1);
    let plans = plan_loads(&setLoadStrategy(&[3]), Regular, &g, &p);
    assert_eq!(plans, vec![LoadPlan::Segments { segments : vec![0], bytes : 1000 }]);
}
