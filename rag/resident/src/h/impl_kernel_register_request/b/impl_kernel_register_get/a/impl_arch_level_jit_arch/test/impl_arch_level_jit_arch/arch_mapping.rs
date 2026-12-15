use crate::a::arch_level::ArchLevel;
use crate::a::compute_capability::ComputeCapability;
use crate::h::impl_kernel_register_request::a::impl_kernel_register_target_arch::a::arch_level_for::arch_level_for;
use crate::a::arch_level::ArchLevel::Sm61;
use crate::a::arch_level::ArchLevel::Sm70;
use crate::a::arch_level::ArchLevel::Sm75;
use crate::a::arch_level::ArchLevel::Sm80;
use crate::a::arch_level::ArchLevel::Sm86;
use crate::a::arch_level::ArchLevel::Sm89;

#[test]
fn arch_mapping() {
    let cases = [
        ((6, 1), Sm61),
        ((7, 0), Sm70),
        ((7, 5), Sm75),
        ((8, 0), Sm80),
        ((8, 6), Sm86),
        ((8, 9), Sm89),
        ((9, 0), Sm75),
        ((6, 0), Sm75),
        ((7, 2), Sm75),
    ];
    for ((ma, mi), lvl) in cases {
        assert_eq!(arch_level_for(ComputeCapability::new(ma, mi)), lvl);
    }
    assert_eq!(ArchLevel::Sm61.jit_arch(), "sm_61");
    assert_eq!(ArchLevel::Sm89.jit_arch(), "sm_89");
    assert_eq!(ArchLevel::Sm86.capability(), ComputeCapability::new(8, 6));
}
