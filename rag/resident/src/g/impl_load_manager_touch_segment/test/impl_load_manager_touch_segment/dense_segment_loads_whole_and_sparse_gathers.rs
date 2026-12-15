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
fn dense_segment_loads_whole_and_sparse_gathers() {
    let p = LoadPolicy::default();
    let plans = plan_loads(&setLoadStrategy(&[0, 1, 15]), Regular, &geo(), &p);
    assert_eq!(
        plans, vec![LoadPlan::Segments { segments : vec![0], bytes : 1000 },
        LoadPlan::Gather { entries : vec![15], bytes : 100 },]
    );
}
