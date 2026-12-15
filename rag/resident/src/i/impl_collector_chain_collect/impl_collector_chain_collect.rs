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
use crate::b::result_error_chain::ResultErrorChain::MissingResult;
use crate::b::result_error_chain::ResultErrorChain::NotMaterialized;
use crate::c::task_result::TaskResult::Hits;
use crate::c::task_result::TaskResult::Scores;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::f::chain_kind::ChainKind::Embedding;
use crate::f::chain_kind::ChainKind::Inference;
use crate::f::chain_kind::ChainKind::Similarity;
use crate::f::step_output::StepOutput::Device;
use crate::f::step_output::StepOutput::Ram;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult::Task;

impl CollectorChain {
    /// Takes the stored result (once) and converts it per `ChainKind`.
    pub(crate) fn collect(&self) -> Result<CollectedResult, ResultErrorChain> {
        let stored = lock_slot(&self.slot).take().ok_or(MissingResult)?;
        let data = match stored {
            Ram(data) => data,
            Device(_) => return Err(NotMaterialized),
        };
        match &self.kind {
            Embedding(_) => self.collect_embeddings(data),
            Similarity { params, report, .. } => {
                match data {
                    HitList(hits) => {
                        Ok(
                            Task(
                                Hits(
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
            Inference { .. } => {
                match data {
                    Floats(scores) => {
                        Ok(Task(Scores(scores)))
                    }
                    other => Err(self.mismatch(&other)),
                }
            }
        }
    }
}
