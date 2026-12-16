use crate::b::checksum_provider::ChecksumProvider;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::b::payload_index::PayloadIndex;
use crate::a::shared_bytes::SharedBytes;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError::Entry;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError::Other;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl EntryStore {
    pub(crate) fn verify(&self) -> Result<(), VerifyError> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        file.ensure_open()?;
        let mut stored = self
            .checksum
            .stored_checksums(file.path())
            .map_err(Other)?;
        stored.sort_by_key(|&(id, _)| id);
        let expected_len = self.header.vector_bytes();
        for (id, stored_checksum) in stored {
            let fail = |cause: String| Entry {
                entry: id,
                cause,
            };
            let payload = file.read(id);
            if payload.vector.len() != expected_len {
                return Err(
                    fail(
                        format!(
                            "decode failure: vector has {} bytes, expected {}", payload
                            .vector.len(), expected_len
                        ),
                    ),
                );
            }
            let computed = self
                .checksum
                .checksum(id, &payload.vector, &payload.meta)
                .map_err(fail)?;
            if computed != stored_checksum {
                return Err(
                    fail(
                        format!(
                            "checksum mismatch: stored {stored_checksum:016x}, computed {computed:016x}"
                        ),
                    ),
                );
            }
        }
        Ok(())
    }
}
