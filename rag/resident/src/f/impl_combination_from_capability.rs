use crate::c::combination_error::CombinationError::NotSingleValued;
use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl Combination {
    /// Every axis must carry exactly one value; `seq_lens` stays empty.
    pub(crate) fn from_capability(set: &CapabilitySet) -> Result<Self, CombinationError> {
        let mut combo = Combination::new();
        for axis in set.axes() {
            let count = set.values(axis).map_or(0, |v| v.len());
            let single = match set.values(axis).and_then(|v| v.iter().next()) {
                Some(v) if count == 1 => v,
                _ => {
                    return Err(NotSingleValued { axis: axis.clone(), count });
                }
            };
            combo.set(axis.clone(), single.clone())?;
        }
        Ok(combo)
    }
}

#[cfg(test)]
#[path = "test/impl_combination_from_capability.rs"]
mod tests;
