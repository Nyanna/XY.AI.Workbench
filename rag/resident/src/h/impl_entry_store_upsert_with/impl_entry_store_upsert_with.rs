use crate::b::checksum_provider::ChecksumProvider;
use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::b::live::Live;
use crate::a::meta_source::MetaSource;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::a::shared_bytes::SharedBytes;
use crate::c::slot_entry::SlotEntry;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use crate::b::stamp_signal::StampSignal;
use std::convert::From;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use tracing::info;
use crate::a::meta_source::MetaSource::Given;
use crate::a::meta_source::MetaSource::Keep;
use crate::b::entry_error::EntryError::Meta;
use crate::b::entry_error::EntryError::Schema;
use std::sync::atomic::Ordering::SeqCst;

impl EntryStore {
    pub(crate) fn upsert_with(
        &self,
        id: EntryId,
        vector: &[u8],
        meta: MetaSource<'_>,
    ) -> Result<Stamp, EntryError> {
        let expected = self.header.vector_bytes();
        if vector.is_empty() || vector.len() != expected {
            return Err(Schema {
                expected,
                found: vector.len(),
            });
        }
        let rt = self.runtime()?;
        let mut overlay = self.overlay_write();
        let meta = match meta {
            Given(bytes) => SharedBytes::from(bytes),
            Keep => self.kept_meta(&overlay, id),
        };
        let checksum = self
            .checksum
            .checksum(id, vector, &meta)
            .map_err(Meta)?;
        let stamp = rt.counter.next()?;
        let meta_len = meta.len();
        overlay
            .insert(
                id,
                SlotEntry::Live(Live {
                    vector: SharedBytes::from(vector),
                    meta,
                    stamp,
                    checksum,
                }),
            );
        self.change_seq.fetch_add(1, SeqCst);
        rt.signal.publish(stamp);
        info!(
            entry = id.0, stamp = stamp.0, vector_len = vector.len(), meta_len,
            "entry upserted"
        );
        Ok(stamp)
    }
}
