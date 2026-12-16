use crate::a::alloc_granule::ALLOC_GRANULE;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::c::rounded_len::a::max_align_memory::MAX_ALIGNMemory;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Validates an allocation request and returns the length rounded up to `ALLOC_GRANULE`.
///
/// `size` must be non-zero, `align` a power of two in `1..=MAX_ALIGN`, and the rounding must not overflow.
pub(crate) fn rounded_len(size: u64, align: u64) -> Result<u64, BackendErrorMemory> {
    if size == 0 || !align.is_power_of_two() || align > MAX_ALIGNMemory {
        return Err(AllocationFailed);
    }
    let padded = size
        .checked_add(ALLOC_GRANULE - 1)
        .ok_or(AllocationFailed)?;
    Ok(padded / ALLOC_GRANULE * ALLOC_GRANULE)
}

#[cfg(test)]
#[path = "test/rounded_len.rs"]
mod tests;
