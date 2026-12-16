use crate::c::cpu_error::CpuError;
use crate::b::lifecycle_error::LifecycleError;
use crate::c::cpu_error::CpuError::Load;
use crate::b::lifecycle_error::LifecycleError::Failed;

pub(crate) fn load_errorCpu(error: LifecycleError) -> CpuError {
    match error {
        Failed(message) => Load(message),
        other => Load(format!("{other:?}")),
    }
}
