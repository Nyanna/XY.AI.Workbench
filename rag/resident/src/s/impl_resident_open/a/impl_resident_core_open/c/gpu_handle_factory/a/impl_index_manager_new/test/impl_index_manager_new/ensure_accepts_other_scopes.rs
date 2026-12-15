use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::a::raw_entry_id::RawEntryId;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use crate::d::scope::Scope::Range;

#[test]
fn ensure_accepts_other_scopes() {
    let (_, controller) = registered(&["a"]);
    let scope = Range {
        start: 1 as RawEntryId,
        end: 3 as RawEntryId,
    };
    controller.ensure(&idResidency("a"), &scope).unwrap();
}
