use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::entry_id::EntryId;
use crate::e::slot_map::SlotMap;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::addr_layout_error::AddrLayoutError::CountMismatch;

impl AddrLayout {
    /// Attach entry ids; `ids[i]` belongs to slot i.
    pub(crate) fn into_slot_map(self, ids: Vec<EntryId>) -> Result<SlotMap, AddrLayoutError> {
        let expected = self.len();
        if ids.len() != expected {
            return Err(CountMismatch {
                expected,
                got: ids.len(),
            });
        }
        Ok(SlotMap { layout: self, ids })
    }
}
