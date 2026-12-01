use crate::g::kernel_register::KernelRegister;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

pub(crate) struct FactoryLoader {
    pub(crate) factory: Arc<dyn Fn() -> Result<KernelRegister, String> + Send + Sync>,
}
