use crate::a::job_background::JobBackground;
use std::collections::VecDeque;

pub(crate) struct QueueState {
    pub(crate) jobs: VecDeque<JobBackground>,
    pub(crate) closed: bool,
}
