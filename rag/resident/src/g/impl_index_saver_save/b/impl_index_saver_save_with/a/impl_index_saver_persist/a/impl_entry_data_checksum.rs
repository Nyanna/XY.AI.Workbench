use crate::b::entry_data::EntryData;

impl EntryData {
    pub(crate) fn checksum(&self) -> u64 {
        self.checksum
    }
}

#[cfg(test)]
#[path = "test/impl_entry_data_checksum.rs"]
mod tests;
