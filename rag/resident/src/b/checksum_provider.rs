use crate::a::entry_id::EntryId;
use std::marker::Send;
use std::marker::Sync;
use std::path::Path;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) trait ChecksumProvider: Send + Sync {
    fn checksum(&self, id: EntryId, vector: &[u8], meta: &[u8]) -> Result<u64, String>;
    fn stored_checksums(&self, path: &Path) -> Result<Vec<(EntryId, u64)>, String>;
}
