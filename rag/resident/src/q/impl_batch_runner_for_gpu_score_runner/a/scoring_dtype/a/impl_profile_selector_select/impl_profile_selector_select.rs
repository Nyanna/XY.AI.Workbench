use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use log::warn;
use std::cmp::PartialOrd;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::a::selection_error::SelectionError::NoActiveProfile;
use std::sync::atomic::Ordering::SeqCst;

impl ProfileSelector {
    /// The profile closest to `wish`; on a tie the more precise one, on equal positions the first.
    pub(crate) fn select<'a>(
        &self,
        wish: Precision,
        profiles: &'a [PrecisionProfile],
    ) -> Result<&'a PrecisionProfile, SelectionError> {
        if self.locked.load(SeqCst) {
            return Err(NoActiveProfile);
        }
        let Some((first, rest)) = profiles.split_first() else {
            if !self.locked.swap(true, SeqCst) {
                warn!(
                    "no active profile available; model locked for this subengine"
                );
            }
            return Err(NoActiveProfile);
        };
        let distance = |p: &PrecisionProfile| p.position.level().abs_diff(wish.level());
        let mut best = first;
        let mut best_dist = distance(best);
        for p in rest {
            let d = distance(p);
            if d < best_dist || (d == best_dist && p.position > best.position) {
                best = p;
                best_dist = d;
            }
        }
        Ok(best)
    }
}

#[cfg(test)]
#[path = "test/impl_profile_selector_select.rs"]
mod tests;
