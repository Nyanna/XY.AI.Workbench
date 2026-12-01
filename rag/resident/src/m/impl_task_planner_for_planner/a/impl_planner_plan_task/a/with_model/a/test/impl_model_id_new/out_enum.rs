use crate::f::similarity_report::SimilarityReport;
use std::clone::Clone;
use std::vec::Vec;

#[derive(Debug, Clone)]
pub(crate) enum Out {
    Vectors(Vec<Vec<f32>>),
    Report(SimilarityReport),
    Num(u32),
}
