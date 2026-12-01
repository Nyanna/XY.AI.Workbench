#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
use std::sync::Arc;

pub(crate) struct ReleaseOnDrop(pub(crate) Arc<Probe>);
