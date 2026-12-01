use crate::l::late_sink::LateSink;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) struct EngineValues {
    pub(crate) late: LateSink<TaskSpec, String>,
}
