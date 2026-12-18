use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::b::live::Live;
use crate::a::open_error::OpenError;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::c::runtime::Runtime;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::b::index_error::IndexError::Backend;
use crate::a::meta_source::MetaSource::Keep;
use crate::c::slot_entry::SlotEntry::Live as SlotEntryLive;
use crate::c::slot_entry::SlotEntry::Tombstone;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::default::Default;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use tracing::error;
use crate::a::index_id::IndexId;
impl Index for EntryStore {
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        self.remove(id).map_err(|e| Backend(e.to_string()))
    }
    fn id(&self) -> IndexId {
        IndexId(
            self
                .file
                .as_ref()
                .map(|file| file.path().display().to_string())
                .unwrap_or_else(|| "entries".to_owned()),
        )
    }
    fn dtype(&self) -> DTypeD {
        DTypeD::F16
    }
    fn read(&self, id: EntryId) -> PayloadIndex {
        match self.overlay_lookup(id) {
            Some(SlotEntryLive(live)) => {
                PayloadIndex {
                    vector: live.vector,
                    meta: live.meta,
                }
            }
            Some(Tombstone) => PayloadIndex::default(),
            None => self.file.as_ref().map(|file| file.read(id)).unwrap_or_default(),
        }
    }
    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        match self.overlay_lookup(id) {
            Some(SlotEntryLive(live)) => Some(live.stamp),
            Some(Tombstone) => None,
            None => {
                let file = self.file.as_ref()?;
                file.stamp(id)
                    .unwrap_or_else(|err| {
                        error!(
                            path = % file.path().display(), cause = % err,
                            "stamp of unavailable index file"
                        );
                        None
                    })
            }
        }
    }
    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        let file = self.file_stamps();
        let overlay: Vec<(EntryId, Option<Stamp>)> = self
            .overlay_read()
            .iter()
            .map(|(id, slot)| match slot {
                SlotEntryLive(live) => (*id, Some(live.stamp)),
                Tombstone => (*id, None),
            })
            .collect();
        merge_stamps(file, overlay)
    }
    fn subscribe(&self) -> StampObserver {
        match self.runtime() {
            Ok(rt) => rt.signal.observer(),
            Err(_) => StampSignal::new(Stamp(0)).observer(),
        }
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let expected = self.header.vector_bytes();
        assert_eq!(
            payload.vector.len(), expected,
            "vector length does not match the index dimension"
        );
        self.upsert_with(id, payload.vector, Keep).map_err(|e| Backend(e.to_string()))
    }
}
fn merge_stamps(
    file: Vec<(EntryId, Stamp)>,
    overlay: Vec<(EntryId, Option<Stamp>)>,
) -> Vec<(EntryId, Stamp)> {
    let mut out = Vec::with_capacity(file.len() + overlay.len());
    let mut file = file.into_iter().peekable();
    let mut overlay = overlay.into_iter().peekable();
    loop {
        let take_file = match (file.peek(), overlay.peek()) {
            (None, None) => break,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (Some(&(file_id, _)), Some(&(overlay_id, _))) => {
                if file_id == overlay_id {
                    file.next();
                }
                file_id < overlay_id
            }
        };
        if take_file {
            out.extend(file.next());
        } else if let Some((id, Some(stamp))) = overlay.next() {
            out.push((id, stamp));
        }
    }
    out
}
