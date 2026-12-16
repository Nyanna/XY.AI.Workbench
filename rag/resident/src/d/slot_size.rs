use crate::a::d_type_d::DTypeD;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::c::slot_error::SlotError::InvalidDimension;
use crate::c::slot_error::SlotError::SlotSizeOverflow;
use std::convert::From;
use std::convert::TryFrom;
use std::result::Result::Err;
use std::result::Result;

/// Slot size in bytes: `max_tokens * dim * dtype.size_in_bytes()`, must fit into `u32`.
pub(crate) fn slot_size(class: SlotClass, dim: u32, dtype: DTypeD) -> Result<u32, SlotError> {
    if dim == 0 {
        return Err(InvalidDimension);
    }
    let bytes = u64::from(class.0)
        .checked_mul(u64::from(dim))
        .and_then(|v| v.checked_mul(dtype.size_in_bytes() as u64))
        .ok_or(SlotSizeOverflow)?;
    u32::try_from(bytes).map_err(|_| SlotSizeOverflow)
}
