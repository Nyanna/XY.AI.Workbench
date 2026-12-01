use crate::f::chain_kind::ChainKind;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::e::device_result::DeviceResult;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::ram_data::RamData;
use crate::b::report_config::ReportConfig;
use crate::a::report_error::ReportError;
use crate::a::report_options::ReportOptions;
use crate::b::result_error_chain::ResultErrorChain;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::f::step_output::StepOutput;
use crate::a::task_id::TaskId;
use crate::c::task_result::TaskResult;
use crate::i::impl_collector_chain_collect::a::build_report::build_report::build_report;
use crate::g::lock_slot::lock_slot;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl CollectorChain {
    /// Takes the stored result (once) and converts it per `ChainKind`.
    pub(crate) fn collect(&self) -> Result<CollectedResult, ResultErrorChain> {
        let stored = lock_slot(&self.slot).take().ok_or(ResultErrorChain::MissingResult)?;
        let data = match stored {
            StepOutput::Ram(data) => data,
            StepOutput::Device(_) => return Err(ResultErrorChain::NotMaterialized),
        };
        match &self.kind {
            ChainKind::Embedding(_) => self.collect_embeddings(data),
            ChainKind::Similarity { params, report, .. } => {
                match data {
                    RamData::HitList(hits) => {
                        Ok(
                            CollectedResult::Task(
                                TaskResult::Hits(
                                    hits
                                        .into_iter()
                                        .map(|(id, score)| HitResult { id, score, stale: false })
                                        .collect(),
                                ),
                            ),
                        )
                    }
                    RamData::ScoredHitResult(result) => {
                        build_report(
                                self.task_id,
                                Some(params),
                                &result,
                                report.options,
                                &*report.source_link,
                            )
                            .map(CollectedResult::Report)
                            .map_err(ResultErrorChain::Report)
                    }
                    other => Err(self.mismatch(&other)),
                }
            }
            ChainKind::Inference { .. } => {
                match data {
                    RamData::Floats(scores) => {
                        Ok(CollectedResult::Task(TaskResult::Scores(scores)))
                    }
                    other => Err(self.mismatch(&other)),
                }
            }
        }
    }
}
