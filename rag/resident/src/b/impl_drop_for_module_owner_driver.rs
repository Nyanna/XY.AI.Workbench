use crate::a::module_owner_driver::ModuleOwnerDriver;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;
use cudarc::driver::result::module::unload;

impl Drop for ModuleOwnerDriver {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { unload(self.raw) };
        }
    }
}
