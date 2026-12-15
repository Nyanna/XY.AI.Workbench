use crate::a::index_id::IndexId;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

/// Index segment owned by the sub-engine. Region and layout only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IndexSegment {
    pub(crate) index: IndexId,
    pub(crate) region: RegionHandle,
    pub(crate) layout: LayoutLayout,
}
