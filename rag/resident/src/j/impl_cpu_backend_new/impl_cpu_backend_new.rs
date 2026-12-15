use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::b::arena_buf::ArenaBuf;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::i::cpu_backend::CpuBackend;
use crate::a::device_kind::DeviceKind;
use crate::h::inner_cpu::InnerCpu;
use crate::a::raw_buf::RawBuf;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::convert::TryFrom;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;
use crate::b::backend_error_memory::BackendErrorMemory::OutOfMemory;

impl CpuBackend {
    /// Creates one zeroed RAM block per arena except `Staging`. Arenas with capacity 0 are empty.
    pub(crate) fn new(
        caps: ArenaCapacities,
        generations: u32,
    ) -> Result<CpuBackend, BackendErrorMemory> {
        let arenas = Arc::new(ArenaSet::new(caps));
        let unrestricted = Budget {
            free: u64::MAX,
            total: u64::MAX,
            generation_reserve: 0,
        };
        let mut buffers = HashMap::new();
        let mut specs = Vec::new();
        for kind in ArenaKind::ALL {
            if kind == Staging {
                continue;
            }
            let arena = arenas
                .ensure(kind, &unrestricted)
                .map_err(|_| AllocationFailed)?;
            let exhausted = OutOfMemory {
                arena: kind,
                requested: arena.capacity,
                free: 0,
            };
            let len = usize::try_from(arena.capacity).map_err(|_| exhausted.clone())?;
            let raw = RawBuf::zeroed(len).ok_or(exhausted)?;
            buffers
                .insert(
                    kind,
                    ArenaBuf {
                        capacity: arena.capacity,
                        data: Mutex::new(raw),
                    },
                );
            specs.push((arena, CpuKind));
        }
        let bookkeeping = Arc::new(Bookkeeping::new(Arc::clone(&arenas)));
        let allocators = AllocatorSet::new(Arc::clone(&bookkeeping), &specs)
            .map_err(|_| AllocationFailed)?;
        Ok(CpuBackend {
            inner: Arc::new(InnerCpu {
                bookkeeping,
                allocators,
                buffers,
                generation_reserve: caps.generation_reserve(generations),
            }),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_backend_new.rs"]
mod tests;
