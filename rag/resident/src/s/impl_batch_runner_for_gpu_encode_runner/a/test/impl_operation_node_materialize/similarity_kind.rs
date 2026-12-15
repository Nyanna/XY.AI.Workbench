use crate::f::chain_kind::ChainKind;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::b::report_config::ReportConfig;
use crate::a::report_options::ReportOptions;
use crate::e::similarity_params::SimilarityParams;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;
use crate::f::chain_kind::ChainKind::Similarity;

pub(crate) fn similarity_kind(queries: Vec<Vec<f32>>, top_k: usize) -> ChainKind {
    Similarity {
        queries,
        params: SimilarityParams::new(IndexId::new("1")).with_top_k(top_k),
        report: ReportConfig {
            options: ReportOptions { temperature: 1.0 },
            source_link: Arc::new(|id| Some(format!("src/{}", id.0))),
        },
    }
}
