use crate::a::kernel_error::KernelError::UnknownKernel;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_handle::KernelHandle;
use crate::c::kernel_state::KernelState;
use crate::b::live_kernel::LiveKernel;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::time::Instant;

impl CpuKernelRegister {
    pub(crate) fn request_at(
        &self,
        name: &str,
        dtype: DTypeD,
        now: Instant,
    ) -> Result<Arc<dyn CpuScoreKernel>, KernelError> {
        let mut st = lock(&self.state);
        let key = (name.to_string(), dtype);
        if let Some(live) = st.live.get_mut(&key) {
            live.last_used = now;
            return Ok(Arc::clone(&live.handle));
        }
        let Some(defined) = st.defined.get(&key).cloned() else {
            return Err(UnknownKernel(format!("{name} ({dtype:?})")));
        };
        let handle: Arc<dyn CpuScoreKernel> = Arc::new(KernelHandle(defined));
        st.live
            .insert(
                key,
                LiveKernel {
                    handle: Arc::clone(&handle),
                    last_used: now,
                },
            );
        Ok(handle)
    }
}
