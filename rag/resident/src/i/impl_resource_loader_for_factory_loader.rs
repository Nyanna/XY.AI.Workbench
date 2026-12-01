use crate::h::factory_loader::FactoryLoader;
use crate::g::kernel_register::KernelRegister;
use crate::a::resource_loader::ResourceLoader;
use std::ops::Fn;
use std::result::Result;
use std::string::String;

impl ResourceLoader<KernelRegister> for FactoryLoader {
    fn load(&self) -> Result<KernelRegister, String> {
        (self.factory)()
    }
}
