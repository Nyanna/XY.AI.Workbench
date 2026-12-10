use crate::a::load_policy::LoadPolicy;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::impl_load_policy_apply_profile::a::density::density;
#[cfg(test)]
use crate::g::impl_load_manager_plan::b::plan_loads::a::impl_load_policy_density_threshold::tests::profile_profile::profileProfile;
use std::default::Default;

#[test]
fn apply_profile_leaves_policy_on_missing_or_bad_value() {
    let mut p = LoadPolicy::default().with_density(0.3);
    let before = p;
    assert!(! p.apply_profile(& profileProfile(& [])));
    assert_eq!(p, before);
    for bad in ["abc", "-5", "0.5", ""] {
        let bad_profile = profileProfile(&[(crate::d::impl_load_policy_apply_profile::a::density::density(), Name::new(bad))]);
        assert!(! p.apply_profile(& bad_profile));
        assert_eq!(p, before);
    }
}
