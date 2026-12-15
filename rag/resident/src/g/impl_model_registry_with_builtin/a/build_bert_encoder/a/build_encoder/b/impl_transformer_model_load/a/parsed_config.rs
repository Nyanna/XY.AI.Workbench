use candle_transformers::models::bert::Config;
use std::string::String;

pub(crate) struct ParsedConfig {
    pub(crate) config: Config,
    pub(crate) model_type: String,
    pub(crate) position_embedding_type: String,
}
