use crate::b::change_event::ChangeEvent;
use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber::Subscriber;
use crate::a::sync_error_manifest::SyncErrorManifest;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn manifest_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Manifest>();
    check::<LeaseManifest>();
    check::<SegmentSpec>();
    check::<ChangeEvent>();
    check::<Subscriber>();
    check::<ManifestStore>();
    check::<ManifestError>();
    check::<SyncErrorManifest>();
}
