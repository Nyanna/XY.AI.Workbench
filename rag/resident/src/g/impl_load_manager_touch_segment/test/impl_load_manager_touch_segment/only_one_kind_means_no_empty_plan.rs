use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;
use std::ops::Index;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn only_one_kind_means_no_empty_plan() {
    let p = LoadPolicy::default();
    let gather_only = plan_loads(&setLoadStrategy(&[5, 25]), Regular, &geo(), &p);
    assert_eq!(
        gather_only, vec![LoadPlan::Gather { entries : vec![5, 25], bytes : 200 }]
    );
    let segment_only = plan_loads(&setLoadStrategy(&[0, 1]), Regular, &geo(), &p);
    assert_eq!(segment_only.len(), 1);
    assert!(matches!(segment_only[0], LoadPlan::Segments { .. }));
}
