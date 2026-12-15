use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::huge::Huge;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::set_load_strategy::setLoadStrategy;
use std::default::Default;
use std::ops::Index;
use crate::g::impl_load_manager_plan::a::access::Access::Rare;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn planning_saturates() {
    let p = LoadPolicy::default().with_density(1.0);
    let plans = plan_loads(&setLoadStrategy(&[1, 2, 3]), Regular, &Huge, &p);
    assert_eq!(plans[0].bytes(), u64::MAX);
    let rare = plan_loads(&setLoadStrategy(&[1, 2]), Rare, &Huge, &p);
    assert!(matches!(rare[0], LoadPlan::Segments { .. }));
}
