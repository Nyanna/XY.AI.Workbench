use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::a::payload_ref::PayloadRef;
use crate::a::save_outcome::SaveOutcome;
use crate::a::save_outcome::SaveOutcome::{Unchanged, Written};
use crate::a::stamp::Stamp;
use crate::b::index_error::IndexError;
use crate::b::index_error::IndexError::Backend;
use crate::b::payload_index::PayloadIndex;
use crate::b::stamp_signal::StampSignal;
use crate::c::stamp_observer::StampObserver;
use crate::d::index::Index;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub(crate) struct FileIndexView {
    id: IndexId,
    children: Vec<Box<dyn Index>>,
    dtype: DTypeD,
    state: Mutex<ViewStamps>,
    signal: Arc<StampSignal>,
}

struct ViewStamps {
    offsets: Vec<u64>,
    mapped: BTreeMap<(usize, Stamp), Stamp>,
    watermark: u64,
}

impl FileIndexView {
    pub(crate) fn named(id: IndexId, children: Vec<Box<dyn Index>>) -> Result<Self, IndexError> {
        let mut view = Self::new(children)?;
        view.id = id;
        Ok(view)
    }

    /// Children are private to the view; all mutations go through its Index contract.
    pub(crate) fn new(children: Vec<Box<dyn Index>>) -> Result<Self, IndexError> {
        if !children.is_empty() && u32::try_from(children.len() - 1).is_err() {
            return Err(Backend("too many file indexes in one view".into()));
        }
        let dtype = children.first().map(|index| index.dtype()).unwrap_or(DTypeD::F16);
        let mut offsets = Vec::with_capacity(children.len());
        let mut watermark = 0u64;
        for child in &children {
            if child.dtype() != dtype { return Err(Backend("incompatible file index dtypes".into())); }
            let mut maximum = child.subscribe().seen.0;
            let mut previous = None;
            for (id, stamp) in child.stamps() {
                if id.0 == 0 || u32::try_from(id.0).is_err() || stamp.0 == 0 || previous.is_some_and(|last| last >= id) {
                    return Err(Backend("invalid file index IDs or stamps".into()));
                }
                previous = Some(id);
                maximum = maximum.max(stamp.0);
            }
            offsets.push(watermark);
            watermark = watermark.checked_add(maximum).ok_or_else(|| Backend("view stamp space exhausted".into()))?;
        }
        Ok(Self {
            id: IndexId("view".to_owned()), children, dtype,
            state: Mutex::new(ViewStamps { offsets, mapped: BTreeMap::new(), watermark }),
            signal: StampSignal::new(Stamp(watermark)),
        })
    }

    pub(crate) fn split(&self, id: EntryId) -> Option<(usize, EntryId)> {
        let ordinal = usize::try_from(id.0 >> 32).ok()?;
        let local = EntryId(id.0 & u64::from(u32::MAX));
        (ordinal < self.children.len() && local.0 != 0).then_some((ordinal, local))
    }

    fn mapped(state: &ViewStamps, ordinal: usize, stamp: Stamp) -> Stamp {
        state.mapped.get(&(ordinal, stamp)).copied().unwrap_or_else(|| Stamp(state.offsets[ordinal] + stamp.0))
    }

    fn publish(&self, state: &mut ViewStamps, ordinal: usize, local: Stamp, next: u64) -> Stamp {
        let stamp = Stamp(next);
        state.watermark = next;
        state.mapped.insert((ordinal, local), stamp);
        self.signal.publish(stamp);
        stamp
    }
}

impl Index for FileIndexView {
    fn id(&self) -> IndexId { self.id.clone() }
    fn dtype(&self) -> DTypeD { self.dtype }
    fn access_methods(&self) -> &[AccessMethod] { &[] }
    fn read(&self, id: EntryId) -> PayloadIndex {
        let _guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.split(id).map(|(ordinal, local)| self.children[ordinal].read(local)).unwrap_or_default()
    }
    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (ordinal, local) = self.split(id)?;
        self.children[ordinal].stamp(local).map(|stamp| Self::mapped(&state, ordinal, stamp))
    }
    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.children.iter().enumerate().flat_map(|(ordinal, child)| {
            child.stamps().into_iter().map(|(local, stamp)| {
                let id = EntryId(((ordinal as u64) << 32) | local.0);
                (id, Self::mapped(&state, ordinal, stamp))
            }).collect::<Vec<_>>()
        }).collect()
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (ordinal, local) = self.split(id).ok_or_else(|| Backend("invalid view entry ID".into()))?;
        let next = state.watermark.checked_add(1).ok_or_else(|| Backend("view stamp space exhausted".into()))?;
        let stamp = self.children[ordinal].write(local, payload)?;
        Ok(self.publish(&mut state, ordinal, stamp, next))
    }
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (ordinal, local) = self.split(id).ok_or_else(|| Backend("invalid view entry ID".into()))?;
        if self.children[ordinal].stamp(local).is_none() { return Ok(None); }
        let next = state.watermark.checked_add(1).ok_or_else(|| Backend("view stamp space exhausted".into()))?;
        let stamp = self.children[ordinal].delete(local)?;
        Ok(stamp.map(|stamp| self.publish(&mut state, ordinal, stamp, next)))
    }
    fn subscribe(&self) -> StampObserver {
        let _guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.signal.observer()
    }
    fn save(&self) -> Result<SaveOutcome, IndexError> {
        let _guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut rows = 0u64;
        let mut row_groups = 0usize;
        let mut changed = false;
        let mut first_error = None;
        for child in &self.children {
            match child.save() {
                Ok(Unchanged) => (),
                Ok(Written { rows: count, row_groups: groups }) => {
                    changed = true;
                    match (rows.checked_add(count), row_groups.checked_add(groups)) {
                        (Some(count), Some(groups)) => { rows = count; row_groups = groups; }
                        _ => { first_error.get_or_insert_with(|| Backend("save counters overflowed".into())); }
                    }
                }
                Err(error) => { first_error.get_or_insert(error); }
            }
        }
        if let Some(error) = first_error { return Err(error); }
        Ok(if changed { Written { rows, row_groups } } else { Unchanged })
    }
}

#[cfg(test)]
#[path = "test/file_index_view.rs"]
mod tests;
