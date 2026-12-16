use crate::a::kernel_error::KernelError::Unavailable;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::c::kernel_state::KernelState;
use crate::a::lock::lock;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl CpuKernelRegister {
    pub(crate) fn register(
        &self,
        name: &str,
        dtype: DTypeD,
        kernel: Arc<dyn CpuScoreKernel>,
    ) -> Result<(), KernelError> {
        let mut st = lock(&self.state);
        let key = (name.to_string(), dtype);
        if st.defined.contains_key(&key) {
            return Err(
                Unavailable(
                    format!("kernel '{name}' for {dtype:?} is already registered"),
                ),
            );
        }
        st.defined.insert(key, kernel);
        Ok(())
    }
}
