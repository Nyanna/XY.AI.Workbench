use crate::g::flight_load::FlightLoad;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use std::result::Result;

impl<V, E> FlightLoad<V, E> {
    pub(crate) async fn wait(&self) -> Result<&V, TaskError<&E>> {
        self.task.wait().await
    }
}
