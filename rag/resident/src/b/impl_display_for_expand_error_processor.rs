use crate::a::expand_error_processor::ExpandErrorProcessor;
use crate::a::expand_error_processor::ExpandErrorProcessor::Planner;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl<PE: Display> Display for ExpandErrorProcessor<PE> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Planner(e) => write!(f, "planner error: {e}"),
        }
    }
}
