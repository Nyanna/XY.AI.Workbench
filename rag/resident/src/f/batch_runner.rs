use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
/// Executes a batch on a lane. The runner finishes or fails every task itself.
pub(crate) trait BatchRunner<P>: Send + Sync + 'static {
    fn activate(&self) -> Result<(), String> {
        Ok(())
    }
    /// CPU: runs synchronously and returns `Finished`. GPU: launches on the lane's stream
    /// and returns `Pending`.
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<P>) -> Launch;
    /// GPU only, after the lane's event completed. `result` is the event outcome.
    fn collect(
        &self,
        lane: &mut Lane,
        batch: ExecBatch<P>,
        result: Result<(), EventError>,
    );
    /// Releases batch-owned resources after device synchronization without publishing results.
    fn discard(&self, _batch: &mut ExecBatch<P>) {}
}
