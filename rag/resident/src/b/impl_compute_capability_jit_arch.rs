use crate::a::compute_capability::ComputeCapability;
use std::string::String;

impl ComputeCapability {
    /// JIT target string, e.g. (7,5) -> "sm_75".
    pub(crate) fn jit_arch(&self) -> String {
        format!("sm_{}{}", self.major, self.minor)
    }
}
