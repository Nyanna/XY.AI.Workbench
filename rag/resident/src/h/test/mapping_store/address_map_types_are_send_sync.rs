use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::a::segment_id::SegmentId;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn address_map_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<EntryAddress>();
    check::<AddressMap>();
    check::<MappingStore>();
    check::<SegmentId>();
    check::<MapError>();
}
