use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::extent::Extent;
use crate::c::variable_layout::VariableLayout;
use crate::b::variable_repr::VariableRepr;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::a::addr_layout_error::AddrLayoutError::Overlap;
use crate::a::addr_layout_error::AddrLayoutError::TooManyEntries;
use crate::b::variable_repr::VariableRepr::Extents;

impl VariableLayout {
    /// Existing segments: slot i = extents[i]; any order, non-overlapping.
    pub(crate) fn from_extents(extents: &[Extent]) -> Result<Self, AddrLayoutError> {
        if extents.len() > u32::MAX as usize {
            return Err(TooManyEntries);
        }
        let mut sorted = Vec::with_capacity(extents.len());
        for (i, e) in extents.iter().enumerate() {
            let end = e.start.checked_add(e.len).ok_or(Overflow)?;
            if e.len > 0 {
                sorted.push((e.start, end, i as u32));
            }
        }
        sorted.sort_unstable();
        if sorted.windows(2).any(|w| w[0].1 > w[1].0) {
            return Err(Overlap);
        }
        Ok(Self {
            repr: Extents {
                by_slot: extents.to_vec(),
                sorted,
            },
        })
    }
}

#[cfg(test)]
#[path = "test/impl_variable_layout_from_extents.rs"]
mod tests;
