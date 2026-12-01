use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::resource_key_type::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use std::iter::Extend;
use std::time::Instant;
use std::vec::Vec;

impl CpuSubengine {
    /// End-of-iteration eviction of encoders, tokenizers and kernels; also marks idle ranges cold.
    pub(crate) fn evict_expired(&self, now: Instant) -> Vec<ResourceKey> {
        let mut evicted = self.encoders.evict_expired(now);
        evicted.extend(self.tokenizers.evict_expired(now));
        evicted.extend(self.kernels.evict_expired(now, self.ram_ttl));
        self.manager.mark_idle_cold(now);
        evicted
    }
}
