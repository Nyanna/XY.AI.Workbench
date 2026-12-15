use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::variable_layout::VariableLayout;
use crate::b::variable_repr::VariableRepr;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::a::addr_layout_error::AddrLayoutError::TooManyEntries;
use crate::b::variable_repr::VariableRepr::Offsets;

impl VariableLayout {
    /// Contiguous: exclusive prefix sum of the lengths on `base`; n lengths give n+1 offsets.
    pub(crate) fn from_lengths(base: u64, lengths: &[u64]) -> Result<Self, AddrLayoutError> {
        if lengths.len() > u32::MAX as usize {
            return Err(TooManyEntries);
        }
        let mut offsets = Vec::with_capacity(lengths.len() + 1);
        let mut cur = base;
        offsets.push(cur);
        for &len in lengths {
            cur = cur.checked_add(len).ok_or(Overflow)?;
            offsets.push(cur);
        }
        Ok(Self {
            repr: Offsets(offsets),
        })
    }
}
