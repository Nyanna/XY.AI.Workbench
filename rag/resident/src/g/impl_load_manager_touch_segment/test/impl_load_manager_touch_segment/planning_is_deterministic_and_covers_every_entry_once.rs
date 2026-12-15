use crate::g::impl_load_manager_plan::a::access::Access;
use crate::c::entry_set::EntrySet;
use crate::a::geometry_load_strategy::GeometryLoadStrategy;
use crate::d::load_plan::LoadPlan;
use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use crate::g::impl_load_manager_touch_segment::impl_load_manager_touch_segment::tests::geo::geo;
use crate::g::impl_load_manager_plan::b::plan_loads::plan_loads::plan_loads;
use std::default::Default;
use std::iter::Iterator;
use crate::d::load_plan::LoadPlan::Gather;
use crate::d::load_plan::LoadPlan::Segments;
use crate::g::impl_load_manager_plan::a::access::Access::Regular;

#[test]
fn planning_is_deterministic_and_covers_every_entry_once() {
    let p = LoadPolicy::default();
    let s = EntrySet::from_ranges([0..13u64, 40..42, 77..78]);
    let a = plan_loads(&s, Regular, &geo(), &p);
    let b = plan_loads(&s, Regular, &geo(), &p);
    assert_eq!(a, b);
    let g = geo();
    for e in s.iter() {
        let in_segment = a
            .iter()
            .any(|plan| match plan {
                Segments { segments, .. } => {
                    segments.contains(&g.segment_of(e))
                }
                _ => false,
            });
        let in_gather = a
            .iter()
            .any(|plan| match plan {
                Gather { entries, .. } => entries.contains(&e),
                _ => false,
            });
        assert!(in_segment ^ in_gather, "entry {e} must be in exactly one plan");
    }
}
