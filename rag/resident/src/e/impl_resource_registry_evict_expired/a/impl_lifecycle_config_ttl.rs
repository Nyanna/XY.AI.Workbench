use crate::a::lifecycle_config::LifecycleConfig;
use crate::a::memory_class::MemoryClass;
use std::time::Duration;

impl LifecycleConfig {
    pub(crate) fn ttl(&self, class: MemoryClass) -> Duration {
        match class {
            MemoryClass::Ram => self.ram_ttl,
            MemoryClass::Vram => self.vram_ttl,
        }
    }
}
