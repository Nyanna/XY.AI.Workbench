use crate::a::data_shape::DataShape;
use crate::a::report_error::ReportError;
use crate::b::result_error_chain::ResultErrorChain;
use std::fmt;

impl fmt::Display for ResultErrorChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResultErrorChain::MissingResult => write!(f, "no result available"),
            ResultErrorChain::NotMaterialized => write!(f, "result is still on the device"),
            ResultErrorChain::KindMismatch { task_kind, found } => {
                write!(f, "{task_kind} task cannot convert {found:?} data")
            }
            ResultErrorChain::EmbeddingSplit { values, texts } => {
                write!(f, "cannot split {values} values into {texts} embeddings")
            }
            ResultErrorChain::Report(e) => write!(f, "report failed: {e:?}"),
        }
    }
}
