use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::h::impl_kernel_register_request::a::impl_kernel_register_target_arch::a::arch_level_for::arch_level_for;

#[test]
fn arch_mapping() {
    let cases = [
        ((6, 1), ArchLevel::Sm61),
        ((7, 0), ArchLevel::Sm70),
        ((7, 5), ArchLevel::Sm75),
        ((8, 0), ArchLevel::Sm80),
        ((8, 6), ArchLevel::Sm86),
        ((8, 9), ArchLevel::Sm89),
        ((9, 0), ArchLevel::Sm75),
        ((6, 0), ArchLevel::Sm75),
        ((7, 2), ArchLevel::Sm75),
    ];
    for ((ma, mi), lvl) in cases {
        assert_eq!(arch_level_for(ComputeCapability::new(ma, mi)), lvl);
    }
    assert_eq!(ArchLevel::Sm61.jit_arch(), "sm_61");
    assert_eq!(ArchLevel::Sm89.jit_arch(), "sm_89");
    assert_eq!(ArchLevel::Sm86.capability(), ComputeCapability::new(8, 6));
}
