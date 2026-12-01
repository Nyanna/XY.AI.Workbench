use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;

impl ProfileSelector {
    /// True iff at least one active profile exists.
    pub(crate) fn is_satisfiable(profiles: &[PrecisionProfile]) -> bool {
        !profiles.is_empty()
    }
}
