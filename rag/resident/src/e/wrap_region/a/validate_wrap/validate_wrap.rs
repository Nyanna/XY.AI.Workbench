use crate::a::adapter_error::AdapterError::LayoutExceedsRegion;
use crate::a::adapter_error::AdapterError::Misaligned;
use crate::a::adapter_error::AdapterError::NotContiguous;
use crate::a::adapter_error::AdapterError::OutOfBounds;
use crate::a::adapter_error::AdapterError::Overflow;
use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::e::wrap_region::a::validate_wrap::a::elems_to_bytes::elems_to_bytes;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn validate_wrap(
    block_len: u64,
    base_addr: u64,
    region: &RegionHandle,
    layout: &LayoutLayout,
) -> Result<(), AdapterError> {
    let offset = region.offset();
    let len = region.len();
    let end = offset.checked_add(len).ok_or(Overflow)?;
    if end > block_len {
        return Err(OutOfBounds {
            offset,
            len,
            block_len,
        });
    }
    let elems = checked_elem_count(layout)?;
    if elems == 0 {
        return Ok(());
    }
    if !layout.is_contiguous() {
        return Err(NotContiguous);
    }
    let required = elems_to_bytes(layout.dtype(), elems)?;
    if required > len {
        return Err(LayoutExceedsRegion {
            required,
            region_len: len,
        });
    }
    let addr = base_addr.checked_add(offset).ok_or(Overflow)?;
    let align = layout.dtype().size_in_bytes();
    if addr % align as u64 != 0 {
        return Err(Misaligned {
            addr,
            align,
        });
    }
    Ok(())
}

pub(crate) fn checked_elem_count(layout: &LayoutLayout) -> Result<u64, AdapterError> {
    if layout.shape().contains(&0) {
        return Ok(0);
    }
    layout
        .shape()
        .iter()
        .try_fold(1u64, |acc, &d| acc.checked_mul(d as u64))
        .ok_or(Overflow)
}
