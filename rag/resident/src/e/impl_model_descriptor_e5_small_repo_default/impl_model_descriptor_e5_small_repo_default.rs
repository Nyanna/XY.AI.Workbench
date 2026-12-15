use crate::a::d_type_d::DTypeD;
use crate::e::impl_model_descriptor_e5_small_repo_default::a::e5_small_repo_dir::E5_SMALL_REPO_DIR;
use crate::c::model_descriptor::ModelDescriptor;
use std::path::Path;

impl ModelDescriptor {
    pub(crate) fn e5_small_repo_default(storage_dtype: DTypeD) -> ModelDescriptor {
        Self::e5_small_default(Path::new(E5_SMALL_REPO_DIR), storage_dtype)
    }
}

#[cfg(test)]
#[path = "test/impl_model_descriptor_e5_small_repo_default.rs"]
mod tests;
