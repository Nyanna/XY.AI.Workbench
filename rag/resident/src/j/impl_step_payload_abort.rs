use crate::i::step_payload::StepPayload;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    pub(crate) fn abort(&mut self) -> bool {
        self.context.cancel();
        self.rest.clear();
        let aborted = self.node.task().abort();
        self.context.complete_operation();
        aborted
    }
}
