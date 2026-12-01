use crate::f::file_lazy_index::FileLazyIndex;
use crate::d::index::Index;
use crate::e::lazy_index::LazyIndex;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl LazyIndex for FileLazyIndex {
    fn get(&self) -> Result<Arc<dyn Index>, String> {
        if let Some(index) = self.slot.get() {
            return Ok(Arc::clone(index));
        }
        let opened = self.build()?;
        let _ = self.slot.set(opened);
        self.slot
            .get()
            .cloned()
            .ok_or_else(|| "index slot is empty after opening".to_string())
    }
}
