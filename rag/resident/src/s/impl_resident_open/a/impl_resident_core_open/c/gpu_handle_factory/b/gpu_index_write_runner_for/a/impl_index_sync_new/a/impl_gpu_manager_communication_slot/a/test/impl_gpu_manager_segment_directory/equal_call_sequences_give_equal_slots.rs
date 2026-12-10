use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

#[test]
fn equal_call_sequences_give_equal_slots() {
    let slots = |f: &FixtureFixture| -> Vec<Option<u32>> {
        (1..=12).map(|id| f.manager.global_slot_of(EntryId(id))).collect()
    };
    let first = FixtureFixture::new();
    first.resident(12);
    let second = FixtureFixture::new();
    second.resident(12);
    assert_eq!(slots(& first), slots(& second));
    let expected: Vec<Option<u32>> = (0..12).map(Some).collect();
    assert_eq!(slots(& first), expected);
}
