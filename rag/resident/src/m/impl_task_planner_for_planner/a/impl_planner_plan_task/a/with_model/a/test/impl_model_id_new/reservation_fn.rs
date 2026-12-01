use crate::a::centroid_id::CentroidId;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::writer_embedding::writerEmbedding;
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
