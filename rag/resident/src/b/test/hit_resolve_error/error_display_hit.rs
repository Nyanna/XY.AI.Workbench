use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::a::slot_kernel::SlotKernel;
use std::string::ToString;
use crate::b::hit_resolve_error::HitResolveError::MissingMapping;

#[test]
fn error_displayHit() {
    assert_eq!(HitResolveError::SlotOutOfRange.to_string(), "slot out of range");
    assert_eq!(HitResolveError::StaleGeneration.to_string(), "stale generation");
    let text = MissingMapping {
        generation: Generation(31),
        slot: SlotKernel(17),
    }
        .to_string();
    assert!(text.contains("missing mapping"));
    assert!(text.contains("31"));
    assert!(text.contains("17"));
}
