use crate::a::d_type::DTypeD;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::d::index::Index;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::l::inner_state::InnerState;
use crate::e::load_request::LoadRequest;
use crate::c::loaded_entry::LoadedEntry;
use crate::b::payload_index::PayloadIndex;
use crate::b::placed::Placed;
use crate::c::placement::Placement;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::load_aggregated;
use crate::a::lock::lock;
use log::info;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Instant;
use std::vec::Vec;
use crate::c::placement::Placement::AlreadyPresent;
use crate::d::scope::Scope::Set;
use crate::e::gpu_manager_error::GpuManagerError::Arena;
use crate::e::gpu_manager_error::GpuManagerError::DTypeMismatch;
use crate::e::gpu_manager_error::GpuManagerError::Resolve;
use std::sync::Arc;

impl GpuManager {
    /// Places the missing members of `set` into slots. Placed segments are reported to the
    /// `LoadedQueue`; publishing them is up to the coordinator.
    pub(crate) fn ensure(&self, set: &EntrySet) -> Result<EnsureReport, GpuManagerError> {
        let inner = &*self.inner;
        let index = inner.index()?;
        if index.dtype() != inner.cfg.dtype {
            return Err(DTypeMismatch {
                index: index.dtype(),
                configured: inner.cfg.dtype,
            });
        }
        let (present, missing) = inner.classify(set.entry_ids());
        let mut report = EnsureReport {
            already_resident: present,
            ..EnsureReport::default()
        };
        let loaded = if missing.is_empty() {
            Vec::new()
        } else {
            let request = LoadRequest {
                index: (),
                scope: Set(EntrySet::from_entry_ids(missing.iter().copied())),
            };
            let source = Arc::clone(&index);
            let lookup = move |_: &()| Some(Arc::clone(&source));
            let mut loads = load_aggregated(
                vec![request],
                &inner.resolver,
                &lookup,
                inner.cell_selector.as_deref(),
            );
            match loads.pop() {
                Some(load) => load.result.map_err(Resolve)?,
                None => Vec::new(),
            }
        };
        let mut exhausted = None;
        {
            let _place = lock(&inner.place_lock);
            for (id, entry) in loaded {
                let Some(entry) = entry else {
                    report.absent_in_index.push(id);
                    continue;
                };
                let vector: &[u8] = &entry.payload.vector;
                let tokens = match inner.validate_vector(vector.len()) {
                    Ok(tokens) => tokens,
                    Err(e) => {
                        report.failed.push((id, e));
                        continue;
                    }
                };
                match inner.place(id, vector, tokens, entry.stamp, true) {
                    Ok(Placement::Placed(placed)) => {
                        report.loaded.push(id);
                        report.bytes_moved += placed.bytes;
                    }
                    Ok(AlreadyPresent) => report.already_resident.push(id),
                    Err(e @ Arena(_)) => {
                        exhausted = Some(e);
                        break;
                    }
                    Err(e) => report.failed.push((id, e)),
                }
            }
            report.segments_created = inner.report_unpublished();
        }
        report.already_resident.sort();
        report.already_resident.dedup();
        self.touch_published(Instant::now());
        info!(
            "gpu_manager ensure: requested={} loaded={} bytes_moved={} segments_created={}",
            set.len(), report.loaded.len(), report.bytes_moved, report.segments_created
        );
        match exhausted {
            Some(e) => Err(e),
            None => Ok(report),
        }
    }
}
