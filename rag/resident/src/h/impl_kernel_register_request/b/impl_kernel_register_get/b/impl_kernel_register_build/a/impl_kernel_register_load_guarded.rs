use crate::b::code_image::CodeImage;
use crate::a::kernel_function::KernelFunction;
use crate::g::kernel_register::KernelRegister;
use crate::a::load_failure::LoadFailure;
use crate::c::module_loader::ModuleLoader;
use crate::a::panic_payload_text::panic_payload_text;
use crate::a::load_failure::LoadFailure::Other;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;

impl KernelRegister {
    pub(crate) fn load_guarded(
        &self,
        image: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        catch_unwind(AssertUnwindSafe(|| self.loader.load(image, symbol)))
            .unwrap_or_else(|p| {
                Err(
                    Other(
                        format!(
                            "loader panicked: {}", panic_payload_text(&* p)
                            .unwrap_or("panic with non-text payload")
                        ),
                    ),
                )
            })
    }
}
