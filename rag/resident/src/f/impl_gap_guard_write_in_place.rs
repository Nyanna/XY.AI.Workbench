use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::d::gap_guard::GapGuard;
use crate::b::mutation_error::MutationError;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::mutation_error::MutationError::Access;

impl<'g> GapGuard<'g> {
    /// In-place update of small data. In persistent mode the kernel may observe a
    /// partially updated range (torn read of valid values); this is accepted.
    pub(crate) fn write_in_place(
        &self,
        region: &AccessRegion,
        offset: usize,
        src: &[u8],
    ) -> Result<(), MutationError> {
        if src.is_empty() {
            return Ok(());
        }
        region.write(offset, src).map_err(Access)
    }
}

#[cfg(test)]
#[path = "test/impl_gap_guard_write_in_place.rs"]
mod tests;
