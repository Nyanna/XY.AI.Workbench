use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use crate::c::variable_layout::VariableLayout;
use std::convert::From;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use crate::d::addr_layout::AddrLayout::Fixed;
use crate::d::addr_layout::AddrLayout::Variable;

/// Chooses fixed vs. variable layout from entry lengths in bytes.
/// `max_padding_permille` is the highest allowed padding share in per mille.
pub(crate) fn choose_layout(
    base: u64,
    lengths: &[u64],
    max_padding_permille: u32,
) -> Result<AddrLayout, AddrLayoutError> {
    let n = lengths.len();
    if n > 0 && n <= u32::MAX as usize {
        let stride = lengths.iter().copied().max().unwrap_or(0);
        if stride > 0 && stride <= u64::from(u32::MAX) {
            let sum: u128 = lengths.iter().map(|&l| u128::from(l)).sum();
            let full = u128::from(stride) * n as u128;
            let padding = full - sum;
            if padding * 1000 <= u128::from(max_padding_permille) * full {
                return Ok(
                    Fixed(FixedLayout::new(base, stride as u32, n as u32)?),
                );
            }
        }
    }
    Ok(Variable(VariableLayout::from_lengths(base, lengths)?))
}

#[cfg(test)]
#[path = "test/choose_layout.rs"]
mod tests;
