use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::a::generation::Generation;
use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::b::layout::LayoutLayout;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::IndexSegments;

pub(crate) fn segmentSubengine(index: &str, offset: u64, rows: usize) -> IndexSegment {
    IndexSegment {
        index: IndexId::new(index),
        region: RegionHandle::new(IndexSegments, offset, 4096, Generation(0))
            .unwrap(),
        layout: LayoutLayout::contiguous(&[rows, 4], DTypeD::F32),
    }
}
