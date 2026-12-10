use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::g::index_store::IndexStore;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::save_outcome::SaveOutcome;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::c::resident_engine_error::resident_engine_error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ResidentCore {
    /// Stops the engine, then saves every index. Saving comes last because only a stopped engine
    /// guarantees that no index write is still in flight, so the saved files are final.
    pub(crate) fn shutdown(self) -> Result<(), ResidentError> {
        let mut first: Option<ResidentError> = self
            .engine
            .shutdown()
            .map(|_| ())
            .err()
            .map(resident_engine_error);
        self.plans.sweep();
        for store in &self.indexes {
            if let Err(e) = store.save() {
                first.get_or_insert(e);
            }
        }
        match first {
            None => Ok(()),
            Some(e) => Err(e),
        }
    }
}
