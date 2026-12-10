use crate::c::capability_set::CapabilitySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::config_cpu::configCpu;
use std::time::Duration;

#[test]
fn config_defaults() {
    let cfg = configCpu();
    assert_eq!(cfg.name, "cpu0");
    assert_eq!(cfg.lifecycle.ram_ttl(), Duration::from_secs(30));
    assert_eq!(cfg.lifecycle.vram_ttl(), Duration::from_secs(300));
    assert_eq!(cfg.lifecycle.backoff(), Duration::from_secs(5));
    assert!(cfg.extra_capabilities.is_empty());
    assert!(cfg.shared_capabilities.is_none());
    assert_eq!(
        cfg.offers, vec![ResourceKind::Tokenizer, ResourceKind::Normalizer,
        ResourceKind::Encoder, ResourceKind::Scorer, ResourceKind::Index,]
    );
    assert_eq!(cfg.calibration_threads, 1);
}
