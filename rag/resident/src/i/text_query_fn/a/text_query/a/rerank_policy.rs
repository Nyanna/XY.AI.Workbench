use crate::a::scoring::Scoring;
use crate::f::similarity_report::SimilarityReport;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;

/// Decision based on the facts of the first report. Some(scoring) runs a rerank.
pub(crate) type RerankPolicy = dyn Fn(&SimilarityReport) -> Option<Scoring> + Send + Sync;
