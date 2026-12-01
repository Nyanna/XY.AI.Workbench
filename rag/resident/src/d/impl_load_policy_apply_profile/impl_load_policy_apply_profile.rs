use crate::a::load_policy::LoadPolicy;
use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::impl_load_policy_apply_profile::a::density::density;
use std::option::Option::None;
use std::option::Option::Some;

impl LoadPolicy {
    /// Takes the density from the `density` axis (whole permille, decimal).
    pub(crate) fn apply_profile(&mut self, profile: &PrecisionProfile) -> bool {
        let permille = profile
            .config
            .get(&crate::d::impl_load_policy_apply_profile::a::density::density())
            .and_then(|v| v.as_str().parse::<u64>().ok());
        match permille {
            Some(p) => {
                *self = self.with_density(p as f64 / 1000.0);
                true
            }
            None => false,
        }
    }
}
