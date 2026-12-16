use crate::a::expand_error_processor::ExpandErrorProcessor::Planner;
use std::error::Error;
use crate::a::expand_error_processor::ExpandErrorProcessor;
use std::option::Option::Some;
use std::option::Option;

impl<PE: Error + 'static> Error for ExpandErrorProcessor<PE> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Planner(e) => Some(e),
        }
    }
}
