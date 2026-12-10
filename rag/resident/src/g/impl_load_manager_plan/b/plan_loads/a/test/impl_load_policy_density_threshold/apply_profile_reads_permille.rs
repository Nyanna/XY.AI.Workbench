use crate::a::load_policy::LoadPolicy;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::impl_load_policy_apply_profile::a::density::density;
#[cfg(test)]
use crate::g::impl_load_manager_plan::b::plan_loads::a::impl_load_policy_density_threshold::tests::profile_profile::profileProfile;
use std::default::Default;

#[test]
fn apply_profile_reads_permille() {
    let mut p = LoadPolicy::default();
    assert!(p.apply_profile(& profileProfile(& [(crate::d::impl_load_policy_apply_profile::a::density::density(), Name::from_number(250))])));
    assert_eq!(p.density_threshold(), 0.25);
    assert!(p.apply_profile(& profileProfile(& [(crate::d::impl_load_policy_apply_profile::a::density::density(), Name::from_number(1500))])));
    assert_eq!(p.density_threshold(), 1.0);
    assert!(p.apply_profile(& profileProfile(& [(crate::d::impl_load_policy_apply_profile::a::density::density(), Name::from_number(0))])));
    assert_eq!(p.density_threshold(), 0.0);
}
