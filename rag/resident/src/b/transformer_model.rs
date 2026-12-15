use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use candle_core::Device;
use candle_transformers::models::bert::BertModel;
use candle_transformers::models::bert::Config;

/// Loaded BERT model. Immutable after `load`.
pub(crate) struct TransformerModel {
    pub(crate) model: BertModel,
    pub(crate) device: Device,
    pub(crate) config: Config,
    pub(crate) handle: DeviceHandle,
    pub(crate) dtype: DTypeD,
    pub(crate) hidden: usize,
    pub(crate) max_seq_len: usize,
}

#[cfg(test)]
#[path = "test/transformer_model.rs"]
mod tests;
