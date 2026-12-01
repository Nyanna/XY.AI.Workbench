use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::a::metric::Metric;
use std::clone::Clone;
use std::marker::Copy;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CpuScoreRequest<'a> {
    pub(crate) index: &'a IndexId,
    pub(crate) metric: Metric,
    pub(crate) query: &'a [f32],
    pub(crate) entries: &'a [EntryId],
}
