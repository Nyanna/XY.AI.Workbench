use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use std::result::Result::Err;
use std::result::Result;
use crate::b::subengine_error::SubengineError::NoPath;

impl SubengineCore {
    /// Asks the sub-engine's own policy; nobody else chooses a path.
    pub(crate) fn select_path(
        &self,
        req: &ResourceRequirements,
    ) -> Result<ComputePath, SubengineError> {
        let no_path = NoPath {
            kind: req.kind(),
        };
        if !req.environment().accepts(self.cfg.device.kind()) {
            return Err(no_path);
        }
        self.policy
            .select(req, &self.cfg.own_capabilities, self.cfg.device)
            .ok_or(no_path)
    }
}
