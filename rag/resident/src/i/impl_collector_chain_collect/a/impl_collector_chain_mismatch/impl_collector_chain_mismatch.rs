use crate::f::chain_kind::ChainKind;
use crate::h::collector_chain::CollectorChain;
use crate::a::data_shape::DataShape;
use crate::d::ram_data::RamData;
use crate::b::result_error_chain::ResultErrorChain;
use crate::b::result_error_chain::ResultErrorChain::KindMismatch;

impl CollectorChain {
    pub(crate) fn mismatch(&self, data: &RamData) -> ResultErrorChain {
        KindMismatch {
            task_kind: self.kind.name(),
            found: data.shape(),
        }
    }
}
