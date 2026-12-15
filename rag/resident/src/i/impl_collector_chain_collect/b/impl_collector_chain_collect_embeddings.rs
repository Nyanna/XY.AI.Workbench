use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult;
use crate::h::collector_chain::CollectorChain;
use crate::d::ram_data::RamData;
use crate::b::result_error_chain::ResultErrorChain;
use crate::c::task_result::TaskResult;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::result_error_chain::ResultErrorChain::EmbeddingSplit;
use crate::c::task_result::TaskResult::Embeddings;
use crate::d::ram_data::RamData::Floats;
use crate::i::impl_collector_chain_collect::a::collected_result::CollectedResult::Task;

impl CollectorChain {
    pub(crate) fn collect_embeddings(&self, data: RamData) -> Result<CollectedResult, ResultErrorChain> {
        let values = match data {
            Floats(values) => values,
            other => return Err(self.mismatch(&other)),
        };
        let texts = self.texts;
        if texts == 0 || values.len() % texts != 0 {
            return Err(EmbeddingSplit {
                values: values.len(),
                texts,
            });
        }
        let dim = values.len() / texts;
        let vectors = (0..texts)
            .map(|i| values[i * dim..(i + 1) * dim].to_vec())
            .collect();
        Ok(Task(Embeddings(vectors)))
    }
}
