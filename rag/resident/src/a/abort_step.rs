pub(crate) trait AbortStep {
    fn abort_step(&mut self) -> bool;
}
