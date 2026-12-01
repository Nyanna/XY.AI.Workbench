#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::k::gpu_services::GpuServices;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::queued::queued;

#[test]
fn applying_does_not_change_the_manifest_generation() {
    let f = FixtureFixture::new();
    queued(&f, 3);
    let before = f.services.manifests().current().generation();
    f.apply();
    assert_eq!(f.services.manifests().current().generation(), before);
}
