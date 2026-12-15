use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::tests::interleaved::Interleaved;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use std::default::Default;
use std::ops::Index;
use crate::d::load_plan::LoadPlan::Gather;
use crate::d::load_plan::LoadPlan::Segments;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn non_monotonic_geometry_keeps_lists_sorted_and_disjoint() {
    let p = LoadPolicy::default().with_density(0.0);
    let s = EntrySet::from_ranges([0..12u64]);
    let plans = plan_loads(&s, Regular, &Interleaved, &p);
    assert_eq!(plans.len(), 2);
    let Segments { segments, bytes } = &plans[0] else {
        panic!("segments plan expected");
    };
    assert_eq!(segments, & vec![0, 1]);
    assert_eq!(* bytes, 2000);
    let Gather { entries, bytes } = &plans[1] else {
        panic!("gather plan expected");
    };
    assert_eq!(entries, & vec![2, 5, 8, 11]);
    assert_eq!(* bytes, 40);
}
