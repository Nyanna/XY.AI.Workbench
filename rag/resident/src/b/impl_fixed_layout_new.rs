use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::a::addr_layout_error::AddrLayoutError::ZeroStride;
use std::convert::From;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl FixedLayout {
    pub(crate) fn new(base: u64, stride: u32, count: u32) -> Result<Self, AddrLayoutError> {
        if stride == 0 {
            return Err(ZeroStride);
        }
        let total = u64::from(stride) * u64::from(count);
        base.checked_add(total).ok_or(Overflow)?;
        Ok(Self { base, stride, count })
    }
}

#[cfg(test)]
#[path = "test/impl_fixed_layout_new.rs"]
mod tests;
