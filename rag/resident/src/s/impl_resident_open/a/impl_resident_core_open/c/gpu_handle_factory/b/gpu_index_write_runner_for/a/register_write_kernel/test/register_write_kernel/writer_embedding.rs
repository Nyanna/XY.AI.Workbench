use crate::a::addr::Addr;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::d::write_error::WriteError;
use crate::a::arena_kind::ArenaKind::IndexSegments;

pub(crate) fn writerEmbedding() -> SegmentWriter {
    let region = RegionHandle::new(
            IndexSegments,
            4096,
            1 << 22,
            Generation(1),
        )
        .unwrap();
    let view = SegmentView::new(region, 4, SlotClass::C32, 4, DTypeD::F32, Generation(2))
        .unwrap();
    SegmentWriter::new(view, Addr(1 << 20)).unwrap()
}
