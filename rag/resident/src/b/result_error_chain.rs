use crate::a::data_shape::DataShape;
use crate::a::report_error::ReportError;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ResultErrorChain {
    MissingResult,
    NotMaterialized,
    KindMismatch { task_kind: &'static str, found: DataShape },
    EmbeddingSplit { values: usize, texts: usize },
    Report(ReportError),
}
