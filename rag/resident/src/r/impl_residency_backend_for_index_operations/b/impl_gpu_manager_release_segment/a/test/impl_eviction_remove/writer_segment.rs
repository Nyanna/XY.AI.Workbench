use crate::a::addr::Addr;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_segment::viewSegment;

pub(crate) fn writerSegment(slot_count: u32) -> SegmentWriter {
    SegmentWriter::new(viewSegment(slot_count), Addr(1 << 20)).expect("writer")
}
