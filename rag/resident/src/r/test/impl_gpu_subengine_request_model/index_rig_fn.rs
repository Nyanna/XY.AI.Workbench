use crate::e::gpu_config::GpuConfig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig::IndexRig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::config_fixture::configFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::index_rig_with::index_rig_with;

pub(crate) fn index_rig() -> IndexRig {
    index_rig_with(configFixture())
}
