use crate::a::memory_class::MemoryClass::Ram;
use crate::a::memory_class::MemoryClass::Vram;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::a::memory_class::MemoryClass;
use std::time::Duration;

impl LifecycleConfig {
    pub(crate) fn ttl(&self, class: MemoryClass) -> Duration {
        match class {
            Ram => self.ram_ttl,
            Vram => self.vram_ttl,
        }
    }
}
