use super::FileIndexView;
use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::b::stamp_signal::StampSignal;
use crate::c::stamp_observer::StampObserver;
use crate::d::index::Index;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
struct Fixture {
    rows: Mutex<BTreeMap<EntryId, (Stamp, Vec<u8>, Vec<u8>)>>,
    signal: Arc<StampSignal>,
}
impl Fixture {
    fn new(rows: &[(u64, u64)]) -> Box<dyn Index> {
        let maximum = rows.iter().map(|row| row.1).max().unwrap_or(0);
        Box::new(Self {
            rows: Mutex::new(
                rows
                    .iter()
                    .map(|&(id, stamp)| (
                        EntryId(id),
                        (Stamp(stamp), vec![0, 0], vec![7]),
                    ))
                    .collect(),
            ),
            signal: StampSignal::new(Stamp(maximum)),
        })
    }
}
impl Index for Fixture {
    fn dtype(&self) -> DTypeD {
        DTypeD::F16
    }
    fn access_methods(&self) -> &[AccessMethod] {
        &[]
    }
    fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.rows.lock().unwrap().get(&id).map(|row| row.0)
    }
    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        self.rows.lock().unwrap().iter().map(|(&id, row)| (id, row.0)).collect()
    }
    fn read(&self, id: EntryId) -> PayloadIndex {
        self.rows
            .lock()
            .unwrap()
            .get(&id)
            .map(|row| PayloadIndex {
                vector: SharedBytes(row.1.clone().into()),
                meta: SharedBytes(row.2.clone().into()),
            })
            .unwrap_or_default()
    }
    fn write(&self, id: EntryId, payload: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        let mut rows = self.rows.lock().unwrap();
        let stamp = Stamp(self.signal.observer().seen.0 + 1);
        rows.insert(id, (stamp, payload.vector.to_vec(), payload.meta.to_vec()));
        self.signal.publish(stamp);
        Ok(stamp)
    }
    fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        let mut rows = self.rows.lock().unwrap();
        if rows.remove(&id).is_none() {
            return Ok(None);
        }
        let stamp = Stamp(self.signal.observer().seen.0 + 1);
        self.signal.publish(stamp);
        Ok(Some(stamp))
    }
    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }
}
fn payload() -> PayloadRef<'static> {
    PayloadRef {
        vector: &[0, 60],
        meta: &[9, 8],
    }
}
#[test]
fn ordered_prefixes_keep_overlapping_local_ids_and_empty_children() {
    let view = FileIndexView::new(
            vec![
                Fixture::new(& [(1, 2), (9, 3)]), Fixture::new(& []), Fixture::new(& [(1,
                1)])
            ],
        )
        .unwrap();
    let ids: Vec<_> = view.stamps().iter().map(|row| row.0.0).collect();
    assert_eq!(ids, [1, 9, (2u64 << 32) | 1]);
    assert_eq!(view.split(EntryId((2u64 << 32) | 1)), Some((2, EntryId(1))));
    assert_eq!(view.stamp(EntryId((2u64 << 32) | 1)), Some(Stamp(4)));
    assert!(view.read(EntryId(1u64 << 32)).vector.is_empty());
}
#[test]
fn earlier_child_mutations_advance_beyond_larger_local_watermark() {
    let view = FileIndexView::new(
            vec![Fixture::new(& [(1, 1)]), Fixture::new(& [(1, 900)])],
        )
        .unwrap();
    let mut observer = view.subscribe();
    let initial = observer.current();
    let written = view.write(EntryId(1), payload()).unwrap();
    assert!(written > initial);
    assert_eq!(observer.wait_newer(Some(Duration::ZERO)), Some(written));
    assert_eq!(view.stamp(EntryId(1)), Some(written));
    assert_eq!(view.subscribe().seen, written);
    assert_eq!(&* view.read(EntryId(1)).meta, & [9, 8]);
    let deleted = view.delete(EntryId((1u64 << 32) | 1)).unwrap().unwrap();
    assert!(deleted > written);
    assert_eq!(observer.wait_newer(Some(Duration::ZERO)), Some(deleted));
    assert_eq!(view.stamp(EntryId((1u64 << 32) | 1)), None);
    assert_eq!(view.delete(EntryId((1u64 << 32) | 1)).unwrap(), None);
    assert_eq!(view.subscribe().seen, deleted);
    assert_eq!(observer.wait_newer(Some(Duration::ZERO)), None);
}
#[test]
fn write_many_preserves_order_and_stops_at_invalid_prefix() {
    let view = FileIndexView::new(vec![Fixture::new(& []), Fixture::new(& [])]).unwrap();
    assert!(
        view.write_many(& [(EntryId((1u64 << 32) | 2), payload()), (EntryId(2u64 << 32),
        payload()), (EntryId(1), payload())]).is_err()
    );
    assert!(view.stamp(EntryId((1u64 << 32) | 2)).is_some());
    assert!(view.stamp(EntryId(1)).is_none());
    let written = view
        .write_many(&[(EntryId((1u64 << 32) | 2), payload()), (EntryId(1), payload())])
        .unwrap();
    assert!(written[0].1 < written[1].1);
    assert!(view.stamps().windows(2).all(| rows | rows[0].0 < rows[1].0));
}
#[test]
fn unrepresentable_local_ids_are_rejected_not_truncated() {
    assert!(
        FileIndexView::new(vec![Fixture::new(& [(u64::from(u32::MAX) + 1, 1)])]).is_err()
    );
    assert!(FileIndexView::new(vec![Fixture::new(& [(0, 1)])]).is_err());
    let view = FileIndexView::new(vec![Fixture::new(& [(u64::from(u32::MAX), 1)])])
        .unwrap();
    assert_eq!(view.stamps() [0].0, EntryId(u64::from(u32::MAX)));
}
#[test]
fn stamp_exhaustion_is_checked_before_mutation() {
    assert!(
        FileIndexView::new(vec![Fixture::new(& [(1, u64::MAX)]), Fixture::new(& [(1,
        1)])]).is_err()
    );
    let view = FileIndexView::new(vec![Fixture::new(& [(1, u64::MAX)])]).unwrap();
    assert!(view.write(EntryId(1), payload()).is_err());
    assert!(view.delete(EntryId(1)).is_err());
    assert_eq!(&* view.read(EntryId(1)).meta, & [7]);
}
#[test]
fn empty_view_has_no_entries_or_successful_writes() {
    let view = FileIndexView::new(Vec::new()).unwrap();
    assert!(view.stamps().is_empty());
    assert_eq!(view.subscribe().seen, Stamp(0));
    assert!(view.read(EntryId(1)).vector.is_empty());
    assert!(view.write(EntryId(1), payload()).is_err());
    assert!(view.delete(EntryId(1)).is_err());
    assert!(view.access_methods().is_empty());
    assert!(view.root().is_err());
    assert!(view.byte_ranges(EntryId(1), EntryId(2)).is_err());
}
