use crate::a::addr::Addr;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;

pub(crate) fn writerSegment(slot_count: u32) -> SegmentWriter {
    SegmentWriter::new(viewSegment(slot_count), Addr(1 << 20)).expect("writer")
}
