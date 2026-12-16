use crate::b::result_error_chain::ResultErrorChain::EmbeddingSplit;
use crate::b::result_error_chain::ResultErrorChain::KindMismatch;
use crate::b::result_error_chain::ResultErrorChain::MissingResult;
use crate::b::result_error_chain::ResultErrorChain::NotMaterialized;
use crate::b::result_error_chain::ResultErrorChain::Report;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::data_shape::DataShape;
use crate::a::report_error::ReportError;
use crate::b::result_error_chain::ResultErrorChain;
use std::fmt;

impl Display for ResultErrorChain {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            MissingResult => write!(f, "no result available"),
            NotMaterialized => write!(f, "result is still on the device"),
            KindMismatch { task_kind, found } => {
                write!(f, "{task_kind} task cannot convert {found:?} data")
            }
            EmbeddingSplit { values, texts } => {
                write!(f, "cannot split {values} values into {texts} embeddings")
            }
            Report(e) => write!(f, "report failed: {e:?}"),
        }
    }
}
