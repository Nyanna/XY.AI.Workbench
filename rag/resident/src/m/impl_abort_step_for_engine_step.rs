use crate::a::abort_step::AbortStep;
use crate::l::engine_step::EngineStep;

impl<D, E> AbortStep for EngineStep<D, E> {
    fn abort_step(&mut self) -> bool {
        self.step.abort()
    }
}
