use crate::h::manifest_inner::ManifestInner;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct Manifest {
    pub(crate) inner: Arc<ManifestInner>,
}
