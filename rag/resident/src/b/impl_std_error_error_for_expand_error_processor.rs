use crate::a::expand_error_processor::ExpandErrorProcessor;
use std::option::Option::Some;
use std::option::Option;

impl<PE: std::error::Error + 'static> std::error::Error for ExpandErrorProcessor<PE> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ExpandErrorProcessor::Planner(e) => Some(e),
        }
    }
}
