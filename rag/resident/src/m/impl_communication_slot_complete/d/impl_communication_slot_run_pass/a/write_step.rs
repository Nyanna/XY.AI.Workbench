use crate::a::readback_error::ReadbackError;

pub(crate) enum WriteStep {
    Applied(usize),
    Skipped,
    Failed(usize),
    Unmapped,
    Readback(ReadbackError),
}
