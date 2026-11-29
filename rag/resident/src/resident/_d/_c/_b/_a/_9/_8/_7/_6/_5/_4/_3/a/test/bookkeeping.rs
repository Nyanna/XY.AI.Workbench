use super::*;
use crate::resident::_d::_c::_b::_a::_9::_8::_7::_6::_5::_4::_3::_2::a::arenas::{
    ArenaCapacities, Budget,
};

fn setupBookkeeping(cap: u64) -> Bookkeeping {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::Weights, cap);
    caps.set(ArenaKind::Staging, cap);
    let set = Arc::new(ArenaSet::new(caps));
    let budget = Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    };
    set.ensure(ArenaKind::Weights, &budget).unwrap();
    set.ensure(ArenaKind::Staging, &budget).unwrap();
    Bookkeeping::new(set)
}

const WBookkeeping: ArenaKind = ArenaKind::Weights;

#[test]
fn first_fit_and_errors() {
    let b = setupBookkeeping(100);
    assert_eq!(b.allocate(WBookkeeping, 0), Err(AllocError::ZeroLength));
    assert_eq!(
        b.allocate(ArenaKind::Workspace, 1),
        Err(AllocError::ArenaNotCreated {
            arena: ArenaKind::Workspace
        })
    );
    let a = b.allocate(WBookkeeping, 40).unwrap();
    let c = b.allocate(WBookkeeping, 40).unwrap();
    assert_eq!((a.offset(), c.offset()), (0, 40));
    assert_eq!(
        b.allocate(WBookkeeping, 30),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 30,
            free: 20
        })
    );
    b.free(WBookkeeping, &a).unwrap();
    let d = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(d.offset(), 0);
    assert_eq!(b.live_bytes(WBookkeeping), 50);
}

#[test]
fn fragmentation_reports_total_free() {
    let b = setupBookkeeping(30);
    let x = b.allocate(WBookkeeping, 10).unwrap();
    let _y = b.allocate(WBookkeeping, 10).unwrap();
    let z = b.allocate(WBookkeeping, 10).unwrap();
    b.free(WBookkeeping, &x).unwrap();
    b.free(WBookkeeping, &z).unwrap();
    assert_eq!(
        b.allocate(WBookkeeping, 20),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 20,
            free: 20
        })
    );
}

#[test]
fn generations_and_liveness() {
    let b = setupBookkeeping(100);
    let r0 = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(r0.generation(), Generation(0));
    assert!(b.is_live(&r0));
    b.free(WBookkeeping, &r0).unwrap();
    assert!(!b.is_live(&r0));
    assert_eq!(b.free(WBookkeeping, &r0), Err(FreeError::AlreadyFreed));
    let r1 = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(r1.generation(), Generation(1));
    assert!(b.is_live(&r1) && !b.is_live(&r0));
    assert_eq!(b.free(WBookkeeping, &r0), Err(FreeError::Mismatch));
    let s = b.allocate(ArenaKind::Staging, 10).unwrap();
    assert_eq!(s.generation(), Generation(0));
}

#[test]
fn strict_free_errors() {
    let b = setupBookkeeping(100);
    let r = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(
        b.free(ArenaKind::Staging, &r),
        Err(FreeError::ForeignArena {
            expected: ArenaKind::Staging,
            found: WBookkeeping
        })
    );
    let other_len = RegionHandle::new(WBookkeeping, r.offset(), 5, r.generation()).unwrap();
    assert_eq!(b.free(WBookkeeping, &other_len), Err(FreeError::Mismatch));
    let unknown = RegionHandle::new(WBookkeeping, 50, r.len(), r.generation()).unwrap();
    assert_eq!(b.free(WBookkeeping, &unknown), Err(FreeError::UnknownRegion));
    assert!(b.is_live(&r));
}

#[test]
fn release_or_ignore_and_resolve() {
    let b = setupBookkeeping(100);
    let r = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(b.resolve(&r), Some((0, 10)));
    assert_eq!(b.release_or_ignore(&r), ReleaseOutcome::Released);
    assert_eq!(b.release_or_ignore(&r), ReleaseOutcome::IgnoredStale);
    assert_eq!(b.resolve(&r), None);
    assert_eq!(b.live_bytes(WBookkeeping), 0);
}

#[test]
fn fault_injection() {
    let b = setupBookkeeping(100);
    b.inject_alloc_failure(WBookkeeping, 2);
    assert_eq!(b.allocate(WBookkeeping, 0), Err(AllocError::ZeroLength));
    assert!(b.allocate(ArenaKind::Staging, 5).is_ok());
    assert_eq!(
        b.allocate(WBookkeeping, 5),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 5,
            free: 100
        })
    );
    assert!(b.allocate(WBookkeeping, 5).is_err());
    let r = b.allocate(WBookkeeping, 5).unwrap();
    assert_eq!((r.offset(), r.generation()), (0, Generation(0)));
    b.inject_alloc_failure(WBookkeeping, 5);
    b.clear_alloc_failure(WBookkeeping);
    assert!(b.allocate(WBookkeeping, 5).is_ok());
}

#[test]
fn zero_capacity() {
    let b = setupBookkeeping(0);
    assert_eq!(
        b.allocate(WBookkeeping, 1),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 1,
            free: 0
        })
    );
}

#[test]
fn concurrent_no_overlap_and_single_free() {
    let b = Arc::new(setupBookkeeping(1000));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let b = b.clone();
            std::thread::spawn(move || {
                (0..20).filter_map(|_| b.allocate(WBookkeeping, 10).ok()).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all: Vec<RegionHandle> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    all.sort_by_key(|r| r.offset());
    for w in all.windows(2) {
        assert!(w[0].offset() + w[0].len() <= w[1].offset());
    }
    assert!(b.live_bytes(WBookkeeping) <= 1000);

    let r = all[0];
    let results: Vec<_> = (0..4)
        .map(|_| {
            let b = b.clone();
            std::thread::spawn(move || b.free(WBookkeeping, &r))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(results
        .iter()
        .filter_map(|r| r.as_ref().err())
        .all(|e| *e == FreeError::AlreadyFreed));
}
