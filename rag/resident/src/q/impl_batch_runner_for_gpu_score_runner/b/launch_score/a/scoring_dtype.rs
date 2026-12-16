use crate::c::combination::Combination;
use crate::a::d_type_d::DTypeD;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use crate::e::gpu_dtype::gpu_dtype;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::vec::Vec;

/// Dtype the scorer reads the documents of an index in. The documents of the VRAM mirror are
/// stored as `storage`, so only profiles with that document dtype take part; the one closest to
/// `wish` is selected. Without such a profile the dtype is `storage`.
pub(crate) fn scoring_dtype(
    selector: &ProfileSelector,
    profiles: &[PrecisionProfile],
    wish: Precision,
    storage: DTypeD,
) -> DTypeD {
    let matching: Vec<PrecisionProfile> = profiles
        .iter()
        .filter(|profile| document_dtype(profile) == Some(storage))
        .cloned()
        .collect();
    if matching.is_empty() {
        return storage;
    }
    match selector.select(wish, &matching) {
        Ok(profile) => document_dtype(profile).unwrap_or(storage),
        Err(_) => storage,
    }
}

/// Dtype the documents are scored in under `profile`; `None` if the profile asks for one the
/// GPU scorer does not support.
pub(crate) fn document_dtype(profile: &PrecisionProfile) -> Option<DTypeD> {
    let combination = Combination {
        values: profile.config.clone(),
        seq_lens: Vec::new(),
    };
    gpu_dtype(&combination).ok()
}

#[cfg(test)]
#[path = "test/scoring_dtype.rs"]
mod tests;
