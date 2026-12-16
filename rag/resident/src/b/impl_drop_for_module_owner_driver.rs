use crate::a::module_owner_driver::ModuleOwnerDriver;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for ModuleOwnerDriver {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::module::unload(self.raw) };
        }
    }
}
