use crate::b::entry_data::EntryData;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
use crate::a::meta_error::MetaError;
use crate::a::shared_bytes::SharedBytes;
use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::e::snapshot_source::SnapshotSource;
use crate::a::snapshot_token::SnapshotToken;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
use crate::f::store_source::StoreSource;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use tracing::error;

impl SnapshotSource for StoreSource {
    fn mark_saved(&self, token: SnapshotToken) {
        self.store.mark_saved_upto(token.0);
    }

    fn snapshot(&self) -> Option<Snapshot> {
        match self.store.export() {
            Ok(None) => None,
            Ok(Some(exported)) => {
                match into_snapshot(exported) {
                    Ok(snapshot) => Some(snapshot),
                    Err(e) => {
                        error!(error = % e, "cannot build snapshot from entry store");
                        None
                    }
                }
            }
            Err(e) => {
                error!(error = % e, "cannot export entry store");
                None
            }
        }
    }
}

fn into_snapshot(exported: Exported) -> Result<Snapshot, String> {
    let mut entries = Vec::with_capacity(exported.entries.len());
    for e in exported.entries {
        let source = SourceRef::from_meta(&e.meta)
            .map_err(|err| format!("entry {}: {err}", e.id.0))?;
        entries
            .push(SnapshotEntry {
                id: e.id,
                stamp: e.stamp,
                data: EntryData::from_stored(e.vector, source, e.checksum),
            });
    }
    Ok(Snapshot {
        token: SnapshotToken(exported.seq),
        max_stamp: exported.max_stamp,
        entries,
    })
}
