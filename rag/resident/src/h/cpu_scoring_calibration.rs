use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::profile_selector::ProfileSelector;
use crate::g::resource_calibration::ResourceCalibration;
use std::sync::Arc;

pub(crate) struct CpuScoringCalibration {
    pub(crate) state: ResourceCalibration,
    pub(crate) kernels: Arc<CpuKernelRegister>,
    pub(crate) model: Arc<ModelDescriptor>,
    pub(crate) selector: ProfileSelector,
}
