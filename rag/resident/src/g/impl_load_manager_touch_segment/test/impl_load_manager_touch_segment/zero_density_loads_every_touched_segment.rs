use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn zero_density_loads_every_touched_segment() {
    let p = LoadPolicy::default().with_density(0.0);
    let plans = plan_loads(&setLoadStrategy(&[3, 25, 99]), Regular, &geo(), &p);
    assert_eq!(
        plans, vec![LoadPlan::Segments { segments : vec![0, 2, 9], bytes : 3000 }]
    );
}
