use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::a::device_kind::DeviceKind::Gpu;
use crate::f::gpu_error::GpuError::Backend;
use crate::f::gpu_error::GpuError::Budget as GpuErrorBudget;
use crate::f::gpu_error::GpuError::InvalidConfig;
use crate::c::access_region::AccessRegion;
use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::f::gpu_error::GpuError;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use crate::e::fit_check::fit_check;
use std::clone::Clone;
use std::collections::HashMap;
use std::ops::Deref;
use std::ops::Fn;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl VramManager {
    pub(crate) fn reserve_all(&self) -> Result<ReservedVram, GpuError> {
        let query = self.backend.memory_query(self.ordinal);
        let budget = Budget::from_query(
                &*query,
                self.capacities.generation_reserve(self.generations),
            )
            .map_err(GpuErrorBudget)?;
        fit_check(&self.capacities, budget.free, self.headroom)
            .map_err(GpuErrorBudget)?;
        let set = Arc::new(ArenaSet::new(self.capacities));
        let mut regions = HashMap::with_capacity(ArenaKind::ALL.len());
        for kind in ArenaKind::ALL {
            let arena = set.ensure(kind, &budget).map_err(GpuErrorBudget)?;
            let region = self
                .backend
                .reserve_arena(self.ordinal, arena)
                .map_err(Backend)?;
            regions.insert(kind, region);
        }
        let arena_of = |kind: ArenaKind| {
            set.get(kind)
                .ok_or_else(|| Backend(format!("arena {kind:?} is missing")))
        };
        let weights = arena_of(Weights)?;
        let segments = arena_of(IndexSegments)?;
        let workspace = arena_of(Workspace)?;
        let bookkeeping = Arc::new(Bookkeeping::new(Arc::clone(&set)));
        let allocators = AllocatorSet::new(
                Arc::clone(&bookkeeping),
                &[
                    (weights, Gpu),
                    (segments, Gpu),
                    (workspace, Gpu),
                ],
            )
            .map_err(|e| InvalidConfig(e.to_string()))?;
        Ok(ReservedVram {
            regions,
            bookkeeping,
            allocators: Arc::new(allocators),
            weights,
        })
    }
}
