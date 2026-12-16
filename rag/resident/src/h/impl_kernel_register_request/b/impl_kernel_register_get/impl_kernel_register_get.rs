use crate::a::arch_level::ArchLevel;
use crate::a::code_kind::CodeKind;
use crate::a::compute_capability::ComputeCapability;
use crate::a::d_type_d::DTypeD;
use crate::e::flight_kernel::FlightKernel;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::b::kernel_key::KernelKey;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::f::slot_kernel_register::SlotKernelRegister;
use crate::a::variant::Variant;
use crate::h::impl_kernel_register_request::b::impl_kernel_register_get::a::dtype_name::dtype_name;
use crate::a::lock::lock;
use log::info;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::time::Instant;

impl KernelRegister {
    pub(crate) fn get(&self, key: &KernelKey) -> Result<Kernel, KernelError> {
        let src = lock(&self.sources).get(key.name.as_str()).cloned();
        let Some(src) = src else {
            return self.library_kernel(&key.name);
        };
        if key.dtype == DTypeD::BF16 || !src.dtypes.contains(&key.dtype) {
            return Err(
                KernelError::Unavailable(
                    format!(
                        "kernel '{}' does not support dtype {}", key.name, dtype_name(key
                        .dtype)
                    ),
                ),
            );
        }
        if self.capability.is_none() {
            return Err(
                KernelError::Unavailable("no compute capability available".to_string()),
            );
        }
        let role = {
            let mut slots = lock(&self.slots);
            match slots.get(key) {
                Some(SlotKernelRegister::Ready(k)) => return Ok(Kernel::Gpu(k.clone())),
                Some(SlotKernelRegister::Pending(f)) => RoleKernel::Wait(f.clone()),
                None => {
                    let f = Arc::new(FlightKernel::new());
                    slots.insert(key.clone(), SlotKernelRegister::Pending(f.clone()));
                    RoleKernel::Lead(f)
                }
            }
        };
        match role {
            RoleKernel::Wait(f) => f.wait().map(Kernel::Gpu),
            RoleKernel::Lead(f) => {
                let started = Instant::now();
                let result = self.build(key, &src);
                {
                    let mut slots = lock(&self.slots);
                    match &result {
                        Ok(k) => {
                            slots.insert(key.clone(), SlotKernelRegister::Ready(k.clone()));
                        }
                        Err(_) => {
                            slots.remove(key);
                        }
                    }
                }
                if let Ok(k) = &result {
                    info!(
                        "kernel '{}' dtype={} arch={} variant={:?} ready ({:?}) in {} ms",
                        key.name, dtype_name(key.dtype), key.arch.jit_arch(), key
                        .variant, k.image_kind, started.elapsed().as_millis()
                    );
                }
                f.complete(result.clone());
                result.map(Kernel::Gpu)
            }
        }
    }
}

pub(crate) enum RoleKernel {
    Lead(Arc<FlightKernel>),
    Wait(Arc<FlightKernel>),
}
