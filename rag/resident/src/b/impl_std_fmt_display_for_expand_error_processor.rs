use crate::a::expand_error_processor::ExpandErrorProcessor;

impl<PE: std::fmt::Display> std::fmt::Display for ExpandErrorProcessor<PE> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExpandErrorProcessor::Planner(e) => write!(f, "planner error: {e}"),
        }
    }
}
