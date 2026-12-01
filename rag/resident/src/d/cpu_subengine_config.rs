use crate::c::capability_set::CapabilitySet;
use crate::a::cpu_topology::CpuTopology;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::option::Option;
use std::string::String;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) struct CpuSubengineConfig {
    pub(crate) name: String,
    pub(crate) topology: CpuTopology,
    pub(crate) lifecycle: LifecycleConfig,
    pub(crate) extra_capabilities: CapabilitySet,
    pub(crate) shared_capabilities: Option<CapabilitySet>,
    pub(crate) offers: Vec<ResourceKind>,
    pub(crate) calibration_threads: usize,
}
