use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use crate::d::impl_profile_selector_select::a::clamp_wish::clamp_wish;
use log::warn;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;

impl ProfileSelector {
    pub(crate) fn select<'a>(
        &self,
        wish: f64,
        profiles: &'a [PrecisionProfile],
    ) -> Result<&'a PrecisionProfile, SelectionError> {
        let wish = clamp_wish(wish)?;
        if self.locked.load(Ordering::SeqCst) {
            return Err(SelectionError::NoActiveProfile);
        }
        if profiles.is_empty() {
            if !self.locked.swap(true, Ordering::SeqCst) {
                log::warn!("no active profile available; model locked for this subengine");
            }
            return Err(SelectionError::NoActiveProfile);
        }
        if profiles
            .iter()
            .any(|p| p.position.is_nan() || !(0.0..=1.0).contains(&p.position))
        {
            return Err(SelectionError::InvalidPrecision);
        }
        let mut best = &profiles[0];
        let mut best_dist = (best.position - wish).abs();
        for p in &profiles[1..] {
            let d = (p.position - wish).abs();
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
