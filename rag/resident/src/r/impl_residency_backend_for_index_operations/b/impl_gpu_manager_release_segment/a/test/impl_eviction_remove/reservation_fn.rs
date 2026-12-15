use crate::a::centroid_id::CentroidId;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_embedding::writerEmbedding;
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
