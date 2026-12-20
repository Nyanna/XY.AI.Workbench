use crate::a::row_span::RowSpan;
use crate::b::region_handle::RegionHandle;
use crate::e::pending_encode::PendingEncode;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct PendingEmbedding {
    pub(crate) output: Arc<PendingEncode>,
    pub(crate) span: RowSpan,
    pub(crate) region: Option<RegionHandle>,
}
