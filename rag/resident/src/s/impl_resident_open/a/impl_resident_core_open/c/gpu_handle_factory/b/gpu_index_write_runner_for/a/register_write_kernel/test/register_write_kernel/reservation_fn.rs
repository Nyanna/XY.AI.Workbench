use crate::a::centroid_id::CentroidId;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::writer_embedding::writerEmbedding;
use std::option::Option::None;

pub(crate) fn reservation(bytes: u64) -> Reservation {
    let mut res = writerEmbedding()
        .reserve(
            EntryRef {
                entry: EntryId(1),
                section: 0,
            },
            1,
            None,
        )
        .unwrap();
    res.target = 100..100 + bytes;
    res
}
