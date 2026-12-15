use crate::a::d_type_d::DTypeD;
use crate::e::impl_model_descriptor_e5_small_repo_default::a::e5_small_repo_dir::E5_SMALL_REPO_DIR;
use crate::c::model_descriptor::ModelDescriptor;
use std::path::Path;

#[test]
fn repo_default_matches_dir_default() {
    assert_eq!(
        ModelDescriptor::e5_small_repo_default(DTypeD::F32),
        ModelDescriptor::e5_small_default(Path::new(E5_SMALL_REPO_DIR), DTypeD::F32)
    );
}
