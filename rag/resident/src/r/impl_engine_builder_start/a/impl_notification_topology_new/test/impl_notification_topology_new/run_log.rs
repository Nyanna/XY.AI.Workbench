use crate::a::batch::Batch;
use crate::a::lane_kind::LaneKind;
use crate::a::row_span::RowSpan;
use std::clone::Clone;
use std::option::Option;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) struct RunLog {
    pub(crate) kind: LaneKind,
    pub(crate) ids: Vec<u32>,
    pub(crate) spans: Vec<RowSpan>,
    pub(crate) batches: Option<Vec<Batch>>,
}
